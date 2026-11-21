//! 表、字段、投影登记与上限常量：全 crate 唯一出现表名字面量的地方。

use crate::error::StoreError;

/// 已登记的表；`TryFrom<&str>` 之外的构造路径不存在。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TableId {
    /// 知识点。
    Kp,
    /// 知识树节点。
    Node,
    /// 节点边。
    Edge,
    /// 来源。
    Source,
    /// 知识点-来源关联。
    KpSource,
    /// 知识点-节点关联。
    KpNode,
    /// 框架。
    Framework,
    /// Agent 运行。
    AgentRun,
    /// Agent 步骤。
    AgentStep,
    /// Agent 检查点。
    AgentCheckpoint,
    /// 复习卡。
    ReviewCard,
    /// 测验题。
    QuizItem,
    /// 决策日志。
    DecisionLog,
    /// 积分账本。
    CreditLedger,
    /// 积分余额头。
    CreditBalance,
    /// 模型能力缓存。
    ModelCapability,
    /// 最近渲染缓存。
    RenderRecent,
}

impl TableId {
    /// 云端表名。
    pub fn as_str(self) -> &'static str {
        match self {
            TableId::Kp => "kp",
            TableId::Node => "node",
            TableId::Edge => "edge",
            TableId::Source => "source",
            TableId::KpSource => "kp_source",
            TableId::KpNode => "kp_node",
            TableId::Framework => "framework",
            TableId::AgentRun => "agent_run",
            TableId::AgentStep => "agent_step",
            TableId::AgentCheckpoint => "agent_checkpoint",
            TableId::ReviewCard => "review_card",
            TableId::QuizItem => "quiz_item",
            TableId::DecisionLog => "decision_log",
            TableId::CreditLedger => "credit_ledger",
            TableId::CreditBalance => "credit_balance",
            TableId::ModelCapability => "model_capability",
            TableId::RenderRecent => "render_recent",
        }
    }
}

impl TryFrom<&str> for TableId {
    type Error = StoreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "kp" => Ok(TableId::Kp),
            "node" => Ok(TableId::Node),
            "edge" => Ok(TableId::Edge),
            "source" => Ok(TableId::Source),
            "kp_source" => Ok(TableId::KpSource),
            "kp_node" => Ok(TableId::KpNode),
            "framework" => Ok(TableId::Framework),
            "agent_run" => Ok(TableId::AgentRun),
            "agent_step" => Ok(TableId::AgentStep),
            "agent_checkpoint" => Ok(TableId::AgentCheckpoint),
            "review_card" => Ok(TableId::ReviewCard),
            "quiz_item" => Ok(TableId::QuizItem),
            "decision_log" => Ok(TableId::DecisionLog),
            "credit_ledger" => Ok(TableId::CreditLedger),
            "credit_balance" => Ok(TableId::CreditBalance),
            "model_capability" => Ok(TableId::ModelCapability),
            "render_recent" => Ok(TableId::RenderRecent),
            other => Err(StoreError::UnknownTable {
                table: other.to_owned(),
            }),
        }
    }
}

/// 缓存投影；仅白名单投影可进入缓存键。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectionId {
    /// 模型能力。
    Models,
    /// 最近渲染。
    Recent,
}

impl ProjectionId {
    /// 投影名。
    pub fn as_str(self) -> &'static str {
        match self {
            ProjectionId::Models => "model_capability",
            ProjectionId::Recent => "render_recent",
        }
    }
}

/// 可查询字段；只含信封字段，不含业务列。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldId {
    /// 行键。
    RowKey,
    /// 版本。
    Version,
    /// schema 版本。
    SchemaVersion,
    /// 更新时间。
    UpdatedAtMs,
    /// 删除时间。
    DeletedAtMs,
}

