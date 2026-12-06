#!/usr/bin/env python3
"""依赖方向总校验：spec §5.2 的 8 条规则 + 契约指纹。

用法：``python3 -B scripts/verify_deps.py [--root <dir>]``

判定逻辑只存在于本文件；``scverify`` 只提供数据、输出、cargo 调用与文件枚举。
"""

import argparse
import hashlib
import re
import sys
from pathlib import Path

from scverify import cargo, contracts, report
from scverify.scan import read_text

ALLOWED_HEADER = "| crate | 允许依赖的 workspace crate |"
SPEC_RELATIVE = Path("docs/dependency-contract.md")
FORBIDDEN_IN_CORE = ("reqwest", "tokio", "tauri")


def _result(ok, evidence, details=()):
    return ok, evidence, tuple(details)


def _clean_cell(cell):
    return cell.strip().strip("`").strip()


def load_allowed_edges(spec_path):
    """从 spec.md §5.2.1-3 表格解析允许依赖边；不复制常量。"""
    lines = read_text(spec_path).splitlines()
    start = None
    for index, line in enumerate(lines):
        if ALLOWED_HEADER in line:
            start = index + 2
            break
    if start is None:
        raise ValueError("spec.md 缺少 §5.2.1-3 允许依赖边表格")

    members = set(contracts.EXPECTED_MEMBER_NAMES)
    edges = []
    for line in lines[start:]:
        if not line.strip().startswith("|"):
            break
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 2:
            continue
        source = _clean_cell(cells[0])
        if source not in members:
            continue
        target_cell = cells[1]
        if "无" in target_cell:
            continue
        if "全部业务 crate" in target_cell:
            targets = sorted(members - {source, "sc-cli"})
        else:
            targets = re.findall(r"`(sc-[a-z]+)`", target_cell)
        for target in targets:
            edges.append((source, target))
    return sorted(edges)


def contract_sha256(spec_path):
    text = read_text(spec_path)
    start = text.index(ALLOWED_HEADER)
    end = text.find("\n\n", start)
    block = text[start : end if end != -1 else len(text)]
    return hashlib.sha256(block.encode("utf-8")).hexdigest()


def check_member_set(metadata_json, root=None):
    names = cargo.member_names(metadata_json)
    expected = list(contracts.EXPECTED_MEMBER_NAMES)
    expected_count = contracts.EXPECTED_MEMBER_COUNT
    ok = len(names) == expected_count and sorted(names) == sorted(expected)
    evidence = f"期望 {expected_count}，实际 {len(names)}；members={','.join(names)}"
    details = []
    if not ok:
        details.append(f"missing={sorted(set(expected) - set(names))}")
        details.append(f"unexpected={sorted(set(names) - set(expected))}")
    return _result(ok, evidence, details)


def check_member_paths(metadata_json, root):
    failures = []
    checked = 0
    for package in metadata_json["packages"]:
        name = package["name"]
        if name not in contracts.EXPECTED_MEMBER_NAMES:
            continue
        if name == "sc-desktop":
            expected = (Path(root) / "apps" / "desktop" / "Cargo.toml").resolve()
        elif name == "workbuddy-broker":
            expected = (Path(root) / "apps" / "workbuddy-broker" / "Cargo.toml").resolve()
        else:
            expected = (Path(root) / "crates" / name / "Cargo.toml").resolve()
        actual = Path(package["manifest_path"]).resolve()
        checked += 1
        if actual != expected:
            failures.append(f"{name} -> {actual} :: 期望 {expected}")
    ok = checked == contracts.EXPECTED_MEMBER_COUNT and not failures
    return _result(ok, f"expected_paths={checked} violations={len(failures)}", failures)


