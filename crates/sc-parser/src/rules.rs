#![allow(dead_code)]
//! 规则表：选择器、区域词表、阈值与权重。全部为常量，禁止域名硬编码。

/// 契约版本。新增可选字段不提升；删除/改义提升主版本。
pub const CONTRACT_VERSION: u16 = 1;

/// 标题候选选择器（4 条）。
pub const SELECTORS_TITLE: &[&str] = &["meta[property=\"og:title\"]", "title", "h1", "article h1"];

/// 作者候选选择器（6 条）。
pub const SELECTORS_AUTHOR: &[&str] = &[
    "meta[name=\"author\"]",
    "meta[property=\"article:author\"]",
    "[rel=\"author\"]",
    "[itemprop=\"author\"]",
    "[class~=\"author\"]",
    "[class~=\"byline\"]",
];

/// 时间候选选择器（4 条）。
pub const SELECTORS_TIME: &[&str] = &[
    "meta[property=\"article:published_time\"]",
    "meta[name=\"pubdate\"]",
    "time[datetime]",
    "[itemprop=\"datePublished\"]",
];

/// 语义根选择器（3 条）。
pub const SELECTORS_ROOT: &[&str] = &["article", "main", "[itemprop=\"articleBody\"]"];

/// 区域属性取值面（4 条）。
pub const SELECTORS_REGION_ATTR: &[&str] = &["[class]", "[id]", "[role]", "[aria-label]"];

/// 广告选择器（3 条）。
pub const SELECTORS_AD: &[&str] = &["ins.adsbygoogle", "[data-ad]", "[data-ad-slot]"];

/// 评论选择器（2 条）。
pub const SELECTORS_COMMENT: &[&str] = &["[role=\"comment\"]", "[itemprop=\"comment\"]"];

/// 脚注选择器（2 条）。
pub const SELECTORS_FOOTNOTE: &[&str] = &["[role=\"doc-endnotes\"]", "[role=\"doc-noteref\"]"];

/// 图片替代文本选择器（1 条）。
pub const SELECTORS_ALT: &[&str] = &["img[alt]"];

/// 区域词表（25 词，整词匹配，不做子串匹配）。
pub const REGION_WORDS: &[&str] = &[
    "nav",
    "menu",
    "header",
    "footer",
    "sidebar",
    "aside",
    "banner",
    "comment",
    "comments",
    "share",
    "social",
    "related",
    "recommend",
    "advertisement",
    "ads",
    "ad",
    "promo",
    "breadcrumb",
    "pagination",
    "toolbar",
    "modal",
    "popup",
    "subscribe",
    "newsletter",
    "login",
];

/// 豁免标签：即使词表命中也不剥离。
pub const REGION_EXEMPTIONS: &[&str] = &["article", "main", "pre", "code", "blockquote"];

/// 空白分隔符集合。
pub const SEPARATORS: &[char] = &[' ', '\t', '\n', '\r', '-', '_', '.', '/'];

/// 评分权重（Σ=10000，`design.md` §2.1.4.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreWeights {
    /// 文本量权重。
    pub text: u32,
    /// 低链接密度权重。
    pub link: u32,
    /// 标点权重。
    pub punctuation: u32,
    /// 块级子节点权重。
    pub blocks: u32,
    /// 语义权重。
    pub semantic: u32,
}

/// 评分权重（Σ=10000）。
pub const SCORE_WEIGHTS: ScoreWeights = ScoreWeights {
    text: 3_000,
    link: 2_500,
    punctuation: 1_500,
    blocks: 1_000,
    semantic: 2_000,
};

/// 置信度权重（Σ=10000，`design.md` §2.1.4.9）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfidenceWeights {
    /// 覆盖度（正文根 plain / 全页 plain）。
    pub coverage: u32,
    /// 低链接密度。
    pub link: u32,
    /// 结构（块数 + 标题）。
    pub structure: u32,
    /// 洁净度（剥离占比）。
    pub clean: u32,
    /// 语义根。
    pub semantic: u32,
}

/// 置信度权重（Σ=10000）。
pub const CONFIDENCE_WEIGHTS: ConfidenceWeights = ConfidenceWeights {
    coverage: 3_000,
    link: 2_000,
    structure: 2_000,
    clean: 1_500,
    semantic: 1_500,
};

