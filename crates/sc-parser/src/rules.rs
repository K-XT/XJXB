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

/// 评分权重（Σ=10000）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreWeights {
    /// 文本密度权重。
    pub text_density: u32,
    /// 链接密度权重。
    pub link_density: u32,
    /// 标签权重。
    pub tag_weight: u32,
    /// 标点权重。
    pub punctuation: u32,
    /// 语义权重。
    pub semantic: u32,
}

/// 评分权重（Σ=10000）。
pub const SCORE_WEIGHTS: ScoreWeights = ScoreWeights {
    text_density: 3_000,
    link_density: 2_000,
    tag_weight: 2_000,
    punctuation: 1_500,
    semantic: 1_500,
};

/// 置信度权重（Σ=10000）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfidenceWeights {
    /// 文本量。
    pub text_volume: u32,
    /// 语义根。
    pub semantic_root: u32,
    /// 标点密度。
    pub punctuation: u32,
    /// 块多样性。
    pub block_variety: u32,
    /// 低链接密度。
    pub low_link_density: u32,
}

/// 置信度权重（Σ=10000）。
pub const CONFIDENCE_WEIGHTS: ConfidenceWeights = ConfidenceWeights {
    text_volume: 3_000,
    semantic_root: 2_500,
    punctuation: 2_000,
    block_variety: 1_500,
    low_link_density: 1_000,
};

/// 语义权重表（0..=10000）。
pub const SEMANTIC_WEIGHTS: &[(&str, u32)] = &[
    ("article", 10_000),
    ("main", 9_000),
    ("section", 3_000),
    ("div", 1_000),
    ("body", 500),
];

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
pub const DECORATIVE_ALT: &[&str] = &["logo", "icon", "avatar", "banner", "decoration"];

/// 需识别的命名实体名（不含 `&` 与 `;`）。
pub const ENTITY_NAMES: &[&str] = &[
    "amp", "lt", "gt", "quot", "apos", "nbsp", "hellip", "mdash", "ndash", "copy",
];

/// 登录墙短语（小写比较）。
pub const LOGIN_PHRASES: &[&str] = &[
    "登录后阅读全文",
    "请登录后查看",
    "sign in to continue",
    "log in to read",
    "subscribe to read",
];

/// 标题后缀最大长度。
pub const TITLE_SUFFIX_MAX: usize = 30;