def check_edge_set(metadata_json, allowed_edges):
    actual = set(cargo.normal_edges(metadata_json))
    allowed = set(allowed_edges)
    missing = sorted(allowed - actual)
    unexpected = sorted(actual - allowed)
    count_ok = len(allowed) == contracts.EXPECTED_ALLOWED_EDGE_COUNT
    ok = count_ok and not missing and not unexpected
    evidence = (
        f"allowed={len(allowed)} actual={len(actual)} "
        f"missing={len(missing)} unexpected={len(unexpected)}"
    )
    details = []
    if not count_ok:
        details.append(
            f"允许矩阵边数 {len(allowed)} != 契约 {contracts.EXPECTED_ALLOWED_EDGE_COUNT}"
        )
    details.extend(f"缺边 {source} -> {target}" for source, target in missing)
    details.extend(f"未登记边 {source} -> {target}" for source, target in unexpected)
    return _result(ok, evidence, details)


def compute_ranks(allowed_edges):
    """由允许矩阵推导层级 rank（最长路径松弛），不硬编码反向边。"""
    nodes = {node for edge in allowed_edges for node in edge}
    ranks = {node: 0 for node in nodes}
    for _ in range(len(nodes)):
        changed = False
        for source, target in allowed_edges:
            if ranks[target] + 1 > ranks[source]:
                ranks[source] = ranks[target] + 1
                changed = True
        if not changed:
            break
    return ranks


def check_reverse_edges(metadata_json, allowed_edges):
    ranks = compute_ranks(allowed_edges)
    violations = []
    for source, target in cargo.normal_edges(metadata_json):
        if source in ranks and target in ranks and ranks[source] <= ranks[target]:
            violations.append(
                f"{source} -> {target} :: 反向或同级依赖（rank {ranks[source]} <= {ranks[target]}）"
            )
    ok = not violations
    return _result(ok, f"ranks={len(ranks)} violations={len(violations)}", violations)


def _tree_hits(root, crate, needles):
    if root is None:
        return None
    try:
        text = "\n".join(cargo.tree_lines(root, crate))
    except cargo.CargoEnvError:
        return None
    return sum(text.count(needle) for needle in needles)


def check_leaf_purity(metadata_json, root=None):
    core_edges = [
        (source, target)
        for source, target in cargo.normal_edges(metadata_json)
        if source == "sc-core"
    ]
    hits = _tree_hits(root, "sc-core", FORBIDDEN_IN_CORE)
    tree_state = "unverified" if hits is None else str(hits)
    ok = not core_edges and hits in (None, 0)
    details = [f"sc-core -> {target}" for _, target in core_edges]
    return _result(
        ok,
        f"core_sc_deps={len(core_edges)} forbidden_hits={tree_state}",
        details,
    )


def check_agent_no_store(metadata_json, root=None):
    edges = [
        (source, target)
        for source, target in cargo.normal_edges(metadata_json)
        if source == "sc-agent" and target == "sc-store"
    ]
    hits = _tree_hits(root, "sc-agent", ("sc-store",))
    tree_state = "unverified" if hits is None else str(hits)
    ok = not edges and hits in (None, 0)
    return _result(
        ok,
        f"agent_store_edges={len(edges)} tree_hits={tree_state}（agent.md R3）",
        [f"sc-agent -> sc-store :: 违反 R3"] if edges else [],
    )


def check_no_cycle(metadata_json, allowed_edges=None):
    adjacency = {}
    for source, target in cargo.normal_edges(metadata_json):
        adjacency.setdefault(source, set()).add(target)
    state = {}
    cycles = []

    def visit(node, path):
        state[node] = "visiting"
        for neighbour in sorted(adjacency.get(node, ())):
            if state.get(neighbour) == "visiting":
                cycles.append(" -> ".join([*path, node, neighbour]))
            elif state.get(neighbour) is None:
                visit(neighbour, [*path, node])
        state[node] = "done"

    for node in sorted(adjacency):
        if state.get(node) is None:
            visit(node, [])
    ok = not cycles
    return _result(ok, f"nodes={len(adjacency)} cycles={len(cycles)}", cycles)


