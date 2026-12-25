//! Persistência transacional do inventário MCP e das decisões de revisão.
//!
//! O catálogo armazena schemas como dados não confiáveis, nunca credenciais ou
//! resultados de execução. Cada snapshot é substituído atomicamente e decisões
//! usam compare-and-swap por revisão e fingerprint.

use capri_application::mcp_catalog::{
    MAX_DISCOVERED_RESOURCES_PER_SERVER, MAX_DISCOVERED_TOOLS_PER_SERVER, McpToolCatalogStore,
    McpToolCatalogStoreFailure,
};
use capri_domain::mcp::McpServerId;
use capri_domain::mcp_catalog::{
    McpDiscoveredResource, McpDiscoveredTool, McpDiscoveredToolFailure, McpToolReviewState,
};
use capri_domain::mcp_policy::McpToolExecutionPolicy;
use capri_domain::tools::{ToolId, ToolPermission, ToolRisk};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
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

const MIGRATION_V2_SQL: &str = "
CREATE TABLE capri_mcp_tool_execution_policies (
    server_id TEXT NOT NULL CHECK (length(server_id) BETWEEN 1 AND 64),
    remote_name TEXT NOT NULL CHECK (length(remote_name) BETWEEN 1 AND 128),
    tool_id TEXT NOT NULL CHECK (length(tool_id) BETWEEN 1 AND 96),
    server_revision INTEGER NOT NULL CHECK (server_revision BETWEEN 1 AND 9223372036854775807),
    entry_revision INTEGER NOT NULL CHECK (entry_revision BETWEEN 1 AND 9223372036854775807),
    content_fingerprint TEXT NOT NULL CHECK (length(content_fingerprint) = 64),
    policy_revision INTEGER NOT NULL CHECK (policy_revision BETWEEN 1 AND 9223372036854775807),
    risk TEXT NOT NULL CHECK (risk IN ('read_only', 'low_risk', 'sensitive', 'destructive')),
    permissions TEXT NOT NULL CHECK (length(permissions) BETWEEN 1 AND 256),
    timeout_ms INTEGER NOT NULL CHECK (timeout_ms BETWEEN 1 AND 120000),
    max_input_bytes INTEGER NOT NULL CHECK (max_input_bytes BETWEEN 1 AND 1048576),
    max_output_bytes INTEGER NOT NULL CHECK (max_output_bytes BETWEEN 1 AND 1048576),
    supports_cancellation INTEGER NOT NULL CHECK (supports_cancellation IN (0, 1)),
    PRIMARY KEY(server_id, remote_name),
    UNIQUE(tool_id)
) WITHOUT ROWID;
";
const SCHEMA_V2_CHECKSUM: &str = "933c70d4a9ec3905101bd51fa8b25e4060a03b5e39617511c48dfb30f4e37f90";

const MIGRATION_V3_SQL: &str = "
CREATE TABLE capri_mcp_resource_catalog (
    server_id TEXT NOT NULL CHECK (length(server_id) BETWEEN 1 AND 64),
    uri TEXT NOT NULL CHECK (length(uri) BETWEEN 1 AND 2048),
    name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 128),
    title TEXT,
    description TEXT,
    mime_type TEXT,
    size_hint INTEGER CHECK (size_hint IS NULL OR size_hint >= 0),
    server_revision INTEGER NOT NULL CHECK (server_revision BETWEEN 1 AND 9223372036854775807),
    content_fingerprint TEXT NOT NULL CHECK (length(content_fingerprint) = 64),
    revision INTEGER NOT NULL CHECK (revision BETWEEN 1 AND 9223372036854775807),
    review_state TEXT NOT NULL CHECK (review_state IN ('pending', 'approved', 'rejected')),
    PRIMARY KEY(server_id, uri)
) WITHOUT ROWID;
";
const SCHEMA_V3_CHECKSUM: &str = "ad8c392e005f8a4e0a009a653725d1bfdcbccf2be0e4ae5658f3ebcaf3c97084";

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

fn risk_name(risk: ToolRisk) -> &'static str {
    match risk {
        ToolRisk::ReadOnly => "read_only",
        ToolRisk::LowRisk => "low_risk",
        ToolRisk::Sensitive => "sensitive",
        ToolRisk::Destructive => "destructive",
    }
}

