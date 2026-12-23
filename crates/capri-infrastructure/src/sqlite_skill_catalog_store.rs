//! SQLite persistence for inert, validated-on-load Skill packages.
//!
// Activation state and human approvals are intentionally not stored. Every
// package is restored as ImportedInactive by the Application service.

use capri_application::skills::{SkillCatalogStore, SkillCatalogStoreFailure, SkillPackageRecord};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const SCHEMA_V1_CHECKSUM: &str = "a22c61edd8a9598c61280ca30ac75a1bdc0c4b72c1fdedcfa15232d95936b75a";

const MAX_STORED_FILES_JSON_BYTES: usize = 1024 * 1024;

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

const SCHEMA_V2_CHECKSUM: &str = "06beef8990fdef45b754bde21c8f5b1904ea5a336224a656786d6c3b40885242";

const MIGRATION_V2_SQL: &str = "
CREATE TABLE skill_packages_v2 (
    skill_id TEXT NOT NULL CHECK (length(skill_id) BETWEEN 1 AND 96),
    version TEXT NOT NULL CHECK (length(version) BETWEEN 5 AND 32),
    content_hash TEXT NOT NULL CHECK (length(content_hash) = 71),
    manifest_json TEXT NOT NULL CHECK (length(manifest_json) BETWEEN 1 AND 16384),
    files_json TEXT NOT NULL CHECK (length(files_json) BETWEEN 1 AND 262144),
    PRIMARY KEY (skill_id, version)
) WITHOUT ROWID;
INSERT INTO skill_packages_v2(skill_id, version, content_hash, manifest_json, files_json)
SELECT skill_id, version, content_hash, manifest_json, files_json FROM skill_packages;
DROP TABLE skill_packages;
ALTER TABLE skill_packages_v2 RENAME TO skill_packages;
";

const SCHEMA_V3_CHECKSUM: &str = "6245ef0140015cb1e586006aa91f8060a2fed37692968937c71ea2ae945523ea";

