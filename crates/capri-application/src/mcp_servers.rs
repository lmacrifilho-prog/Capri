//! Cadastro e revogação local de servidores MCP.
//!
//! Este serviço só manipula configuração persistente. Não possui cliente HTTP,
//! processo filho, token, executor de tool nem capacidade de ativação.

use capri_domain::mcp::{
    McpServerEndpoint, McpServerId, McpServerRegistration, McpServerState, McpServerValueFailure,
};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerStoreFailure {
    Unavailable,
    Conflict,
    CorruptData,
}

pub trait McpServerRegistryStore: Send + Sync {
    fn create_disabled(&self, server: &McpServerRegistration) -> Result<(), McpServerStoreFailure>;
    fn find_by_id(
        &self,
        id: &McpServerId,
    ) -> Result<Option<McpServerRegistration>, McpServerStoreFailure>;
    fn list_servers(&self) -> Result<Vec<McpServerRegistration>, McpServerStoreFailure>;
    fn update_disabled(
        &self,
        server: &McpServerRegistration,
        expected_revision: u64,
    ) -> Result<bool, McpServerStoreFailure>;
    fn revoke_disabled(
        &self,
        id: &McpServerId,
        expected_revision: u64,
    ) -> Result<bool, McpServerStoreFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerRegistryFailure {
    StoreUnavailable,
    Conflict,
    CorruptData,
    NotFound,
    InvalidRegistration(McpServerValueFailure),
    InvalidState,
    RevisionMismatch,
    ConnectionPermitExpired,
}

/// Presentation-safe, local summary of one MCP server registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpServerDisplayState {
    Disabled,
    Revoked,
}

/// Stable UI contract. It exposes validated endpoint metadata, never credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpServerSummary {
    pub server_id: String,
    pub display_name: String,
    pub endpoint: String,
    pub state: McpServerDisplayState,
    pub revision: u64,
}

impl From<McpServerRegistration> for McpServerSummary {
    fn from(server: McpServerRegistration) -> Self {
        Self {
            server_id: server.id().as_str().to_owned(),
            display_name: server.display_name().to_owned(),
            endpoint: server.endpoint().as_str().to_owned(),
            state: match server.state() {
                McpServerState::Disabled => McpServerDisplayState::Disabled,
                McpServerState::Revoked => McpServerDisplayState::Revoked,
            },
            revision: server.revision(),
        }
    }
}

impl From<McpServerStoreFailure> for McpServerRegistryFailure {
    fn from(value: McpServerStoreFailure) -> Self {
        match value {
            McpServerStoreFailure::Unavailable => Self::StoreUnavailable,
            McpServerStoreFailure::Conflict => Self::Conflict,
            McpServerStoreFailure::CorruptData => Self::CorruptData,
        }
    }
}

/// Short-lived, non-cloneable capability for one explicit connection probe.
///
/// The UI must request this value only in the direct handler for a user-initiated
/// "Test connection" action. It is local, ephemeral, revision-bound and never
/// grants discovery or tool execution. Ownership makes it consumable only once.
pub struct McpServerConnectionPermit {
    server_id: McpServerId,
    server_revision: u64,
    issued_at: Instant,
}

impl std::fmt::Debug for McpServerConnectionPermit {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("McpServerConnectionPermit")
            .field("server_id", &self.server_id)
            .field("server_revision", &self.server_revision)
            .field("issued_at", &"[monotonic timestamp]")
            .finish()
    }
}

const CONNECTION_PROBE_PERMIT_TTL: Duration = Duration::from_secs(30);

#[derive(Clone)]
pub struct McpServerRegistryService {
    store: Arc<dyn McpServerRegistryStore>,
}

impl std::fmt::Debug for McpServerRegistryService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("McpServerRegistryService([store])")
    }
}

impl McpServerRegistryService {
    pub fn new(store: Arc<dyn McpServerRegistryStore>) -> Self {
        Self { store }
    }

    /// Persists a Disabled config. This method performs no DNS, TLS, auth or network I/O.
    pub fn register_disabled(
        &self,
        id: McpServerId,
        display_name: impl Into<String>,
        endpoint: McpServerEndpoint,
    ) -> Result<McpServerRegistration, McpServerRegistryFailure> {
        let server = McpServerRegistration::new_disabled(id, display_name, endpoint)
            .map_err(McpServerRegistryFailure::InvalidRegistration)?;
        self.store.create_disabled(&server)?;
        Ok(server)
    }

    pub fn list_servers(&self) -> Result<Vec<McpServerRegistration>, McpServerRegistryFailure> {
        self.store.list_servers().map_err(Into::into)
    }

    pub fn list_server_summaries(&self) -> Result<Vec<McpServerSummary>, McpServerRegistryFailure> {
        self.list_servers()
            .map(|servers| servers.into_iter().map(McpServerSummary::from).collect())
    }

