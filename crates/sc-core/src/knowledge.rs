//! 知识点与来源实体：标量类型、归一化与聚合校验。

use crate::error::{DomainError, InvalidIdKind, Validation, ValidationErrors};
use crate::id::{KpId, SourceId};
use crate::text;
use crate::ulid::ULID_TIMESTAMP_MAX;

/// 规范名长度上限。
pub const MAX_CANONICAL_NAME_CHARS: usize = 200;
/// 定义长度上限。
pub const MAX_DEFINITION_CHARS: usize = 4_000;
/// 别名数量上限。
pub const MAX_ALIASES: usize = 20;
/// 单个别名长度上限。
pub const MAX_ALIAS_CHARS: usize = 100;
/// 标签数量上限。
pub const MAX_TAGS: usize = 20;
/// 单个标签长度上限。
pub const MAX_TAG_CHARS: usize = 50;
/// 单个知识点的来源数量上限。
pub const MAX_SOURCES_PER_KP: usize = 50;
/// 引用长度上限。
pub const MAX_QUOTE_CHARS: usize = 2_000;

/// 知识点类型允许的原始文本。
pub const KP_TYPE_ALLOWED: [&str; 4] = ["Concept", "Method", "Case", "Tool"];

const DIFFICULTY_ALLOWED: [&str; 5] = ["1", "2", "3", "4", "5"];
const SOURCE_URL_SCHEMES: [&str; 2] = ["http://", "https://"];
const MAX_SOURCE_URL_CHARS: usize = 2_048;
const MAX_SOURCE_TITLE_CHARS: usize = 300;
const MAX_SOURCE_AUTHOR_CHARS: usize = 100;
const MAX_SOURCE_HASH_CHARS: usize = 128;

/// 知识点类型（区分大小写精确匹配）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KpType {
    /// 概念。
    Concept,
    /// 方法。
    Method,
    /// 案例。
    Case,
    /// 工具。
    Tool,
}

impl KpType {
    /// 规范文本。
    pub fn as_str(self) -> &'static str {
        match self {
            KpType::Concept => "Concept",
            KpType::Method => "Method",
            KpType::Case => "Case",
            KpType::Tool => "Tool",
        }
    }

    /// 从文本解析；不接受大小写变体。
    pub fn parse(value: &str) -> Result<KpType, DomainError> {
        match value {
            "Concept" => Ok(KpType::Concept),
            "Method" => Ok(KpType::Method),
            "Case" => Ok(KpType::Case),
            "Tool" => Ok(KpType::Tool),
            _ => Err(DomainError::InvalidEnumValue {
                field: "kp.kp_type",
                allowed: &KP_TYPE_ALLOWED,
            }),
        }
    }
}

/// 难度（闭区间 `1..=5`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Difficulty(u8);

impl Difficulty {
    /// 下限。
    pub const MIN: u8 = 1;
    /// 上限。
    pub const MAX: u8 = 5;

    /// 构造难度；越界返回枚举错误。
    pub fn new(value: u8) -> Result<Difficulty, DomainError> {
        if (Difficulty::MIN..=Difficulty::MAX).contains(&value) {
            Ok(Difficulty(value))
        } else {
            Err(DomainError::InvalidEnumValue {
                field: "kp.difficulty",
                allowed: &DIFFICULTY_ALLOWED,
            })
        }
    }

    /// 取原始值。
    pub fn value(self) -> u8 {
        self.0
    }
}

/// 标签；值即规范名。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Tag(String);

impl Tag {
    /// 解析并规范化标签。
    pub fn parse(value: &str) -> Result<Tag, DomainError> {
        let folded = text::fold_case(&text::collapse_whitespace(text::trim(value)));
        let chars = text::char_count(&folded);
        if folded.is_empty() {
            return Err(DomainError::EmptyField { field: "kp.tags[]" });
        }
        if chars > MAX_TAG_CHARS {
            return Err(DomainError::FieldTooLong {
                field: "kp.tags[]",
                max: MAX_TAG_CHARS,
                actual: chars,
            });
        }
        Ok(Tag(folded))
    }

    /// 取规范文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 来源引用输入。
pub struct SourceQuoteInput<'a> {
    /// 来源 ID。
    pub source_id: SourceId,
    /// 原文引用。
    pub quote: &'a str,
}

