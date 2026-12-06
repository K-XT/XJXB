use std::fs;
use std::path::{Path, PathBuf};

use sc_store::local::{LocalSnapshotStore, SaveOutcome, SnapshotObject};
use serde::Serialize;

use crate::model::{StoreData, truncate_chars};

pub const CURRENT_DATA_VERSION: u32 = 6;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStatus {
    pub ready: bool,
    pub write_blocked: bool,
    pub database_path: String,
    pub legacy_path: String,
    pub revision: Option<u64>,
    pub backup_count: usize,
    pub legacy_migrated: bool,
    pub error: Option<String>,
}

pub struct StorageState {
    database_path: PathBuf,
    legacy_path: PathBuf,
    store: Option<LocalSnapshotStore>,
    revision: Option<u64>,
    backup_count: usize,
    legacy_migrated: bool,
    write_blocked: bool,
    error: Option<String>,
}

impl StorageState {
    pub fn open(database_path: PathBuf, legacy_path: PathBuf, error: Option<String>) -> Self {
        let (store, open_error) = match LocalSnapshotStore::open(&database_path) {
            Ok(store) => (Some(store), None),
            Err(open_error) => (
                None,
                Some(format!(
                    "本地数据库无法打开：{open_error}。为避免覆盖数据，写入已暂停。"
                )),
            ),
        };
        let write_blocked = store.is_none();
        Self {
            database_path,
            legacy_path,
            store,
            revision: None,
            backup_count: 0,
            legacy_migrated: false,
            write_blocked,
            error: error.or(open_error),
        }
    }

    pub fn load_payload(&mut self) -> Result<Option<Vec<u8>>, String> {
        let loaded = {
            let Some(store) = self.store.as_ref() else {
                self.write_blocked = true;
                return Err(self
                    .error
                    .clone()
                    .unwrap_or_else(|| "本地数据库不可用，写入已暂停。".to_owned()));
            };
            self.backup_count = store.list_backups().map(|items| items.len()).unwrap_or(0);
            store.load_snapshot()
        };
        match loaded {
            Ok(Some(snapshot)) => {
                self.revision = Some(snapshot.meta.revision);
                Ok(Some(snapshot.payload))
            }
            Ok(None) => match self.load_legacy() {
                Ok(payload) => Ok(payload),
                Err(error) => {
                    self.write_blocked = true;
                    self.error = Some(format!("旧版数据迁移失败：{error}。写入已暂停。"));
                    Err(self.error.clone().unwrap_or_default())
                }
            },
            Err(error) => {
                self.write_blocked = true;
                self.error = Some(format!(
                    "本地主库校验失败：{error}。写入已暂停，可从最近备份恢复。"
                ));
                Err(self.error.clone().unwrap_or_default())
            }
        }
    }

    pub fn save(&mut self, data: &StoreData) -> Result<(), String> {
        if self.write_blocked {
            return Err(self
                .error
                .clone()
                .unwrap_or_else(|| "本地主库处于恢复模式，写入已暂停。".to_owned()));
        }
        let store = self
            .store
            .as_ref()
            .ok_or_else(|| "本地数据库不可用，写入已暂停。".to_owned())?;
        let payload =
            serde_json::to_vec(data).map_err(|error| format!("无法序列化本地数据：{error}"))?;
        let objects = snapshot_objects(data)?;
        let outcome = store
            .save_snapshot_with_objects(CURRENT_DATA_VERSION, &payload, unix_ms(), &objects)
            .map_err(|error| format!("无法提交本地数据事务：{error}"))?;
        self.commit_outcome(outcome);
        Ok(())
    }

    pub fn recover_latest_backup(&mut self) -> Result<Vec<u8>, String> {
        if self.store.is_none() {
            self.quarantine_unopenable_database()?;
            let store = LocalSnapshotStore::open(&self.database_path)
                .map_err(|error| format!("无法重建本地数据库：{error}"))?;
            self.store = Some(store);
        }
        let store = self
            .store
            .as_ref()
            .ok_or_else(|| "本地数据库不可用".to_owned())?;
        let backup = store
            .load_latest_valid_backup()
            .map_err(|error| format!("没有可恢复的有效备份：{error}"))?;
        let outcome = store
            .restore_snapshot(backup.meta.schema_version, &backup.payload, unix_ms())
            .map_err(|error| format!("无法把备份恢复为主库：{error}"))?;
        self.commit_outcome(outcome);
        self.write_blocked = false;
        self.error = None;
        Ok(backup.payload)
    }

