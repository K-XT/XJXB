//! 查询：条件、分页、排序、游标与单点校验。

use crate::envelope::{RowEnvelope, RowView};
use crate::error::StoreError;
use crate::registry::{DEFAULT_LIMIT, FieldId, MAX_LIMIT, MAX_OFFSET_SPAN, TableId};

/// 排序方向。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderKey {
    /// 升序。
    Asc,
    /// 降序。
    Desc,
}

/// 查询构造器；必须经 `validate` 才能提交。
#[derive(Clone, Debug)]
pub struct Query {
    table: TableId,
    conditions: Vec<(FieldId, String)>,
    limit: u32,
    offset: u64,
    order: Vec<(FieldId, OrderKey)>,
    view: RowView,
    all_scan: bool,
}

impl Query {
    /// 以表构造默认查询。
    pub fn new(table: TableId) -> Self {
        Query {
            table,
            conditions: Vec::new(),
            limit: DEFAULT_LIMIT,
            offset: 0,
            order: Vec::new(),
            view: RowView::ExcludeDeleted,
            all_scan: false,
        }
    }

    /// 追加等值条件。
    pub fn where_eq(mut self, field: FieldId, value: &str) -> Self {
        self.conditions.push((field, value.to_owned()));
        self
    }

    /// 显式声明全表扫描。
    pub fn all_scan(mut self) -> Self {
        self.all_scan = true;
        self
    }

    /// 设置分页大小。
    pub fn limit(mut self, value: u32) -> Self {
        self.limit = value;
        self
    }

    /// 设置偏移。
    pub fn offset(mut self, value: u64) -> Self {
        self.offset = value;
        self
    }

    /// 追加排序键。
    pub fn order_by(mut self, field: FieldId, key: OrderKey) -> Self {
        self.order.push((field, key));
        self
    }

    /// 设置软删视图。
    pub fn view(mut self, view: RowView) -> Self {
        self.view = view;
        self
    }

    /// 唯一校验入口；无界、越界、跨度均在此拒绝。
    pub fn validate(&self) -> Result<ValidatedQuery, StoreError> {
        if self.limit == 0 || self.limit > MAX_LIMIT {
            return Err(StoreError::LimitExceeded {
                max: MAX_LIMIT,
                actual: self.limit,
            });
        }
        if self.offset > MAX_OFFSET_SPAN {
            return Err(StoreError::OffsetOutOfRange {
                span: self.offset,
                max: MAX_OFFSET_SPAN,
            });
        }
        if self.conditions.is_empty() && !self.all_scan {
            return Err(StoreError::UnboundedQuery);
        }
        Ok(ValidatedQuery {
            table: self.table,
            conditions: self.conditions.clone(),
            limit: self.limit,
            offset: self.offset,
            order: self.order.clone(),
            view: self.view,
        })
    }
}

/// 已校验查询；类型上不可再修改。
#[derive(Clone, Debug)]
pub struct ValidatedQuery {
    table: TableId,
    conditions: Vec<(FieldId, String)>,
    limit: u32,
    offset: u64,
    order: Vec<(FieldId, OrderKey)>,
    view: RowView,
}

impl ValidatedQuery {
    /// 目标表。
    pub fn table(&self) -> TableId {
        self.table
    }

    /// 等值条件。
    pub fn conditions(&self) -> &[(FieldId, String)] {
        &self.conditions
    }

    /// 分页大小。
    pub fn limit(&self) -> u32 {
        self.limit
    }

    /// 偏移。
    pub fn offset(&self) -> u64 {
        self.offset
    }

    /// 排序键。
    pub fn order(&self) -> &[(FieldId, OrderKey)] {
        &self.order
    }

    /// 软删视图。
    pub fn view(&self) -> RowView {
        self.view
    }
}

/// 不透明游标；**不携带版本，不保证跨页快照一致性**。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor(String);

impl Cursor {
    /// 由服务器返回值构造。
    pub fn new(value: impl Into<String>) -> Self {
        Cursor(value.into())
    }

    /// 原始文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 单页结果。
#[derive(Clone, Debug)]
pub struct Page {
    /// 行集合。
    pub rows: Vec<RowEnvelope>,
    /// 下一页游标；`None` 表示末页。
    pub next_cursor: Option<Cursor>,
    /// 本页扫描行数。
    pub scanned: u64,
}

impl Page {
    /// 空页。
    pub fn empty() -> Self {
        Page {
            rows: Vec::new(),
            next_cursor: None,
            scanned: 0,
        }
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Query {
        Query::new(TableId::Kp).where_eq(FieldId::RowKey, "r")
    }

    #[test]
    fn test_limit_bounds() {
        assert!(matches!(
            base().limit(0).validate(),
            Err(StoreError::LimitExceeded { actual: 0, .. })
        ));
        assert!(matches!(
            base().limit(1_001).validate(),
            Err(StoreError::LimitExceeded { .. })
        ));
        assert!(base().limit(1_000).validate().is_ok());
    }

    #[test]
    fn test_offset_span() {
        assert!(matches!(
            base().offset(10_001).validate(),
            Err(StoreError::OffsetOutOfRange { .. })
        ));
    }

    #[test]
    fn test_unbounded_query() {
        assert!(matches!(
            Query::new(TableId::Kp).validate(),
            Err(StoreError::UnboundedQuery)
        ));
    }

    #[test]
    fn test_all_scan_allowed() {
        assert!(Query::new(TableId::Kp).all_scan().validate().is_ok());
    }

    #[test]
    fn test_conditions_preserved() {
        let validated = base().validate().expect("valid");
        assert_eq!(validated.conditions().len(), 1);
        assert_eq!(validated.conditions()[0].0, FieldId::RowKey);
    }

    #[test]
    fn test_order_and_view() {
        let validated = base()
            .order_by(FieldId::RowKey, OrderKey::Desc)
            .view(RowView::IncludeDeleted)
            .validate()
            .expect("valid");
        assert_eq!(validated.order().len(), 1);
        assert_eq!(validated.view(), RowView::IncludeDeleted);
    }

    #[test]
    fn test_cursor_roundtrip() {
        assert_eq!(Cursor::new("abc").as_str(), "abc");
    }

    #[test]
    fn test_page_empty() {
        let page = Page::empty();
        assert!(page.is_empty());
        assert_eq!(page.len(), 0);
    }
}