/// 知识点构造输入。
pub struct KpInput<'a> {
    /// 知识点 ID。
    pub id: KpId,
    /// 规范名。
    pub canonical_name: &'a str,
    /// 定义。
    pub definition: &'a str,
    /// 类型。
    pub kp_type: KpType,
    /// 难度。
    pub difficulty: Difficulty,
    /// 别名原文。
    pub aliases: &'a [&'a str],
    /// 标签原文。
    pub tags: &'a [&'a str],
    /// 来源引用。
    pub sources: &'a [SourceQuoteInput<'a>],
    /// 创建时间（毫秒）。
    pub created_at_ms: u64,
    /// 更新时间（毫秒）。
    pub updated_at_ms: u64,
    /// 版本号。
    pub version: u64,
}

/// 来源引用实体。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceQuote {
    id: SourceId,
    quote: String,
}

impl SourceQuote {
    /// 来源 ID。
    pub fn id(&self) -> SourceId {
        self.id
    }

    /// 引用原文。
    pub fn quote(&self) -> &str {
        &self.quote
    }
}

/// 知识点实体。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kp {
    id: KpId,
    canonical_name: String,
    definition: String,
    kp_type: KpType,
    difficulty: Difficulty,
    aliases: Vec<String>,
    tags: Vec<Tag>,
    sources: Vec<SourceQuote>,
    created_at_ms: u64,
    updated_at_ms: u64,
    version: u64,
}

impl Kp {
    /// 只校验不构造；一次返回全部违规。
    pub fn validate(input: &KpInput<'_>) -> Result<(), ValidationErrors> {
        let mut errors = Vec::new();

        let canonical_name = text::trim(input.canonical_name);
        let canonical_chars = text::char_count(canonical_name);
        if canonical_name.is_empty() {
            errors.push(DomainError::EmptyField {
                field: "kp.canonical_name",
            });
        }
        if canonical_chars > MAX_CANONICAL_NAME_CHARS {
            errors.push(DomainError::FieldTooLong {
                field: "kp.canonical_name",
                max: MAX_CANONICAL_NAME_CHARS,
                actual: canonical_chars,
            });
        }

        let definition = text::trim(input.definition);
        let definition_chars = text::char_count(definition);
        if definition.is_empty() {
            errors.push(DomainError::EmptyField {
                field: "kp.definition",
            });
        }
        if definition_chars > MAX_DEFINITION_CHARS {
            errors.push(DomainError::FieldTooLong {
                field: "kp.definition",
                max: MAX_DEFINITION_CHARS,
                actual: definition_chars,
            });
        }

        let non_empty_aliases = input
            .aliases
            .iter()
            .filter(|alias| !text::trim(alias).is_empty())
            .count();
        if non_empty_aliases > MAX_ALIASES {
            errors.push(DomainError::FieldTooLong {
                field: "kp.aliases",
                max: MAX_ALIASES,
                actual: non_empty_aliases,
            });
        }
        for alias in input.aliases {
            let trimmed = text::trim(alias);
            if trimmed.is_empty() {
                continue;
            }
            let chars = text::char_count(trimmed);
            if chars > MAX_ALIAS_CHARS {
                errors.push(DomainError::FieldTooLong {
                    field: "kp.aliases",
                    max: MAX_ALIAS_CHARS,
                    actual: chars,
                });
            }
        }

        let canonical_folded = text::fold_case(canonical_name);
        for alias in normalize_aliases(input.aliases) {
            if alias == canonical_folded {
                errors.push(DomainError::AliasEqualsCanonical {
                    alias: text::truncate_display(&alias),
                });
            }
        }

        if input.tags.len() > MAX_TAGS {
            errors.push(DomainError::FieldTooLong {
                field: "kp.tags",
                max: MAX_TAGS,
                actual: input.tags.len(),
            });
        }
        errors.extend(normalize_tags(input.tags).1);

        if input.sources.is_empty() {
            errors.push(DomainError::EmptyCollection {
                field: "kp.sources",
            });
        }
        if input.sources.len() > MAX_SOURCES_PER_KP {
            errors.push(DomainError::FieldTooLong {
                field: "kp.sources",
                max: MAX_SOURCES_PER_KP,
                actual: input.sources.len(),
            });
        }
        for source in input.sources {
            let chars = text::char_count(text::trim(source.quote));
            if chars == 0 || chars > MAX_QUOTE_CHARS {
                errors.push(DomainError::FieldLengthOutOfRange {
                    field: "kp.sources[].quote",
                    min: 1,
                    max: MAX_QUOTE_CHARS,
                    actual: chars,
                });
            }
        }
        let mut source_ids: Vec<SourceId> = input
            .sources
            .iter()
            .map(|source| source.source_id)
            .collect();
        source_ids.sort();
        let mut index = 0;
        while index < source_ids.len() {
            let mut end = index + 1;
            while end < source_ids.len() && source_ids[end] == source_ids[index] {
                end += 1;
            }
            if end - index > 1 {
                errors.push(DomainError::DuplicateReference {
                    field: "kp.sources",
                    id: source_ids[index],
                });
            }
            index = end;
        }

        if input.updated_at_ms < input.created_at_ms {
            errors.push(DomainError::TimestampOrder {
                field: "kp.updated_at_ms",
            });
        }
        if input.created_at_ms > ULID_TIMESTAMP_MAX {
            errors.push(DomainError::InvalidId {
                kind: InvalidIdKind::TimestampOverflow {
                    injected_ms: input.created_at_ms,
                },
            });
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(ValidationErrors::finish(errors))
        }
    }