/// 语义权重表（0..=10000）；未登记标签取 1000。
pub const SEMANTIC_WEIGHTS: &[(&str, u32)] = &[
    ("article", 10_000),
    ("main", 9_000),
    ("section", 6_000),
    ("div", 4_000),
    ("td", 2_000),
];

/// 未登记标签的语义权重。
pub const SEMANTIC_FALLBACK: u32 = 1_000;

/// `role=main`/`role=article` 的语义加成。
pub const SEMANTIC_ROLE_BONUS: u32 = 1_000;

/// `itemprop=articleBody` 的语义加成。
pub const ARTICLE_BODY_BONUS: u32 = 2_000;

/// 块级标签集合（候选容器的直接块子节点计数）。
pub const BLOCK_TAGS: &[&str] = &[
    "p",
    "div",
    "li",
    "section",
    "article",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "pre",
    "table",
    "tr",
    "ul",
    "ol",
    "figure",
];

/// 标点密度参考值（8% 为满分）。
pub const PUNCT_REF: u64 = 800;

/// 块级子节点参考值（20 为满分）。
pub const BLOCK_REF: u64 = 20;

/// 同构重复判定的链接密度下限。
pub const REPEATED_LINK_DENSITY: u8 = 30;

/// 评论判定：块文本上限。
pub const COMMENT_TEXT_MAX: usize = 2_000;

/// 作者简介剥离：可见文本上限。
pub const AUTHOR_BIO_TEXT_MAX: usize = 300;

/// 剥离记录路径摘要上限。
pub const STRIP_PATH_MAX: usize = 64;

/// 闸门阈值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateThresholds {
    /// 最小正文字符数。
    pub min_text_chars: usize,
    /// 最小置信度。
    pub min_confidence: u8,
    /// 链接密度阈值（百分比）。
    pub link_density: u8,
    /// 节点上限。
    pub max_nodes: usize,
    /// 深度上限。
    pub max_depth: u16,
}

/// 闸门阈值。
pub const GATE_THRESHOLDS: GateThresholds = GateThresholds {
    min_text_chars: 120,
    min_confidence: 30,
    link_density: 50,
    max_nodes: 200_000,
    max_depth: 256,
};

/// 句末标点集合。
pub const PUNCT_SET: &[char] = &['。', '！', '？', '.', '!', '?', '；', ';'];

/// 装饰性替代文本词。
pub const DECORATIVE_ALT: &[&str] = &[
    "logo",
    "icon",
    "avatar",
    "banner",
    "decoration",
    "image",
    "photo",
    "picture",
    "graphic",
    "图片",
    "配图",
];

/// 文档格式阈值（只读；`ParseOptions` 的默认值来源）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocLimits {
    /// PDF 最大页数。
    pub max_pdf_pages: usize,
    /// 单页最大字符数。
    pub max_chars_per_page: usize,
    /// 判定扫描件的最小每页文本层字符数。
    pub min_text_layer_chars_per_page: usize,
    /// 判定扫描件的最小文本覆盖率（万分比）。
    pub min_text_coverage: u16,
    /// DOCX 解压后最大字节数。
    pub max_docx_uncompressed_bytes: u64,
    /// DOCX 最大压缩比。
    pub max_docx_compression_ratio: u16,
    /// DOCX 最大条目数。
    pub max_docx_entries: usize,
}

/// 文档格式阈值默认值。
pub const DOC_LIMITS: DocLimits = DocLimits {
    max_pdf_pages: 500,
    max_chars_per_page: 200_000,
    min_text_layer_chars_per_page: 20,
    min_text_coverage: 2,
    max_docx_uncompressed_bytes: 67_108_864,
    max_docx_compression_ratio: 100,
    max_docx_entries: 10_000,
};

/// 扫描件判定的万分比上界。
pub const COVERAGE_BP_SCALE: u32 = 10_000;

/// 页码形态前缀。
pub const PAGE_NUMBER_FORMS: &[&str] = &["第 ", "Page "];

/// 需识别的命名实体名（不含 `&` 与 `;`）。
pub const ENTITY_NAMES: &[&str] = &[
    "amp", "lt", "gt", "quot", "apos", "nbsp", "hellip", "mdash", "ndash", "copy",
];

/// 登录墙短语（小写比较）。
pub const LOGIN_PHRASES: &[&str] = &[
    "login",
    "sign in",
    "register",
    "subscribe",
    "paywall",
    "登录后阅读",
    "付费",
    "订阅",
];

/// 标题后缀最大长度。
pub const TITLE_SUFFIX_MAX: usize = 30;
