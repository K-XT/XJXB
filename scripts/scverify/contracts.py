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
    ExternalDependency(
        name="scraper",
        version="=0.29.0",
        license="ISC",
        owner_task="T-09",
        kind="direct",
    ),
    ExternalDependency(
        name="bitflags",
        version="2.13.2",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="cfg-if",
        version="1.0.5",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="cssparser",
        version="0.38.0",
        license="MPL-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="cssparser-macros",
        version="0.7.1",
        license="MPL-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="derive_more",
        version="2.1.1",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="derive_more-impl",
        version="2.1.1",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="dtoa",
        version="1.0.11",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="dtoa-short",
        version="0.3.5",
        license="MPL-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="ego-tree",
        version="0.11.1",
        license="ISC",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="fastrand",
        version="2.5.0",
        license="Apache-2.0 OR MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="getopts",
        version="0.2.24",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="html5ever",
        version="0.40.1",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="itoa",
        version="1.0.19",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="lock_api",
        version="0.4.14",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="log",
        version="0.4.35",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="markup5ever",
        version="0.40.0",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="memchr",
        version="2.8.3",
        license="Unlicense OR MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="new_debug_unreachable",
        version="1.0.6",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="parking_lot",
        version="0.12.5",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="parking_lot_core",
        version="0.9.12",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="phf",
        version="0.14.0",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="phf_codegen",
        version="0.14.0",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="phf_generator",
        version="0.14.0",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="phf_macros",
        version="0.14.0",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="phf_shared",
        version="0.14.0",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="precomputed-hash",
        version="0.1.1",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="proc-macro2",
        version="1.0.107",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="quote",
        version="1.0.47",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="redox_syscall",
        version="0.5.18",
        license="MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="rustc-hash",
        version="2.1.3",
        license="Apache-2.0 OR MIT",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="rustc_version",
        version="0.4.1",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="scopeguard",
        version="1.2.0",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="selectors",
        version="0.41.0",
        license="MPL-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="semver",
        version="1.0.28",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        # U-03=A：sc-ingest 直接使用 serde/serde_json（T-11）；owner_task 与 kind 保持 T-09 原值
        name="serde",
        version="1.0.229",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="serde_core",
        version="1.0.229",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="serde_derive",
        version="1.0.229",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="servo_arc",
        version="0.5.0",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="siphasher",
        version="1.0.4",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="smallvec",
        version="1.16.6",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="stable_deref_trait",
        version="1.2.1",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="string_cache",
        version="0.11.0",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="string_cache_codegen",
        version="0.11.2",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="syn",
        version="2.0.119",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="syn",
        version="3.0.10",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="tendril",
        version="0.5.1",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="unicode-ident",
        version="1.0.27",
        license="(MIT OR Apache-2.0) AND Unicode-3.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="unicode-width",
        version="0.2.3",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="web_atoms",
        version="0.3.0",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="windows-link",
        version="0.2.1",
        license="MIT OR Apache-2.0",
        owner_task="T-09",
        kind="transitive",
    ),
    ExternalDependency(
        name="pulldown-cmark",
        version="=0.13.0",
        license="MIT",
        owner_task="T-10",
        kind="direct",
    ),
    ExternalDependency(
        name="quick-xml",
        version="=0.37.5",
        license="MIT",
        owner_task="T-10",
        kind="direct",
    ),
    ExternalDependency(
        name="flate2",
        version="=1.1.1",
        license="MIT OR Apache-2.0",
        owner_task="T-10",
        kind="direct",
    ),
    ExternalDependency(
        name="unicase",
        version="2.8.1",
        license="MIT OR Apache-2.0",
        owner_task="T-10",
        kind="transitive",
    ),
    ExternalDependency(
        name="adler2",
        version="2.0.0",
        license="0BSD OR MIT OR Apache-2.0",
        owner_task="T-10",
        kind="transitive",
    ),
    ExternalDependency(
        name="crc32fast",
        version="1.4.2",
        license="MIT OR Apache-2.0",
        owner_task="T-10",
        kind="transitive",
    ),
    ExternalDependency(
        name="miniz_oxide",
        version="0.8.8",
        license="MIT OR Zlib OR Apache-2.0",
        owner_task="T-10",
        kind="transitive",
    ),
    ExternalDependency(
        name="atomic-waker",
        version="=1.1.2",
        license="Apache-2.0 OR MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="axum",
        version="=0.8.9",
        license="MIT",
        owner_task="T-11",
        kind="direct",
    ),
    ExternalDependency(
        name="axum-core",
        version="=0.5.6",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="bytes",
        version="=1.12.2",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="form_urlencoded",
        version="=1.2.3",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="futures-core",
        version="=0.3.34",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="futures-task",
        version="=0.3.34",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="futures-util",
        version="=0.3.34",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="http",
        version="=1.5.0",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="http-body",
        version="=1.1.0",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="http-body-util",
        version="=0.1.5",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="httparse",
        version="=1.10.1",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="httpdate",
        version="=1.0.3",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="hyper",
        version="=1.12.0",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="hyper-util",
        version="=0.1.21",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="matchit",
        version="=0.8.4",
        license="MIT AND BSD-3-Clause",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="mime",
        version="=0.3.18",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="mio",
        version="=1.2.5",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="once_cell",
        version="=1.21.4",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="percent-encoding",
        version="=2.3.2",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="pin-project-lite",
        version="=0.2.18",
        license="Apache-2.0 OR MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="ryu",
        version="=1.0.23",
        license="Apache-2.0 OR BSL-1.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="serde_json",
        version="=1.0.154",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="direct",
    ),
    ExternalDependency(
        name="serde_path_to_error",
        version="=0.1.20",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="serde_urlencoded",
        version="=0.7.1",
        license="MIT/Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="slab",
        version="=0.4.12",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="socket2",
        version="=0.6.5",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="sync_wrapper",
        version="=1.0.2",
        license="Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="tokio",
        version="=1.54.1",
        license="MIT",
        owner_task="T-11",
        kind="direct",
    ),
    ExternalDependency(
        name="tokio-macros",
        version="=2.7.2",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="tower",
        version="=0.5.3",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="tower-layer",
        version="=0.3.3",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="tower-service",
        version="=0.3.3",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="tracing",
        version="=0.1.44",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="tracing-core",
        version="=0.1.36",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="wasi",
        version="=0.11.1+wasi-snapshot-preview1",
        license="Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="windows-sys",
        version="=0.61.2",
        license="MIT OR Apache-2.0",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="zmij",
        version="=1.0.23",
        license="MIT",
        owner_task="T-11",
        kind="transitive",
    ),
    ExternalDependency(
        name="autocfg",
        version="=1.5.1",
        license="Apache-2.0 OR MIT",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="bytemuck",
        version="=1.25.2",
        license="Zlib OR Apache-2.0 OR MIT",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="byteorder-lite",
        version="=0.1.0",
        license="Unlicense OR MIT",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="color_quant",
        version="=1.1.0",
        license="MIT",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="fdeflate",
        version="=0.3.7",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="gif",
        version="=0.14.2",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="image",
        version="=0.25.10",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="direct",
    ),
    ExternalDependency(
        name="image-webp",
        version="=0.2.4",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="moxcms",
        version="=0.8.1",
        license="BSD-3-Clause OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="num-traits",
        version="=0.2.19",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="png",
        version="=0.18.1",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="pxfm",
        version="=0.1.30",
        license="BSD-3-Clause OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="quick-error",
        version="=2.0.1",
        license="MIT/Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="simd-adler32",
        version="=0.3.10",
        license="MIT",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="weezl",
        version="=0.1.12",
        license="MIT OR Apache-2.0",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="zune-core",
        version="=0.5.3",
        license="MIT OR Apache-2.0 OR Zlib",
        owner_task="T-13",
        kind="transitive",
    ),
    ExternalDependency(
        name="zune-jpeg",
        version="=0.5.15",
        license="MIT OR Apache-2.0 OR Zlib",
        owner_task="T-13",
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
    allowed_source_suffixes=(".html", ".json", ".md", ".bin", ".txt", ".pdf", ".docx", ".doc"),
    allowed_manifest_basenames=(),
    owner_task="T-09",
),
)

# T-12（apps/extension）门禁例外：路径 + 归属 + 类型三重判定
EXTENSION_PATH_PREFIX = "apps/extension/"
EXTENSION_OWNER_TASK = "T-12"
EXTENSION_ALLOWED_SUFFIXES = (".js", ".mjs", ".css", ".html", ".md")
EXTENSION_ALLOWED_BASENAMES = ("manifest.json",)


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