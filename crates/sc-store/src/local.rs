//! SQLite-backed local snapshot storage with checksums and external rolling backups.
//!
//! The desktop application currently works with a complete in-memory snapshot. This
//! module replaces direct JSON-file replacement with a transactional SQLite primary
//! copy while the domain is progressively normalized into incremental tables.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

const SNAPSHOT_ID: i64 = 1;
const BACKUP_KEEP: usize = 5;

/// Error raised by the local SQLite snapshot store.
#[derive(Debug)]
pub enum LocalStoreError {
    /// A filesystem operation failed.
    Io {
        /// Operation being attempted.
        operation: &'static str,
        /// Path involved in the operation.
        path: PathBuf,
        /// Underlying error message.
        detail: String,
    },
    /// SQLite rejected an operation.
    Sqlite {
        /// Underlying error message.
        detail: String,
    },
    /// The primary snapshot failed checksum validation.
    CorruptPrimary {
        /// Expected SHA-256 checksum.
        expected: String,
        /// Actual SHA-256 checksum.
        actual: String,
    },
    /// No valid external backup exists.
    NoValidBackup,
    /// The snapshot store lock was poisoned.
    LockPoisoned,
}

impl core::fmt::Display for LocalStoreError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Io {
                operation,
                path,
                detail,
            } => write!(
                formatter,
                "local store {operation} failed at {}: {detail}",
                path.display()
            ),
            Self::Sqlite { detail } => write!(formatter, "local SQLite error: {detail}"),
            Self::CorruptPrimary { expected, actual } => write!(
                formatter,
                "local snapshot checksum mismatch: expected {expected}, got {actual}"
            ),
            Self::NoValidBackup => formatter.write_str("no valid local snapshot backup found"),
            Self::LockPoisoned => formatter.write_str("local snapshot store lock is poisoned"),
        }
    }
}

impl std::error::Error for LocalStoreError {}

/// Metadata describing one durable local snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotMeta {
    /// Monotonic snapshot revision.
    pub revision: u64,
    /// Application schema version contained in the payload.
    pub schema_version: u32,
    /// Time at which the snapshot was committed.
    pub updated_at_ms: u64,
    /// SHA-256 checksum of the payload.
    pub checksum: String,
}

/// A durable snapshot and its metadata.
#[derive(Clone, Debug)]
pub struct SnapshotRecord {
    /// Snapshot metadata.
    pub meta: SnapshotMeta,
    /// Serialized application snapshot.
    pub payload: Vec<u8>,
}

/// One entity mirrored beside the recovery snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotObject {
    /// Logical entity collection.
    pub collection: String,
    /// Stable entity identifier within the collection.
    pub id: String,
    /// JSON payload for the entity.
    pub payload: Vec<u8>,
}

/// Result of committing a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOutcome {
    /// Metadata for the newly committed snapshot.
    pub meta: SnapshotMeta,
    /// Whether the previous snapshot was copied to the rolling backup directory.
    pub backup_created: bool,
}

/// Description of one external rolling backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupInfo {
    /// Revision represented by the backup.
    pub revision: u64,
    /// Path to the backup payload.
    pub path: PathBuf,
}

/// A SQLite primary snapshot with external SHA-256-verified backups.
pub struct LocalSnapshotStore {
    path: PathBuf,
    backup_dir: PathBuf,
    connection: Mutex<Connection>,
}