    pub fn get_server(
        &self,
        id: &McpServerId,
    ) -> Result<Option<McpServerRegistration>, McpServerRegistryFailure> {
        self.store.find_by_id(id).map_err(Into::into)
    }

    pub fn get_server_summary(
        &self,
        id: &str,
    ) -> Result<Option<McpServerSummary>, McpServerRegistryFailure> {
        let id = McpServerId::new(id).map_err(McpServerRegistryFailure::InvalidRegistration)?;
        self.get_server(&id)
            .map(|server| server.map(McpServerSummary::from))
    }

    /// Parses UI text at the application boundary; the presentation layer never imports Domain.
    pub fn register_disabled_from_values(
        &self,
        id: &str,
        display_name: &str,
        endpoint: &str,
    ) -> Result<McpServerSummary, McpServerRegistryFailure> {
        let id = McpServerId::new(id).map_err(McpServerRegistryFailure::InvalidRegistration)?;
        let endpoint = McpServerEndpoint::parse(endpoint)
            .map_err(McpServerRegistryFailure::InvalidRegistration)?;
        self.register_disabled(id, display_name.to_owned(), endpoint)
            .map(McpServerSummary::from)
    }

    pub fn edit_disabled(
        &self,
        id: &McpServerId,
        display_name: impl Into<String>,
        endpoint: McpServerEndpoint,
    ) -> Result<McpServerRegistration, McpServerRegistryFailure> {
        let current = self
            .store
            .find_by_id(id)?
            .ok_or(McpServerRegistryFailure::NotFound)?;
        if current.state() != McpServerState::Disabled {
            return Err(McpServerRegistryFailure::InvalidState);
        }
        let updated = current
            .edited_disabled(display_name, endpoint)
            .map_err(McpServerRegistryFailure::InvalidRegistration)?;
        if !self.store.update_disabled(&updated, current.revision())? {
            return Err(McpServerRegistryFailure::Conflict);
        }
        Ok(updated)
    }

    /// Issues a one-shot, 30-second permit for a connection probe.
    ///
    /// Call only from a direct user-initiated UI action. This does not enable
    /// the persisted server, modify its revision, discover remote capabilities
    /// or authorize tool calls.
    pub fn authorize_connection_probe(
        &self,
        id: &McpServerId,
        expected_revision: u64,
    ) -> Result<McpServerConnectionPermit, McpServerRegistryFailure> {
        let server = self
            .store
            .find_by_id(id)?
            .ok_or(McpServerRegistryFailure::NotFound)?;
        if server.state() != McpServerState::Disabled {
            return Err(McpServerRegistryFailure::InvalidState);
        }
        if server.revision() != expected_revision {
            return Err(McpServerRegistryFailure::RevisionMismatch);
        }

        Ok(McpServerConnectionPermit {
            server_id: id.clone(),
            server_revision: expected_revision,
            issued_at: Instant::now(),
        })
    }

    /// Revalidates a pending probe permit without consuming it.
    ///
    /// Call before potentially slow DNS resolution, then consume it again at
    /// the final boundary immediately before opening a network connection.
    /// This prevents a permit from remaining valid across a concurrent edit,
    /// revocation, or expiration during DNS resolution.
    pub fn validate_connection_probe(
        &self,
        permit: &McpServerConnectionPermit,
    ) -> Result<McpServerRegistration, McpServerRegistryFailure> {
        if permit.issued_at.elapsed() > CONNECTION_PROBE_PERMIT_TTL {
            return Err(McpServerRegistryFailure::ConnectionPermitExpired);
        }

        let server = self
            .store
            .find_by_id(&permit.server_id)?
            .ok_or(McpServerRegistryFailure::NotFound)?;
        if server.state() != McpServerState::Disabled {
            return Err(McpServerRegistryFailure::InvalidState);
        }
        if server.revision() != permit.server_revision {
            return Err(McpServerRegistryFailure::RevisionMismatch);
        }

        Ok(server)
    }

    /// Consumes a one-shot permit after the final registry check.
    ///
    /// The caller must invoke this immediately before the operation that opens
    /// the socket. No reusable transport may escape after this method returns.
    pub fn consume_connection_probe(
        &self,
        permit: McpServerConnectionPermit,
    ) -> Result<McpServerRegistration, McpServerRegistryFailure> {
        self.validate_connection_probe(&permit)
    }

    pub fn revoke(&self, id: &McpServerId) -> Result<bool, McpServerRegistryFailure> {
        let current = self
            .store
            .find_by_id(id)?
            .ok_or(McpServerRegistryFailure::NotFound)?;
        if current.state() == McpServerState::Revoked {
            return Ok(false);
        }
        self.store
            .revoke_disabled(id, current.revision())
            .map_err(Into::into)
    }

