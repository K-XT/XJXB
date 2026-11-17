"""测试支撑：临时仓库副本、最小假 cargo metadata、断言助手。

只服务于 unittest 用例，不含任何判定逻辑；绝不写入真实仓库的 crates/。
"""

import contextlib
import json
import shutil
import tempfile
from pathlib import Path

from scverify.contracts import EXPECTED_MEMBER_NAMES

REPO_ROOT = Path(__file__).resolve().parents[2]

_IGNORE = shutil.ignore_patterns(
    "target",
    ".git",
    "__pycache__",
    "*.egg-info",
    ".codeartsdoer",
    "docs",
)


@contextlib.contextmanager
def temp_repo():
    """把真实仓库复制到临时目录；退出时自动清理。"""
    with tempfile.TemporaryDirectory(prefix="scverify-") as tmp:
        destination = Path(tmp) / "repo"
        shutil.copytree(REPO_ROOT, destination, ignore=_IGNORE)
        yield destination


def fake_metadata(member_names=None, edges=None) -> dict:
    """构造最小可用的 cargo metadata JSON。"""
    members = list(member_names if member_names is not None else EXPECTED_MEMBER_NAMES)
    edge_list = list(edges or [])
    packages = [
        {
            "id": f"path+file:///repo/crates/{name}#0.1.0",
            "name": name,
            "manifest_path": f"/repo/crates/{name}/Cargo.toml",
        }
        for name in members
    ]
    ids = {package["name"]: package["id"] for package in packages}
    nodes = []
    for name in members:
        deps = [
            {
                "name": target.replace("-", "_"),
                "pkg": ids[target],
                "dep_kinds": [{"kind": None, "target": None}],
            }
            for source, target in edge_list
            if source == name and target in ids
        ]
        nodes.append({"id": ids[name], "deps": deps})
    return {"packages": packages, "resolve": {"nodes": nodes}}


def write_metadata(path, metadata_json) -> None:
    Path(path).write_text(json.dumps(metadata_json), encoding="utf-8")


def read(path) -> str:
    return Path(path).read_text(encoding="utf-8")


def write(path, content) -> None:
    target = Path(path)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(content, encoding="utf-8")