    /// 校验并构造；成功时全部字段已归一化。
    pub fn try_new(input: KpInput<'_>) -> Validation<Kp> {
        Kp::validate(&input)?;
        let sources = input
            .sources
            .iter()
            .map(|source| SourceQuote {
                id: source.source_id,
                quote: text::trim(source.quote).to_owned(),
            })
            .collect();
        Ok(Kp {
            id: input.id,
            canonical_name: text::trim(input.canonical_name).to_owned(),
            definition: text::trim(input.definition).to_owned(),
            kp_type: input.kp_type,
            difficulty: input.difficulty,
            aliases: normalize_aliases(input.aliases),
            tags: normalize_tags(input.tags).0,
            sources,
            created_at_ms: input.created_at_ms,
            updated_at_ms: input.updated_at_ms,
            version: input.version,
        })
    }

    /// 知识点 ID。
    pub fn id(&self) -> KpId {
        self.id
    }

    /// 规范名。
    pub fn canonical_name(&self) -> &str {
        &self.canonical_name
    }

    /// 定义。
    pub fn definition(&self) -> &str {
        &self.definition
    }

    /// 类型。
    pub fn kp_type(&self) -> KpType {
        self.kp_type
    }

    /// 难度。
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    /// 归一化别名。
    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }

    /// 归一化标签。
    pub fn tags(&self) -> &[Tag] {
        &self.tags
    }

    /// 来源引用。
    pub fn sources(&self) -> &[SourceQuote] {
        &self.sources
    }

    /// 创建时间（毫秒）。
    pub fn created_at_ms(&self) -> u64 {
        self.created_at_ms
    }

    /// 更新时间（毫秒）。
    pub fn updated_at_ms(&self) -> u64 {
        self.updated_at_ms
    }

    /// 版本号。
    pub fn version(&self) -> u64 {
        self.version
    }
}

/// 来源平台（区分大小写精确匹配）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourcePlatform {
    /// 浏览器扩展。
    BrowserExtension,
    /// 移动端分享。
    MobileShare,
    /// 本地文件。
    LocalFile,
    /// 截图。
    Screenshot,
}

/// 来源平台允许的原始文本。
pub const SOURCE_PLATFORM_ALLOWED: [&str; 4] =
    ["BrowserExtension", "MobileShare", "LocalFile", "Screenshot"];

impl SourcePlatform {
    /// 规范文本。
    pub fn as_str(self) -> &'static str {
        match self {
            SourcePlatform::BrowserExtension => "BrowserExtension",
            SourcePlatform::MobileShare => "MobileShare",
            SourcePlatform::LocalFile => "LocalFile",
            SourcePlatform::Screenshot => "Screenshot",
        }
    }

    /// 从文本解析；不接受大小写变体。
    pub fn parse(value: &str) -> Result<SourcePlatform, DomainError> {
        match value {
            "BrowserExtension" => Ok(SourcePlatform::BrowserExtension),
            "MobileShare" => Ok(SourcePlatform::MobileShare),
            "LocalFile" => Ok(SourcePlatform::LocalFile),
            "Screenshot" => Ok(SourcePlatform::Screenshot),
            _ => Err(DomainError::InvalidEnumValue {
                field: "source.platform",
                allowed: &SOURCE_PLATFORM_ALLOWED,
            }),
        }
    }

    fn allows_empty_url(self) -> bool {
        matches!(self, SourcePlatform::LocalFile | SourcePlatform::Screenshot)
    }
}

/// 来源构造输入。
pub struct SourceInput<'a> {
    /// 来源 ID。
    pub id: SourceId,
    /// 平台。
    pub platform: SourcePlatform,
    /// URL（可空）。
    pub url: Option<&'a str>,
    /// 标题（可空）。
    pub title: Option<&'a str>,
    /// 作者（可空）。
    pub author: Option<&'a str>,
    /// 采集时间（毫秒）。
    pub captured_at_ms: u64,
    /// 内容指纹。
    pub content_hash: &'a str,
}