    pub fn mark_corrupt(&mut self, detail: String) {
        self.write_blocked = true;
        self.error = Some(format!(
            "本地数据内容无效：{detail}。写入已暂停，可从最近备份恢复。"
        ));
    }

    pub fn status(&mut self) -> StorageStatus {
        if let Some(store) = self.store.as_ref() {
            self.backup_count = store.list_backups().map(|items| items.len()).unwrap_or(0);
        }
        StorageStatus {
            ready: self.store.is_some() && !self.write_blocked,
            write_blocked: self.write_blocked,
            database_path: self.database_path.display().to_string(),
            legacy_path: self.legacy_path.display().to_string(),
            revision: self.revision,
            backup_count: self.backup_count,
            legacy_migrated: self.legacy_migrated,
            error: self.error.clone(),
        }
    }

    pub fn needs_object_sync(&self) -> bool {
        self.store
            .as_ref()
            .and_then(|store| store.load_objects().ok())
            .is_some_and(|objects| objects.is_empty())
    }

    fn load_legacy(&mut self) -> Result<Option<Vec<u8>>, String> {
        if !self.legacy_path.is_file() {
            return Ok(None);
        }
        let payload = fs::read(&self.legacy_path).map_err(|error| {
            format!(
                "无法读取旧版数据文件 {}：{error}",
                self.legacy_path.display()
            )
        })?;
        let mut data: StoreData = serde_json::from_slice(&payload).map_err(|error| {
            format!(
                "旧版数据文件 {} 内容无效：{error}",
                self.legacy_path.display()
            )
        })?;
        if !(2..=CURRENT_DATA_VERSION).contains(&data.version) {
            return Err(format!("旧版数据版本 {} 不受支持", data.version));
        }
        data.version = CURRENT_DATA_VERSION;
        let migrated =
            serde_json::to_vec(&data).map_err(|error| format!("无法迁移旧版数据：{error}"))?;
        let outcome = self
            .store
            .as_ref()
            .ok_or_else(|| "本地数据库不可用".to_owned())?
            .save_snapshot(CURRENT_DATA_VERSION, &migrated, unix_ms())
            .map_err(|error| format!("无法把旧版数据写入主库：{error}"))?;
        self.commit_outcome(outcome);
        self.legacy_migrated = true;
        Ok(Some(migrated))
    }

    fn commit_outcome(&mut self, outcome: SaveOutcome) {
        self.revision = Some(outcome.meta.revision);
        if let Some(store) = self.store.as_ref() {
            self.backup_count = store.list_backups().map(|items| items.len()).unwrap_or(0);
        }
    }

    fn quarantine_unopenable_database(&self) -> Result<(), String> {
        let timestamp = unix_ms();
        for suffix in ["", "-wal", "-shm"] {
            let source = PathBuf::from(format!("{}{suffix}", self.database_path.display()));
            if !source.exists() {
                continue;
            }
            let target = PathBuf::from(format!(
                "{}.corrupt-{timestamp}{suffix}",
                self.database_path.display()
            ));
            fs::rename(&source, &target).map_err(|error| {
                format!("无法保留损坏数据库 {}：{error}", truncate_path(&source))
            })?;
        }
        Ok(())
    }
}

