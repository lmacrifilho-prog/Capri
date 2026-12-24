//! Persistência SQLite do registro de servidores MCP.
//!
//! O store contém somente metadados Disabled/Revoked. Não armazena tokens,
//! schemas remotos, resultados de tools ou sessões.

use capri_application::mcp_servers::{McpServerRegistryStore, McpServerStoreFailure};
use capri_domain::mcp::{McpServerEndpoint, McpServerId, McpServerRegistration, McpServerState};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const MIGRATION_V1_SQL: &str = "
CREATE TABLE mcp_servers (
    server_id TEXT NOT NULL PRIMARY KEY CHECK (length(server_id) BETWEEN 1 AND 64),
    display_name TEXT NOT NULL CHECK (length(display_name) BETWEEN 1 AND 120),
    endpoint TEXT NOT NULL CHECK (length(endpoint) BETWEEN 1 AND 2048),
    state TEXT NOT NULL CHECK (state IN ('disabled', 'revoked')),
    revision INTEGER NOT NULL CHECK (revision BETWEEN 1 AND 9223372036854775807)
) WITHOUT ROWID;
";
const SCHEMA_V1_CHECKSUM: &str = "dd792469e42eeb9cd22930251f6df7b386c2fdb0c9b22f1634978d31977193b5";
const MIGRATIONS_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_mcp_server_migrations (
    version INTEGER NOT NULL PRIMARY KEY,
    checksum TEXT NOT NULL
);
";

fn migration_checksum(sql: &str) -> String {
    let digest = Sha256::digest(sql.as_bytes());
    let mut rendered = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(&mut rendered, "{byte:02x}");
    }
    rendered
}

fn parse_state(value: &str) -> Result<McpServerState, McpServerStoreFailure> {
    match value {
        "disabled" => Ok(McpServerState::Disabled),
        "revoked" => Ok(McpServerState::Revoked),
        _ => Err(McpServerStoreFailure::CorruptData),
    }
}

#[derive(Debug)]
pub struct SqliteMcpServerRegistryStore {
    connection: Mutex<Connection>,
}

impl SqliteMcpServerRegistryStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, McpServerStoreFailure> {
        let connection = Connection::open(path).map_err(|_| McpServerStoreFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(connection: Connection) -> Result<Self, McpServerStoreFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let store = Self {
            connection: Mutex::new(connection),
        };
        store.initialize_schema()?;
        Ok(store)
    }

    fn initialize_schema(&self) -> Result<(), McpServerStoreFailure> {
        if migration_checksum(MIGRATION_V1_SQL) != SCHEMA_V1_CHECKSUM {
            return Err(McpServerStoreFailure::CorruptData);
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        transaction
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_mcp_server_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| McpServerStoreFailure::CorruptData)?;
        match version {
            0 => {
                let exists: bool = transaction.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='mcp_servers')",
                    [], |row| row.get(0)
                ).map_err(|_| McpServerStoreFailure::CorruptData)?;
                if exists {
                    return Err(McpServerStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| McpServerStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_server_migrations(version, checksum) VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| McpServerStoreFailure::Unavailable)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_mcp_server_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| McpServerStoreFailure::CorruptData)?;
                let exists: bool = transaction.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='mcp_servers')",
                    [], |row| row.get(0)
                ).map_err(|_| McpServerStoreFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM || !exists {
                    return Err(McpServerStoreFailure::CorruptData);
                }
            }
            _ => return Err(McpServerStoreFailure::CorruptData),
        }
        transaction
            .commit()
            .map_err(|_| McpServerStoreFailure::Unavailable)
    }

    fn decode_row(
        id: String,
        name: String,
        endpoint: String,
        state: String,
        revision: i64,
    ) -> Result<McpServerRegistration, McpServerStoreFailure> {
        let id = McpServerId::new(id).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let endpoint =
            McpServerEndpoint::parse(endpoint).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let state = parse_state(&state)?;
        let revision = u64::try_from(revision).map_err(|_| McpServerStoreFailure::CorruptData)?;
        McpServerRegistration::from_persisted(id, name, endpoint, state, revision)
            .map_err(|_| McpServerStoreFailure::CorruptData)
    }
}

impl McpServerRegistryStore for SqliteMcpServerRegistryStore {
    fn create_disabled(&self, server: &McpServerRegistration) -> Result<(), McpServerStoreFailure> {
        if server.state() != McpServerState::Disabled || server.revision() != 1 {
            return Err(McpServerStoreFailure::CorruptData);
        }
        let revision =
            i64::try_from(server.revision()).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        connection
            .execute(
                "INSERT INTO mcp_servers(server_id, display_name, endpoint, state, revision)
             VALUES (?1, ?2, ?3, 'disabled', ?4)",
                params![
                    server.id().as_str(),
                    server.display_name(),
                    server.endpoint().as_str(),
                    revision
                ],
            )
            .map_err(|error| match error {
                rusqlite::Error::SqliteFailure(code, _)
                    if code.code == rusqlite::ErrorCode::ConstraintViolation =>
                {
                    McpServerStoreFailure::Conflict
                }
                _ => McpServerStoreFailure::Unavailable,
            })?;
        Ok(())
    }