/// 来源实体。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    id: SourceId,
    platform: SourcePlatform,
    url: Option<String>,
    title: Option<String>,
    author: Option<String>,
    captured_at_ms: u64,
    content_hash: String,
}

impl Source {
    /// 校验并构造来源。
    pub fn try_new(input: SourceInput<'_>) -> Validation<Source> {
        let mut errors = Vec::new();

        let url = input.url.map(text::trim).filter(|value| !value.is_empty());
        match url {
            Some(value) => {
                if !SOURCE_URL_SCHEMES
                    .iter()
                    .any(|scheme| value.starts_with(scheme))
                {
                    errors.push(DomainError::InvalidEnumValue {
                        field: "source.url",
                        allowed: &SOURCE_URL_SCHEMES,
                    });
                }
                let chars = text::char_count(value);
                if chars == 0 || chars > MAX_SOURCE_URL_CHARS {
                    errors.push(DomainError::FieldLengthOutOfRange {
                        field: "source.url",
                        min: 1,
                        max: MAX_SOURCE_URL_CHARS,
                        actual: chars,
                    });
                }
            }
            None => {
                if !input.platform.allows_empty_url() {
                    errors.push(DomainError::InvalidEnumValue {
                        field: "source.url",
                        allowed: &SOURCE_URL_SCHEMES,
                    });
                }
            }
        }

        let title = input
            .title
            .map(text::trim)
            .filter(|value| !value.is_empty());
        if let Some(value) = title {
            let chars = text::char_count(value);
            if chars > MAX_SOURCE_TITLE_CHARS {
                errors.push(DomainError::FieldTooLong {
                    field: "source.title",
                    max: MAX_SOURCE_TITLE_CHARS,
                    actual: chars,
                });
            }
        }

        let author = input
            .author
            .map(text::trim)
            .filter(|value| !value.is_empty());
        if let Some(value) = author {
            let chars = text::char_count(value);
            if chars > MAX_SOURCE_AUTHOR_CHARS {
                errors.push(DomainError::FieldTooLong {
                    field: "source.author",
                    max: MAX_SOURCE_AUTHOR_CHARS,
                    actual: chars,
                });
            }
        }

        if input.captured_at_ms > ULID_TIMESTAMP_MAX {
            errors.push(DomainError::InvalidId {
                kind: InvalidIdKind::TimestampOverflow {
                    injected_ms: input.captured_at_ms,
                },
            });
        }

        let content_hash = text::trim(input.content_hash);
        let hash_chars = text::char_count(content_hash);
        if content_hash.is_empty() {
            errors.push(DomainError::EmptyField {
                field: "source.content_hash",
            });
        } else if hash_chars > MAX_SOURCE_HASH_CHARS {
            errors.push(DomainError::FieldTooLong {
                field: "source.content_hash",
                max: MAX_SOURCE_HASH_CHARS,
                actual: hash_chars,
            });
        }

        if errors.is_empty() {
            Ok(Source {
                id: input.id,
                platform: input.platform,
                url: url.map(str::to_owned),
                title: title.map(str::to_owned),
                author: author.map(str::to_owned),
                captured_at_ms: input.captured_at_ms,
                content_hash: content_hash.to_owned(),
            })
        } else {
            Err(ValidationErrors::finish(errors))
        }
    }

    /// 来源 ID。
    pub fn id(&self) -> SourceId {
        self.id
    }

    /// 平台。
    pub fn platform(&self) -> SourcePlatform {
        self.platform
    }

    /// URL。
    pub fn url(&self) -> Option<&str> {
        self.url.as_deref()
    }

    /// 标题。
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// 作者。
    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// 采集时间（毫秒）。
    pub fn captured_at_ms(&self) -> u64 {
        self.captured_at_ms
    }

    /// 内容指纹。
    pub fn content_hash(&self) -> &str {
        &self.content_hash
    }
}

fn normalize_aliases(aliases: &[&str]) -> Vec<String> {
    let mut normalized: Vec<String> = aliases
        .iter()
        .map(|alias| text::fold_case(text::trim(alias)))
        .filter(|alias| !alias.is_empty())
        .collect();
    normalized.sort();
    normalized.dedup();
    normalized
}

fn normalize_tags(tags: &[&str]) -> (Vec<Tag>, Vec<DomainError>) {
    let mut normalized = Vec::new();
    let mut errors = Vec::new();
    for raw in tags {
        match Tag::parse(raw) {
            Ok(tag) => normalized.push(tag),
            Err(error) => errors.push(error),
        }
    }
    normalized.sort();
    normalized.dedup();
    (normalized, errors)
}
