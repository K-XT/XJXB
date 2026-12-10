#!/usr/bin/env python3
"""仓库卫生与语言分层校验：8 条断言 + I-1…I-4 计数证据。

用法：``python3 -B scripts/check_repo_hygiene.py [--root <dir>]``
"""

import argparse
import ast
import sys
import tomllib
from pathlib import Path

from scverify import contracts, report
from scverify.scan import find_lines, iter_files, layer_of, path_owner, read_text

ENTRY_MAX_LINES = 15
SKELETON_PHASE_CRATES = set()
BUSINESS_KEYWORDS = ("struct ", "enum ", "impl ", "trait ", "use ", "const ", "static ")
ABS_PATH_MARKERS = ("/" + "Users/", "/" + "home/")
LOCAL_TOOL_MODULES = (
    "scverify",
    "e2e",
    "tests",
    "verify_deps",
    "check_ci_contract",
    "check_repo_hygiene",
)
SOURCE_SUFFIXES = (".py", ".js", ".ts", ".tsx", ".css", ".swift", ".kt", ".sh")


def _entry_files(root):
    base = Path(root)
    return sorted(base.glob("crates/*/src/lib.rs")) + sorted(base.glob("crates/*/src/main.rs"))


def _is_extension_file(rel, rule):
    if not rel.startswith(contracts.EXTENSION_PATH_PREFIX):
        return False
    if contracts.EXTENSION_OWNER_TASK not in rule.owner_task:
        return False
    name = Path(rel).name
    suffix = Path(name).suffix.lower()
    return (
        suffix in contracts.EXTENSION_ALLOWED_SUFFIXES
        or name in contracts.EXTENSION_ALLOWED_BASENAMES
    )


def check_file_whitelist(root):
    files = iter_files(root)
    violations = []
    for rel in files:
        rule = layer_of(rel)
        if rule is None:
            name = Path(rel).name
            suffix = Path(name).suffix.lower()
            owner = path_owner(rel)
            if owner is not None:
                violations.append(f"{rel} :: {owner.layer_id} 不允许 {suffix or name}")
            else:
                violations.append(f"{rel} :: 未归入 L1-L5 任一层（默认拒绝）")
            continue
        if rule.layer_id == "L5":
            if _is_extension_file(rel, rule):
                continue
        name = Path(rel).name
        suffix = Path(name).suffix.lower()
        if name in rule.allowed_manifest_basenames or suffix in rule.allowed_source_suffixes:
            continue
        violations.append(
            f"{rel} :: {rule.layer_id} 不允许 {suffix or name}（归属 {rule.owner_task}）"
        )
    return (not violations), f"files={len(files)} violations={len(violations)}", violations


def _is_extension_artifact_allowed(name):
    suffix = Path(name).suffix.lower()
    return (
        suffix in contracts.EXTENSION_ALLOWED_SUFFIXES
        or name in contracts.EXTENSION_ALLOWED_BASENAMES
    )


def check_forbidden_artifacts(root):
    hits = []
    for rel in iter_files(root):
        name = Path(rel).name
        parts = Path(rel).parts
        if name == "package.json":
            hits.append(f"{rel} :: 禁止产物 package.json")
            continue
        if rel.startswith(contracts.EXTENSION_PATH_PREFIX) and _is_extension_artifact_allowed(name):
            continue
        rule = layer_of(rel)
        if rule is not None and rule.layer_id == "L5":
            suffix = Path(name).suffix.lower()
            if (
                name in rule.allowed_manifest_basenames
                or suffix in rule.allowed_source_suffixes
            ):
                continue
        for pattern in contracts.FORBIDDEN_ARTIFACT_PATTERNS:
            if pattern == "node_modules":
                if pattern in parts:
                    hits.append(f"{rel} :: 出现 node_modules")
            elif pattern.startswith("."):
                if name.endswith(pattern):
                    hits.append(f"{rel} :: 禁止产物 {pattern}")
            elif name == pattern:
                hits.append(f"{rel} :: 禁止产物 {pattern}")
    return (not hits), f"hits={len(hits)}", hits


def check_cloud_keyword(root):
    hits = []
    for rel in iter_files(root):
        for line_no, keyword in find_lines(Path(root) / rel, contracts.CLOUD_KEYWORDS):
            hits.append(f"{rel}:{line_no} :: 红线词 {keyword}")
    return (not hits), f"hits={len(hits)}", hits


def check_abs_path(root):
    hits = []
    for rel in iter_files(root):
        for line_no, marker in find_lines(Path(root) / rel, ABS_PATH_MARKERS):
            hits.append(f"{rel}:{line_no} :: 绝对路径 {marker}")
    return (not hits), f"hits={len(hits)}", hits


def check_crate_header(root):
    entries = _entry_files(root)
    violations = []
    for path in entries:
        rel = path.relative_to(root).as_posix()
        text = read_text(path)
        if "//!" not in text:
            violations.append(f"{rel} :: 缺少 //! 文档注释")
        if "不做" not in text:
            violations.append(f"{rel} :: 缺少“本 crate 不做”声明")
    ok = len(entries) == contracts.EXPECTED_CRATE_COUNT and not violations
    return ok, f"entries={len(entries)} violations={len(violations)}", violations


