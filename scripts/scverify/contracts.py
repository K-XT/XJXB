"""契约数据唯一存放点。

本模块只定义常量，不定义任何 ``check_`` 前缀函数，也不做判定。
判定逻辑只允许存在于 scripts/ 下的四个入口脚本。
"""

from typing import NamedTuple


class LayerRule(NamedTuple):
    """语言分层规则：字段即契约。"""

    layer_id: str
    name: str
    path_prefixes: tuple
    allowed_source_suffixes: tuple
    allowed_manifest_basenames: tuple
    owner_task: str


class ExternalDependency(NamedTuple):
    """外部依赖白名单条目：字段即契约。"""

    name: str
    version: str
    license: str
    owner_task: str
    kind: str


EXTERNAL_DEPENDENCY_WHITELIST = (
    ExternalDependency(
        name="redb",
        version="=2.6.4",
        license="MIT OR Apache-2.0",
        owner_task="T-08",
        kind="direct",
    ),
    ExternalDependency(
        name="libc",
        version="0.2.191",
        license="MIT OR Apache-2.0",
        owner_task="T-08",
        kind="transitive",
    ),
)

EXPECTED_MEMBER_COUNT = 9

EXPECTED_ALLOWED_EDGE_COUNT = 21

EXPECTED_MEMBER_NAMES = (
    "sc-agent",
    "sc-cli",
    "sc-core",
    "sc-gateway",
    "sc-index",
    "sc-ingest",
    "sc-parser",
    "sc-store",
    "sc-tools",
)

FROZEN_CONTRACT_SHA256 = "1a813c76e47c23f221dd4c7d7e2092a580cf6db9f3f24d15671e83ed355dcdc9"

LANGUAGE_LAYER_RULES = (
    LayerRule(
        layer_id="L1",
        name="业务实现",
        path_prefixes=("crates/",),
        allowed_source_suffixes=(".rs",),
        allowed_manifest_basenames=("Cargo.toml",),
        owner_task="",
    ),
    LayerRule(
        layer_id="L2",
        name="工程工具",
        path_prefixes=("scripts/",),
        allowed_source_suffixes=(".py",),
        allowed_manifest_basenames=("pyproject.toml",),
        owner_task="",
    ),
    LayerRule(
        layer_id="L3",
        name="门禁与配置",
        path_prefixes=(".github/", ""),
        allowed_source_suffixes=(".toml", ".lock", ".yml", ".yaml", ".gitignore"),
        allowed_manifest_basenames=("justfile", ".gitignore"),
        owner_task="",
    ),
    LayerRule(
        layer_id="L4",
        name="文档",
        path_prefixes=("**/*.md",),
        allowed_source_suffixes=(".md",),
        allowed_manifest_basenames=(),
        owner_task="",
    ),
    LayerRule(
        layer_id="L5",
        name="平台绑定",
        path_prefixes=(
            "ui/bridge/",
            "apps/extension/",
            "apps/mobile/",
            "ui/styles/",
        ),
        allowed_source_suffixes=(".js", ".swift", ".kt", ".css"),
        allowed_manifest_basenames=(),
        owner_task="T-02/T-12/T-34/T-24",
    ),
LayerRule(
    layer_id="L6",
    name="测试夹具",
    path_prefixes=("fixtures/",),
    allowed_source_suffixes=(".html", ".json", ".md", ".bin", ".txt"),
    allowed_manifest_basenames=(),
    owner_task="T-09",
),
)

SCAN_EXCLUDED_DIRS = (
    ".arts",
    ".codeartsdoer",
    ".git",
    "__pycache__",
    "docs",
    "target",
)

SCAN_EXCLUDED_SUFFIXES = (".egg-info",)

SCAN_EXCLUDED_FILES = (".DS_Store",)

FORBIDDEN_ARTIFACT_PATTERNS = (
    "package.json",
    "node_modules",
    ".js",
    ".ts",
    ".tsx",
    ".css",
    ".swift",
    ".kt",
    ".sh",
)

CLOUD_KEYWORDS = (
    "create" + "WorkBuddyCloud",
    "/.cloud/" + "llm/",
    "api" + "_key",
    "api" + "Key",
)

EXIT_OK = 0
EXIT_STUB = 1
EXIT_CONTRACT = 2
EXIT_ENV = 3

PLACEHOLDER_TASKS = {
    "test-regress": "T-20",
    "ui-dev": "T-24",
    "dev": "T-01",
    "build": "T-01",
    "build-mobile": "T-34",
}

REQUIRED_JUST_TASKS = (
    "default",
    "setup",
    "check",
    "test",
    "verify-deps",
    "verify-self",
    "verify-placeholders",
    "verify-hygiene",
    "verify-ci",
    "verify-all",
    "fmt",
    "lint",
    "test-regress",
    "ui-dev",
    "dev",
    "build",
    "build-mobile",
)

CI_REQUIRED_JUST_REFERENCES = (
    "just verify-self",
    "just verify-deps",
    "just check",
    "just test",
    "just verify-hygiene",
    "just verify-placeholders",
    "just verify-ci",
)

CI_SKIPPED_MARKERS = ("[skipped][T-09]", "[skipped][T-24]", "[skipped][T-01]")

CI_FORBIDDEN_STRINGS = (
    "continue-on-error",
    "|| true",
    "set +e",
)