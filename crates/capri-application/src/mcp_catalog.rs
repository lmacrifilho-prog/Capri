//! Catálogo de ferramentas MCP descobertas e revisão humana.
//!
//! O serviço mantém apenas snapshots locais. Ele não possui transporte, não
//! executa tools e não cria permissões. Um futuro adapter persistente deve
//! implementar o port de store com operações transacionais e CAS.

use crate::mcp_servers::{McpServerRegistryFailure, McpServerRegistryService};
use capri_domain::mcp::{McpServerId, McpServerState};
use capri_domain::mcp_catalog::{
    McpDiscoveredTool, McpDiscoveredToolFailure, McpToolReviewDecision, McpToolReviewState,
};
use capri_domain::tools::{ToolId, ToolSchema};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Immutable snapshot of a locally reviewed MCP tool contract.
///
/// This is not a ToolManifest, does not declare capabilities, and cannot be
/// dispatched by itself. Consumers must call validate_reviewed_contract again
/// at their own final registration/execution boundary to close stale-review gaps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewedMcpToolContract {
    server_id: McpServerId,
    server_revision: u64,
    remote_name: String,
    entry_revision: u64,
    content_fingerprint: String,
    tool_id: ToolId,
    input_schema: ToolSchema,
}

impl ReviewedMcpToolContract {
    pub fn server_id(&self) -> &McpServerId {
        &self.server_id
    }
    pub const fn server_revision(&self) -> u64 {
        self.server_revision
    }
    pub fn remote_name(&self) -> &str {
        &self.remote_name
    }
    pub const fn entry_revision(&self) -> u64 {
        self.entry_revision
    }
    pub fn content_fingerprint(&self) -> &str {
        &self.content_fingerprint
    }
    pub fn tool_id(&self) -> &ToolId {
        &self.tool_id
    }
    pub fn input_schema(&self) -> &ToolSchema {
        &self.input_schema
    }
}

pub const MAX_DISCOVERED_TOOLS_PER_SERVER: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolCatalogStoreFailure {
    Unavailable,
    Conflict,
    CorruptData,
}

pub trait McpToolCatalogStore: Send + Sync {
    fn list_for_server(
        &self,
        server_id: &McpServerId,
    ) -> Result<Vec<McpDiscoveredTool>, McpToolCatalogStoreFailure>;

    /// Replaces the entire snapshot atomically. Implementations must remove
    /// tools absent from the new list and reject entries for another server.
    fn replace_snapshot(
        &self,
        server_id: &McpServerId,
        server_revision: u64,
        entries: &[McpDiscoveredTool],
    ) -> Result<(), McpToolCatalogStoreFailure>;

    /// Persists a review with compare-and-swap on the previous entry revision
    /// and fingerprint. A concurrent refresh must make this return false.
    fn update_review(
        &self,
        entry: &McpDiscoveredTool,
        expected_revision: u64,
        expected_fingerprint: &str,
    ) -> Result<bool, McpToolCatalogStoreFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpToolCatalogFailure {
    StoreUnavailable,
    Conflict,
    CorruptData,
    ServerNotFound,
    ServerRevoked,
    ServerRevisionMismatch,
    InvalidSnapshot,
    DuplicateRemoteName,
    ToolNotFound,
    InvalidTool(McpDiscoveredToolFailure),
}

impl From<McpToolCatalogStoreFailure> for McpToolCatalogFailure {
    fn from(value: McpToolCatalogStoreFailure) -> Self {
        match value {
            McpToolCatalogStoreFailure::Unavailable => Self::StoreUnavailable,
            McpToolCatalogStoreFailure::Conflict => Self::Conflict,
            McpToolCatalogStoreFailure::CorruptData => Self::CorruptData,
        }
    }
}

impl From<McpServerRegistryFailure> for McpToolCatalogFailure {
    fn from(value: McpServerRegistryFailure) -> Self {
        match value {
            McpServerRegistryFailure::StoreUnavailable => Self::StoreUnavailable,
            McpServerRegistryFailure::Conflict => Self::Conflict,
            McpServerRegistryFailure::CorruptData => Self::CorruptData,
            McpServerRegistryFailure::NotFound => Self::ServerNotFound,
            McpServerRegistryFailure::InvalidRegistration(_) => Self::CorruptData,
            McpServerRegistryFailure::InvalidState => Self::ServerRevoked,
        }
    }
}

#[derive(Clone)]
pub struct McpToolCatalogService {
    store: Arc<dyn McpToolCatalogStore>,
    servers: McpServerRegistryService,
}

impl std::fmt::Debug for McpToolCatalogService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("McpToolCatalogService([store, registry])")
    }
}