    fn find_by_id(
        &self,
        id: &McpServerId,
    ) -> Result<Option<McpServerRegistration>, McpServerStoreFailure> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let row: Option<(String, String, String, String, i64)> = connection.query_row(
            "SELECT server_id, display_name, endpoint, state, revision FROM mcp_servers WHERE server_id=?1",
            [id.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?))
        ).optional().map_err(|_| McpServerStoreFailure::Unavailable)?;
        row.map(|(id, name, endpoint, state, revision)| {
            Self::decode_row(id, name, endpoint, state, revision)
        })
        .transpose()
    }

    fn list_servers(&self) -> Result<Vec<McpServerRegistration>, McpServerStoreFailure> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let mut statement = connection.prepare(
            "SELECT server_id, display_name, endpoint, state, revision FROM mcp_servers ORDER BY server_id"
        ).map_err(|_| McpServerStoreFailure::Unavailable)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let mut servers = Vec::new();
        for row in rows {
            let (id, name, endpoint, state, revision) =
                row.map_err(|_| McpServerStoreFailure::CorruptData)?;
            servers.push(Self::decode_row(id, name, endpoint, state, revision)?);
        }
        Ok(servers)
    }

    fn update_disabled(
        &self,
        server: &McpServerRegistration,
        expected_revision: u64,
    ) -> Result<bool, McpServerStoreFailure> {
        if server.state() != McpServerState::Disabled {
            return Err(McpServerStoreFailure::CorruptData);
        }
        let next = expected_revision
            .checked_add(1)
            .ok_or(McpServerStoreFailure::CorruptData)?;
        if server.revision() != next {
            return Err(McpServerStoreFailure::CorruptData);
        }
        let expected =
            i64::try_from(expected_revision).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let next = i64::try_from(next).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let changed = connection
            .execute(
                "UPDATE mcp_servers SET display_name=?1, endpoint=?2, revision=?3
             WHERE server_id=?4 AND state='disabled' AND revision=?5",
                params![
                    server.display_name(),
                    server.endpoint().as_str(),
                    next,
                    server.id().as_str(),
                    expected
                ],
            )
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        Ok(changed == 1)
    }

    fn revoke_disabled(
        &self,
        id: &McpServerId,
        expected_revision: u64,
    ) -> Result<bool, McpServerStoreFailure> {
        let next = expected_revision
            .checked_add(1)
            .ok_or(McpServerStoreFailure::CorruptData)?;
        let expected =
            i64::try_from(expected_revision).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let next = i64::try_from(next).map_err(|_| McpServerStoreFailure::CorruptData)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let changed = connection
            .execute(
                "UPDATE mcp_servers SET state='revoked', revision=?1
             WHERE server_id=?2 AND state='disabled' AND revision=?3",
                params![next, id.as_str(), expected],
            )
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        Ok(changed == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_database_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-mcp-servers-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    fn registration(id: &str, endpoint: &str) -> McpServerRegistration {
        McpServerRegistration::new_disabled(
            McpServerId::new(id).unwrap(),
            id,
            McpServerEndpoint::parse(endpoint).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn registration_reopens_disabled_and_listing_is_deterministic() {
        let path = unique_database_path();
        {
            let store = SqliteMcpServerRegistryStore::open(&path).unwrap();
            store
                .create_disabled(&registration("server-b", "https://b.example.com/mcp"))
                .unwrap();
            store
                .create_disabled(&registration("server-a", "https://a.example.com/mcp"))
                .unwrap();
            let rows = store.list_servers().unwrap();
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].id().as_str(), "server-a");
            assert_eq!(rows[0].state(), McpServerState::Disabled);
        }
        {
            let store = SqliteMcpServerRegistryStore::open(&path).unwrap();
            let id = McpServerId::new("server-a").unwrap();
            let row = store.find_by_id(&id).unwrap().unwrap();
            assert_eq!(row.state(), McpServerState::Disabled);
            assert_eq!(row.revision(), 1);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn updates_require_expected_revision_and_revoked_servers_are_immutable() {
        let store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let original = registration("server-a", "https://a.example.com/mcp");
        store.create_disabled(&original).unwrap();
        let edited = original
            .edited_disabled(
                "renamed",
                McpServerEndpoint::parse("https://a.example.com/v2").unwrap(),
            )
            .unwrap();

        assert!(store.update_disabled(&edited, 1).unwrap());
        assert!(!store.update_disabled(&edited, 1).unwrap());
        assert!(store.revoke_disabled(original.id(), 2).unwrap());
        assert!(!store.update_disabled(&edited, 1).unwrap());

        let stored = store.find_by_id(original.id()).unwrap().unwrap();
        assert_eq!(stored.state(), McpServerState::Revoked);
        assert_eq!(stored.revision(), 3);
    }

    #[test]
    fn duplicate_id_conflicts_and_revocation_is_terminal() {
        let store =
            SqliteMcpServerRegistryStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let original = registration("server-a", "https://a.example.com/mcp");
        store.create_disabled(&original).unwrap();
        assert_eq!(
            store.create_disabled(&original),
            Err(McpServerStoreFailure::Conflict)
        );
        assert!(store.revoke_disabled(original.id(), 1).unwrap());
        assert!(!store.revoke_disabled(original.id(), 2).unwrap());
    }
}
