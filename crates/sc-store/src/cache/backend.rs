#![allow(clippy::result_large_err)]
#![allow(dead_code)]
//! redb 后端：全 crate 唯一 `use redb` 的模块与六张表定义。
//!
//! 耐久分级：缓存表用 `Durability::None`，`local_durable` 用 `Durability::Immediate`。
//! 同一 DB 文件存在两种耐久等级是刻意设计（design §2.1.4.3）。

use std::path::Path;

use redb::{Database, Durability, ReadableTable, TableDefinition};

/// 缓存元数据表。
pub(crate) const CACHE_META: TableDefinition<&str, &[u8]> = TableDefinition::new("cache_meta");
/// 缓存载荷表。
pub(crate) const CACHE_PAYLOAD: TableDefinition<&str, &[u8]> =
    TableDefinition::new("cache_payload");
/// LRU 序表：键为 `投影:零填充序号`。
pub(crate) const CACHE_LRU: TableDefinition<&str, &str> = TableDefinition::new("cache_lru");
/// 序号表。
pub(crate) const CACHE_SEQ: TableDefinition<&str, u64> = TableDefinition::new("cache_seq");
/// 状态表。
pub(crate) const CACHE_STATE: TableDefinition<&str, &[u8]> = TableDefinition::new("cache_state");
/// 本地耐久表（批次意图、待补记）。
pub(crate) const LOCAL_DURABLE: TableDefinition<&str, &[u8]> =
    TableDefinition::new("local_durable");

const TOMBSTONE: [u8; 20] = [0u8; 20];

/// 待补记前缀。
pub(crate) const PENDING_PREFIX: &str = "pending:";

/// 批次意图前缀。
pub(crate) const BATCH_PREFIX: &str = "batch:";

/// 缓存数据库句柄。
pub(crate) struct CacheDb {
    database: Database,
}

impl CacheDb {
    /// 打开或创建缓存库；第二进程会被 redb 文件锁拒绝。
    pub(crate) fn open(path: &Path) -> Result<CacheDb, redb::Error> {
        let database = Database::create(path)?;
        let handle = CacheDb { database };
        handle.init_tables()?;
        Ok(handle)
    }