    pub fn revoke_by_id(&self, id: &str) -> Result<bool, McpServerRegistryFailure> {
        let id = McpServerId::new(id).map_err(McpServerRegistryFailure::InvalidRegistration)?;
        self.revoke(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MemoryRegistry {
        entries: Mutex<BTreeMap<McpServerId, McpServerRegistration>>,
    }

    impl McpServerRegistryStore for MemoryRegistry {
        fn create_disabled(
            &self,
            server: &McpServerRegistration,
        ) -> Result<(), McpServerStoreFailure> {
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| McpServerStoreFailure::Unavailable)?;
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
            self.entries
                .lock()
                .map(|entries| entries.get(id).cloned())
                .map_err(|_| McpServerStoreFailure::Unavailable)
        }
        fn list_servers(&self) -> Result<Vec<McpServerRegistration>, McpServerStoreFailure> {
            self.entries
                .lock()
                .map(|entries| entries.values().cloned().collect())
                .map_err(|_| McpServerStoreFailure::Unavailable)
        }
        fn update_disabled(
            &self,
            server: &McpServerRegistration,
            expected_revision: u64,
        ) -> Result<bool, McpServerStoreFailure> {
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| McpServerStoreFailure::Unavailable)?;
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
            let mut entries = self
                .entries
                .lock()
                .map_err(|_| McpServerStoreFailure::Unavailable)?;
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

    #[test]
    fn registration_is_disabled_and_does_not_connect() {
        let service = McpServerRegistryService::new(Arc::new(MemoryRegistry::default()));
        let registered = service
            .register_disabled(
                McpServerId::new("local-server").unwrap(),
                "Local server",
                McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
            )
            .unwrap();
        assert_eq!(registered.state(), McpServerState::Disabled);
        assert_eq!(service.list_servers().unwrap(), vec![registered]);
    }

    #[test]
    fn connection_probe_permit_is_short_lived_one_shot_and_revision_bound() {
        let service = McpServerRegistryService::new(Arc::new(MemoryRegistry::default()));
        let id = McpServerId::new("probe-server").unwrap();
        let registered = service
            .register_disabled(
                id.clone(),
                "Probe server",
                McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
            )
            .unwrap();

        let permit = service
            .authorize_connection_probe(&id, registered.revision())
            .unwrap();
        let consumed = service.consume_connection_probe(permit).unwrap();
        assert_eq!(consumed, registered);
    }

    #[test]
    fn connection_probe_permit_is_invalidated_by_edit_or_revocation() {
        let service = McpServerRegistryService::new(Arc::new(MemoryRegistry::default()));
        let id = McpServerId::new("probe-server").unwrap();
        let registered = service
            .register_disabled(
                id.clone(),
                "Probe server",
                McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
            )
            .unwrap();

        let stale = service
            .authorize_connection_probe(&id, registered.revision())
            .unwrap();
        service
            .edit_disabled(
                &id,
                "Probe server revised",
                McpServerEndpoint::parse("https://mcp.example.com/v2").unwrap(),
            )
            .unwrap();
        assert_eq!(
            service.consume_connection_probe(stale),
            Err(McpServerRegistryFailure::RevisionMismatch)
        );

        let current = service.get_server(&id).unwrap().unwrap();
        let revoked_permit = service
            .authorize_connection_probe(&id, current.revision())
            .unwrap();
        service.revoke(&id).unwrap();
        assert_eq!(
            service.consume_connection_probe(revoked_permit),
            Err(McpServerRegistryFailure::InvalidState)
        );
        assert!(matches!(
            service.authorize_connection_probe(&id, current.revision()),
            Err(McpServerRegistryFailure::InvalidState)
        ));
    }

    #[test]
    fn edits_are_revisioned_and_revocation_is_terminal() {
        let service = McpServerRegistryService::new(Arc::new(MemoryRegistry::default()));
        let id = McpServerId::new("local-server").unwrap();
        service
            .register_disabled(
                id.clone(),
                "Local",
                McpServerEndpoint::parse("https://mcp.example.com/rpc").unwrap(),
            )
            .unwrap();
        let edited = service
            .edit_disabled(
                &id,
                "Local v2",
                McpServerEndpoint::parse("https://mcp.example.com/v2").unwrap(),
            )
            .unwrap();
        assert_eq!(edited.revision(), 2);
        assert!(service.revoke(&id).unwrap());
        assert!(!service.revoke(&id).unwrap());
        assert_eq!(
            service.edit_disabled(
                &id,
                "resurrected",
                McpServerEndpoint::parse("https://mcp.example.com").unwrap()
            ),
            Err(McpServerRegistryFailure::InvalidState)
        );
    }
}