impl LocalSnapshotStore {
    /// Opens or creates a local snapshot database.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, LocalStoreError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| LocalStoreError::Io {
                operation: "create database directory",
                path: parent.to_path_buf(),
                detail: error.to_string(),
            })?;
        }
        let backup_dir = backup_directory_for(&path);
        fs::create_dir_all(&backup_dir).map_err(|error| LocalStoreError::Io {
            operation: "create backup directory",
            path: backup_dir.clone(),
            detail: error.to_string(),
        })?;
        let connection = Connection::open(&path).map_err(sqlite_error)?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(sqlite_error)?;
        connection
            .pragma_update(None, "synchronous", "FULL")
            .map_err(sqlite_error)?;
        connection
            .pragma_update(None, "busy_timeout", 5_000)
            .map_err(sqlite_error)?;
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS snapshots (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    revision INTEGER NOT NULL,
                    schema_version INTEGER NOT NULL,
                    updated_at_ms INTEGER NOT NULL,
                    payload BLOB NOT NULL,
                    checksum TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS objects (
                    collection TEXT NOT NULL,
                    id TEXT NOT NULL,
                    payload BLOB NOT NULL,
                    PRIMARY KEY (collection, id)
                );",
            )
            .map_err(sqlite_error)?;
        Ok(Self {
            path,
            backup_dir,
            connection: Mutex::new(connection),
        })
    }

    /// Returns the primary database path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the external backup directory.
    pub fn backup_dir(&self) -> &Path {
        &self.backup_dir
    }

    /// Loads and verifies the current primary snapshot.
    pub fn load_snapshot(&self) -> Result<Option<SnapshotRecord>, LocalStoreError> {
        let connection = self.lock_connection()?;
        let row = connection
            .query_row(
                "SELECT revision, schema_version, updated_at_ms, payload, checksum
                 FROM snapshots WHERE id = ?1",
                [SNAPSHOT_ID],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, u32>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, Vec<u8>>(3)?,
                        row.get::<_, String>(4)?,
                    ))
                },
            )
            .optional()
            .map_err(sqlite_error)?;
        let Some((revision, schema_version, updated_at_ms, payload, checksum)) = row else {
            return Ok(None);
        };
        let actual = checksum_hex(&payload);
        if actual != checksum {
            return Err(LocalStoreError::CorruptPrimary {
                expected: checksum,
                actual,
            });
        }
        Ok(Some(SnapshotRecord {
            meta: SnapshotMeta {
                revision: revision.max(0) as u64,
                schema_version,
                updated_at_ms: updated_at_ms.max(0) as u64,
                checksum,
            },
            payload,
        }))
    }

    /// Commits a snapshot transactionally and backs up the previous revision.
    pub fn save_snapshot(
        &self,
        schema_version: u32,
        payload: &[u8],
        updated_at_ms: u64,
    ) -> Result<SaveOutcome, LocalStoreError> {
        self.save_snapshot_inner(schema_version, payload, updated_at_ms, &[])
    }

    /// Commits a snapshot and its per-entity mirror in one SQLite transaction.
    pub fn save_snapshot_with_objects(
        &self,
        schema_version: u32,
        payload: &[u8],
        updated_at_ms: u64,
        objects: &[SnapshotObject],
    ) -> Result<SaveOutcome, LocalStoreError> {
        for object in objects {
            if object.collection.trim().is_empty() || object.id.trim().is_empty() {
                return Err(LocalStoreError::Sqlite {
                    detail: "snapshot object collection and id must be non-empty".to_owned(),
                });
            }
        }
        self.save_snapshot_inner(schema_version, payload, updated_at_ms, objects)
    }

    fn save_snapshot_inner(
        &self,
        schema_version: u32,
        payload: &[u8],
        updated_at_ms: u64,
        objects: &[SnapshotObject],
    ) -> Result<SaveOutcome, LocalStoreError> {
        if payload.is_empty() {
            return Err(LocalStoreError::Sqlite {
                detail: "refusing to store an empty snapshot".to_owned(),
            });
        }
        if schema_version == 0 {
            return Err(LocalStoreError::Sqlite {
                detail: "snapshot schema version must be positive".to_owned(),
            });
        }
        let checksum = checksum_hex(payload);
        let mut connection = self.lock_connection()?;
        let previous = connection
            .query_row(
                "SELECT revision, payload, checksum FROM snapshots WHERE id = ?1",
                [SNAPSHOT_ID],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, Vec<u8>>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(sqlite_error)?;
        let (revision, backup_created) = match previous {
            Some((revision, previous_payload, previous_checksum)) => {
                let actual = checksum_hex(&previous_payload);
                if actual != previous_checksum {
                    return Err(LocalStoreError::CorruptPrimary {
                        expected: previous_checksum,
                        actual,
                    });
                }
                self.write_backup(
                    revision.max(0) as u64,
                    &previous_payload,
                    &previous_checksum,
                )?;
                (revision.max(0) as u64 + 1, true)
            }
            None => (1, false),
        };
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sqlite_error)?;
        transaction
            .execute(
                "INSERT INTO snapshots
                    (id, revision, schema_version, updated_at_ms, payload, checksum)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                    revision = excluded.revision,
                    schema_version = excluded.schema_version,
                    updated_at_ms = excluded.updated_at_ms,
                    payload = excluded.payload,
                    checksum = excluded.checksum",
                params![
                    SNAPSHOT_ID,
                    revision as i64,
                    schema_version,
                    updated_at_ms.min(i64::MAX as u64) as i64,
                    payload,
                    checksum
                ],
            )
            .map_err(sqlite_error)?;
        transaction
            .execute("DELETE FROM objects", [])
            .map_err(sqlite_error)?;
        {
            let mut statement = transaction
                .prepare("INSERT INTO objects (collection, id, payload) VALUES (?1, ?2, ?3)")
                .map_err(sqlite_error)?;
            for object in objects {
                statement
                    .execute(params![&object.collection, &object.id, &object.payload])
                    .map_err(sqlite_error)?;
            }
        }
        transaction.commit().map_err(sqlite_error)?;
        Ok(SaveOutcome {
            meta: SnapshotMeta {
                revision,
                schema_version,
                updated_at_ms,
                checksum,
            },
            backup_created,
        })
    }

    /// Returns all mirrored objects in deterministic collection/id order.
    pub fn load_objects(&self) -> Result<Vec<SnapshotObject>, LocalStoreError> {
        let connection = self.lock_connection()?;
        let mut statement = connection
            .prepare("SELECT collection, id, payload FROM objects ORDER BY collection, id")
            .map_err(sqlite_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(SnapshotObject {
                    collection: row.get(0)?,
                    id: row.get(1)?,
                    payload: row.get(2)?,
                })
            })
            .map_err(sqlite_error)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(sqlite_error)
    }

    /// Replaces an unreadable primary snapshot with a validated backup payload.
    ///
    /// This method intentionally skips validation of the previous primary checksum
    /// and must only be called as the result of an explicit recovery action.
    pub fn restore_snapshot(
        &self,
        schema_version: u32,
        payload: &[u8],
        updated_at_ms: u64,
    ) -> Result<SaveOutcome, LocalStoreError> {
        if payload.is_empty() || schema_version == 0 {
            return Err(LocalStoreError::Sqlite {
                detail: "recovery snapshot must be non-empty and versioned".to_owned(),
            });
        }
        let checksum = checksum_hex(payload);
        let mut connection = self.lock_connection()?;
        let previous = connection
            .query_row(
                "SELECT revision, payload, checksum FROM snapshots WHERE id = ?1",
                [SNAPSHOT_ID],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, Vec<u8>>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(sqlite_error)?;
        if let Some((revision, current_payload, current_checksum)) = previous.as_ref() {
            let actual = checksum_hex(current_payload);
            if actual == *current_checksum {
                self.write_backup((*revision).max(0) as u64, current_payload, current_checksum)?;
            }
        }
        let previous_revision = previous.map_or(0, |(revision, _, _)| revision.max(0) as u64);
        let revision = previous_revision.saturating_add(1);
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(sqlite_error)?;
        transaction
            .execute(
                "INSERT INTO snapshots
                    (id, revision, schema_version, updated_at_ms, payload, checksum)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                    revision = excluded.revision,
                    schema_version = excluded.schema_version,
                    updated_at_ms = excluded.updated_at_ms,
                    payload = excluded.payload,
                    checksum = excluded.checksum",
                params![
                    SNAPSHOT_ID,
                    revision as i64,
                    schema_version,
                    updated_at_ms.min(i64::MAX as u64) as i64,
                    payload,
                    checksum
                ],
            )
            .map_err(sqlite_error)?;
        transaction.commit().map_err(sqlite_error)?;
        Ok(SaveOutcome {
            meta: SnapshotMeta {
                revision,
                schema_version,
                updated_at_ms,
                checksum,
            },
            backup_created: false,
        })
    }

    /// Lists external backups from oldest to newest.
    pub fn list_backups(&self) -> Result<Vec<BackupInfo>, LocalStoreError> {
        let mut backups = Vec::new();
        let entries = fs::read_dir(&self.backup_dir).map_err(|error| LocalStoreError::Io {
            operation: "read backup directory",
            path: self.backup_dir.clone(),
            detail: error.to_string(),
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| LocalStoreError::Io {
                operation: "read backup entry",
                path: self.backup_dir.clone(),
                detail: error.to_string(),
            })?;
            let path = entry.path();
            let Some(revision) = revision_from_backup_name(&path) else {
                continue;
            };
            backups.push(BackupInfo { revision, path });
        }
        backups.sort_by_key(|backup| backup.revision);
        Ok(backups)
    }

    /// Loads the newest backup whose payload and checksum are valid.
    pub fn load_latest_valid_backup(&self) -> Result<SnapshotRecord, LocalStoreError> {
        let backups = self.list_backups()?;
        for backup in backups.into_iter().rev() {
            let payload = fs::read(&backup.path).map_err(|error| LocalStoreError::Io {
                operation: "read snapshot backup",
                path: backup.path.clone(),
                detail: error.to_string(),
            })?;
            let checksum_path = checksum_path(&backup.path);
            let checksum =
                fs::read_to_string(&checksum_path).map_err(|error| LocalStoreError::Io {
                    operation: "read snapshot backup checksum",
                    path: checksum_path.clone(),
                    detail: error.to_string(),
                })?;
            let expected = checksum.trim();
            let actual = checksum_hex(&payload);
            if expected == actual {
                return Ok(SnapshotRecord {
                    meta: SnapshotMeta {
                        revision: backup.revision,
                        schema_version: detect_schema_version(&payload),
                        updated_at_ms: 0,
                        checksum: actual,
                    },
                    payload,
                });
            }
        }
        Err(LocalStoreError::NoValidBackup)
    }

    /// Restores the newest valid backup as a new primary revision.
    pub fn restore_latest_backup(
        &self,
        updated_at_ms: u64,
    ) -> Result<SaveOutcome, LocalStoreError> {
        let backup = self.load_latest_valid_backup()?;
        self.restore_snapshot(backup.meta.schema_version, &backup.payload, updated_at_ms)
    }

    fn write_backup(
        &self,
        revision: u64,
        payload: &[u8],
        checksum: &str,
    ) -> Result<(), LocalStoreError> {
        let path = self
            .backup_dir
            .join(format!("snapshot-{revision:020}.json"));
        write_atomic(&path, payload)?;
        write_atomic(&checksum_path(&path), checksum.as_bytes())?;
        self.prune_backups()?;
        Ok(())
    }

    fn prune_backups(&self) -> Result<(), LocalStoreError> {
        let backups = self.list_backups()?;
        let remove_count = backups.len().saturating_sub(BACKUP_KEEP);
        for backup in backups.into_iter().take(remove_count) {
            fs::remove_file(&backup.path).map_err(|error| LocalStoreError::Io {
                operation: "remove old snapshot backup",
                path: backup.path.clone(),
                detail: error.to_string(),
            })?;
            let checksum = checksum_path(&backup.path);
            if checksum.exists() {
                fs::remove_file(&checksum).map_err(|error| LocalStoreError::Io {
                    operation: "remove old backup checksum",
                    path: checksum,
                    detail: error.to_string(),
                })?;
            }
        }
        Ok(())
    }

    fn lock_connection(&self) -> Result<MutexGuard<'_, Connection>, LocalStoreError> {
        self.connection
            .lock()
            .map_err(|_| LocalStoreError::LockPoisoned)
    }
}

