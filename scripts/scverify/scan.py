"""文件枚举与语言分层归层。

只返回 ``(相对路径, 分层规则或 None)``，不做"是否通过"的判定。
"""

import os
from pathlib import Path

from .contracts import (
    LANGUAGE_LAYER_RULES,
    SCAN_EXCLUDED_DIRS,
    SCAN_EXCLUDED_FILES,
    SCAN_EXCLUDED_SUFFIXES,
)

# 版本库元数据：`.git` 既可能是目录（常规 clone），也可能是文件
# （git worktree / submodule 的 gitdir 指针）。两种形态都不属于仓库内容，
# 必须跳过；否则 worktree 的 `.git` 指针会被当成未归层文件报违规，
# 指针里的类 Unix 绝对路径（如 gitdir: 指向某台机器的用户目录）还会误触
# “绝对路径”门禁。
VCS_METADATA_NAMES = frozenset({".git"})


def _excluded_file(name: str) -> bool:
    return name in SCAN_EXCLUDED_FILES or name in VCS_METADATA_NAMES


def _rule_by_id(layer_id: str):
    for rule in LANGUAGE_LAYER_RULES:
        if rule.layer_id == layer_id:
            return rule
    return None


def _excluded_dir(name: str) -> bool:
    if name in SCAN_EXCLUDED_DIRS:
        return True
    return any(name.endswith(suffix) for suffix in SCAN_EXCLUDED_SUFFIXES)


def iter_files(root) -> list:
    base = Path(root)
    collected = []
    for current, dirs, files in os.walk(base):
        dirs[:] = sorted(name for name in dirs if not _excluded_dir(name))
        current_path = Path(current)
        for name in sorted(files):
            if _excluded_file(name):
                continue
            rel = (current_path / name).relative_to(base)
            collected.append(rel.as_posix())
    return sorted(collected)


def _is_root_file(rel_path: str) -> bool:
    return "/" not in rel_path


def _prefix_length(rule, rel_path: str) -> int:
    if rule.layer_id == "L4":
        return 1
    best = 0
    for prefix in rule.path_prefixes:
        if prefix == "":
            if _is_root_file(rel_path):
                best = max(best, 1)
        elif rel_path.startswith(prefix):
            best = max(best, len(prefix))
    return best


def layer_of(rel_path: str):
    """类型候选层 → 候选层内最长前缀 → 同长度 L1/L2 优先 L4。

    L5 先按具体路径前缀判定；随后只保留"允许该文件类型"的候选层，
    再在候选层内取最长前缀，避免 ``crates/*/README.md`` 被 ``crates/``
    前缀误归 L1。未命中任何层返回 ``None``（由调用方判违规）。
    """
    l5 = _rule_by_id("L5")
    if any(rel_path.startswith(prefix) for prefix in l5.path_prefixes):
        return l5

    name = rel_path.rsplit("/", 1)[-1]
    suffix = Path(name).suffix.lower()
    candidates = []
    for rule in LANGUAGE_LAYER_RULES:
        if rule.layer_id == "L5":
            continue
        if suffix in rule.allowed_source_suffixes:
            candidates.append(rule)
        elif name in rule.allowed_manifest_basenames:
            candidates.append(rule)

    if not candidates:
        if rel_path.startswith(".github/") or _is_root_file(rel_path):
            return _rule_by_id("L3")
        return None

    scored = []
    for rule in candidates:
        score = _prefix_length(rule, rel_path)
        if score > 0:
            scored.append((score, rule.layer_id, rule))
    if not scored:
        return None
    scored.sort(key=lambda item: (-item[0], item[1]))
    return scored[0][2]


def path_owner(rel_path: str):
    """返回路径前缀所属层（用于未归层时给出更精确的违规定位）。"""
    owner = None
    best = 0
    for rule in LANGUAGE_LAYER_RULES:
        if rule.layer_id in ("L4", "L5"):
            continue
        for prefix in rule.path_prefixes:
            if prefix and rel_path.startswith(prefix) and len(prefix) > best:
                owner = rule
                best = len(prefix)
    return owner


def read_text(path) -> str:
    with open(path, "r", encoding="utf-8", errors="replace") as handle:
        return handle.read()


def find_lines(path, keywords) -> list:
    """返回 ``[(行号, 关键词), ...]``，只做检索不做判定。"""
    hits = []
    for number, line in enumerate(read_text(path).splitlines(), start=1):
        for keyword in keywords:
            if keyword in line:
                hits.append((number, keyword))
    return hits