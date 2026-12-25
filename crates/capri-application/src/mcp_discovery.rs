//! Caso de uso explícito para descobrir inventários MCP remotos.
//!
//! A Application controla a autorização; o adapter de Infrastructure somente
//! executa o transporte e grava inventários como metadados não confiáveis.

use crate::mcp_catalog::McpToolCatalogService;
use crate::mcp_servers::{
    McpServerConnectionPermit, McpServerRegistryFailure, McpServerRegistryService,
};
use capri_domain::mcp::McpServerId;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpDiscoverySummary {
    pub tools_discovered: usize,
    pub resources_discovered: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpDiscoveryFailure {
    InvalidServerId,
    ServerNotFound,
    ServerRevoked,
    ServerRevisionMismatch,
    ConnectionPermitExpired,
    RegistryUnavailable,
    CatalogUnavailable,
    AdapterUnavailable,
    DiscoveryFailed,
}

impl From<McpServerRegistryFailure> for McpDiscoveryFailure {
    fn from(value: McpServerRegistryFailure) -> Self {
        match value {
            McpServerRegistryFailure::NotFound => Self::ServerNotFound,
            McpServerRegistryFailure::InvalidState => Self::ServerRevoked,
            McpServerRegistryFailure::RevisionMismatch | McpServerRegistryFailure::Conflict => {
                Self::ServerRevisionMismatch
            }
            McpServerRegistryFailure::ConnectionPermitExpired => Self::ConnectionPermitExpired,
            McpServerRegistryFailure::StoreUnavailable
            | McpServerRegistryFailure::CorruptData
            | McpServerRegistryFailure::InvalidRegistration(_) => Self::RegistryUnavailable,
        }
    }
}

/// Infrastructure port for one explicitly authorized, bounded MCP discovery.
///
/// Implementations must not retain the permit or expose a reusable client.
/// Remote metadata remains untrusted and is stored only as Pending inventory.
pub trait McpDiscoveryPort: Send + Sync {
    fn discover(
        &self,
        registry: McpServerRegistryService,
        catalog: McpToolCatalogService,
        server_id: McpServerId,
        permit: McpServerConnectionPermit,
    ) -> Result<McpDiscoverySummary, McpDiscoveryFailure>;
}

#[derive(Clone)]
pub struct McpDiscoveryService {
    registry: McpServerRegistryService,
    catalog: McpToolCatalogService,
    adapter: Arc<dyn McpDiscoveryPort>,
}

impl std::fmt::Debug for McpDiscoveryService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("McpDiscoveryService([registry, catalog, adapter])")
    }
}

impl McpDiscoveryService {
    pub fn new(
        registry: McpServerRegistryService,
        catalog: McpToolCatalogService,
        adapter: Arc<dyn McpDiscoveryPort>,
    ) -> Self {
        Self {
            registry,
            catalog,
            adapter,
        }
    }

    /// Starts discovery only after an explicit UI action supplies the current
    /// server revision. A one-shot permit is issued at this boundary.
    pub fn discover_server(
        &self,
        server_id: &str,
        expected_revision: u64,
    ) -> Result<McpDiscoverySummary, McpDiscoveryFailure> {
        let id = McpServerId::new(server_id).map_err(|_| McpDiscoveryFailure::InvalidServerId)?;
        let permit = self
            .registry
            .authorize_connection_probe(&id, expected_revision)?;
        self.adapter.discover(
            self.registry.clone(),
            self.catalog.clone(),
            id,
            permit,
        )
    }
}

#[cfg(all(test, feature = "test-support"))]
mod tests {
    use super::*;
    use crate::test_support::runtime_with_reviewable_mcp_tools;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct RecordingDiscoveryPort {
        calls: AtomicUsize,
    }

    impl McpDiscoveryPort for RecordingDiscoveryPort {
        fn discover(
            &self,
            registry: McpServerRegistryService,
            _catalog: McpToolCatalogService,
            server_id: McpServerId,
            _permit: McpServerConnectionPermit,
        ) -> Result<McpDiscoverySummary, McpDiscoveryFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let server = registry
                .get_server(&server_id)?
                .ok_or(McpDiscoveryFailure::ServerNotFound)?;
            assert_eq!(server.state(), capri_domain::mcp::McpServerState::Disabled);
            Ok(McpDiscoverySummary {
                tools_discovered: 2,
                resources_discovered: 1,
            })
        }
    }

    #[test]
    fn discovery_use_case_requires_current_disabled_server_revision_and_user_permit() {
        let (runtime, server_id) = runtime_with_reviewable_mcp_tools();
        let port = Arc::new(RecordingDiscoveryPort {
            calls: AtomicUsize::new(0),
        });
        let runtime = runtime.with_mcp_discovery_port(port.clone());
        let discovery = runtime
            .mcp_discovery()
            .expect("a composed discovery port and catalog should expose the use case");

        assert_eq!(
            discovery.discover_server(&server_id, 999),
            Err(McpDiscoveryFailure::ServerRevisionMismatch)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);

        let result = discovery.discover_server(&server_id, 1).unwrap();
        assert_eq!(
            result,
            McpDiscoverySummary {
                tools_discovered: 2,
                resources_discovered: 1,
            }
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            runtime
                .mcp_server_registry()
                .unwrap()
                .get_server_summary(&server_id)
                .unwrap()
                .unwrap()
                .state,
            crate::mcp_servers::McpServerDisplayState::Disabled
        );
    }
}
