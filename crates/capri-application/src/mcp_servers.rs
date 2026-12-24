//! Cadastro e revogação local de servidores MCP.
//!
//! Este serviço só manipula configuração persistente. Não possui cliente HTTP,
//! processo filho, token, executor de tool nem capacidade de ativação.

use capri_domain::mcp::{
    McpServerEndpoint, McpServerId, McpServerRegistration, McpServerState, McpServerValueFailure,
};
use std::sync::Arc;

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

    pub fn get_server(
        &self,
        id: &McpServerId,
    ) -> Result<Option<McpServerRegistration>, McpServerRegistryFailure> {
        self.store.find_by_id(id).map_err(Into::into)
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
