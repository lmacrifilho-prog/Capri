//! SQLite persistence for inert, validated-on-load Skill packages.
 //!
 //! Activation state and human approvals are intentionally not stored. Every
 //! package is restored as ImportedInactive by the Application service.

use capri_application::skills::{
    SkillCatalogStore, SkillCatalogStoreFailure, SkillPackageRecord,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str =
    "a22c61edd8a9598c61280ca30ac75a1bdc0c4b72c1fdedcfa15232d95936b75a";

const MIGRATIONS_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_skill_catalog_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

const MIGRATION_V1_SQL: &str = "
CREATE TABLE skill_packages (
    skill_id TEXT NOT NULL CHECK (length(skill_id) BETWEEN 1 AND 64),
    version TEXT NOT NULL CHECK (length(version) BETWEEN 5 AND 32),
    content_hash TEXT NOT NULL CHECK (length(content_hash) = 71),
    manifest_json TEXT NOT NULL CHECK (length(manifest_json) BETWEEN 1 AND 16384),
    files_json TEXT NOT NULL CHECK (length(files_json) BETWEEN 1 AND 262144),
    PRIMARY KEY (skill_id, version)
) WITHOUT ROWID;
";

#[derive(Debug)]
pub struct SqliteSkillCatalogStore {
    connection: Mutex<Connection>,
}

impl SqliteSkillCatalogStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, SkillCatalogStoreFailure> {
        let connection =
            Connection::open(path).map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(connection: Connection) -> Result<Self, SkillCatalogStoreFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        let store = Self {
            connection: Mutex::new(connection),
        };
        store.initialize_schema()?;
        Ok(store)
    }

    fn initialize_schema(&self) -> Result<(), SkillCatalogStoreFailure> {
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        let transaction = connection
            .transaction()
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        transaction
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_skill_catalog_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;

        match version {
            0 => {
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name='skill_packages'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
                if table_exists {
                    return Err(SkillCatalogStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_skill_catalog_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
                let table_exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM sqlite_master
                            WHERE type='table' AND name='skill_packages'
                        )",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM || !table_exists {
                    return Err(SkillCatalogStoreFailure::CorruptData);
                }
            }
            _ => return Err(SkillCatalogStoreFailure::CorruptData),
        }

        transaction
            .commit()
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)
    }
}

impl SkillCatalogStore for SqliteSkillCatalogStore {
    fn load_packages(&self) -> Result<Vec<SkillPackageRecord>, SkillCatalogStoreFailure> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        let mut statement = connection
            .prepare(
                "SELECT skill_id, version, content_hash, manifest_json, files_json
                 FROM skill_packages ORDER BY skill_id COLLATE BINARY, version COLLATE BINARY",
            )
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                ))
            })
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;

        let mut packages = Vec::new();
        for row in rows {
            let (skill_id, version, content_hash, manifest_json, files_json) =
                row.map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
            let files: BTreeMap<String, String> = serde_json::from_str(&files_json)
                .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
            packages.push(SkillPackageRecord {
                skill_id,
                version,
                content_hash,
                manifest_json,
                files,
            });
        }
        Ok(packages)
    }

    fn store_package(
        &self,
        package: &SkillPackageRecord,
    ) -> Result<(), SkillCatalogStoreFailure> {
        let files_json =
            serde_json::to_string(&package.files).map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
        if package.skill_id.is_empty()
            || package.skill_id.len() > 64
            || package.version.len() < 5
            || package.version.len() > 32
            || package.content_hash.len() != 71
            || package.manifest_json.is_empty()
            || package.manifest_json.len() > 16 * 1024
            || files_json.is_empty()
            || files_json.len() > 256 * 1024
        {
            return Err(SkillCatalogStoreFailure::CorruptData);
        }

        let connection = self
            .connection
            .lock()
            .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
        connection
            .execute(
                "INSERT INTO skill_packages(
                    skill_id, version, content_hash, manifest_json, files_json
                 ) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    package.skill_id,
                    package.version,
                    package.content_hash,
                    package.manifest_json,
                    files_json
                ],
            )
            .map_err(|error| match error.sqlite_error_code() {
                Some(rusqlite::ffi::ErrorCode::ConstraintViolation) => {
                    SkillCatalogStoreFailure::Conflict
                }
                _ => SkillCatalogStoreFailure::Unavailable,
            })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn record() -> SkillPackageRecord {
        SkillPackageRecord {
            skill_id: "document-summary".to_owned(),
            version: "1.0.0".to_owned(),
            content_hash: format!("sha256:{}", "a".repeat(64)),
            manifest_json: r#"{"schema_version":1}"#.to_owned(),
            files: BTreeMap::from([(
                "SKILL.md".to_owned(),
                "# Declarative content".to_owned(),
            )]),
        }
    }

    fn unique_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-skill-catalog-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    #[test]
    fn packages_survive_reopen_as_data_only_records() {
        let path = unique_path();
        {
            let store = SqliteSkillCatalogStore::open(&path).expect("store should initialize");
            let package = record();
            store.store_package(&package).expect("package should persist");
            assert_eq!(store.load_packages().unwrap(), vec![package]);
        }

        {
            let reopened = SqliteSkillCatalogStore::open(&path).expect("store should reopen");
            assert_eq!(reopened.load_packages().unwrap(), vec![record()]);
        }
        std::fs::remove_file(&path).expect("temporary database should be removed");
    }

    #[test]
    fn duplicate_skill_version_is_rejected_without_overwrite() {
        let store = SqliteSkillCatalogStore::new(
            Connection::open_in_memory().expect("in-memory SQLite should open"),
        )
        .expect("store should initialize");
        let package = record();
        store.store_package(&package).unwrap();
        assert_eq!(
            store.store_package(&package),
            Err(SkillCatalogStoreFailure::Conflict)
        );
        assert_eq!(store.load_packages().unwrap(), vec![package]);
    }
}
