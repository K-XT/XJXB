"""cargo 调用与 JSON 解码。

只返回结构化数据；失败统一转成 :class:`CargoEnvError`，由入口映射为 ``EXIT_ENV``。
"""

import json
import subprocess
from pathlib import Path


class CargoEnvError(RuntimeError):
    """cargo 不可用或调用失败（环境问题，不是契约违规）。"""


def run_cargo(args, root: Path) -> str:
    try:
        completed = subprocess.run(
            ["cargo", *args],
            cwd=str(root),
            capture_output=True,
            text=True,
            # cargo 输出固定为 UTF-8；Windows 默认按 locale(GBK) 解码会让含中文
            # 路径（如 F:\星际学伴\XJXB）的字节触发 UnicodeDecodeError。
            encoding="utf-8",
            errors="replace",
            check=False,
        )
    except FileNotFoundError as exc:
        raise CargoEnvError("cargo 不可用：未找到可执行文件") from exc
    if completed.returncode != 0:
        stderr = completed.stderr.strip().splitlines()
        reason = stderr[-1] if stderr else f"exit={completed.returncode}"
        raise CargoEnvError(f"cargo {' '.join(args)} 失败：{reason}")
    return completed.stdout


def metadata(root: Path) -> dict:
    return json.loads(run_cargo(["metadata", "--format-version", "1"], root))


def package_names(metadata_json: dict) -> dict:
    return {package["id"]: package["name"] for package in metadata_json["packages"]}


def member_names(metadata_json: dict) -> list:
    workspace_members = set(metadata_json.get("workspace_members", ()))
    if not workspace_members:
        return sorted(package["name"] for package in metadata_json["packages"])
    return sorted(
        package["name"]
        for package in metadata_json["packages"]
        if package["id"] in workspace_members
    )


def normal_edges(metadata_json: dict) -> list:
    """返回 workspace 内部、kind 为普通依赖的边，形如 ``[(from, to), ...]``。"""
    names = package_names(metadata_json)
    edges = []
    for node in metadata_json["resolve"]["nodes"]:
        source = names[node["id"]]
        if not source.startswith("sc-"):
            continue
        for dep in node["deps"]:
            target = names[dep["pkg"]]
            if not target.startswith("sc-"):
                continue
            if any(kind["kind"] in (None, "normal") for kind in dep["dep_kinds"]):
                edges.append((source, target))
    return sorted(edges)


def tree_lines(root: Path, crate: str) -> list:
    output = run_cargo(
        ["tree", "-p", crate, "--edges", "normal", "--depth", "1"],
        root,
    )
    return [line for line in output.splitlines() if line.strip()]