fn backup_directory_for(path: &Path) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("desktop-data");
    path.with_file_name(format!("{stem}-backups"))
}

fn revision_from_backup_name(path: &Path) -> Option<u64> {
    let name = path.file_name()?.to_str()?;
    let revision = name.strip_prefix("snapshot-")?.strip_suffix(".json")?;
    revision.parse().ok()
}

fn checksum_path(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("snapshot.json");
    path.with_file_name(format!("{name}.sha256"))
}

fn write_atomic(path: &Path, payload: &[u8]) -> Result<(), LocalStoreError> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, payload).map_err(|error| LocalStoreError::Io {
        operation: "write temporary file",
        path: temporary.clone(),
        detail: error.to_string(),
    })?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| LocalStoreError::Io {
            operation: "replace existing backup",
            path: path.to_path_buf(),
            detail: error.to_string(),
        })?;
    }
    fs::rename(&temporary, path).map_err(|error| LocalStoreError::Io {
        operation: "commit temporary file",
        path: path.to_path_buf(),
        detail: error.to_string(),
    })
}

fn checksum_hex(payload: &[u8]) -> String {
    let digest = Sha256::digest(payload);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn detect_schema_version(payload: &[u8]) -> u32 {
    serde_json::from_slice::<serde_json::Value>(payload)
        .ok()
        .and_then(|value| value.get("version").and_then(serde_json::Value::as_u64))
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(1)
}

fn sqlite_error(error: rusqlite::Error) -> LocalStoreError {
    LocalStoreError::Sqlite {
        detail: error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "sc-store-local-{tag}-{}-{}",
            std::process::id(),
            updated_at_ms()
        ))
    }

    fn updated_at_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or_default()
    }

    #[test]
    fn snapshot_roundtrip_and_rolling_backup() {
        let dir = test_dir("roundtrip");
        let store = LocalSnapshotStore::open(dir.join("desktop.sqlite3"))
            .unwrap_or_else(|error| panic!("{error}"));
        assert!(
            store
                .load_snapshot()
                .unwrap_or_else(|error| panic!("{error}"))
                .is_none()
        );
        store
            .save_snapshot(4, br#"{"version":4,"value":"a"}"#, 10)
            .unwrap_or_else(|error| panic!("{error}"));
        let saved = store
            .save_snapshot(4, br#"{"version":4,"value":"b"}"#, 20)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(saved.meta.revision, 2);
        assert!(saved.backup_created);
        assert_eq!(
            store
                .list_backups()
                .unwrap_or_else(|error| panic!("{error}"))
                .len(),
            1
        );
        let loaded = store
            .load_snapshot()
            .unwrap_or_else(|error| panic!("{error}"))
            .unwrap_or_else(|| panic!("snapshot missing"));
        assert_eq!(loaded.payload, br#"{"version":4,"value":"b"}"#);
        let backup = store
            .load_latest_valid_backup()
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(backup.payload, br#"{"version":4,"value":"a"}"#);
        drop(store);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn checksum_detects_tamper() {
        let dir = test_dir("tamper");
        let store = LocalSnapshotStore::open(dir.join("desktop.sqlite3"))
            .unwrap_or_else(|error| panic!("{error}"));
        store
            .save_snapshot(4, br#"{"version":4}"#, 10)
            .unwrap_or_else(|error| panic!("{error}"));
        {
            let connection = store.connection.lock().unwrap_or_else(|_| panic!("lock"));
            connection
                .execute(
                    "UPDATE snapshots SET payload = ?1 WHERE id = 1",
                    [br#"{"version":4,"tampered":true}"#.as_slice()],
                )
                .unwrap_or_else(|error| panic!("{error}"));
        }
        assert!(matches!(
            store.load_snapshot(),
            Err(LocalStoreError::CorruptPrimary { .. })
        ));
        drop(store);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn backup_restore_creates_new_revision() {
        let dir = test_dir("restore");
        let store = LocalSnapshotStore::open(dir.join("desktop.sqlite3"))
            .unwrap_or_else(|error| panic!("{error}"));
        store
            .save_snapshot(4, br#"{"version":4,"value":"a"}"#, 10)
            .unwrap_or_else(|error| panic!("{error}"));
        store
            .save_snapshot(4, br#"{"version":4,"value":"b"}"#, 20)
            .unwrap_or_else(|error| panic!("{error}"));
        let restored = store
            .restore_latest_backup(30)
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(restored.meta.revision, 3);
        let loaded = store
            .load_snapshot()
            .unwrap_or_else(|error| panic!("{error}"))
            .unwrap_or_else(|| panic!("snapshot missing"));
        assert_eq!(loaded.payload, br#"{"version":4,"value":"a"}"#);
        store
            .restore_latest_backup(40)
            .unwrap_or_else(|error| panic!("{error}"));
        let redone = store
            .load_snapshot()
            .unwrap_or_else(|error| panic!("{error}"))
            .unwrap_or_else(|| panic!("snapshot missing"));
        assert_eq!(redone.payload, br#"{"version":4,"value":"b"}"#);
        drop(store);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn restore_can_repair_a_corrupt_primary_from_backup() {
        let dir = test_dir("repair-corrupt");
        let store = LocalSnapshotStore::open(dir.join("desktop.sqlite3"))
            .unwrap_or_else(|error| panic!("{error}"));
        store
            .save_snapshot(4, br#"{"version":4,"value":"a"}"#, 10)
            .unwrap_or_else(|error| panic!("{error}"));
        store
            .save_snapshot(4, br#"{"version":4,"value":"b"}"#, 20)
            .unwrap_or_else(|error| panic!("{error}"));
        {
            let connection = store.connection.lock().unwrap_or_else(|_| panic!("lock"));
            connection
                .execute(
                    "UPDATE snapshots SET payload = ?1 WHERE id = 1",
                    [br#"{"version":4,"tampered":true}"#.as_slice()],
                )
                .unwrap_or_else(|error| panic!("{error}"));
        }
        assert!(matches!(
            store.load_snapshot(),
            Err(LocalStoreError::CorruptPrimary { .. })
        ));
        store
            .restore_latest_backup(30)
            .unwrap_or_else(|error| panic!("{error}"));
        let restored = store
            .load_snapshot()
            .unwrap_or_else(|error| panic!("{error}"))
            .unwrap_or_else(|| panic!("snapshot missing"));
        assert_eq!(restored.payload, br#"{"version":4,"value":"a"}"#);
        drop(store);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn entity_objects_commit_with_the_snapshot() {
        let dir = test_dir("objects");
        let store = LocalSnapshotStore::open(dir.join("desktop.sqlite3"))
            .unwrap_or_else(|error| panic!("{error}"));
        let objects = vec![
            SnapshotObject {
                collection: "node".to_owned(),
                id: "root".to_owned(),
                payload: br#"{"id":"root"}"#.to_vec(),
            },
            SnapshotObject {
                collection: "knowledge_point".to_owned(),
                id: "kp-1".to_owned(),
                payload: br#"{"id":"kp-1"}"#.to_vec(),
            },
        ];
        store
            .save_snapshot_with_objects(5, br#"{"version":5}"#, 10, &objects)
            .unwrap_or_else(|error| panic!("{error}"));
        let loaded = store
            .load_objects()
            .unwrap_or_else(|error| panic!("{error}"));
        let mut expected = objects;
        expected.sort_by(|left, right| {
            (&left.collection, &left.id).cmp(&(&right.collection, &right.id))
        });
        assert_eq!(loaded, expected);
        drop(store);
        fs::remove_dir_all(dir).unwrap_or_else(|error| panic!("{error}"));
    }
}