impl McpToolCatalogService {
    pub fn new(store: Arc<dyn McpToolCatalogStore>, servers: McpServerRegistryService) -> Self {
        Self { store, servers }
    }

    /// Records a complete discovery result for the current Disabled server.
    /// The caller must obtain discovery data from a future transport adapter;
    /// this method itself performs no network I/O.
    pub fn replace_discovery_snapshot(
        &self,
        server_id: &McpServerId,
        expected_server_revision: u64,
        discovered: Vec<McpDiscoveredTool>,
    ) -> Result<Vec<McpDiscoveredTool>, McpToolCatalogFailure> {
        let server = self
            .servers
            .get_server(server_id)?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if server.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }
        if server.revision() != expected_server_revision {
            return Err(McpToolCatalogFailure::ServerRevisionMismatch);
        }
        if discovered.len() > MAX_DISCOVERED_TOOLS_PER_SERVER {
            return Err(McpToolCatalogFailure::InvalidSnapshot);
        }

        let mut names = BTreeSet::new();
        for entry in &discovered {
            if entry.server_id() != server_id
                || entry.server_revision() != expected_server_revision
                || entry.revision() != 1
                || entry.review_state() != McpToolReviewState::Pending
            {
                return Err(McpToolCatalogFailure::InvalidSnapshot);
            }
            if !names.insert(entry.remote_name().to_owned()) {
                return Err(McpToolCatalogFailure::DuplicateRemoteName);
            }
        }

        let existing = self.store.list_for_server(server_id)?;
        let mut reconciled = Vec::with_capacity(discovered.len());
        for candidate in discovered {
            let entry = match existing
                .iter()
                .find(|current| current.remote_name() == candidate.remote_name())
            {
                Some(current) => current
                    .refreshed(candidate)
                    .map_err(McpToolCatalogFailure::InvalidTool)?,
                None => candidate,
            };
            reconciled.push(entry);
        }
        reconciled.sort_by(|left, right| left.remote_name().cmp(right.remote_name()));

