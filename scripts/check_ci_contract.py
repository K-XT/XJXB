#!/usr/bin/env python3
"""CI 工作流文本契约校验：7 条静态断言。

用法：``python3 -B scripts/check_ci_contract.py [--root <dir>]``

本脚本只读解析，不执行工作流。
"""

import argparse
import re
import sys
from pathlib import Path

from scverify import contracts, report
from scverify.scan import read_text

CI_RELATIVE = Path(".github/workflows/ci.yml")
TASK_RE = re.compile(r"^([a-zA-Z][a-zA-Z0-9_-]*):")


def recipe_bodies(text):
    recipes = {}
    current = None
    for line in text.splitlines():
        matched = TASK_RE.match(line)
        if matched:
            current = matched.group(1)
            recipes[current] = []
            continue
        if current is not None and (line.startswith("\t") or line.startswith("    ")):
            recipes[current].append(line.strip())
        elif line.strip() and not line.startswith((" ", "\t")):
            current = None
    return recipes


def check_ci_trigger(text):
    ok = "pull_request" in text and "push" in text and "branches:" in text
    return ok, f"pull_request={'yes' if 'pull_request' in text else 'no'} push={'yes' if 'push' in text else 'no'}", ()


def check_ci_required_steps(text):
    missing = [ref for ref in contracts.CI_REQUIRED_JUST_REFERENCES if ref not in text]
    return not missing, f"required={len(contracts.CI_REQUIRED_JUST_REFERENCES)} missing={len(missing)}", tuple(missing)


def check_ci_skipped_steps(text):
    missing = [marker for marker in contracts.CI_SKIPPED_MARKERS if marker not in text]
    details = tuple(
        f"skipped 步骤缺失：{marker.replace('[skipped][', '').replace(']', '')}"
        for marker in missing
    )
    return not missing, f"skipped={len(contracts.CI_SKIPPED_MARKERS)} missing={len(missing)}", details


def check_ci_no_masking(text):
    hits = [needle for needle in contracts.CI_FORBIDDEN_STRINGS if needle in text]
    return not hits, f"hits={len(hits)}", tuple(f"禁止字符串：{needle}" for needle in hits)


def check_ci_cache_key(text):
    has_toolchain = "hashFiles('rust-toolchain.toml')" in text
    has_lock = "hashFiles('Cargo.lock')" in text
    ok = has_toolchain and has_lock
    return ok, f"hash_toolchain={has_toolchain} hash_lock={has_lock}", ()


def check_toolchain_pin(text):
    hits = re.findall(r"1\.85(?:\.\d+)?", text)
    return not hits, f"hardcoded_rust_versions={len(hits)}", tuple(f"硬编码 Rust 版本：{hit}" for hit in hits)


def check_no_duplicate_logic(justfile_text):
    bodies = recipe_bodies(justfile_text)
    problems = []
    verify_tasks = {name: lines for name, lines in bodies.items() if name.startswith("verify-")}
    for name, lines in sorted(verify_tasks.items()):
        if not lines:
            problems.append(f"{name} :: 任务体为空")
            continue
        for line in lines:
            if not line.startswith(("python -B", "python3 -B", "node --check", "just verify-")):
                problems.append(f"{name} :: 任务体包含未登记动作：{line}")
            if "cargo metadata" in line or "cargo tree" in line:
                problems.append(f"{name} :: 含重复判定逻辑：{line}")
    ok = bool(verify_tasks) and not problems
    return ok, f"verify_tasks={len(verify_tasks)} violations={len(problems)}", tuple(problems)


def run_checks(ci_text, justfile_text):
    return [
        ("CI 触发范围覆盖 PR 与 main", "check_ci_trigger", check_ci_trigger(ci_text)),
        ("CI 必过步骤齐全", "check_ci_required_steps", check_ci_required_steps(ci_text)),
        ("历史 skipped 已清零", "check_ci_skipped_steps", check_ci_skipped_steps(ci_text)),
        ("CI 无掩盖失败写法", "check_ci_no_masking", check_ci_no_masking(ci_text)),
        ("CI 缓存键含两个哈希", "check_ci_cache_key", check_ci_cache_key(ci_text)),
        ("CI 不硬编码 Rust 版本", "check_toolchain_pin", check_toolchain_pin(ci_text)),
        ("justfile 无第二套判定逻辑", "check_no_duplicate_logic", check_no_duplicate_logic(justfile_text)),
    ]


def main(argv=None):
    parser = argparse.ArgumentParser(description="CI 契约静态校验")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    ci_path = root / CI_RELATIVE
    justfile_path = root / "justfile"

    for path in (ci_path, justfile_path):
        if not path.exists():
            report.report_fail("被检查对象存在", "read_text", f"missing={path}")
            report.emit(0, 1, contracts.EXIT_CONTRACT)
            return

    passed = 0
    failed = 0
    for name, check_fn, (ok, evidence, details) in run_checks(
        read_text(ci_path), read_text(justfile_path)
    ):
        if ok:
            report.report_pass(name, check_fn, evidence)
            passed += 1
        else:
            report.report_fail(name, check_fn, evidence)
            failed += 1
            for detail in details:
                report.report_detail(detail)

    exit_code = contracts.EXIT_OK if failed == 0 else contracts.EXIT_CONTRACT
    report.emit(passed, failed, exit_code)


if __name__ == "__main__":
    main()
