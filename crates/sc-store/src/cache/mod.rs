#![allow(dead_code)]
//! 缓存门面：配置、四段键、三重校验、LRU 淘汰、墓碑失效与耐久表。

pub(crate) mod backend;
pub(crate) mod policy;

use std::path::PathBuf;

use crate::codec::fnv1a64;
use crate::envelope::{RowKey, RowView};
use crate::error::StoreError;
use crate::registry::{
    CACHE_CAP_PER_PROJECTION, CACHE_TTL_MS, CACHE_WHITELIST, CURRENT_CACHE_FORMAT, ProjectionId,
    TableId,
};

use backend::CacheDb;
use policy::{DegradeReason, Policy};

const META_LEN: usize = 20;
const MAX_KEY_LEN: usize = 256;

/// 缓存配置；目录必须由调用方注入，默认不指向仓库目录。
#[derive(Clone, Debug)]
pub struct CacheConfig {
    /// 缓存目录。
    pub dir: PathBuf,
    /// 每投影容量。
    pub cap_per_projection: usize,
    /// TTL（毫秒）。
    pub ttl_ms: u64,
    /// 是否启用。
    pub enabled: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        CacheConfig {
            dir: std::env::temp_dir().join("sc-store-cache"),
            cap_per_projection: CACHE_CAP_PER_PROJECTION,
            ttl_ms: CACHE_TTL_MS,
            enabled: true,
        }
    }
}

/// 四段缓存键：格式版本 + 表 + 行键 + 投影。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheKey {
    text: String,
    projection: ProjectionId,
}

impl CacheKey {
    /// 构造并校验四段与白名单。
    pub fn build(
        format: u32,
        table: TableId,
        row_key: &RowKey,
        projection: ProjectionId,
    ) -> Result<CacheKey, StoreError> {
        if format == 0 || format != CURRENT_CACHE_FORMAT {
            return Err(StoreError::InvalidCacheKey { segment: "format" });
        }
        if !CACHE_WHITELIST.contains(&table) {
            return Err(StoreError::CacheNotAllowed {
                table: table.as_str(),
                projection: projection.as_str(),
            });
        }
        let matched = matches!(
            (table, projection),
            (TableId::ModelCapability, ProjectionId::Models)
                | (TableId::RenderRecent, ProjectionId::Recent)
        );
        if !matched {
            return Err(StoreError::CacheNotAllowed {
                table: table.as_str(),
                projection: projection.as_str(),
            });
        }
        if row_key.as_str().contains(':') {
            return Err(StoreError::InvalidCacheKey { segment: "row_key" });
        }
        let text = format!(
            "{format}|{}|{}|{}",
            table.as_str(),
            row_key.as_str(),
            projection.as_str()
        );
        if text.len() > MAX_KEY_LEN {
            return Err(StoreError::InvalidCacheKey { segment: "length" });
        }
        Ok(CacheKey { text, projection })
    }

    /// 原始键文本。
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// 所属投影。
    pub(crate) fn projection(&self) -> ProjectionId {
        self.projection
    }
}

/// 命中结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheHit {
    /// 载荷。
    pub payload: Vec<u8>,
    /// 是否已过期。
    pub expired: bool,
}

/// 缓存访问结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CacheOutcome {
    /// 命中。
    Hit(CacheHit),
    /// 未命中。
    Miss,
    /// 已降级（不可用但未报错）。
    Degraded,
}

/// 缓存句柄。
pub struct Cache {
    db: Option<CacheDb>,
    policy: Policy,
    config: CacheConfig,
    degrade: Option<DegradeReason>,
    invalidations_failed: u64,
}

impl Cache {
    pub(crate) fn open(config: CacheConfig, _now_ms: u64) -> Result<Cache, StoreError> {
        if !config.enabled {
            return Ok(Cache {
                db: None,
                policy: Policy::new(config.cap_per_projection, config.ttl_ms),
                config,
                degrade: None,
                invalidations_failed: 0,
            });
        }
        if config.cap_per_projection == 0 || config.cap_per_projection > 10_000 {
            return Err(StoreError::ShapeInvalid {
                field: "cache.cap",
                rule: "range_1_10000",
            });
        }
        let policy = Policy::new(config.cap_per_projection, config.ttl_ms);
        if std::fs::create_dir_all(&config.dir).is_err() {
            return Ok(Cache {
                db: None,
                policy,
                config,
                degrade: Some(DegradeReason::NotWritable),
                invalidations_failed: 0,
            });
        }
        let (db, degrade) = match CacheDb::open(&config.dir.join("sc-store.redb")) {
            Ok(database) => (Some(database), None),
            Err(_) => (None, Some(DegradeReason::NotWritable)),
        };
        Ok(Cache {
            db,
            policy,
            config,
            degrade,
            invalidations_failed: 0,
        })
    }