const MIGRATION_V3_SQL: &str = "
CREATE TABLE skill_packages_v3 (
    skill_id TEXT NOT NULL CHECK (length(skill_id) BETWEEN 1 AND 96),
    version TEXT NOT NULL CHECK (length(version) BETWEEN 5 AND 32),
    content_hash TEXT NOT NULL CHECK (length(content_hash) = 71),
    manifest_json TEXT NOT NULL CHECK (length(manifest_json) BETWEEN 1 AND 16384),
    files_json TEXT NOT NULL CHECK (length(files_json) BETWEEN 1 AND 1048576),
    PRIMARY KEY (skill_id, version)
) WITHOUT ROWID;
INSERT INTO skill_packages_v3(skill_id, version, content_hash, manifest_json, files_json)
SELECT skill_id, version, content_hash, manifest_json, files_json FROM skill_packages;
DROP TABLE skill_packages;
ALTER TABLE skill_packages_v3 RENAME TO skill_packages;
";
fn migration_sql_checksum(sql: &str) -> String {
    let digest = Sha256::digest(sql.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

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
        if migration_sql_checksum(MIGRATION_V1_SQL) != SCHEMA_V1_CHECKSUM
            || migration_sql_checksum(MIGRATION_V2_SQL) != SCHEMA_V2_CHECKSUM
            || migration_sql_checksum(MIGRATION_V3_SQL) != SCHEMA_V3_CHECKSUM
        {
            return Err(SkillCatalogStoreFailure::CorruptData);
        }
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
                transaction
                    .execute_batch(MIGRATION_V2_SQL)
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (2, ?1)",
                        [SCHEMA_V2_CHECKSUM],
                    )
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (3, ?1)",
                        [SCHEMA_V3_CHECKSUM],
                    )
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
            }
            1 => {
                let checksum_v1: String = transaction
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
                if checksum_v1 != SCHEMA_V1_CHECKSUM || !table_exists {
                    return Err(SkillCatalogStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V2_SQL)
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (2, ?1)",
                        [SCHEMA_V2_CHECKSUM],
                    )
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (3, ?1)",
                        [SCHEMA_V3_CHECKSUM],
                    )
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
            }
            2 => {
                let checksum_v1: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_skill_catalog_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
                let checksum_v2: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_skill_catalog_migrations WHERE version=2",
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
                if checksum_v1 != SCHEMA_V1_CHECKSUM
                    || checksum_v2 != SCHEMA_V2_CHECKSUM
                    || !table_exists
                {
                    return Err(SkillCatalogStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (3, ?1)",
                        [SCHEMA_V3_CHECKSUM],
                    )
                    .map_err(|_| SkillCatalogStoreFailure::Unavailable)?;
            }
            3 => {
                let checksum_v1: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_skill_catalog_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
                let checksum_v2: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_skill_catalog_migrations WHERE version=2",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
                let checksum_v3: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_skill_catalog_migrations WHERE version=3",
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
                if checksum_v1 != SCHEMA_V1_CHECKSUM
                    || checksum_v2 != SCHEMA_V2_CHECKSUM
                    || checksum_v3 != SCHEMA_V3_CHECKSUM
                    || !table_exists
                {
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

    fn store_package(&self, package: &SkillPackageRecord) -> Result<(), SkillCatalogStoreFailure> {
        let files_json = serde_json::to_string(&package.files)
            .map_err(|_| SkillCatalogStoreFailure::CorruptData)?;
        if package.skill_id.is_empty()
            || package.skill_id.len() > 96
            || package.version.len() < 5
            || package.version.len() > 32
            || package.content_hash.len() != 71
            || package.manifest_json.is_empty()
            || package.manifest_json.len() > 16 * 1024
            || files_json.is_empty()
            || files_json.len() > MAX_STORED_FILES_JSON_BYTES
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

    #[test]
    fn migration_checksums_match_their_sql_definitions() {
        assert_eq!(migration_sql_checksum(MIGRATION_V1_SQL), SCHEMA_V1_CHECKSUM);
        assert_eq!(migration_sql_checksum(MIGRATION_V2_SQL), SCHEMA_V2_CHECKSUM);
        assert_eq!(migration_sql_checksum(MIGRATION_V3_SQL), SCHEMA_V3_CHECKSUM);
    }

    fn record() -> SkillPackageRecord {
        SkillPackageRecord {
            skill_id: "document-summary".to_owned(),
            version: "1.0.0".to_owned(),
            content_hash: format!("sha256:{}", "a".repeat(64)),
            manifest_json: r#"{"schema_version":1}"#.to_owned(),
            files: BTreeMap::from([("SKILL.md".to_owned(), "# Declarative content".to_owned())]),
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
            store
                .store_package(&package)
                .expect("package should persist");
            assert_eq!(store.load_packages().unwrap(), vec![package]);
        }

        {
            let reopened = SqliteSkillCatalogStore::open(&path).expect("store should reopen");
            assert_eq!(reopened.load_packages().unwrap(), vec![record()]);
        }
        std::fs::remove_file(&path).expect("temporary database should be removed");
    }

    fn long_id_record() -> SkillPackageRecord {
        let mut package = record();
        package.skill_id = format!("s{}", "a".repeat(95));
        package
    }

    #[test]
    fn legacy_v1_catalog_migrates_without_data_loss_and_accepts_domain_maximum_id() {
        let connection = Connection::open_in_memory().expect("in-memory SQLite should open");
        connection
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .expect("migration table should be created");
        connection
            .execute_batch(MIGRATION_V1_SQL)
            .expect("legacy v1 table should be created");
        connection
            .execute(
                "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (1, ?1)",
                [SCHEMA_V1_CHECKSUM],
            )
            .expect("legacy v1 checksum should be recorded");

        let existing = record();
        let existing_files = serde_json::to_string(&existing.files).unwrap();
        connection
            .execute(
                "INSERT INTO skill_packages(skill_id, version, content_hash, manifest_json, files_json)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    existing.skill_id,
                    existing.version,
                    existing.content_hash,
                    existing.manifest_json,
                    existing_files
                ],
            )
            .expect("legacy package should be stored before migration");

        let store = SqliteSkillCatalogStore::new(connection)
            .expect("version 1 catalog should migrate to version 2");
        assert_eq!(store.load_packages().unwrap(), vec![existing]);

        let long_id = long_id_record();
        assert_eq!(long_id.skill_id.len(), 96);
        store
            .store_package(&long_id)
            .expect("domain maximum skill ID should persist after migration");
        let packages = store.load_packages().unwrap();
        assert_eq!(packages.len(), 2);
        assert!(packages.iter().any(|package| package == &long_id));
    }

    #[test]
    fn legacy_v2_catalog_migrates_to_v3_without_data_loss() {
        let connection = Connection::open_in_memory().expect("in-memory SQLite should open");
        connection
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .expect("migration table should be created");
        connection
            .execute_batch(MIGRATION_V1_SQL)
            .expect("legacy v1 table should be created");
        connection
            .execute(
                "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (1, ?1)",
                [SCHEMA_V1_CHECKSUM],
            )
            .expect("legacy v1 checksum should be recorded");
        connection
            .execute_batch(MIGRATION_V2_SQL)
            .expect("legacy v2 table should be created");
        connection
            .execute(
                "INSERT INTO capri_skill_catalog_migrations(version, checksum) VALUES (2, ?1)",
                [SCHEMA_V2_CHECKSUM],
            )
            .expect("legacy v2 checksum should be recorded");

        let existing = long_id_record();
        let files_json = serde_json::to_string(&existing.files).unwrap();
        connection
            .execute(
                "INSERT INTO skill_packages(skill_id, version, content_hash, manifest_json, files_json)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    existing.skill_id,
                    existing.version,
                    existing.content_hash,
                    existing.manifest_json,
                    files_json
                ],
            )
            .expect("legacy v2 package should be stored");

        let store = SqliteSkillCatalogStore::new(connection)
            .expect("version 2 catalog should migrate to version 3");
        assert_eq!(store.load_packages().unwrap(), vec![existing]);
    }

    #[test]
    fn escaped_markdown_content_round_trips_within_bounded_storage_limit() {
        let store = SqliteSkillCatalogStore::new(
            Connection::open_in_memory().expect("in-memory SQLite should open"),
        )
        .expect("store should initialize");

        // These bytes are valid Markdown content for the Domain contract, but
        // JSON serialization escapes every quote and backslash and grows >2x.
        let escaped_content = "\"\\".repeat(30_000);
        let package = SkillPackageRecord {
            skill_id: "escaped-markdown".to_owned(),
            version: "1.0.0".to_owned(),
            content_hash: format!("sha256:{}", "b".repeat(64)),
            manifest_json: r#"{"schema_version":1}"#.to_owned(),
            files: BTreeMap::from([
                ("SKILL.md".to_owned(), escaped_content.clone()),
                ("README.md".to_owned(), escaped_content.clone()),
                ("references/one.md".to_owned(), escaped_content.clone()),
                ("references/two.md".to_owned(), escaped_content),
            ]),
        };
        let raw_package_bytes: usize = package.files.values().map(String::len).sum();
        let files_json = serde_json::to_string(&package.files).unwrap();
        assert!(raw_package_bytes < 256 * 1024);
        assert!(files_json.len() > 256 * 1024);
        assert!(files_json.len() <= MAX_STORED_FILES_JSON_BYTES);

        store.store_package(&package).unwrap();
        assert_eq!(store.load_packages().unwrap(), vec![package]);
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