fn parse_risk(value: &str) -> Result<ToolRisk, McpToolCatalogStoreFailure> {
    match value {
        "read_only" => Ok(ToolRisk::ReadOnly),
        "low_risk" => Ok(ToolRisk::LowRisk),
        "sensitive" => Ok(ToolRisk::Sensitive),
        "destructive" => Ok(ToolRisk::Destructive),
        _ => Err(McpToolCatalogStoreFailure::CorruptData),
    }
}

fn permission_name(permission: ToolPermission) -> &'static str {
    match permission {
        ToolPermission::ReadConversation => "read_conversation",
        ToolPermission::ReadWorkspace => "read_workspace",
        ToolPermission::WriteWorkspace => "write_workspace",
        ToolPermission::NetworkAccess => "network_access",
        ToolPermission::ClipboardRead => "clipboard_read",
        ToolPermission::ClipboardWrite => "clipboard_write",
        ToolPermission::DesktopObserve => "desktop_observe",
        ToolPermission::DesktopInteract => "desktop_interact",
    }
}

fn parse_permission(value: &str) -> Result<ToolPermission, McpToolCatalogStoreFailure> {
    match value {
        "read_conversation" => Ok(ToolPermission::ReadConversation),
        "read_workspace" => Ok(ToolPermission::ReadWorkspace),
        "write_workspace" => Ok(ToolPermission::WriteWorkspace),
        "network_access" => Ok(ToolPermission::NetworkAccess),
        "clipboard_read" => Ok(ToolPermission::ClipboardRead),
        "clipboard_write" => Ok(ToolPermission::ClipboardWrite),
        "desktop_observe" => Ok(ToolPermission::DesktopObserve),
        "desktop_interact" => Ok(ToolPermission::DesktopInteract),
        _ => Err(McpToolCatalogStoreFailure::CorruptData),
    }
}

fn encode_permissions(permissions: &BTreeSet<ToolPermission>) -> String {
    permissions
        .iter()
        .map(|permission| permission_name(*permission))
        .collect::<Vec<_>>()
        .join(",")
}