def check_skeleton_size(root):
    """仅对"骨架期 crate"断言入口体积与无业务关键字。

    某个 crate 进入业务切片时，把它从 SKELETON_PHASE_CRATES 移除即可，
    无需删除断言本身，避免 T-06 的骨架约束被整体废除。
    """
    violations = []
    entries = _entry_files(root)
    checked = 0
    for path in entries:
        rel = path.relative_to(root).as_posix()
        crate = rel.split("/")[1] if rel.startswith("crates/") else ""
        if crate not in SKELETON_PHASE_CRATES:
            continue
        checked += 1
        text = read_text(path)
        line_count = len(text.splitlines())
        if line_count > ENTRY_MAX_LINES:
            violations.append(f"{rel} :: 行数 {line_count} > {ENTRY_MAX_LINES}")
        code_text = "\n".join(
            line for line in text.splitlines() if not line.strip().startswith("//")
        )
        for keyword in BUSINESS_KEYWORDS:
            if keyword in code_text:
                violations.append(f"{rel} :: 出现业务关键字 {keyword.strip()}")
    ok = not violations
    return ok, f"entries={len(entries)} checked={checked} violations={len(violations)}", violations


def check_script_stdlib_only(root):
    allowed = set(sys.stdlib_module_names) | set(LOCAL_TOOL_MODULES)
    violations = []
    scripts = sorted(Path(root).glob("scripts/**/*.py"))
    for path in scripts:
        rel = path.relative_to(root).as_posix()
        parsed = ast.parse(read_text(path))
        for node in ast.walk(parsed):
            if isinstance(node, ast.Import):
                for alias in node.names:
                    root_name = alias.name.split(".")[0]
                    if root_name not in allowed:
                        violations.append(f"{rel}:{node.lineno} :: 非标准库依赖 {alias.name}")
            elif isinstance(node, ast.ImportFrom):
                if node.level:
                    continue
                if node.module:
                    root_name = node.module.split(".")[0]
                    if root_name not in allowed:
                        violations.append(f"{rel}:{node.lineno} :: 非标准库依赖 {node.module}")
    ok = not violations
    return ok, f"scripts={len(scripts)} violations={len(violations)}", violations


def check_py_deps_empty(root):
    manifest = Path(root) / "scripts" / "pyproject.toml"
    if not manifest.exists():
        return False, "missing=scripts/pyproject.toml", ("缺失依赖声明",)
    data = tomllib.loads(read_text(manifest))
    dependencies = data.get("project", {}).get("dependencies")
    ok = dependencies == []
    evidence = f"dependencies={dependencies}"
    details = () if ok else (f"第三方依赖：{dependencies}",)
    return ok, evidence, details


def invariant_lines(root):
    files = iter_files(root)
    rust_sources = [rel for rel in files if rel.startswith("crates/") and rel.endswith(".rs")]
    tool_sources = [rel for rel in files if rel.startswith("scripts/") and rel.endswith(".py")]
    non_rust = [rel for rel in files if rel.endswith(SOURCE_SUFFIXES)]
    tool_part = [rel for rel in non_rust if rel.startswith("scripts/")]
    platform_part = [
        rel for rel in non_rust if (layer := layer_of(rel)) is not None and layer.layer_id == "L5"
    ]
    other_part = [
        rel for rel in non_rust if rel not in tool_part and rel not in platform_part
    ]
    forbidden_count = len(check_forbidden_artifacts(root)[2])
    return [
        f"I-1 rust_sources={len(rust_sources)} suffixes=[.rs]",
        f"I-2 tool_sources={len(tool_sources)} suffixes=[.py]",
        f"I-3 nonrust_tool_sources={len(tool_part)} all_in=tool_layer",
        f"I-3b platform_binding_sources={len(platform_part)} all_in=platform_layer",
        f"I-3c other_nonrust_sources={len(other_part)}",
        f"I-4 forbidden_hits={forbidden_count}",
    ]


def run_checks(root):
    return [
        ("文件类型符合 L1-L5 分层", "check_file_whitelist", check_file_whitelist(root)),
        ("禁止产物计数为 0", "check_forbidden_artifacts", check_forbidden_artifacts(root)),
        ("云调用红线词计数为 0", "check_cloud_keyword", check_cloud_keyword(root)),
        ("无绝对路径残留", "check_abs_path", check_abs_path(root)),
        ("入口注释含职责与不做", "check_crate_header", check_crate_header(root)),
        ("入口体积与业务关键字达标", "check_skeleton_size", check_skeleton_size(root)),
        ("脚本仅使用标准库", "check_script_stdlib_only", check_script_stdlib_only(root)),
        ("pyproject 零第三方依赖", "check_py_deps_empty", check_py_deps_empty(root)),
    ]


def main(argv=None):
    parser = argparse.ArgumentParser(description="仓库卫生与语言分层校验")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()

    passed = 0
    failed = 0
    for name, check_fn, (ok, evidence, details) in run_checks(root):
        if ok:
            report.report_pass(name, check_fn, evidence)
            passed += 1
        else:
            report.report_fail(name, check_fn, evidence)
            failed += 1
            for detail in details:
                report.report_detail(detail)

    for line in invariant_lines(root):
        report.report_detail(line)

    exit_code = contracts.EXIT_OK if failed == 0 else contracts.EXIT_CONTRACT
    report.emit(passed, failed, exit_code)


if __name__ == "__main__":
    main()
