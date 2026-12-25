//! Fixtures de integração para testes de camadas consumidoras da Application.
//!
//! Este módulo é compilado somente quando a feature `test-support` é habilitada.
//! Ele centraliza detalhes Domain/dispatcher para que testes de apresentação
//! não precisem importar diretamente tipos internos de outras camadas.

use crate::ApplicationRuntime;
use crate::mcp_catalog::{
    McpToolCatalogService, McpToolCatalogStore, McpToolCatalogStoreFailure,
};
use crate::mcp_discovery::{McpDiscoveryFailure, McpDiscoveryPort, McpDiscoverySummary};
use crate::mcp_servers::{
    McpServerConnectionPermit, McpServerRegistryService, McpServerRegistryStore,
    McpServerStoreFailure,
};
use crate::tools::{
    ToolApprovalLedger, ToolAuditEvent, ToolAuditFailure, ToolAuditSink, ToolCancellation,
    ToolDispatcher, ToolExecutionFailure, ToolExecutor, ToolPolicyEngine, ToolRegistry,
};
use capri_domain::mcp::{McpServerId, McpServerRegistration, McpServerState};
use capri_domain::mcp_catalog::{McpDiscoveredResource, McpDiscoveredTool, McpToolReviewState};
use capri_domain::mcp_policy::McpToolExecutionPolicy;
use capri_domain::skills::SkillPackage;
use capri_domain::tools::{
    ToolId, ToolManifest, ToolOrigin, ToolPermission, ToolRisk, ToolSchema, ToolValue, ToolVersion,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Default)]
struct InMemoryMcpServerRegistryStore {
    servers: std::sync::Mutex<BTreeMap<McpServerId, McpServerRegistration>>,
}

impl McpServerRegistryStore for InMemoryMcpServerRegistryStore {
    fn create_disabled(&self, server: &McpServerRegistration) -> Result<(), McpServerStoreFailure> {
        let mut servers = self
            .servers
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        if servers.contains_key(server.id()) {
            return Err(McpServerStoreFailure::Conflict);
        }
        servers.insert(server.id().clone(), server.clone());
        Ok(())
    }

    fn find_by_id(
        &self,
        id: &McpServerId,
    ) -> Result<Option<McpServerRegistration>, McpServerStoreFailure> {
        self.servers
            .lock()
            .map(|servers| servers.get(id).cloned())
            .map_err(|_| McpServerStoreFailure::Unavailable)
    }

    fn list_servers(&self) -> Result<Vec<McpServerRegistration>, McpServerStoreFailure> {
        self.servers
            .lock()
            .map(|servers| servers.values().cloned().collect())
            .map_err(|_| McpServerStoreFailure::Unavailable)
    }

    fn update_disabled(
        &self,
        server: &McpServerRegistration,
        expected_revision: u64,
    ) -> Result<bool, McpServerStoreFailure> {
        let mut servers = self
            .servers
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let Some(current) = servers.get(server.id()) else {
            return Ok(false);
        };
        if current.state() != McpServerState::Disabled
            || server.state() != McpServerState::Disabled
            || current.revision() != expected_revision
            || expected_revision.checked_add(1) != Some(server.revision())
        {
            return Ok(false);
        }
        servers.insert(server.id().clone(), server.clone());
        Ok(true)
    }

    fn revoke_disabled(
        &self,
        id: &McpServerId,
        expected_revision: u64,
    ) -> Result<bool, McpServerStoreFailure> {
        let mut servers = self
            .servers
            .lock()
            .map_err(|_| McpServerStoreFailure::Unavailable)?;
        let Some(current) = servers.get(id) else {
            return Ok(false);
        };
        if current.state() != McpServerState::Disabled || current.revision() != expected_revision {
            return Ok(false);
        }
        let revoked = current
            .revoked()
            .map_err(|_| McpServerStoreFailure::CorruptData)?;
        servers.insert(id.clone(), revoked);
        Ok(true)
    }
}

