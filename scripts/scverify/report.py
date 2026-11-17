"""输出格式与退出码语义。

所有校验入口统一使用：结果行 ``[PASS]/[FAIL] <中文检查名> (<check_fn>) :: <计数证据>``，
摘要行 ``SUMMARY passed=<n> failed=<m> exit=<code>``。本模块不做判定。
"""

import sys


def report_pass(name: str, check_fn: str, evidence: str) -> None:
    print(f"[PASS] {name} ({check_fn}) :: {evidence}")


def report_fail(name: str, check_fn: str, evidence: str) -> None:
    print(f"[FAIL] {name} ({check_fn}) :: {evidence}")


def report_detail(detail: str) -> None:
    print(f"  - {detail}")


def summary(passed: int, failed: int, exit_code: int) -> int:
    print(f"SUMMARY passed={passed} failed={failed} exit={exit_code}")
    return exit_code


def emit(passed: int, failed: int, exit_code: int) -> None:
    sys.exit(summary(passed, failed, exit_code))