        // Re-check the server after preparing the snapshot. A concurrent edit
        // or revocation must not make the newly recorded inventory current.
        let latest = self
            .servers
            .get_server(server_id)?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if latest.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }
        if latest.revision() != expected_server_revision {
            return Err(McpToolCatalogFailure::ServerRevisionMismatch);
        }

        self.store
            .replace_snapshot(server_id, expected_server_revision, &reconciled)?;
        Ok(reconciled)
    }

    pub fn list_for_server(
        &self,
        server_id: &McpServerId,
    ) -> Result<Vec<McpDiscoveredTool>, McpToolCatalogFailure> {
        self.store.list_for_server(server_id).map_err(Into::into)
    }

    /// Builds a local, non-executable contract from an explicitly reviewed
    /// entry. Remote metadata is not converted into risk, permissions, or a
    /// ToolManifest. The returned snapshot must be revalidated before use.
    pub fn reviewed_contract(
        &self,
        server_id: &McpServerId,
        remote_name: &str,
    ) -> Result<ReviewedMcpToolContract, McpToolCatalogFailure> {
        let server = self
            .servers
            .get_server(server_id)?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if server.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }

        let entries = self.store.list_for_server(server_id)?;
        let entry = entries
            .iter()
            .find(|entry| entry.remote_name() == remote_name)
            .ok_or(McpToolCatalogFailure::ToolNotFound)?;

        let tool_id = entry
            .reviewed_local_tool_id(&server)
            .map_err(McpToolCatalogFailure::InvalidTool)?;
        let input_schema = entry
            .reviewed_input_schema(&server)
            .map_err(McpToolCatalogFailure::InvalidTool)?;

        let latest = self
            .servers
            .get_server(server_id)?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if latest.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }
        if latest.revision() != server.revision() {
            return Err(McpToolCatalogFailure::ServerRevisionMismatch);
        }

        Ok(ReviewedMcpToolContract {
            server_id: server_id.clone(),
            server_revision: server.revision(),
            remote_name: entry.remote_name().to_owned(),
            entry_revision: entry.revision(),
            content_fingerprint: entry.content_fingerprint().to_owned(),
            tool_id,
            input_schema,
        })
    }

    /// Re-reads server and catalog state to reject stale reviewed snapshots.
    /// The caller must still revalidate at the final dispatcher boundary.
    pub fn validate_reviewed_contract(
        &self,
        contract: &ReviewedMcpToolContract,
    ) -> Result<(), McpToolCatalogFailure> {
        let server = self
            .servers
            .get_server(contract.server_id())?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if server.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }
        if server.revision() != contract.server_revision() {
            return Err(McpToolCatalogFailure::ServerRevisionMismatch);
        }

        let entries = self.store.list_for_server(contract.server_id())?;
        let current = entries
            .iter()
            .find(|entry| entry.remote_name() == contract.remote_name())
            .ok_or(McpToolCatalogFailure::ToolNotFound)?;
        if current.revision() != contract.entry_revision()
            || current.content_fingerprint() != contract.content_fingerprint()
        {
            return Err(McpToolCatalogFailure::Conflict);
        }

        let tool_id = current
            .reviewed_local_tool_id(&server)
            .map_err(McpToolCatalogFailure::InvalidTool)?;
        let input_schema = current
            .reviewed_input_schema(&server)
            .map_err(McpToolCatalogFailure::InvalidTool)?;
        if tool_id != *contract.tool_id() || input_schema != *contract.input_schema() {
            return Err(McpToolCatalogFailure::InvalidSnapshot);
        }

        let latest = self
            .servers
            .get_server(contract.server_id())?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if latest.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }
        if latest.revision() != contract.server_revision() {
            return Err(McpToolCatalogFailure::ServerRevisionMismatch);
        }
        Ok(())
    }

    /// Records an explicit local human decision. This does not grant a
    /// capability, alter policy, or make a tool executable by itself.
    pub fn review_tool(
        &self,
        server_id: &McpServerId,
        remote_name: &str,
        expected_entry_revision: u64,
        expected_fingerprint: &str,
        decision: McpToolReviewDecision,
    ) -> Result<McpDiscoveredTool, McpToolCatalogFailure> {
        let server = self
            .servers
            .get_server(server_id)?
            .ok_or(McpToolCatalogFailure::ServerNotFound)?;
        if server.state() == McpServerState::Revoked {
            return Err(McpToolCatalogFailure::ServerRevoked);
        }
        let entries = self.store.list_for_server(server_id)?;
        let current = entries
            .iter()
            .find(|entry| entry.remote_name() == remote_name)
            .ok_or(McpToolCatalogFailure::ToolNotFound)?;
        if current.server_revision() != server.revision() {
            return Err(McpToolCatalogFailure::ServerRevisionMismatch);
        }
        let reviewed = current
            .reviewed(expected_entry_revision, expected_fingerprint, decision)
            .map_err(McpToolCatalogFailure::InvalidTool)?;
        if !self
            .store
            .update_review(&reviewed, expected_entry_revision, expected_fingerprint)?
        {
            return Err(McpToolCatalogFailure::Conflict);
        }
        Ok(reviewed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp_servers::{McpServerRegistryStore, McpServerStoreFailure};
    use capri_domain::mcp::{McpServerEndpoint, McpServerRegistration};
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MemoryServerStore {
        entries: Mutex<BTreeMap<McpServerId, McpServerRegistration>>,
    }

    impl McpServerRegistryStore for MemoryServerStore {
        fn create_disabled(
            &self,
            server: &McpServerRegistration,
        ) -> Result<(), McpServerStoreFailure> {
            let mut entries = self.entries.lock().unwrap();
            if entries.contains_key(server.id()) {
                return Err(McpServerStoreFailure::Conflict);
            }
            entries.insert(server.id().clone(), server.clone());
            Ok(())
        }

        fn find_by_id(
            &self,
            id: &McpServerId,
        ) -> Result<Option<McpServerRegistration>, McpServerStoreFailure> {
            Ok(self.entries.lock().unwrap().get(id).cloned())
        }

        fn list_servers(&self) -> Result<Vec<McpServerRegistration>, McpServerStoreFailure> {
            Ok(self.entries.lock().unwrap().values().cloned().collect())
        }

        fn update_disabled(
            &self,
            server: &McpServerRegistration,
            expected_revision: u64,
        ) -> Result<bool, McpServerStoreFailure> {
            let mut entries = self.entries.lock().unwrap();
            let Some(current) = entries.get(server.id()) else {
                return Ok(false);
            };
            if current.state() != McpServerState::Disabled
                || current.revision() != expected_revision
                || server.revision() != expected_revision + 1
            {
                return Ok(false);
            }
            entries.insert(server.id().clone(), server.clone());
            Ok(true)
        }

        fn revoke_disabled(
            &self,
            id: &McpServerId,
            expected_revision: u64,
        ) -> Result<bool, McpServerStoreFailure> {
            let mut entries = self.entries.lock().unwrap();
            let Some(current) = entries.get(id) else {
                return Ok(false);
            };
            if current.state() != McpServerState::Disabled
                || current.revision() != expected_revision
            {
                return Ok(false);
            }
            let revoked = current
                .revoked()
                .map_err(|_| McpServerStoreFailure::CorruptData)?;
            entries.insert(id.clone(), revoked);
            Ok(true)
        }
    }

    #[derive(Default)]
    struct MemoryCatalogStore {
        entries: Mutex<BTreeMap<(McpServerId, String), McpDiscoveredTool>>,
    }

    impl McpToolCatalogStore for MemoryCatalogStore {
        fn list_for_server(
            &self,
            server_id: &McpServerId,
        ) -> Result<Vec<McpDiscoveredTool>, McpToolCatalogStoreFailure> {
            Ok(self
                .entries
                .lock()
                .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?
                .iter()
                .filter(|((id, _), _)| id == server_id)
                .map(|(_, entry)| entry.clone())
                .collect())
        }

        fn replace_snapshot(
            &self,
            server_id: &McpServerId,
            server_revision: u64,
            entries: &[McpDiscoveredTool],
        ) -> Result<(), McpToolCatalogStoreFailure> {
            let mut stored = self
                .entries
                .lock()
                .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
            stored.retain(|(id, _), _| id != server_id);
            for entry in entries {
                if entry.server_id() != server_id || entry.server_revision() != server_revision {
                    return Err(McpToolCatalogStoreFailure::CorruptData);
                }
                stored.insert(
                    (server_id.clone(), entry.remote_name().to_owned()),
                    entry.clone(),
                );
            }
            Ok(())
        }

        fn update_review(
            &self,
            entry: &McpDiscoveredTool,
            expected_revision: u64,
            expected_fingerprint: &str,
        ) -> Result<bool, McpToolCatalogStoreFailure> {
            let mut stored = self
                .entries
                .lock()
                .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
            let key = (entry.server_id().clone(), entry.remote_name().to_owned());
            let Some(current) = stored.get(&key) else {
                return Ok(false);
            };
            if current.revision() != expected_revision
                || current.content_fingerprint() != expected_fingerprint
            {
                return Ok(false);
            }
            stored.insert(key, entry.clone());
            Ok(true)
        }
    }

    fn setup() -> (McpToolCatalogService, McpServerRegistryService, McpServerId) {
        let server_store = Arc::new(MemoryServerStore::default());
        let servers = McpServerRegistryService::new(server_store);
        let id = McpServerId::new("research").unwrap();
        servers
            .register_disabled(
                id.clone(),
                "Research",
                McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
            )
            .unwrap();
        let catalog = Arc::new(MemoryCatalogStore::default());
        (
            McpToolCatalogService::new(catalog, servers.clone()),
            servers,
            id,
        )
    }

    fn discovered(id: &McpServerId, description: &str, name: &str) -> McpDiscoveredTool {
        McpDiscoveredTool::new_pending(
            id.clone(),
            1,
            name,
            Some(description.to_owned()),
            r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}"#,
        )
        .unwrap()
    }

    #[test]
    fn discovery_records_pending_inventory_and_requires_explicit_review() {
        let (catalog, servers, id) = setup();
        let entries = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")])
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].review_state(), McpToolReviewState::Pending);
        let approved = catalog
            .review_tool(
                &id,
                "search",
                1,
                entries[0].content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let server = servers.get_server(&id).unwrap().unwrap();
        assert!(approved.is_approved_for(&server));
    }

    #[test]
    fn reviewed_contract_is_unavailable_until_approved_and_is_revalidated() {
        let (catalog, _servers, id) = setup();
        let entries = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")])
            .unwrap();

        assert_eq!(
            catalog.reviewed_contract(&id, "search"),
            Err(McpToolCatalogFailure::InvalidTool(
                McpDiscoveredToolFailure::ReviewRequired
            ))
        );

        catalog
            .review_tool(
                &id,
                "search",
                entries[0].revision(),
                entries[0].content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let contract = catalog.reviewed_contract(&id, "search").unwrap();
        assert!(contract.tool_id().as_str().starts_with("mcp-research-"));
        assert_eq!(contract.server_revision(), 1);
        assert_eq!(contract.entry_revision(), 2);
        assert!(catalog.validate_reviewed_contract(&contract).is_ok());
    }

    #[test]
    fn reviewed_contract_is_invalidated_by_content_refresh_or_server_edit() {
        let (catalog, servers, id) = setup();
        let entries = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")])
            .unwrap();
        catalog
            .review_tool(
                &id,
                "search",
                entries[0].revision(),
                entries[0].content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let contract = catalog.reviewed_contract(&id, "search").unwrap();

        let refreshed = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search v2", "search")])
            .unwrap();
        assert_eq!(refreshed[0].review_state(), McpToolReviewState::Pending);
        assert_eq!(
            catalog.validate_reviewed_contract(&contract),
            Err(McpToolCatalogFailure::Conflict)
        );

        catalog
            .review_tool(
                &id,
                "search",
                refreshed[0].revision(),
                refreshed[0].content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        let second_contract = catalog.reviewed_contract(&id, "search").unwrap();
        servers
            .edit_disabled(
                &id,
                "Research",
                McpServerEndpoint::parse("https://new.example.com/rpc").unwrap(),
            )
            .unwrap();
        assert_eq!(
            catalog.validate_reviewed_contract(&second_contract),
            Err(McpToolCatalogFailure::ServerRevisionMismatch)
        );
    }

    #[test]
    fn changed_description_or_schema_invalidates_previous_review() {
        let (catalog, _servers, id) = setup();
        let initial = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")])
            .unwrap();
        catalog
            .review_tool(
                &id,
                "search",
                1,
                initial[0].content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();

        let refreshed = catalog
            .replace_discovery_snapshot(
                &id,
                1,
                vec![discovered(&id, "Search and browse", "search")],
            )
            .unwrap();
        assert_eq!(refreshed[0].review_state(), McpToolReviewState::Pending);
        assert_eq!(refreshed[0].revision(), 3);
    }

    #[test]
    fn endpoint_edit_invalidates_review_and_blocks_review_of_stale_entry() {
        let (catalog, servers, id) = setup();
        let entries = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")])
            .unwrap();
        catalog
            .review_tool(
                &id,
                "search",
                1,
                entries[0].content_fingerprint(),
                McpToolReviewDecision::Approve,
            )
            .unwrap();
        servers
            .edit_disabled(
                &id,
                "Research",
                McpServerEndpoint::parse("https://new.example.com/rpc").unwrap(),
            )
            .unwrap();
        assert_eq!(
            catalog.review_tool(
                &id,
                "search",
                2,
                entries[0].content_fingerprint(),
                McpToolReviewDecision::Approve
            ),
            Err(McpToolCatalogFailure::ServerRevisionMismatch)
        );
    }

    #[test]
    fn revoked_server_cannot_receive_new_inventory_or_reviews() {
        let (catalog, servers, id) = setup();
        let entries = catalog
            .replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")])
            .unwrap();
        servers.revoke(&id).unwrap();
        assert_eq!(
            catalog.replace_discovery_snapshot(&id, 1, vec![discovered(&id, "Search", "search")]),
            Err(McpToolCatalogFailure::ServerRevoked)
        );
        assert_eq!(
            catalog.review_tool(
                &id,
                "search",
                1,
                entries[0].content_fingerprint(),
                McpToolReviewDecision::Approve
            ),
            Err(McpToolCatalogFailure::ServerRevoked)
        );
    }

    #[test]
    fn duplicate_names_and_stale_server_revision_are_rejected() {
        let (catalog, _servers, id) = setup();
        assert_eq!(
            catalog.replace_discovery_snapshot(
                &id,
                1,
                vec![
                    discovered(&id, "Search", "search"),
                    discovered(&id, "Different", "search")
                ]
            ),
            Err(McpToolCatalogFailure::DuplicateRemoteName)
        );
        assert_eq!(
            catalog.replace_discovery_snapshot(&id, 2, vec![]),
            Err(McpToolCatalogFailure::ServerRevisionMismatch)
        );
    }
}