/// Provides an Application-composed in-memory MCP registry for presentation tests.
pub fn runtime_with_mcp_server_registry() -> (ApplicationRuntime, McpServerRegistryService) {
    let runtime = ApplicationRuntime::start()
        .with_mcp_server_registry_store(Arc::new(InMemoryMcpServerRegistryStore::default()));
    let registry = runtime
        .mcp_server_registry()
        .expect("test runtime should compose the MCP registry")
        .clone();
    (runtime, registry)
}

#[derive(Default)]
struct InMemoryMcpToolCatalogStore {
    entries: std::sync::Mutex<BTreeMap<McpServerId, Vec<McpDiscoveredTool>>>,
    resources: std::sync::Mutex<BTreeMap<McpServerId, Vec<McpDiscoveredResource>>>,
    policies: std::sync::Mutex<BTreeMap<(McpServerId, String), McpToolExecutionPolicy>>,
}

impl McpToolCatalogStore for InMemoryMcpToolCatalogStore {
    fn list_for_server(
        &self,
        server_id: &McpServerId,
    ) -> Result<Vec<McpDiscoveredTool>, McpToolCatalogStoreFailure> {
        self.entries
            .lock()
            .map(|entries| entries.get(server_id).cloned().unwrap_or_default())
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)
    }

    fn replace_snapshot(
        &self,
        server_id: &McpServerId,
        server_revision: u64,
        entries: &[McpDiscoveredTool],
    ) -> Result<(), McpToolCatalogStoreFailure> {
        let mut seen = BTreeSet::new();
        if entries.iter().any(|entry| {
            entry.server_id() != server_id
                || entry.server_revision() != server_revision
                || !seen.insert(entry.remote_name().to_owned())
        }) {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
        self.entries
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?
            .insert(server_id.clone(), entries.to_vec());
        self.policies
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?
            .retain(|(policy_server_id, remote_name), _| {
                policy_server_id != server_id
                    || entries.iter().any(|entry| {
                        entry.remote_name() == remote_name
                            && entry.review_state() == McpToolReviewState::Approved
                    })
            });
        Ok(())
    }

    fn update_review(
        &self,
        entry: &McpDiscoveredTool,
        expected_revision: u64,
        expected_fingerprint: &str,
    ) -> Result<bool, McpToolCatalogStoreFailure> {
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let Some(current) = entries.get_mut(entry.server_id()).and_then(|items| {
            items
                .iter_mut()
                .find(|item| item.remote_name() == entry.remote_name())
        }) else {
            return Ok(false);
        };
        if current.revision() != expected_revision
            || current.content_fingerprint() != expected_fingerprint
            || current.review_state() != McpToolReviewState::Pending
        {
            return Ok(false);
        }
        *current = entry.clone();
        Ok(true)
    }

    fn list_resources_for_server(
        &self,
        server_id: &McpServerId,
    ) -> Result<Vec<McpDiscoveredResource>, McpToolCatalogStoreFailure> {
        self.resources
            .lock()
            .map(|resources| resources.get(server_id).cloned().unwrap_or_default())
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)
    }

    fn replace_resource_snapshot(
        &self,
        server_id: &McpServerId,
        server_revision: u64,
        entries: &[McpDiscoveredResource],
    ) -> Result<(), McpToolCatalogStoreFailure> {
        let mut seen = BTreeSet::new();
        if entries.iter().any(|entry| {
            entry.server_id() != server_id
                || entry.server_revision() != server_revision
                || !seen.insert(entry.uri().to_owned())
        }) {
            return Err(McpToolCatalogStoreFailure::CorruptData);
        }
        self.resources
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?
            .insert(server_id.clone(), entries.to_vec());
        Ok(())
    }

    fn update_resource_review(
        &self,
        entry: &McpDiscoveredResource,
        expected_revision: u64,
        expected_fingerprint: &str,
    ) -> Result<bool, McpToolCatalogStoreFailure> {
        let mut resources = self
            .resources
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        let Some(current) = resources
            .get_mut(entry.server_id())
            .and_then(|items| items.iter_mut().find(|item| item.uri() == entry.uri()))
        else {
            return Ok(false);
        };
        if current.revision() != expected_revision
            || current.content_fingerprint() != expected_fingerprint
            || current.review_state() != McpToolReviewState::Pending
        {
            return Ok(false);
        }
        *current = entry.clone();
        Ok(true)
    }

    fn get_execution_policy(
        &self,
        server_id: &McpServerId,
        remote_name: &str,
    ) -> Result<Option<McpToolExecutionPolicy>, McpToolCatalogStoreFailure> {
        self.policies
            .lock()
            .map(|policies| {
                policies
                    .get(&(server_id.clone(), remote_name.to_owned()))
                    .cloned()
            })
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)
    }

    fn put_execution_policy(
        &self,
        policy: &McpToolExecutionPolicy,
        expected_revision: Option<u64>,
    ) -> Result<bool, McpToolCatalogStoreFailure> {
        let key = (policy.server_id().clone(), policy.remote_name().to_owned());
        let mut policies = self
            .policies
            .lock()
            .map_err(|_| McpToolCatalogStoreFailure::Unavailable)?;
        match (policies.get(&key), expected_revision) {
            (None, None) if policy.revision() == 1 => {
                policies.insert(key, policy.clone());
                Ok(true)
            }
            (Some(current), Some(expected))
                if current.revision() == expected
                    && expected.checked_add(1) == Some(policy.revision()) =>
            {
                policies.insert(key, policy.clone());
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// Provides a disabled local server and two Pending remote-tool summaries for GPUI review tests.
pub fn runtime_with_reviewable_mcp_tools() -> (ApplicationRuntime, String) {
    let (runtime, registry) = runtime_with_mcp_server_registry();
    let server = registry
        .register_disabled_from_values(
            "mcp-review-ui",
            "MCP review fixture",
            "https://mcp.example.com/rpc",
        )
        .expect("test server registration should be valid");
    let runtime =
        runtime.with_mcp_tool_catalog_store(Arc::new(InMemoryMcpToolCatalogStore::default()));
    let catalog = runtime
        .mcp_tool_catalog()
        .expect("test runtime should compose the MCP catalogue")
        .clone();
    let server_id = McpServerId::new(server.server_id.clone()).expect("test server ID is valid");
    let description = "Untrusted remote metadata for UI review".to_owned();
    let tools = ["search", "lookup"]
        .into_iter()
        .map(|remote_name| {
            McpDiscoveredTool::new_pending(
                server_id.clone(),
                server.revision,
                remote_name,
                Some(description.clone()),
                r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"],"additionalProperties":false}"#,
            )
            .expect("test MCP tool metadata should be valid")
        })
        .collect();
    catalog
        .replace_discovery_snapshot(&server_id, server.revision, tools)
        .expect("test MCP inventory should be stored as Pending");

    let resources = [
        ("capri://docs/overview", "Capri overview"),
        ("https://docs.example.test/security", "Security guide"),
    ]
    .into_iter()
    .map(|(uri, name)| {
        McpDiscoveredResource::new_pending(
            server_id.clone(),
            server.revision,
            uri,
            name,
            Some("Local review fixture".to_owned()),
            Some("Metadata only; reading is not enabled.".to_owned()),
            Some("text/markdown".to_owned()),
            Some(256),
        )
        .expect("test MCP resource metadata should be valid")
    })
    .collect();
    catalog
        .replace_resource_discovery_snapshot(&server_id, server.revision, resources)
        .expect("test MCP resources should be stored as Pending");
    (runtime, server.server_id)
}

/// Fake discovery port for GPUI tests. The fake lives in Application test
/// support so the desktop presentation layer never imports Domain contracts.
struct CountingMcpDiscoveryPort {
    calls: Arc<AtomicUsize>,
}

impl McpDiscoveryPort for CountingMcpDiscoveryPort {
    fn discover(
        &self,
        registry: McpServerRegistryService,
        catalog: McpToolCatalogService,
        server_id: McpServerId,
        permit: McpServerConnectionPermit,
    ) -> Result<McpDiscoverySummary, McpDiscoveryFailure> {
        registry
            .consume_connection_probe(permit)
            .map_err(McpDiscoveryFailure::from)?;
        self.calls.fetch_add(1, Ordering::SeqCst);

        let server = registry
            .get_server(&server_id)
            .map_err(McpDiscoveryFailure::from)?
            .ok_or(McpDiscoveryFailure::ServerNotFound)?;
        assert_eq!(server.state(), McpServerState::Disabled);

        let tools = catalog
            .list_tool_summaries_by_server_id(server_id.as_str())
            .map_err(|_| McpDiscoveryFailure::CatalogUnavailable)?;
        let resources = catalog
            .list_resource_summaries_by_server_id(server_id.as_str())
            .map_err(|_| McpDiscoveryFailure::CatalogUnavailable)?;

        Ok(McpDiscoverySummary {
            tools_discovered: tools.len(),
            resources_discovered: resources.len(),
        })
    }
}

/// Returns a fake adapter plus its observable invocation counter for
/// presentation-layer tests. It consumes the same one-shot permit as the
/// production adapter but performs no network I/O.
pub fn recording_mcp_discovery_port() -> (Arc<AtomicUsize>, Arc<dyn McpDiscoveryPort>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let adapter: Arc<dyn McpDiscoveryPort> = Arc::new(CountingMcpDiscoveryPort {
        calls: calls.clone(),
    });
    (calls, adapter)
}

struct ReviewFixtureExecutor;

impl ToolExecutor for ReviewFixtureExecutor {
    fn execute(
        &self,
        _manifest: &ToolManifest,
        _invocation: &crate::tools::ToolInvocation,
        _cancellation: &ToolCancellation,
    ) -> Result<ToolValue, ToolExecutionFailure> {
        Ok(ToolValue::Boolean(true))
    }
}

struct ReviewFixtureAudit;

impl ToolAuditSink for ReviewFixtureAudit {
    fn record(&self, _event: ToolAuditEvent) -> Result<(), ToolAuditFailure> {
        Ok(())
    }
}

/// Builds an Application runtime containing one benign, inactive, reviewable
/// Skill. The central policy has no grants; the fixture is for UI review tests.
pub fn runtime_with_reviewable_skill() -> ApplicationRuntime {
    let manifest = ToolManifest::new(
        ToolId::new("text-metrics").expect("fixture tool ID is valid"),
        ToolVersion::new(1, 0, 0),
        "Read-only Skills review test capability",
        ToolOrigin::BuiltIn,
        ToolRisk::ReadOnly,
        BTreeSet::from([ToolPermission::ReadConversation]),
        ToolSchema::Null,
        ToolSchema::Boolean,
        5_000,
        128,
        128,
        true,
    )
    .expect("fixture tool manifest is valid");
    let mut registry = ToolRegistry::new();
    registry
        .register(manifest)
        .expect("fixture tool ID is unique");
    let dispatcher = ToolDispatcher::new(
        registry,
        ToolPolicyEngine::new(),
        ToolApprovalLedger::new(),
        Arc::new(ReviewFixtureExecutor),
        Arc::new(ReviewFixtureAudit),
    );

    let runtime = ApplicationRuntime::start().with_tool_dispatcher(dispatcher);
    let files = BTreeMap::from([(
        "SKILL.md".to_owned(),
        "# Document Summary\nDeclarative test instructions only.".to_owned(),
    )]);
    let content_hash = SkillPackage::compute_content_hash(&files);
    let skill_manifest = format!(
        r#"{{"schema_version":1,"id":"document-summary","version":"1.0.0","name":"Document Summary","description":"Summarizes selected documents.","author":"Capri test fixture","license":"MIT","origin":"local","sha256":"{}","capabilities":[{{"tool_id":"text-metrics","tool_version":"1.0.0"}}],"dependencies":[]}}"#,
        content_hash
    );
    runtime
        .skill_service()
        .expect("fixture runtime composes the Skill service")
        .import(&skill_manifest, files)
        .expect("benign Markdown Skill imports inactive");
    runtime
}