    pub(crate) fn get(&mut self, key: &CacheKey, now_ms: u64) -> Result<CacheOutcome, StoreError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(CacheOutcome::Degraded);
        };
        let Some(meta) = db.get_meta(key.as_str()).map_err(map_backend)? else {
            return Ok(CacheOutcome::Miss);
        };
        // meta 不可解码、已过期或已 tombstone：一律回收条目，不让它继续占容量。
        let Some((expires_at_ms, payload_len, fingerprint)) = decode_meta(&meta) else {
            self.discard(key);
            return Ok(CacheOutcome::Miss);
        };
        if expires_at_ms == 0 || now_ms >= expires_at_ms {
            self.discard(key);
            return Ok(CacheOutcome::Miss);
        }
        let Some(payload) = db.get_payload(key.as_str()).map_err(map_backend)? else {
            self.discard(key);
            return Ok(CacheOutcome::Miss);
        };
        // 长度或指纹不符说明载荷已损坏，同样回收。
        if payload.len() != payload_len as usize || fnv1a64(&payload) != fingerprint {
            self.discard(key);
            return Ok(CacheOutcome::Miss);
        }
        let seq = db.next_seq().map_err(map_backend)?;
        let lru_key = format!("{}:{seq:020}", key.projection().as_str());
        db.touch_lru(&lru_key, key.as_str()).map_err(map_backend)?;
        Ok(CacheOutcome::Hit(CacheHit {
            payload,
            expired: false,
        }))
    }

    /// 回收一个不可用的条目；失败不影响读路径的 Miss 语义。
    fn discard(&mut self, key: &CacheKey) {
        if let Some(db) = self.db.as_ref() {
            let _ = db.remove_entry(key.as_str());
        }
    }

    pub(crate) fn put(
        &mut self,
        key: &CacheKey,
        payload: &[u8],
        now_ms: u64,
    ) -> Result<(), StoreError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };
        let seq = db.next_seq().map_err(map_backend)?;
        let expires_at_ms = now_ms.saturating_add(self.policy.ttl_ms);
        let meta = encode_meta(expires_at_ms, payload.len() as u32, fnv1a64(payload));
        let lru_key = format!("{}:{seq:020}", key.projection().as_str());
        db.put_entry(key.as_str(), &meta, payload, &lru_key)
            .map_err(map_backend)?;
        let projection = key.projection().as_str();
        while db.count_projection(projection).map_err(map_backend)? > self.policy.cap_per_projection
        {
            if !db.evict_oldest(projection).map_err(map_backend)? {
                break;
            }
        }
        Ok(())
    }

    pub(crate) fn invalidate_row(
        &mut self,
        table: TableId,
        row_key: &RowKey,
    ) -> Result<(), StoreError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };
        let prefix = format!(
            "{CURRENT_CACHE_FORMAT}|{}|{}|",
            table.as_str(),
            row_key.as_str()
        );
        match db.invalidate_prefix(&prefix) {
            Ok(_) => Ok(()),
            Err(_) => {
                // cache_invalidate_failed：已提交的云写不回滚，仅计数并留墓碑。
                self.invalidations_failed = self.invalidations_failed.saturating_add(1);
                Ok(())
            }
        }
    }

    pub(crate) fn invalidation_failures(&self) -> u64 {
        self.invalidations_failed
    }

    /// 写本地耐久条目。
    pub(crate) fn durable_put(
        &mut self,
        category: &str,
        id: &str,
        bytes: &[u8],
    ) -> Result<(), StoreError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };
        db.durable_put(category, id, bytes).map_err(map_backend)
    }

    /// 扫描本地耐久条目。
    pub(crate) fn durable_scan(&mut self, category: &str) -> Result<Vec<String>, StoreError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(Vec::new());
        };
        db.durable_scan(category).map_err(map_backend)
    }

    /// 删除本地耐久条目。
    pub(crate) fn durable_delete(&mut self, category: &str, id: &str) -> Result<(), StoreError> {
        let Some(db) = self.db.as_ref() else {
            return Ok(());
        };
        db.durable_delete(category, id).map_err(map_backend)
    }

    /// 当前配置。
    pub fn config(&self) -> &CacheConfig {
        &self.config
    }

    /// 降级原因（若已降级）。
    pub(crate) fn degrade_reason(&self) -> Option<DegradeReason> {
        self.degrade
    }

    /// 是否为降级形态。
    pub(crate) fn is_degraded(&self) -> bool {
        self.degrade.is_some()
    }

    /// 是否启用。
    pub(crate) fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    /// 行视图（缓存不区分视图，保留签名以对齐调用侧）。
    pub(crate) fn view_hint(&self) -> RowView {
        RowView::ExcludeDeleted
    }
}