fn decode_permissions(value: &str) -> Result<BTreeSet<ToolPermission>, McpToolCatalogStoreFailure> {
    if value.is_empty() {
        return Err(McpToolCatalogStoreFailure::CorruptData);
    }
    let mut permissions = BTreeSet::new();
    for item in value.split(',') {
        if !permissions.insert(parse_permission(item)?) {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
    }
    if encode_permissions(&permissions) != value {
        return Err(McpToolCatalogStoreFailure::CorruptData);
    }
    Ok(permissions)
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
        if migration_checksum(MIGRATION_V1_SQL) != SCHEMA_V1_CHECKSUM
            || migration_checksum(MIGRATION_V2_SQL) != SCHEMA_V2_CHECKSUM
            || migration_checksum(MIGRATION_V3_SQL) != SCHEMA_V3_CHECKSUM
        {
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

        let table_exists = |name: &str| -> Result<bool, McpToolCatalogStoreFailure> {
            transaction
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
                    [name],
                    |row| row.get(0),
                )
                .map_err(|_| McpToolCatalogStoreFailure::CorruptData)
        };
        let recorded_checksum = |version: i64| -> Result<String, McpToolCatalogStoreFailure> {
            transaction
                .query_row(
                    "SELECT checksum FROM capri_mcp_tool_catalog_migrations WHERE version=?1",
                    [version],
                    |row| row.get(0),
                )
                .map_err(|_| McpToolCatalogStoreFailure::CorruptData)
        };

        match version {
            0 => {
                if table_exists("capri_mcp_tool_catalog")?
                    || table_exists("capri_mcp_tool_execution_policies")?
                    || table_exists("capri_mcp_resource_catalog")?
                {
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
                transaction
                    .execute_batch(MIGRATION_V2_SQL)
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (2, ?1)",
                        [SCHEMA_V2_CHECKSUM],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (3, ?1)",
                        [SCHEMA_V3_CHECKSUM],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
            }
            1 => {
                if recorded_checksum(1)? != SCHEMA_V1_CHECKSUM
                    || !table_exists("capri_mcp_tool_catalog")?
                    || table_exists("capri_mcp_tool_execution_policies")?
                {
                    return Err(McpToolCatalogStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V2_SQL)
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (2, ?1)",
                        [SCHEMA_V2_CHECKSUM],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (3, ?1)",
                        [SCHEMA_V3_CHECKSUM],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
            }
            2 => {
                if recorded_checksum(1)? != SCHEMA_V1_CHECKSUM
                    || recorded_checksum(2)? != SCHEMA_V2_CHECKSUM
                    || !table_exists("capri_mcp_tool_catalog")?
                    || !table_exists("capri_mcp_tool_execution_policies")?
                    || table_exists("capri_mcp_resource_catalog")?
                {
                    return Err(McpToolCatalogStoreFailure::CorruptData);
                }
                transaction
                    .execute_batch(MIGRATION_V3_SQL)
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (3, ?1)",
                        [SCHEMA_V3_CHECKSUM],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
            }
            3 => {
                if recorded_checksum(1)? != SCHEMA_V1_CHECKSUM
                    || recorded_checksum(2)? != SCHEMA_V2_CHECKSUM
                    || recorded_checksum(3)? != SCHEMA_V3_CHECKSUM
                    || !table_exists("capri_mcp_tool_catalog")?
                    || !table_exists("capri_mcp_tool_execution_policies")?
                    || !table_exists("capri_mcp_resource_catalog")?
                {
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

    #[allow(clippy::too_many_arguments)]
    fn decode_resource_row(
        server_id: String,
        server_revision: i64,
        uri: String,
        name: String,
        title: Option<String>,
        description: Option<String>,
        mime_type: Option<String>,
        size_hint: Option<i64>,
        fingerprint: String,
        revision: i64,
        review_state: String,
    ) -> Result<McpDiscoveredResource, McpToolCatalogStoreFailure> {
        let server_id =
            McpServerId::new(server_id).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let server_revision =
            u64::try_from(server_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let revision =
            u64::try_from(revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let size_hint = size_hint
            .map(u64::try_from)
            .transpose()
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        McpDiscoveredResource::from_persisted(
            server_id,
            server_revision,
            uri,
            name,
            title,
            description,
            mime_type,
            size_hint,
            fingerprint,
            revision,
            parse_review_state(&review_state)?,
        )
        .map_err(|_| McpToolCatalogStoreFailure::CorruptData)
    }

    #[allow(clippy::too_many_arguments)]
    fn decode_policy_row(
        server_id: String,
        remote_name: String,
        tool_id: String,
        server_revision: i64,
        entry_revision: i64,
        content_fingerprint: String,
        policy_revision: i64,
        risk: String,
        permissions: String,
        timeout_ms: i64,
        max_input_bytes: i64,
        max_output_bytes: i64,
        supports_cancellation: i64,
    ) -> Result<McpToolExecutionPolicy, McpToolCatalogStoreFailure> {
        let server_id =
            McpServerId::new(server_id).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let tool_id = ToolId::new(tool_id).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let server_revision =
            u64::try_from(server_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let entry_revision =
            u64::try_from(entry_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let policy_revision =
            u64::try_from(policy_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let timeout_ms =
            u32::try_from(timeout_ms).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let max_input_bytes = usize::try_from(max_input_bytes)
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let max_output_bytes = usize::try_from(max_output_bytes)
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let supports_cancellation = match supports_cancellation {
            0 => false,
            1 => true,
            _ => return Err(McpToolCatalogStoreFailure::CorruptData),
        };
        McpToolExecutionPolicy::new_local(
            server_id,
            server_revision,
            remote_name,
            entry_revision,
            content_fingerprint,
            tool_id,
            policy_revision,
            parse_risk(&risk)?,
            decode_permissions(&permissions)?,
            timeout_ms,
            max_input_bytes,
            max_output_bytes,
            supports_cancellation,
        )
        .map_err(|_| McpToolCatalogStoreFailure::CorruptData)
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
        // Drop local policies when a tool was removed or its approval binding changed.
        transaction
            .execute(
                "DELETE FROM capri_mcp_tool_execution_policies AS policy
                 WHERE policy.server_id=?1
                   AND NOT EXISTS (
                       SELECT 1 FROM capri_mcp_tool_catalog AS catalog
                       WHERE catalog.server_id=policy.server_id
                         AND catalog.remote_name=policy.remote_name
                         AND catalog.server_revision=policy.server_revision
                         AND catalog.revision=policy.entry_revision
                         AND catalog.content_fingerprint=policy.content_fingerprint
                         AND catalog.review_state='approved'
                   )",
                [server_id.as_str()],
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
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

    fn list_resources_for_server(
        &self,
        server_id: &McpServerId,
    ) -> Result<Vec<McpDiscoveredResource>, McpToolCatalogStoreFailure> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let mut statement = connection
            .prepare(
                "SELECT server_id, server_revision, uri, name, title, description, mime_type,
                        size_hint, content_fingerprint, revision, review_state
                 FROM capri_mcp_resource_catalog WHERE server_id=?1 ORDER BY uri",
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let rows = statement
            .query_map([server_id.as_str()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<i64>>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, i64>(9)?,
                    row.get::<_, String>(10)?,
                ))
            })
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let mut entries = Vec::new();
        for row in rows {
            let (
                server_id,
                server_revision,
                uri,
                name,
                title,
                description,
                mime_type,
                size_hint,
                fingerprint,
                revision,
                review_state,
            ) = row.map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
            entries.push(Self::decode_resource_row(
                server_id,
                server_revision,
                uri,
                name,
                title,
                description,
                mime_type,
                size_hint,
                fingerprint,
                revision,
                review_state,
            )?);
        }
        Ok(entries)
    }

    fn replace_resource_snapshot(
        &self,
        server_id: &McpServerId,
        server_revision: u64,
        entries: &[McpDiscoveredResource],
    ) -> Result<(), McpToolCatalogStoreFailure> {
        if server_revision == 0 || entries.len() > MAX_DISCOVERED_RESOURCES_PER_SERVER {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
        let server_revision =
            i64::try_from(server_revision).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let mut seen = BTreeSet::new();
        for entry in entries {
            if entry.server_id() != server_id
                || i64::try_from(entry.server_revision()).ok() != Some(server_revision)
                || !seen.insert(entry.uri().to_owned())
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
                "DELETE FROM capri_mcp_resource_catalog WHERE server_id=?1",
                [server_id.as_str()],
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        for entry in entries {
            let revision = i64::try_from(entry.revision())
                .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
            let size_hint = entry
                .size_hint()
                .map(i64::try_from)
                .transpose()
                .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
            transaction
                .execute(
                    "INSERT INTO capri_mcp_resource_catalog(
                        server_id, uri, name, title, description, mime_type, size_hint,
                        server_revision, content_fingerprint, revision, review_state
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                    params![
                        server_id.as_str(),
                        entry.uri(),
                        entry.name(),
                        entry.title(),
                        entry.description(),
                        entry.mime_type(),
                        size_hint,
                        server_revision,
                        entry.content_fingerprint(),
                        revision,
                        review_state_name(entry.review_state()),
                    ],
                )
                .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        }
        transaction
            .commit()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)
    }

    fn update_resource_review(
        &self,
        entry: &McpDiscoveredResource,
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
                "UPDATE capri_mcp_resource_catalog SET revision=?1, review_state=?2
                 WHERE server_id=?3 AND uri=?4 AND revision=?5 AND content_fingerprint=?6",
                params![
                    next_revision,
                    review_state_name(entry.review_state()),
                    entry.server_id().as_str(),
                    entry.uri(),
                    expected_revision,
                    expected_fingerprint
                ],
            )
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        Ok(changed == 1)
    }

    fn get_execution_policy(
        &self,
        server_id: &McpServerId,
        remote_name: &str,
    ) -> Result<Option<McpToolExecutionPolicy>, McpToolCatalogStoreFailure> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let row = connection
            .query_row(
                "SELECT server_id, remote_name, tool_id, server_revision, entry_revision,
                        content_fingerprint, policy_revision, risk, permissions, timeout_ms,
                        max_input_bytes, max_output_bytes, supports_cancellation
                 FROM capri_mcp_tool_execution_policies
                 WHERE server_id=?1 AND remote_name=?2",
                params![server_id.as_str(), remote_name],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, i64>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, String>(8)?,
                        row.get::<_, i64>(9)?,
                        row.get::<_, i64>(10)?,
                        row.get::<_, i64>(11)?,
                        row.get::<_, i64>(12)?,
                    ))
                },
            )
            .optional()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        row.map(|row| {
            Self::decode_policy_row(
                row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9, row.10,
                row.11, row.12,
            )
        })
        .transpose()
    }

    fn put_execution_policy(
        &self,
        policy: &McpToolExecutionPolicy,
        expected_revision: Option<u64>,
    ) -> Result<bool, McpToolCatalogStoreFailure> {
        let expected_next = match expected_revision {
            None => 1,
            Some(revision) => revision
                .checked_add(1)
                .ok_or(McpToolCatalogStoreFailure::CorruptData)?,
        };
        if policy.revision() != expected_next {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }

        McpToolExecutionPolicy::new_local(
            policy.server_id().clone(),
            policy.server_revision(),
            policy.remote_name(),
            policy.entry_revision(),
            policy.content_fingerprint(),
            policy.tool_id().clone(),
            policy.revision(),
            policy.risk(),
            policy.permissions().clone(),
            policy.timeout_ms(),
            policy.max_input_bytes(),
            policy.max_output_bytes(),
            policy.supports_cancellation(),
        )
        .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;

        let server_revision = i64::try_from(policy.server_revision())
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let entry_revision = i64::try_from(policy.entry_revision())
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let policy_revision = i64::try_from(policy.revision())
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let max_input_bytes = i64::try_from(policy.max_input_bytes())
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        let max_output_bytes = i64::try_from(policy.max_output_bytes())
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;

        let mut connection = self
            .connection
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let transaction = connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;

        // The store itself enforces the policy's approval binding in the
        // same transaction; callers cannot persist a policy for a pending or
        // refreshed remote description by bypassing the application service.
        let approved_entry: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM capri_mcp_tool_catalog
                    WHERE server_id=?1
                      AND remote_name=?2
                      AND server_revision=?3
                      AND revision=?4
                      AND content_fingerprint=?5
                      AND review_state='approved'
                )",
                params![
                    policy.server_id().as_str(),
                    policy.remote_name(),
                    server_revision,
                    entry_revision,
                    policy.content_fingerprint()
                ],
                |row| row.get(0),
            )
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        if !approved_entry {
            return Ok(false);
        }

        let collision: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM capri_mcp_tool_execution_policies
                    WHERE tool_id=?1 AND NOT (server_id=?2 AND remote_name=?3)
                )",
                params![
                    policy.tool_id().as_str(),
                    policy.server_id().as_str(),
                    policy.remote_name()
                ],
                |row| row.get(0),
            )
            .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
        if collision {
            return Ok(false);
        }

        let changed = match expected_revision {
            None => {
                let exists: bool = transaction
                    .query_row(
                        "SELECT EXISTS(
                            SELECT 1 FROM capri_mcp_tool_execution_policies
                            WHERE server_id=?1 AND remote_name=?2
                        )",
                        params![policy.server_id().as_str(), policy.remote_name()],
                        |row| row.get(0),
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
                if exists {
                    return Ok(false);
                }
                transaction
                    .execute(
                        "INSERT INTO capri_mcp_tool_execution_policies(
                            server_id, remote_name, tool_id, server_revision, entry_revision,
                            content_fingerprint, policy_revision, risk, permissions, timeout_ms,
                            max_input_bytes, max_output_bytes, supports_cancellation
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                        params![
                            policy.server_id().as_str(),
                            policy.remote_name(),
                            policy.tool_id().as_str(),
                            server_revision,
                            entry_revision,
                            policy.content_fingerprint(),
                            policy_revision,
                            risk_name(policy.risk()),
                            encode_permissions(policy.permissions()),
                            i64::from(policy.timeout_ms()),
                            max_input_bytes,
                            max_output_bytes,
                            if policy.supports_cancellation() {
                                1_i64
                            } else {
                                0_i64
                            },
                        ],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?
            }
            Some(expected) => {
                let expected =
                    i64::try_from(expected).map_err(|_| McpToolCatalogStoreFailure::CorruptData)?;
                transaction
                    .execute(
                        "UPDATE capri_mcp_tool_execution_policies
                         SET tool_id=?1, server_revision=?2, entry_revision=?3,
                             content_fingerprint=?4, policy_revision=?5, risk=?6,
                             permissions=?7, timeout_ms=?8, max_input_bytes=?9,
                             max_output_bytes=?10, supports_cancellation=?11
                         WHERE server_id=?12 AND remote_name=?13 AND policy_revision=?14",
                        params![
                            policy.tool_id().as_str(),
                            server_revision,
                            entry_revision,
                            policy.content_fingerprint(),
                            policy_revision,
                            risk_name(policy.risk()),
                            encode_permissions(policy.permissions()),
                            i64::from(policy.timeout_ms()),
                            max_input_bytes,
                            max_output_bytes,
                            if policy.supports_cancellation() {
                                1_i64
                            } else {
                                0_i64
                            },
                            policy.server_id().as_str(),
                            policy.remote_name(),
                            expected,
                        ],
                    )
                    .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?
            }
        };
        transaction
            .commit()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        Ok(changed == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::mcp_catalog::{McpToolReviewDecision, McpToolReviewState};
    use capri_domain::mcp_policy::McpToolExecutionPolicy;
    use capri_domain::tools::{ToolId, ToolPermission, ToolRisk};
    use std::collections::BTreeSet;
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

    fn resource() -> McpDiscoveredResource {
        McpDiscoveredResource::new_pending(
            McpServerId::new("research").unwrap(),
            1,
            "capri://docs/overview",
            "overview",
            Some("Overview".to_owned()),
            Some("Metadata only".to_owned()),
            Some("text/markdown".to_owned()),
            Some(256),
        )
        .unwrap()
    }

    fn policy(entry: &McpDiscoveredTool, revision: u64) -> McpToolExecutionPolicy {
        McpToolExecutionPolicy::new_local(
            entry.server_id().clone(),
            entry.server_revision(),
            entry.remote_name(),
            entry.revision(),
            entry.content_fingerprint(),
            ToolId::new("mcp-research-0123456789abcdef01234567").unwrap(),
            revision,
            ToolRisk::ReadOnly,
            BTreeSet::from([ToolPermission::NetworkAccess]),
            5_000,
            16_384,
            8_192,
            true,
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
    fn schema_v1_database_is_upgraded_to_v3_without_losing_catalog_data() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(MIGRATIONS_TABLE_SQL).unwrap();
        connection.execute_batch(MIGRATION_V1_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO capri_mcp_tool_catalog_migrations(version, checksum) VALUES (1, ?1)",
                [SCHEMA_V1_CHECKSUM],
            )
            .unwrap();
        let candidate = entry();
        connection
            .execute(
                "INSERT INTO capri_mcp_tool_catalog(
                    server_id, server_revision, remote_name, description,
                    input_schema_json, content_fingerprint, revision, review_state
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    candidate.server_id().as_str(),
                    i64::try_from(candidate.server_revision()).unwrap(),
                    candidate.remote_name(),
                    candidate.description(),
                    candidate.input_schema_json(),
                    candidate.content_fingerprint(),
                    i64::try_from(candidate.revision()).unwrap(),
                    review_state_name(candidate.review_state()),
                ],
            )
            .unwrap();
        let store = SqliteMcpToolCatalogStore::new(connection).unwrap();
        assert_eq!(
            store.list_for_server(candidate.server_id()).unwrap(),
            vec![candidate]
        );
        let connection = store.connection.lock().unwrap();
        let has_policy_table: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='capri_mcp_tool_execution_policies')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let has_resource_table: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='capri_mcp_resource_catalog')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let version: i64 = connection
            .query_row(
                "SELECT MAX(version) FROM capri_mcp_tool_catalog_migrations",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(has_policy_table);
        assert!(has_resource_table);
        assert_eq!(version, 3);
    }

    #[test]
    fn resource_snapshot_persists_metadata_and_review_with_compare_and_swap() {
        let path = unique_database_path();
        let candidate = resource();
        {
            let store = SqliteMcpToolCatalogStore::open(&path).unwrap();
            store
                .replace_resource_snapshot(
                    candidate.server_id(),
                    candidate.server_revision(),
                    std::slice::from_ref(&candidate),
                )
                .unwrap();
            assert_eq!(
                store
                    .list_resources_for_server(candidate.server_id())
                    .unwrap(),
                vec![candidate.clone()]
            );

            let approved = candidate
                .reviewed(
                    candidate.revision(),
                    candidate.content_fingerprint(),
                    McpToolReviewDecision::Approve,
                )
                .unwrap();
            assert!(
                store
                    .update_resource_review(
                        &approved,
                        candidate.revision(),
                        candidate.content_fingerprint()
                    )
                    .unwrap()
            );
            assert!(
                !store
                    .update_resource_review(
                        &approved,
                        candidate.revision(),
                        candidate.content_fingerprint()
                    )
                    .unwrap()
            );
        }
        {
            let store = SqliteMcpToolCatalogStore::open(&path).unwrap();
            let loaded = store
                .list_resources_for_server(candidate.server_id())
                .unwrap();
            assert_eq!(loaded.len(), 1);
            assert_eq!(loaded[0].uri(), "capri://docs/overview");
            assert_eq!(loaded[0].review_state(), McpToolReviewState::Approved);
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn policy_store_refuses_unreviewed_or_stale_catalog_bindings() {
        let store = SqliteMcpToolCatalogStore::new(Connection::open_in_memory().unwrap()).unwrap();
        let candidate = entry();
        store
            .replace_snapshot(candidate.server_id(), 1, std::slice::from_ref(&candidate))
            .unwrap();
        assert!(
            !store
                .put_execution_policy(&policy(&candidate, 1), None)
                .unwrap()
        );

        let approved = candidate
            .reviewed(
                candidate.revision(),
                candidate.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        assert!(
            store
                .update_review(
                    &approved,
                    candidate.revision(),
                    candidate.content_fingerprint()
                )
                .unwrap()
        );
        assert!(
            !store
                .put_execution_policy(&policy(&candidate, 1), None)
                .unwrap()
        );
        let approved_policy = policy(&approved, 1);
        assert!(store.put_execution_policy(&approved_policy, None).unwrap());

        let changed = McpDiscoveredTool::new_pending(
            approved.server_id().clone(),
            approved.server_revision(),
            approved.remote_name(),
            Some("Changed content".to_owned()),
            approved.input_schema_json(),
        )
        .unwrap();
        store
            .replace_snapshot(approved.server_id(), approved.server_revision(), &[changed])
            .unwrap();
        assert_eq!(
            store
                .get_execution_policy(approved.server_id(), approved.remote_name())
                .unwrap(),
            None
        );
    }

    #[test]
    fn local_policy_persists_and_updates_with_compare_and_swap() {
        let path = unique_database_path();
        let candidate = entry();
        let approved = candidate
            .reviewed(
                candidate.revision(),
                candidate.content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let first = policy(&approved, 1);
        let second = policy(&approved, 2);
        {
            let store = SqliteMcpToolCatalogStore::open(&path).unwrap();
            store
                .replace_snapshot(
                    approved.server_id(),
                    approved.server_revision(),
                    std::slice::from_ref(&approved),
                )
                .unwrap();
            assert!(store.put_execution_policy(&first, None).unwrap());
            assert_eq!(
                store
                    .get_execution_policy(approved.server_id(), approved.remote_name())
                    .unwrap(),
                Some(first.clone())
            );
            assert!(store.put_execution_policy(&second, Some(1)).unwrap());
            assert!(!store.put_execution_policy(&second, Some(1)).unwrap());
        }
        {
            let store = SqliteMcpToolCatalogStore::open(&path).unwrap();
            assert_eq!(
                store
                    .get_execution_policy(approved.server_id(), approved.remote_name())
                    .unwrap(),
                Some(second)
            );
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