def check_dev_edges(metadata_json, root=None):
    names = cargo.package_names(metadata_json)
    workspace = {name for name in names.values() if name.startswith("sc-")}
    dev = 0
    build = 0
    for node in metadata_json["resolve"]["nodes"]:
        source = names[node["id"]]
        if source not in workspace:
            continue
        for dep in node["deps"]:
            target = names[dep["pkg"]]
            if target not in workspace:
                continue
            for kind in dep["dep_kinds"]:
                if kind["kind"] == "dev":
                    dev += 1
                elif kind["kind"] == "build":
                    build += 1
    ok = dev == 0 and build == 0
    return _result(ok, f"dev_edges={dev} build_edges={build}")


def check_external_deps(metadata_json, root=None):
    workspace_names = set(contracts.EXPECTED_MEMBER_NAMES)
    direct = {
        dependency["name"]
        for package in metadata_json["packages"]
        if package["name"] in workspace_names
        for dependency in package.get("dependencies", ())
        if dependency["name"] not in workspace_names
    }
    allowed = set(contracts.ALLOWED_DIRECT_EXTERNAL_DEPENDENCIES)
    unlisted = sorted(direct - allowed)
    stale = sorted(allowed - direct)
    ok = not unlisted and not stale
    evidence = (
        f"packages={len(metadata_json['packages'])} direct={len(direct)} "
        f"allowed={len(allowed)} "
        f"unlisted={len(unlisted)} stale={len(stale)}"
    )
    details = [f"未登记直接依赖 {name}" for name in unlisted]
    details.extend(f"允许清单条目未出现 {name}" for name in stale)
    return _result(ok, evidence, details)


def run_checks(root, metadata_json, allowed_edges):
    return [
        ("成员集合精确为 11", "check_member_set", check_member_set(metadata_json)),
        ("成员路径符合 crates/<name>", "check_member_paths", check_member_paths(metadata_json, root)),
        ("依赖边双向差集为空", "check_edge_set", check_edge_set(metadata_json, allowed_edges)),
        ("无反向或同级依赖", "check_reverse_edges", check_reverse_edges(metadata_json, allowed_edges)),
        ("sc-core 为叶子且无禁用库", "check_leaf_purity", check_leaf_purity(metadata_json, root)),
        ("sc-agent 不依赖 sc-store（R3）", "check_agent_no_store", check_agent_no_store(metadata_json, root)),
        ("依赖图无环", "check_no_cycle", check_no_cycle(metadata_json)),
        ("无 dev/build 依赖边", "check_dev_edges", check_dev_edges(metadata_json)),
        ("直接外部依赖在允许清单", "check_external_deps", check_external_deps(metadata_json)),
    ]


def main(argv=None):
    parser = argparse.ArgumentParser(description="依赖方向总校验")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    spec_path = root / SPEC_RELATIVE

    if not spec_path.exists():
        report.report_fail("允许依赖矩阵可读取", "load_allowed_edges", f"missing={spec_path}")
        report.emit(0, 1, contracts.EXIT_ENV)
        return

    try:
        allowed_edges = load_allowed_edges(spec_path)
        metadata_json = cargo.metadata(root)
    except ValueError as exc:
        report.report_fail("允许依赖矩阵可解析", "load_allowed_edges", str(exc))
        report.emit(0, 1, contracts.EXIT_CONTRACT)
        return
    except cargo.CargoEnvError as exc:
        report.report_fail("cargo 环境可用", "cargo.metadata", str(exc))
        report.emit(0, 1, contracts.EXIT_ENV)
        return

    passed = 0
    failed = 0
    for name, check_fn, (ok, evidence, details) in run_checks(root, metadata_json, allowed_edges):
        if ok:
            report.report_pass(name, check_fn, evidence)
            passed += 1
        else:
            report.report_fail(name, check_fn, evidence)
            failed += 1
            for detail in details:
                report.report_detail(detail)

    print(f"CONTRACT_SHA256={contract_sha256(spec_path)}")
    exit_code = contracts.EXIT_OK if failed == 0 else contracts.EXIT_CONTRACT
    report.emit(passed, failed, exit_code)


if __name__ == "__main__":
    main()