fn encode_meta(expires_at_ms: u64, payload_len: u32, fingerprint: u64) -> [u8; META_LEN] {
    let mut out = [0u8; META_LEN];
    out[0..8].copy_from_slice(&expires_at_ms.to_be_bytes());
    out[8..12].copy_from_slice(&payload_len.to_be_bytes());
    out[12..20].copy_from_slice(&fingerprint.to_be_bytes());
    out
}

fn decode_meta(bytes: &[u8]) -> Option<(u64, u32, u64)> {
    if bytes.len() != META_LEN {
        return None;
    }
    let expires = u64::from_be_bytes(bytes[0..8].try_into().ok()?);
    let len = u32::from_be_bytes(bytes[8..12].try_into().ok()?);
    let fingerprint = u64::from_be_bytes(bytes[12..20].try_into().ok()?);
    Some((expires, len, fingerprint))
}

fn map_backend<E>(_error: E) -> StoreError {
    StoreError::Upstream {
        request_id: None,
        retryable: false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn row_key(value: &str) -> RowKey {
        RowKey::new(value).expect("key")
    }

    fn models_key(value: &str) -> CacheKey {
        CacheKey::build(
            CURRENT_CACHE_FORMAT,
            TableId::ModelCapability,
            &row_key(value),
            ProjectionId::Models,
        )
        .expect("key")
    }

    fn temp_config(tag: &str) -> CacheConfig {
        CacheConfig {
            dir: std::env::temp_dir().join(format!("sc-store-{tag}-{}", std::process::id())),
            cap_per_projection: 200,
            ttl_ms: 300_000,
            enabled: true,
        }
    }

    #[test]
    fn test_cache_key_whitelist() {
        assert!(models_key("r").as_str().contains("model_capability"));
    }

    #[test]
    fn test_cache_key_not_allowed() {
        assert!(matches!(
            CacheKey::build(
                CURRENT_CACHE_FORMAT,
                TableId::Kp,
                &row_key("r"),
                ProjectionId::Models
            ),
            Err(StoreError::CacheNotAllowed { .. })
        ));
    }

    #[test]
    fn test_cache_key_colon_rejected() {
        assert!(matches!(
            CacheKey::build(
                CURRENT_CACHE_FORMAT,
                TableId::ModelCapability,
                &row_key("a:b"),
                ProjectionId::Models
            ),
            Err(StoreError::InvalidCacheKey { .. })
        ));
    }

    #[test]
    fn test_cache_key_format_mismatch() {
        assert!(matches!(
            CacheKey::build(
                2,
                TableId::ModelCapability,
                &row_key("r"),
                ProjectionId::Models
            ),
            Err(StoreError::InvalidCacheKey { .. })
        ));
    }

    #[test]
    fn test_cache_disabled_degrades() {
        let mut cache = Cache::open(
            CacheConfig {
                enabled: false,
                ..CacheConfig::default()
            },
            0,
        )
        .expect("open");
        assert_eq!(
            cache.get(&models_key("r"), 0).expect("get"),
            CacheOutcome::Degraded
        );
    }

    #[test]
    fn test_cache_open_enabled() {
        let cache = Cache::open(temp_config("open"), 0).expect("open");
        assert!(cache.is_enabled());
    }

    #[test]
    fn test_cache_put_get_roundtrip() {
        let mut cache = Cache::open(temp_config("roundtrip"), 0).expect("open");
        let key = models_key("r");
        cache.put(&key, b"abc", 1).expect("put");
        match cache.get(&key, 2).expect("get") {
            CacheOutcome::Hit(hit) => assert_eq!(hit.payload, b"abc"),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn test_cache_ttl_expired() {
        let mut config = temp_config("ttl");
        config.ttl_ms = 1;
        let mut cache = Cache::open(config, 0).expect("open");
        let key = models_key("r");
        cache.put(&key, b"abc", 1).expect("put");
        assert_eq!(cache.get(&key, 10).expect("get"), CacheOutcome::Miss);
    }

    #[test]
    fn test_cache_invalidate_prefix() {
        let mut cache = Cache::open(temp_config("invalidate"), 0).expect("open");
        let key = models_key("r");
        cache.put(&key, b"abc", 1).expect("put");
        cache
            .invalidate_row(TableId::ModelCapability, &row_key("r"))
            .expect("invalidate");
        assert_eq!(cache.get(&key, 2).expect("get"), CacheOutcome::Miss);
    }

    #[test]
    fn test_cache_lru_evict() {
        let mut config = temp_config("lru");
        config.cap_per_projection = 1;
        let mut cache = Cache::open(config, 0).expect("open");
        cache.put(&models_key("a"), b"1", 1).expect("put a");
        cache.put(&models_key("b"), b"2", 1).expect("put b");
        let count = cache
            .db
            .as_ref()
            .expect("db")
            .count_projection("model_capability")
            .expect("count");
        assert_eq!(count, 1);
    }
}