    fn init_tables(&self) -> Result<(), redb::Error> {
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::None);
        {
            let _ = txn.open_table(CACHE_META)?;
            let _ = txn.open_table(CACHE_PAYLOAD)?;
            let _ = txn.open_table(CACHE_LRU)?;
            let _ = txn.open_table(CACHE_SEQ)?;
            let _ = txn.open_table(CACHE_STATE)?;
            let _ = txn.open_table(LOCAL_DURABLE)?;
        }
        txn.commit()?;
        Ok(())
    }

    /// 读元数据块。
    pub(crate) fn get_meta(&self, key: &str) -> Result<Option<Vec<u8>>, redb::Error> {
        let txn = self.database.begin_read()?;
        let table = txn.open_table(CACHE_META)?;
        Ok(table.get(key)?.map(|guard| guard.value().to_vec()))
    }

    /// 读载荷。
    pub(crate) fn get_payload(&self, key: &str) -> Result<Option<Vec<u8>>, redb::Error> {
        let txn = self.database.begin_read()?;
        let table = txn.open_table(CACHE_PAYLOAD)?;
        Ok(table.get(key)?.map(|guard| guard.value().to_vec()))
    }

    /// 同一写事务内写 meta + payload + lru 指针。
    pub(crate) fn put_entry(
        &self,
        key: &str,
        meta: &[u8],
        payload: &[u8],
        lru_key: &str,
    ) -> Result<(), redb::Error> {
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::None);
        {
            let mut table = txn.open_table(CACHE_META)?;
            table.insert(key, meta)?;
        }
        {
            let mut table = txn.open_table(CACHE_PAYLOAD)?;
            table.insert(key, payload)?;
        }
        {
            let mut table = txn.open_table(CACHE_LRU)?;
            table.insert(lru_key, key)?;
        }
        txn.commit()?;
        Ok(())
    }

    /// 追加一个 LRU 指针。
    pub(crate) fn touch_lru(&self, lru_key: &str, key: &str) -> Result<(), redb::Error> {
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::None);
        {
            let mut table = txn.open_table(CACHE_LRU)?;
            table.insert(lru_key, key)?;
        }
        txn.commit()?;
        Ok(())
    }

    /// 取下一个全局序号。
    pub(crate) fn next_seq(&self) -> Result<u64, redb::Error> {
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::None);
        let next = {
            let mut table = txn.open_table(CACHE_SEQ)?;
            let current = table.get("global")?.map(|guard| guard.value()).unwrap_or(0);
            let next = current + 1;
            table.insert("global", next)?;
            next
        };
        txn.commit()?;
        Ok(next)
    }

    /// 统计某投影下的条目数。
    pub(crate) fn count_projection(&self, projection: &str) -> Result<usize, redb::Error> {
        let prefix = format!("{projection}:");
        let txn = self.database.begin_read()?;
        let table = txn.open_table(CACHE_LRU)?;
        let mut count = 0usize;
        for item in table.iter()? {
            let (key, _) = item?;
            if key.value().starts_with(&prefix) {
                count += 1;
            }
        }
        Ok(count)
    }

    /// 淘汰某投影最久未使用的一条。
    pub(crate) fn evict_oldest(&self, projection: &str) -> Result<bool, redb::Error> {
        let prefix = format!("{projection}:");
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::None);
        let mut evicted = false;
        {
            let mut lru = txn.open_table(CACHE_LRU)?;
            let oldest = {
                let mut found: Option<(String, String)> = None;
                for item in lru.iter()? {
                    let (key, value) = item?;
                    let lru_key = key.value().to_owned();
                    if lru_key.starts_with(&prefix) {
                        found = Some((lru_key, value.value().to_owned()));
                        break;
                    }
                }
                found
            };
            if let Some((lru_key, cache_key)) = oldest {
                {
                    let mut meta = txn.open_table(CACHE_META)?;
                    meta.remove(cache_key.as_str())?;
                }
                {
                    let mut payload = txn.open_table(CACHE_PAYLOAD)?;
                    payload.remove(cache_key.as_str())?;
                }
                lru.remove(lru_key.as_str())?;
                evicted = true;
            }
        }
        txn.commit()?;
        Ok(evicted)
    }

    /// 按键前缀写墓碑（`expires_at_ms=0`），不做全量清空。
    pub(crate) fn invalidate_prefix(&self, prefix: &str) -> Result<usize, redb::Error> {
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::None);
        let mut affected = 0usize;
        {
            let mut table = txn.open_table(CACHE_META)?;
            let keys: Vec<String> = table
                .iter()?
                .filter_map(|item| item.ok())
                .filter_map(|(key, _)| {
                    let text = key.value().to_owned();
                    if text.starts_with(prefix) {
                        Some(text)
                    } else {
                        None
                    }
                })
                .collect();
            for key in keys {
                table.insert(key.as_str(), TOMBSTONE.as_slice())?;
                affected += 1;
            }
        }
        txn.commit()?;
        Ok(affected)
    }

    /// 写本地耐久条目（前缀 `pending:` 或 `batch:`）。
    pub(crate) fn durable_put(
        &self,
        category: &str,
        id: &str,
        bytes: &[u8],
    ) -> Result<(), redb::Error> {
        let key = format!("{category}:{id}");
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::Immediate);
        {
            let mut table = txn.open_table(LOCAL_DURABLE)?;
            table.insert(key.as_str(), bytes)?;
        }
        txn.commit()?;
        Ok(())
    }

    /// 按类别扫描本地耐久条目。
    pub(crate) fn durable_scan(&self, category: &str) -> Result<Vec<String>, redb::Error> {
        let prefix = format!("{category}:");
        let txn = self.database.begin_read()?;
        let table = txn.open_table(LOCAL_DURABLE)?;
        let keys: Vec<String> = table
            .iter()?
            .filter_map(|item| item.ok())
            .filter_map(|(key, _)| {
                let text = key.value().to_owned();
                if text.starts_with(&prefix) {
                    Some(text)
                } else {
                    None
                }
            })
            .collect();
        Ok(keys)
    }

    /// 删除本地耐久条目。
    pub(crate) fn durable_delete(&self, category: &str, id: &str) -> Result<(), redb::Error> {
        let key = format!("{category}:{id}");
        let mut txn = self.database.begin_write()?;
        txn.set_durability(Durability::Immediate);
        {
            let mut table = txn.open_table(LOCAL_DURABLE)?;
            table.remove(key.as_str())?;
        }
        txn.commit()?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db(tag: &str) -> CacheDb {
        let path =
            std::env::temp_dir().join(format!("sc-store-db-{tag}-{}.redb", std::process::id()));
        CacheDb::open(&path).expect("open")
    }

    #[test]
    fn test_open_new_db() {
        let db = temp_db("new");
        assert!(db.get_meta("missing").expect("get").is_none());
    }

    #[test]
    fn test_seq_monotonic() {
        let db = temp_db("seq");
        assert_eq!(db.next_seq().expect("seq"), 1);
        assert_eq!(db.next_seq().expect("seq"), 2);
    }

    #[test]
    fn test_durable_put_scan_delete() {
        let db = temp_db("durable");
        db.durable_put("pending", "p1", b"x").expect("put");
        assert_eq!(db.durable_scan("pending").expect("scan").len(), 1);
        db.durable_delete("pending", "p1").expect("delete");
        assert!(db.durable_scan("pending").expect("scan").is_empty());
    }

    #[test]
    fn test_lru_count_and_evict() {
        let db = temp_db("lru");
        db.touch_lru("m:0001", "k1").expect("touch");
        db.touch_lru("m:0002", "k2").expect("touch");
        assert_eq!(db.count_projection("m").expect("count"), 2);
        assert!(db.evict_oldest("m").expect("evict"));
        assert_eq!(db.count_projection("m").expect("count"), 1);
    }

    #[test]
    fn test_invalidate_prefix() {
        let db = temp_db("invalidate");
        db.put_entry("1|kp|r|m", &[0u8; 20], b"x", "m:0001")
            .expect("put");
        assert_eq!(db.invalidate_prefix("1|kp|r|").expect("invalidate"), 1);
        assert_eq!(db.get_meta("1|kp|r|m").expect("get"), Some(vec![0u8; 20]));
    }

    #[test]
    fn test_second_open_locked() {
        let path =
            std::env::temp_dir().join(format!("sc-store-db-lock-{}.redb", std::process::id()));
        let first = CacheDb::open(&path).expect("first");
        let second = CacheDb::open(&path);
        assert!(second.is_err());
        drop(first);
    }
}