impl FieldId {
    /// 字段名。
    pub fn as_str(self) -> &'static str {
        match self {
            FieldId::RowKey => "row_key",
            FieldId::Version => "version",
            FieldId::SchemaVersion => "schema_version",
            FieldId::UpdatedAtMs => "updated_at_ms",
            FieldId::DeletedAtMs => "deleted_at_ms",
        }
    }
}

impl TryFrom<&str> for FieldId {
    type Error = StoreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "row_key" => Ok(FieldId::RowKey),
            "version" => Ok(FieldId::Version),
            "schema_version" => Ok(FieldId::SchemaVersion),
            "updated_at_ms" => Ok(FieldId::UpdatedAtMs),
            "deleted_at_ms" => Ok(FieldId::DeletedAtMs),
            other => Err(StoreError::UnknownField {
                field: other.to_owned(),
            }),
        }
    }
}

/// 默认分页大小。
pub const DEFAULT_LIMIT: u32 = 200;
/// 分页大小上限。
pub const MAX_LIMIT: u32 = 1_000;
/// 分页偏移跨度上限。
pub const MAX_OFFSET_SPAN: u64 = 10_000;
/// 每个投影的缓存容量。
pub const CACHE_CAP_PER_PROJECTION: usize = 200;
/// 缓存 TTL（毫秒）。
pub const CACHE_TTL_MS: u64 = 300_000;
/// 支持的 schema 版本上限。
pub const SUPPORTED_SCHEMA_MAX: u32 = 1;
/// 当前缓存格式版本。
pub const CURRENT_CACHE_FORMAT: u32 = 1;

/// 可进入缓存的表集合；账本、余额头、决策日志永不进入。
pub const CACHE_WHITELIST: [TableId; 2] = [TableId::ModelCapability, TableId::RenderRecent];
#[cfg(test)]
mod tests {
    use super::*;

    const TABLES: [TableId; 17] = [
        TableId::Kp,
        TableId::Node,
        TableId::Edge,
        TableId::Source,
        TableId::KpSource,
        TableId::KpNode,
        TableId::Framework,
        TableId::AgentRun,
        TableId::AgentStep,
        TableId::AgentCheckpoint,
        TableId::ReviewCard,
        TableId::QuizItem,
        TableId::DecisionLog,
        TableId::CreditLedger,
        TableId::CreditBalance,
        TableId::ModelCapability,
        TableId::RenderRecent,
    ];

    #[test]
    fn test_table_try_from_roundtrip() {
        for table in TABLES {
            assert_eq!(TableId::try_from(table.as_str()).expect("known"), table);
        }
    }

    #[test]
    fn test_unknown_table_error() {
        assert!(matches!(
            TableId::try_from("kp_unknown"),
            Err(StoreError::UnknownTable { .. })
        ));
    }

    #[test]
    fn test_field_try_from() {
        for field in [
            FieldId::RowKey,
            FieldId::Version,
            FieldId::SchemaVersion,
            FieldId::UpdatedAtMs,
            FieldId::DeletedAtMs,
        ] {
            assert_eq!(FieldId::try_from(field.as_str()).expect("known"), field);
        }
        assert!(matches!(
            FieldId::try_from("payload"),
            Err(StoreError::UnknownField { .. })
        ));
    }

    #[test]
    fn test_cache_whitelist_len_2() {
        assert_eq!(CACHE_WHITELIST.len(), 2);
        assert!(CACHE_WHITELIST.contains(&TableId::ModelCapability));
        assert!(!CACHE_WHITELIST.contains(&TableId::CreditLedger));
    }

    #[test]
    fn test_constants_values() {
        assert_eq!(DEFAULT_LIMIT, 200);
        assert_eq!(MAX_LIMIT, 1_000);
        assert_eq!(MAX_OFFSET_SPAN, 10_000);
        assert_eq!(CACHE_CAP_PER_PROJECTION, 200);
        assert_eq!(CACHE_TTL_MS, 300_000);
        assert_eq!(SUPPORTED_SCHEMA_MAX, 1);
        assert_eq!(CURRENT_CACHE_FORMAT, 1);
    }
}
