#!/usr/bin/env python3
"""占位命令契约校验：5 个占位任务必须存在、不得被改成 0 退出、不得内含构建命令。

用法：``python3 -B scripts/check_placeholders.py [--root <dir>]``
"""

import argparse
import re
import shutil
import subprocess
import sys
from pathlib import Path

from scverify import contracts, report
from scverify.scan import read_text

TASK_RE = re.compile(r"^([a-zA-Z][a-zA-Z0-9_-]*):")
FORBIDDEN_IN_PLACEHOLDER = ("cargo tauri", "trunk", "cargo nextest")


def parse_recipes(text):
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


def check_placeholder_contract(recipes, exit_codes=None):
    problems = []
    observed = []
    for task, owner in contracts.PLACEHOLDER_TASKS.items():
        if task not in recipes:
            problems.append(f"{task} :: 占位任务缺失")
            observed.append(f"{task} exit=missing")
            continue
        body = "\n".join(recipes[task])
        if "未实现" not in body:
            problems.append(f"{task} :: 缺少“未实现”字样")
        if owner not in body:
            problems.append(f"{task} :: 缺少任务编号 {owner}")
        if "exit 1" not in body:
            problems.append(f"{task} :: 缺少 exit 1（骨架期必须非零退出）")
        if exit_codes is None:
            observed.append(f"{task} exit=unverified")
            continue
        code = exit_codes.get(task)
        if code is None:
            observed.append(f"{task} exit=unverified")
            continue
        observed.append(f"{task} exit={code}")
        if code == 0:
            problems.append(f"{task} 退出码 0，违反骨架期契约")
    execution_state = "unverified" if exit_codes is None else "measured"
    evidence = (
        f"placeholders={len(contracts.PLACEHOLDER_TASKS)} "
        f"violations={len(problems)} exec={execution_state}"
    )
    return (not problems), evidence, problems, observed


def check_placeholder_no_build(recipes):
    hits = []
    for task in contracts.PLACEHOLDER_TASKS:
        body = "\n".join(recipes.get(task, []))
        for forbidden in FORBIDDEN_IN_PLACEHOLDER:
            if forbidden in body:
                hits.append(f"{task} :: 含构建命令 {forbidden}")
    ok = not hits
    return ok, f"forbidden_hits={len(hits)}", hits


def collect_exit_codes(root):
    if shutil.which("just") is None:
        return None
    codes = {}
    for task in contracts.PLACEHOLDER_TASKS:
        completed = subprocess.run(
            ["just", task],
            cwd=str(root),
            capture_output=True,
            text=True,
            # 与 scverify/cargo.py 一致：显式 UTF-8，避免 Windows GBK locale 解码失败。
            encoding="utf-8",
            errors="replace",
            check=False,
        )
        codes[task] = completed.returncode
    return codes


def main(argv=None):
    parser = argparse.ArgumentParser(description="占位命令契约校验")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parents[1]))
    args = parser.parse_args(argv)
    root = Path(args.root).resolve()
    justfile = root / "justfile"

    if not justfile.exists():
        report.report_fail("justfile 存在", "parse_recipes", f"missing={justfile}")
        report.emit(0, 1, contracts.EXIT_CONTRACT)
        return

    recipes = parse_recipes(read_text(justfile))
    exit_codes = collect_exit_codes(root)

    passed = 0
    failed = 0

    ok, evidence, problems, observed = check_placeholder_contract(recipes, exit_codes)
    if ok:
        report.report_pass("占位命令存在且非零退出", "check_placeholder_contract", evidence)
        passed += 1
    else:
        report.report_fail("占位命令存在且非零退出", "check_placeholder_contract", evidence)
        failed += 1
        for problem in problems:
            report.report_detail(problem)

    for line in observed:
        report.report_detail(f"实测 {line}")

    ok, evidence, hits = check_placeholder_no_build(recipes)
    if ok:
        report.report_pass("占位命令不含构建动作", "check_placeholder_no_build", evidence)
        passed += 1
    else:
        report.report_fail("占位命令不含构建动作", "check_placeholder_no_build", evidence)
        failed += 1
        for hit in hits:
            report.report_detail(hit)

    if exit_codes is None:
        print("ENV just 不可用：占位命令退出码未验证")
        report.emit(passed, failed + 0, contracts.EXIT_ENV)
        return

    exit_code = contracts.EXIT_OK if failed == 0 else contracts.EXIT_CONTRACT
    report.emit(passed, failed, exit_code)


if __name__ == "__main__":
    main()