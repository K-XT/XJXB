#![allow(dead_code)]
//! 缓存策略：容量、TTL 与降级原因。

/// 降级原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DegradeReason {
    /// 目录不可写。
    NotWritable,
    /// 被第二进程占用。
    Locked,
    /// 格式版本不匹配。
    FormatMismatch,
}

/// 缓存策略参数；默认容量取自 `CACHE_CAP_PER_PROJECTION`。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Policy {
    /// 每投影容量。
    pub(crate) cap_per_projection: usize,
    /// TTL（毫秒）。
    pub(crate) ttl_ms: u64,
}

impl Policy {
    /// 从配置构造。
    pub(crate) fn new(cap_per_projection: usize, ttl_ms: u64) -> Policy {
        Policy {
            cap_per_projection,
            ttl_ms,
        }
    }

    /// 条目是否过期。
    pub(crate) fn is_expired(&self, written_at_ms: u64, now_ms: u64) -> bool {
        now_ms.saturating_sub(written_at_ms) > self.ttl_ms
    }
}
