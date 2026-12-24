//! Persistência transacional do inventário MCP e das decisões de revisão.
//!
//! O catálogo armazena schemas como dados não confiáveis, nunca credenciais ou
//! resultados de execução. Cada snapshot é substituído atomicamente e decisões
//! usam compare-and-swap por revisão e fingerprint.

use capri_application::mcp_catalog::{
    MAX_DISCOVERED_TOOLS_PER_SERVER, McpToolCatalogStore, McpToolCatalogStoreFailure,
};
use capri_domain::mcp::McpServerId;
use capri_domain::mcp_catalog::{McpDiscoveredTool, McpDiscoveredToolFailure, McpToolReviewState};
use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const MIGRATION_V1_SQL: &str = "
CREATE TABLE capri_mcp_tool_catalog (
    server_id TEXT NOT NULL CHECK (length(server_id) BETWEEN 1 AND 64),
    remote_name TEXT NOT NULL CHECK (length(remote_name) BETWEEN 1 AND 128),
    server_revision INTEGER NOT NULL CHECK (server_revision BETWEEN 1 AND 9223372036854775807),
    description TEXT,
    input_schema_json TEXT NOT NULL CHECK (length(input_schema_json) BETWEEN 2 AND 65536),
    content_fingerprint TEXT NOT NULL CHECK (length(content_fingerprint) = 64),
    revision INTEGER NOT NULL CHECK (revision BETWEEN 1 AND 9223372036854775807),
    review_state TEXT NOT NULL CHECK (review_state IN ('pending', 'approved', 'rejected')),
    PRIMARY KEY(server_id, remote_name)
) WITHOUT ROWID;
";
const SCHEMA_V1_CHECKSUM: &str = "72a8d5e426a9ccfb7cbb289c4158217cc39c406f9bd22255dc67aa1b1d12fa9a";
const MIGRATIONS_TABLE_SQL: &str = "
CREATE TABLE IF NOT EXISTS capri_mcp_tool_catalog_migrations (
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

fn review_state_name(state: McpToolReviewState) -> &'static str {
    match state {
        McpToolReviewState::Pending => "pending",
        McpToolReviewState::Approved => "approved",
        McpToolReviewState::Rejected => "rejected",
    }
}

fn parse_review_state(value: &str) -> Result<McpToolReviewState, McpToolCatalogStoreFailure> {
    match value {
        "pending" => Ok(McpToolReviewState::Pending),
        "approved" => Ok(McpToolReviewState::Approved),
        "rejected" => Ok(McpToolReviewState::Rejected),
        _ => Err(McpToolCatalogStoreFailure::CorruptData),
    }
}

#[derive(Debug)]
pub struct SqliteMcpToolCatalogStore {
    connection: Mutex<Connection>,
}

impl SqliteMcpToolCatalogStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, McpToolCatalogStoreFailure> {
        let connection =
            Connection::open(path).map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        Self::new(connection)
    }

    pub fn new(connection: Connection) -> Result<Self, McpToolCatalogStoreFailure> {
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let store = Self {
            connection: Mutex::new(connection),
        };
        store.initialize_schema()?;
        Ok(store)
    }

    fn initialize_schema(&self) -> Result<(), McpToolCatalogStoreFailure> {
        if migration_checksum(MIGRATION_V1_SQL) != SCHEMA_V1_CHECKSUM {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        transaction
            .execute_batch(MIGRATIONS_TABLE_SQL)
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let version: i64 = transaction
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM capri_mcp_tool_catalog_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        match version {
            0 => {
                let exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='capri_mcp_tool_catalog')",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
                if exists {
                    return Err(McpToolCatalogStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V1_SQL)
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (1, ?1)",
                        [SCHEMA_V1_CHECKSUM],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
            }
            1 => {
                let checksum: String = transaction
                    .query_row(
                        "SELECT checksum FROM capri_mcp_tool_catalog_migrations WHERE version=1",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
                let exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='capri_mcp_tool_catalog')",
                        [],
                        |row| row.get(0),
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
                if checksum != SCHEMA_V1_CHECKSUM || !exists {
                    return Err(McpToolCatalogStoreFailure::CorruptData);
                }
            }
            _ => return Err(McpToolCatalogStoreFailure::CorruptData),
        }
        transaction
            .commit()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)
    }

    #[allow(clippy::too_many_arguments)]
    fn decode_row(
        server_id: String,
        server_revision: i64,
        remote_name: String,
        description: Option<String>,
        input_schema_json: String,
        fingerprint: String,
        revision: i64,
        review_state: String,
    ) -> Result<McpDiscoveredTool, McpToolCatalogStoreFailure> {
        let server_id =
            McpServerId::new(server_id).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let server_revision =
            u64::try_from(server_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let revision =
            u64::try_from(revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let review_state = parse_review_state(&review_state)?;
        McpDiscoveredTool::from_persisted(
            server_id,
            server_revision,
            remote_name,
            description,
            input_schema_json,
            fingerprint,
            revision,
            review_state,
        )
        .map_err(|failure| match failure {
            McpDiscoveredToolFailure::ContentMismatch
            | McpDiscoveredToolFailure::InvalidInputSchema
            | McpDiscoveredToolFailure::InvalidRemoteName
            | McpDiscoveredToolFailure::InvalidDescription
            | McpDiscoveredToolFailure::InvalidServerRevision
            | McpDiscoveredToolFailure::InvalidRevision
            | McpDiscoveredToolFailure::InvalidReviewState
            | McpDiscoveredToolFailure::RevisionConflict
            | McpDiscoveredToolFailure::ReviewRequired
            | McpDiscoveredToolFailure::UnsupportedInputSchema
            | McpDiscoveredToolFailure::InvalidLocalToolId => {
                McpToolCatalogStoreFailure::CorruptData
            }
        })
    }
}

impl McpToolCatalogStore for SqliteMcpToolCatalogStore {
    fn list_for_server(
        &self,
        server_id: &McpServerId,
    ) -> Result<Vec<McpDiscoveredTool>, McpToolCatalogStoreFailure> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let mut statement = connection
            .prepare(
                "SELECT server_id, server_revision, remote_name, description, input_schema_json, content_fingerprint, revision, review_state
                 FROM capri_mcp_tool_catalog WHERE server_id=?1 ORDER BY remote_name",
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let rows = statement
            .query_map([server_id.as_str()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, String>(7)?,
                ))
            })
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let mut entries = Vec::new();
        for row in rows {
            let (
                server_id,
                server_revision,
                remote_name,
                description,
                input_schema_json,
                fingerprint,
                revision,
                review_state,
            ) = row.map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
            entries.push(Self::decode_row(
                server_id,
                server_revision,
                remote_name,
                description,
                input_schema_json,
                fingerprint,
                revision,
                review_state,
            )?);
        }
        Ok(entries)
    }

    fn replace_snapshot(
        &self,
        server_id: &McpServerId,
        server_revision: u64,
        entries: &[McpDiscoveredTool],
    ) -> Result<(), McpToolCatalogStoreFailure> {
        if server_revision == 0 || entries.len() > MAX_DISCOVERED_TOOLS_PER_SERVER {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
        let server_revision =
            i64::try_from(server_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        for entry in entries {
            if entry.server_id() != server_id
                || i64::try_from(entry.server_revision()).ok() != Some(server_revision)
            {
                return Err(McpToolCatalogStoreFailure::CorruptData);
            }
        }
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        transaction
            .execute(
                "DELETE FROM capri_mcp_tool_catalog WHERE server_id=?1",
                [server_id.as_str()],
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        for entry in entries {
            let revision = i64::try_from(entry.revision())
                .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
            transaction
                .execute(
                    "INSERT INTO capri_mcp_tool_catalog(
                        server_id, server_revision, remote_name, description,
                        input_schema_json, content_fingerprint, revision, review_state
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        server_id.as_str(),
                        server_revision,
                        entry.remote_name(),
                        entry.description(),
                        entry.input_schema_json(),
                        entry.content_fingerprint(),
                        revision,
                        review_state_name(entry.review_state())
                    ],
                )
                .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        }
        transaction
            .commit()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)
    }

    fn update_review(
        &self,
        entry: &McpDiscoveredTool,
        expected_revision: u64,
        expected_fingerprint: &str,
    ) -> Result<bool, McpToolCatalogStoreFailure> {
        let next_revision = expected_revision
            .checked_add(1)
            .ok_or(McpToolCatalogStoreFailure::CorruptData)?;
        if entry.revision() != next_revision
            || entry.content_fingerprint() != expected_fingerprint
            || entry.review_state() == McpToolReviewState::Pending
        {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
        let expected_revision = i64::try_from(expected_revision)
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let next_revision =
            i64::try_from(next_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let changed = connection
            .execute(
                "UPDATE capri_mcp_tool_catalog SET revision=?1, review_state=?2
                 WHERE server_id=?3 AND remote_name=?4 AND revision=?5 AND content_fingerprint=?6",
                params![
                    next_revision,
                    review_state_name(entry.review_state()),
                    entry.server_id().as_str(),
                    entry.remote_name(),
                    expected_revision,
                    expected_fingerprint
                ],
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        Ok(changed == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::mcp_catalog::{McpToolReviewDecision, McpToolReviewState};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn entry() -> McpDiscoveredTool {
        McpDiscoveredTool::new_pending(
            McpServerId::new("research").unwrap(),
            1,
            "search",
            Some("Search".to_owned()),
            r#"{"type":"object","properties":{"query":{"type":"string"}}}"#,
        )
        .unwrap()
    }

    fn unique_database_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-mcp-catalog-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    #[test]
    fn snapshot_reopens_with_raw_schema_and_pending_review() {
        let path = unique_database_path();
        {
            let store = SqliteMcpToolCatalogStore::open(&path).unwrap();
            let candidate = entry();
            store
                .replace_snapshot(candidate.server_id(), 1, std::slice::from_ref(&candidate))
                .unwrap();
            let loaded = store.list_for_server(candidate.server_id()).unwrap();
            assert_eq!(loaded, vec![candidate]);
            assert_eq!(loaded[0].review_state(), McpToolReviewState::Pending);
        }
        {
            let store = SqliteMcpToolCatalogStore::open(&path).unwrap();
            let loaded = store
                .list_for_server(&McpServerId::new("research").unwrap())
                .unwrap();
            assert_eq!(loaded.len(), 1);
            assert_eq!(loaded[0].remote_name(), "search");
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn review_compare_and_swap_is_single_use_and_bound_to_fingerprint() {
        let store = SqliteMcpToolCatalogStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let candidate = entry();
        store
            .replace_snapshot(candidate.server_id(), 1, std::slice::from_ref(&candidate))
            .unwrap();
        let approved = candidate
            .reviewed(
                1,
                candidate.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        assert!(
            store
                .update_review(&approved, 1, candidate.content_fingerprint())
                .unwrap()
        );
        assert!(
            !store
                .update_review(&approved, 1, candidate.content_fingerprint())
                .unwrap()
        );
        let loaded = store.list_for_server(candidate.server_id()).unwrap();
        assert_eq!(loaded[0].review_state(), McpToolReviewState::Approved);
    }
}