fn snapshot_objects(data: &StoreData) -> Result<Vec<SnapshotObject>, String> {
    let mut objects = Vec::new();
    push_collection(&mut objects, "node", &data.nodes)?;
    push_collection(&mut objects, "knowledge_point", &data.knowledge_points)?;
    push_collection(&mut objects, "source", &data.sources)?;
    push_collection(&mut objects, "kp_source", &data.kp_sources)?;
    push_collection(&mut objects, "knowledge_edge", &data.knowledge_edges)?;
    push_collection(&mut objects, "decision_log", &data.decision_log)?;
    push_collection(&mut objects, "preview", &data.previews)?;
    push_collection(&mut objects, "review", &data.reviews)?;
    push_collection(&mut objects, "agent_run", &data.agent_runs)?;
    push_collection(
        &mut objects,
        "knowledge_revision",
        &data.knowledge_revisions,
    )?;
    push_collection(&mut objects, "ocr_run", &data.ocr_runs)?;
    push_collection(&mut objects, "operation", &data.operations)?;
    push_singleton(&mut objects, "setting", "mode", &data.mode)?;
    push_singleton(&mut objects, "setting", "llm", &data.llm)?;
    push_singleton(&mut objects, "setting", "workbuddy", &data.workbuddy)?;
    push_singleton(
        &mut objects,
        "setting",
        "response_style",
        &data.response_style,
    )?;
    Ok(objects)
}

fn push_collection<T: Serialize>(
    objects: &mut Vec<SnapshotObject>,
    collection: &str,
    values: &[T],
) -> Result<(), String> {
    for (index, value) in values.iter().enumerate() {
        let value = serde_json::to_value(value)
            .map_err(|error| format!("无法序列化 {collection}：{error}"))?;
        let id = value
            .get("id")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{index:08}"));
        objects.push(SnapshotObject {
            collection: collection.to_owned(),
            id,
            payload: serde_json::to_vec(&value)
                .map_err(|error| format!("无法编码 {collection}：{error}"))?,
        });
    }
    Ok(())
}

fn push_singleton<T: Serialize>(
    objects: &mut Vec<SnapshotObject>,
    collection: &str,
    id: &str,
    value: &T,
) -> Result<(), String> {
    objects.push(SnapshotObject {
        collection: collection.to_owned(),
        id: id.to_owned(),
        payload: serde_json::to_vec(value)
            .map_err(|error| format!("无法编码 {collection}/{id}：{error}"))?,
    });
    Ok(())
}

fn truncate_path(path: &Path) -> String {
    truncate_chars(&path.display().to_string(), 120).to_owned()
}

fn unix_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::empty_data;

    fn test_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "xjxb-persistence-{tag}-{}-{}",
            std::process::id(),
            unix_ms()
        ))
    }

    #[test]
    fn legacy_json_is_migrated_to_sqlite() {
        let dir = test_dir("legacy");
        fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
        let legacy_path = dir.join("desktop-data.json");
        let data = empty_data();
        fs::write(
            &legacy_path,
            serde_json::to_vec(&data).unwrap_or_else(|error| panic!("{error}")),
        )
        .unwrap_or_else(|error| panic!("{error}"));
        let mut storage = StorageState::open(dir.join("desktop-data.sqlite3"), legacy_path, None);
        let payload = storage
            .load_payload()
            .unwrap_or_else(|error| panic!("{error}"))
            .unwrap_or_else(|| panic!("legacy payload missing"));
        let loaded: StoreData =
            serde_json::from_slice(&payload).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(loaded.version, CURRENT_DATA_VERSION);
        assert!(storage.status().legacy_migrated);
        assert!(storage.status().ready);
        drop(storage);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn corrupt_payload_blocks_new_writes() {
        let dir = test_dir("corrupt");
        let mut storage = StorageState::open(
            dir.join("desktop-data.sqlite3"),
            dir.join("legacy.json"),
            None,
        );
        storage
            .load_payload()
            .unwrap_or_else(|error| panic!("{error}"));
        storage.mark_corrupt("bad version".to_owned());
        let mut data = empty_data();
        data.version = 99;
        assert!(storage.save(&data).is_err());
        assert!(storage.status().write_blocked);
        drop(storage);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn invalid_legacy_file_enters_recovery_mode() {
        let dir = test_dir("invalid-legacy");
        fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
        let legacy_path = dir.join("desktop-data.json");
        fs::write(&legacy_path, b"{broken").unwrap_or_else(|error| panic!("{error}"));
        let mut storage = StorageState::open(dir.join("desktop-data.sqlite3"), legacy_path, None);
        assert!(storage.load_payload().is_err());
        assert!(storage.status().write_blocked);
        assert!(storage.status().error.is_some());
        drop(storage);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }
}
