//! Camada de aplicação e composição de casos de uso Capri.
//!
//! O bootstrap inicial é puro e não inicia rede, armazenamento ou processos.

#![forbid(unsafe_code)]

pub mod agent_orchestration;
pub mod browser;
pub mod computer_use;
pub mod conversation;
pub mod mcp_catalog;
pub mod mcp_discovery;
pub mod mcp_servers;
pub mod provider_connection;
pub mod provider_gateway;
pub mod skills;
pub mod tools;

#[cfg(feature = "test-support")]
pub mod test_support;

use agent_orchestration::{
    AgentOrchestrationRunner, AgentRunDefinition, AgentRunDefinitionFailure,
    AgentRunDefinitionStore, AgentRunFailure, AgentTaskExecutor, AgentTaskResult,
    OrchestrationSession, OrchestrationSessionFailure, TaskAuditSink, TaskCheckpointStore,
};
use capri_domain::tasks::{
    RetrySafety, SideEffectState, TaskBudget, TaskDefinition, TaskGraph, TaskGraphFailure, TaskId,
    TaskState, TaskValueFailure,
};
use capri_domain::tools::ToolPermission;
use capri_domain::{
    CAPRI_IDENTITY, CapabilityStatus, CatalogError, ProductIdentity, ProfileId, ProviderEndpoint,
    ProviderModelDescriptor, ProviderProfile, ProviderProfileState, SupportedModelCatalog,
};
use conversation::{
    ChatGenerationAdapter, ConversationCancellation, ConversationMessageItem,
    ConversationProgressUpdate, ConversationRepositoryHandle, ConversationService,
    ConversationStorageStatus,
};
use provider_connection::{
    ConnectionTestError, PersistedConnectionEvidence, ProviderCancellation,
    ProviderConnectionAdapter, ProviderConnectionEvidence, ProviderConnectionTestService,
};
use provider_gateway::{
    ProviderConfigurationAdapter, ProviderFailure, ProviderFailureKind,
    ProviderModelDiscoveryAdapter, ProviderProfileDraft, ProviderProfileRepository,
    ProviderSecretStore, ProviderSetupError, ProviderSetupService, RepositoryFailure,
    SecretStoreFailure,
};
use skills::SkillService;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use tools::{
    ToolApprovalId, ToolApprovalPort, ToolCancellation, ToolDispatchFailure, ToolDispatcher,
    ToolInvocation, ToolPolicyFailure,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderProfileStorageStatus {
    NotConfigured,
    Ready,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderProfileStatus {
    AwaitingConnectionTest,
    Ready,
    Disabled,
}

impl ProviderProfileStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::AwaitingConnectionTest => "Aguardando teste",
            Self::Ready => "Pronto",
            Self::Disabled => "Desativado",
        }
    }
}

/// Safe presentation contract for a saved provider profile.
///
/// Deliberately excludes endpoint, credential reference, timeout and any
/// secret material. Desktop views consume this DTO rather than domain objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderProfileSummary {
    /// Opaque local profile ID. It is not a credential or provider secret.
    pub profile_id: String,
    pub display_name: String,
    pub provider_id: String,
    pub model_id: String,
    pub status: ProviderProfileStatus,
}

impl From<ProviderProfile> for ProviderProfileSummary {
    fn from(profile: ProviderProfile) -> Self {
        let status = match profile.state() {
            ProviderProfileState::AwaitingConnectionTest => {
                ProviderProfileStatus::AwaitingConnectionTest
            }
            ProviderProfileState::Ready => ProviderProfileStatus::Ready,
            ProviderProfileState::Disabled => ProviderProfileStatus::Disabled,
        };

        Self {
            profile_id: profile.id().as_str().to_owned(),
            display_name: profile.display_name().to_owned(),
            provider_id: profile.key().provider_id().as_str().to_owned(),
            model_id: profile.key().model_id().as_str().to_owned(),
            status,
        }
    }
}

/// Shared, serialized access to the provider-profile repository.
///
/// The synchronous repository is never accessed from GPUI rendering. Callers
/// must dispatch these operations from an application worker before updating UI.
#[derive(Clone)]
pub struct ProviderProfileRepositoryHandle {
    repository: Arc<Mutex<Box<dyn ProviderProfileRepository>>>,
}

impl std::fmt::Debug for ProviderProfileRepositoryHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProviderProfileRepositoryHandle([configured])")
    }
}

impl ProviderProfileRepositoryHandle {
    pub fn new<R>(repository: R) -> Self
    where
        R: ProviderProfileRepository + 'static,
    {
        Self {
            repository: Arc::new(Mutex::new(Box::new(repository))),
        }
    }

    fn lock(
        &self,
    ) -> Result<MutexGuard<'_, Box<dyn ProviderProfileRepository>>, RepositoryFailure> {
        self.repository
            .lock()
            .map_err(|_| RepositoryFailure::Unavailable)
    }

    /// Validates a profile against the approved catalog and provider adapter
    /// before any repository write. This is synchronous local work and must be
    /// dispatched by an application worker, never from the GPUI render thread.
    pub fn configure_profile<A, S>(
        &self,
        catalog: &SupportedModelCatalog,
        adapter: &A,
        secret_store: &S,
        draft: ProviderProfileDraft,
    ) -> Result<ProviderProfile, ProviderSetupError>
    where
        A: ProviderConfigurationAdapter + ?Sized,
        S: ProviderSecretStore,
    {
        let mut repository = self.lock().map_err(ProviderSetupError::from)?;
        ProviderSetupService::new(catalog, adapter, secret_store, repository.as_mut())
            .configure(draft)
    }

    pub fn find_by_id(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<ProviderProfile>, RepositoryFailure> {
        self.lock()?.find_by_id(profile_id)
    }

    pub fn list_profiles(&self) -> Result<Vec<ProviderProfile>, RepositoryFailure> {
        self.lock()?.list_profiles()
    }

    /// Returns presentation-safe metadata without endpoint or credential references.
    pub fn list_profile_summaries(&self) -> Result<Vec<ProviderProfileSummary>, RepositoryFailure> {
        let profiles = self.lock()?.list_profiles()?;
        Ok(profiles
            .into_iter()
            .map(ProviderProfileSummary::from)
            .collect())
    }

    /// Edit a profile while preserving its immutable ID. The resulting profile
    /// is always pending and the repository invalidates all prior evidence.
    pub fn edit_profile<A, S>(
        &self,
        catalog: &SupportedModelCatalog,
        adapter: &A,
        secret_store: &S,
        profile_id: &ProfileId,
        draft: ProviderProfileDraft,
    ) -> Result<ProviderProfile, ProviderSetupError>
    where
        A: ProviderConfigurationAdapter + ?Sized,
        S: ProviderSecretStore,
    {
        let mut repository = self.lock().map_err(ProviderSetupError::from)?;
        ProviderSetupService::new(catalog, adapter, secret_store, repository.as_mut())
            .edit(profile_id, draft)
    }

    /// Persists a connection attestation only when it belongs to the current
    /// profile revision. The repository performs the state and evidence write
    /// in one transaction.
    pub fn persist_connection_evidence_and_mark_ready(
        &self,
        profile_id: &ProfileId,
        evidence: &ProviderConnectionEvidence,
    ) -> Result<bool, RepositoryFailure> {
        self.lock()?
            .persist_connection_evidence_and_mark_ready(profile_id, evidence)
    }

    pub fn connection_evidence(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<PersistedConnectionEvidence>, RepositoryFailure> {
        self.lock()?.connection_evidence(profile_id)
    }

    pub fn set_disabled(&self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
        self.lock()?.set_disabled(profile_id)
    }

    /// Parses a UI-supplied opaque identifier before disabling a pending profile.
    pub fn set_disabled_by_id(&self, profile_id: &str) -> Result<bool, RepositoryFailure> {
        let profile_id = ProfileId::new(profile_id).map_err(|_| RepositoryFailure::InvalidState)?;
        self.set_disabled(&profile_id)
    }

    pub fn delete(&self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
        self.lock()?.delete(profile_id)
    }

    /// Removes profile metadata only; credential revocation remains a separate operation.
    pub fn delete_by_id(&self, profile_id: &str) -> Result<bool, RepositoryFailure> {
        let profile_id = ProfileId::new(profile_id).map_err(|_| RepositoryFailure::InvalidState)?;
        self.delete(&profile_id)
    }
}

/// Capability status exposed by the application presentation contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderCapabilityStatus {
    Unknown,
    Supported,
    Unsupported,
}

impl From<CapabilityStatus> for ProviderCapabilityStatus {
    fn from(value: CapabilityStatus) -> Self {
        match value {
            CapabilityStatus::Unknown => Self::Unknown,
            CapabilityStatus::Supported => Self::Supported,
            CapabilityStatus::Unsupported => Self::Unsupported,
        }
    }
}

/// Presentation-safe candidate returned by explicit provider discovery.
/// Domain descriptors and endpoint values remain encapsulated in Application.
#[derive(Debug, Clone)]
pub struct ProviderModelCandidate {
    descriptor: ProviderModelDescriptor,
    endpoint: ProviderEndpoint,
}

impl ProviderModelCandidate {
    fn new(descriptor: ProviderModelDescriptor, endpoint: ProviderEndpoint) -> Self {
        Self {
            descriptor,
            endpoint,
        }
    }

    pub fn provider_id(&self) -> &str {
        self.descriptor.key().provider_id().as_str()
    }

    pub fn model_id(&self) -> &str {
        self.descriptor.key().model_id().as_str()
    }

    pub fn api_revision(&self) -> &str {
        self.descriptor.api_revision()
    }

    pub fn model_digest(&self) -> Option<&str> {
        self.descriptor.model_digest()
    }

    pub fn tool_calling(&self) -> ProviderCapabilityStatus {
        self.descriptor.capabilities().tool_calling.into()
    }

    pub fn multimodal_input(&self) -> ProviderCapabilityStatus {
        self.descriptor.capabilities().multimodal_input.into()
    }
}

/// Serviços de provider disponíveis depois de uma descoberta explícita.
#[derive(Clone)]
pub struct ProviderGatewayRuntime {
    discovery: Arc<dyn ProviderModelDiscoveryAdapter>,
    configuration: Arc<dyn ProviderConfigurationAdapter>,
    connection: Arc<dyn ProviderConnectionAdapter>,
    catalog: Arc<Mutex<SupportedModelCatalog>>,
}

impl std::fmt::Debug for ProviderGatewayRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProviderGatewayRuntime([configured])")
    }
}

struct NoSecretStore;

impl ProviderSecretStore for NoSecretStore {
    fn contains(
        &self,
        _reference: &capri_domain::SecretReference,
    ) -> Result<bool, SecretStoreFailure> {
        Ok(false)
    }

    fn store(
        &self,
        _reference: &capri_domain::SecretReference,
        _secret: &[u8],
    ) -> Result<(), SecretStoreFailure> {
        Err(SecretStoreFailure::Unavailable)
    }

    fn with_secret<R, F>(
        &self,
        _reference: &capri_domain::SecretReference,
        _consume: F,
    ) -> Result<R, SecretStoreFailure>
    where
        F: FnOnce(&[u8]) -> R,
    {
        Err(SecretStoreFailure::Unavailable)
    }

    fn delete(&self, _reference: &capri_domain::SecretReference) -> Result<(), SecretStoreFailure> {
        Ok(())
    }
}

impl ProviderGatewayRuntime {
    pub fn new(
        discovery: Arc<dyn ProviderModelDiscoveryAdapter>,
        configuration: Arc<dyn ProviderConfigurationAdapter>,
        connection: Arc<dyn ProviderConnectionAdapter>,
    ) -> Self {
        Self {
            discovery,
            configuration,
            connection,
            catalog: Arc::new(Mutex::new(SupportedModelCatalog::default())),
        }
    }

    /// Executa a descoberta somente quando o usuário a solicita.
    /// O snapshot substitui o catálogo anterior de forma atômica.
    pub fn discover_models_at(
        &self,
        endpoint: &str,
        timeout: Duration,
    ) -> Result<Vec<ProviderModelCandidate>, ProviderFailure> {
        let endpoint = ProviderEndpoint::parse(endpoint.to_owned())
            .map_err(|_| ProviderFailure::new(ProviderFailureKind::Validation, false))?;
        self.discover_models(&endpoint, timeout)
    }

    pub fn discover_models(
        &self,
        endpoint: &ProviderEndpoint,
        timeout: Duration,
    ) -> Result<Vec<ProviderModelCandidate>, ProviderFailure> {
        let provider_id = self.discovery.provider_id();
        if provider_id != self.configuration.provider_id()
            || provider_id != self.connection.provider_id()
        {
            return Err(ProviderFailure::new(ProviderFailureKind::Validation, false));
        }

        let descriptors = self.discovery.discover_models(endpoint, timeout)?;
        let mut catalog = SupportedModelCatalog::default();
        for descriptor in &descriptors {
            catalog.insert(descriptor.clone()).map_err(
                |CatalogError::DuplicateProviderModel| {
                    ProviderFailure::new(ProviderFailureKind::Validation, false)
                },
            )?;
        }

        let mut current = self
            .catalog
            .lock()
            .map_err(|_| ProviderFailure::new(ProviderFailureKind::Internal, false))?;
        *current = catalog;
        Ok(descriptors
            .into_iter()
            .map(|descriptor| ProviderModelCandidate::new(descriptor, endpoint.clone()))
            .collect())
    }

    /// Validates and persists an explicitly selected discovery candidate.
    /// The profile remains AwaitingConnectionTest and no credential is stored here.
    pub fn configure_candidate(
        &self,
        repository: &ProviderProfileRepositoryHandle,
        candidate: &ProviderModelCandidate,
        profile_id: &str,
        display_name: String,
        request_timeout_seconds: u16,
    ) -> Result<ProviderProfile, ProviderSetupError> {
        let id = ProfileId::new(profile_id.to_owned())
            .map_err(|_| ProviderSetupError::InvalidConfiguration)?;
        let draft = ProviderProfileDraft {
            id,
            display_name,
            key: candidate.descriptor.key().clone(),
            model_digest: candidate.descriptor.model_digest().map(str::to_owned),
            endpoint: candidate.endpoint.clone(),
            secret_reference: None,
            request_timeout_seconds,
        };
        self.configure_profile(repository, draft)
    }

    /// Valida e persiste metadados; o perfil continua aguardando teste de conexão.
    pub fn configure_profile(
        &self,
        repository: &ProviderProfileRepositoryHandle,
        draft: ProviderProfileDraft,
    ) -> Result<ProviderProfile, ProviderSetupError> {
        let catalog = self
            .catalog
            .lock()
            .map_err(|_| ProviderSetupError::RepositoryUnavailable)?
            .clone();
        repository.configure_profile(&catalog, self.configuration.as_ref(), &NoSecretStore, draft)
    }

    /// Renames or changes the configuration of an existing profile after
    /// rediscovery and full adapter/catalog validation. The profile ID is fixed.
    pub fn edit_profile(
        &self,
        repository: &ProviderProfileRepositoryHandle,
        profile_id: &str,
        candidate: &ProviderModelCandidate,
        display_name: String,
    ) -> Result<ProviderProfile, ProviderSetupError> {
        let id = ProfileId::new(profile_id.to_owned())
            .map_err(|_| ProviderSetupError::InvalidConfiguration)?;
        let existing = repository
            .find_by_id(&id)
            .map_err(|_| ProviderSetupError::RepositoryUnavailable)?
            .ok_or(ProviderSetupError::RepositoryConflict)?;
        let draft = ProviderProfileDraft {
            id: id.clone(),
            display_name,
            key: candidate.descriptor.key().clone(),
            model_digest: candidate.descriptor.model_digest().map(str::to_owned),
            endpoint: candidate.endpoint.clone(),
            secret_reference: existing.secret_reference().cloned(),
            request_timeout_seconds: existing.request_timeout_seconds(),
        };
        let catalog = self
            .catalog
            .lock()
            .map_err(|_| ProviderSetupError::RepositoryUnavailable)?
            .clone();
        repository
            .edit_profile(
                &catalog,
                self.configuration.as_ref(),
                &NoSecretStore,
                &id,
                draft,
            )
            .map_err(|error| match error {
                ProviderSetupError::RepositoryUnavailable
                | ProviderSetupError::RepositoryReadFailed
                | ProviderSetupError::RepositoryWriteFailed
                | ProviderSetupError::RepositoryCorruptData
                | ProviderSetupError::RepositoryInvalidState
                | ProviderSetupError::RepositoryConflict => error,
                _ => ProviderSetupError::InvalidConfiguration,
            })
    }

    /// Testa endpoint e modelo sem enviar mensagens de conversa nem ativar perfil.
    pub fn test_connection(
        &self,
        repository: &ProviderProfileRepositoryHandle,
        profile_id: &str,
        cancellation: &ProviderCancellation,
    ) -> Result<ProviderConnectionEvidence, ConnectionTestError> {
        let profile_id = ProfileId::new(profile_id.to_owned())
            .map_err(|_| ConnectionTestError::ProfileNotFound)?;
        let profile = repository
            .find_by_id(&profile_id)
            .map_err(|_| ConnectionTestError::RepositoryUnavailable)?
            .ok_or(ConnectionTestError::ProfileNotFound)?;
        let catalog = self
            .catalog
            .lock()
            .map_err(|_| ConnectionTestError::RepositoryUnavailable)?
            .clone();
        let service =
            ProviderConnectionTestService::new(&catalog, self.connection.as_ref(), &NoSecretStore);
        let evidence = service.test_connection(&profile, cancellation)?;
        let persisted = repository
            .persist_connection_evidence_and_mark_ready(&profile_id, &evidence)
            .map_err(|_| ConnectionTestError::RepositoryUnavailable)?;
        if !persisted {
            return Err(ConnectionTestError::DescriptorMismatch);
        }
        Ok(evidence)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentRunStartFailure {
    StorageUnavailable,
    ExecutorUnavailable,
    InvalidProfile,
    ProviderRepository(RepositoryFailure),
    InvalidTask,
    InvalidBudget,
    TaskGraph(TaskGraphFailure),
    Session(OrchestrationSessionFailure),
    Policy(ToolPolicyFailure),
    DefinitionStore(AgentRunDefinitionFailure),
}

#[derive(Clone)]
pub struct ApplicationRuntime {
    identity: ProductIdentity,
    profile_repository: Option<ProviderProfileRepositoryHandle>,
    provider_gateway: Option<ProviderGatewayRuntime>,
    profile_storage_status: ProviderProfileStorageStatus,
    conversation_repository: Option<ConversationRepositoryHandle>,
    conversation_storage_status: ConversationStorageStatus,
    chat_generation_adapter: Option<Arc<dyn ChatGenerationAdapter>>,
    tool_dispatcher: Option<Arc<ToolDispatcher>>,
    skill_service: Option<SkillService>,
    orchestration_session: Option<agent_orchestration::OrchestrationSessionHandle>,
    orchestration_audit_sink: Option<Arc<dyn TaskAuditSink>>,
    orchestration_checkpoint_store: Option<Arc<dyn TaskCheckpointStore>>,
    agent_run_definition_store: Option<Arc<dyn AgentRunDefinitionStore>>,
    agent_run_recovery_notice: Option<String>,
    agent_run_restored: bool,
    agent_task_executor: Option<Arc<AgentTaskExecutor>>,
    orchestration_runner: Option<AgentOrchestrationRunner>,
    mcp_server_registry: Option<mcp_servers::McpServerRegistryService>,
    mcp_tool_catalog: Option<mcp_catalog::McpToolCatalogService>,
    mcp_discovery: Option<mcp_discovery::McpDiscoveryService>,
    browser_launch_service: Option<browser::BrowserLaunchService>,
    desktop_observation_service: Option<computer_use::DesktopObservationService>,
    desktop_ocr_observation_service: Option<computer_use::DesktopOcrObservationService>,
}

impl std::fmt::Debug for ApplicationRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApplicationRuntime")
            .field("identity", &self.identity)
            .field(
                "provider_profile_storage_status",
                &self.profile_storage_status,
            )
            .field(
                "conversation_storage_status",
                &self.conversation_storage_status,
            )
            .field(
                "provider_repository_configured",
                &self.profile_repository.is_some(),
            )
            .field(
                "provider_gateway_configured",
                &self.provider_gateway.is_some(),
            )
            .field(
                "conversation_repository_configured",
                &self.conversation_repository.is_some(),
            )
            .field(
                "chat_generation_configured",
                &self.chat_generation_adapter.is_some(),
            )
            .field(
                "tool_dispatcher_configured",
                &self.tool_dispatcher.is_some(),
            )
            .field("skill_service_configured", &self.skill_service.is_some())
            .field(
                "agent_run_definition_store_configured",
                &self.agent_run_definition_store.is_some(),
            )
            .field("agent_run_restored", &self.agent_run_restored)
            .field(
                "mcp_server_registry_configured",
                &self.mcp_server_registry.is_some(),
            )
            .field(
                "mcp_tool_catalog_configured",
                &self.mcp_tool_catalog.is_some(),
            )
            .field("mcp_discovery_configured", &self.mcp_discovery.is_some())
            .field(
                "browser_launch_configured",
                &self.browser_launch_service.is_some(),
            )
            .field(
                "desktop_observation_configured",
                &self.desktop_observation_service.is_some(),
            )
            .field(
                "desktop_local_ocr_configured",
                &self.desktop_ocr_observation_service.is_some(),
            )
            .field(
                "orchestration_session_configured",
                &self.orchestration_session.is_some(),
            )
            .finish()
    }
}

impl ApplicationRuntime {
    /// Creates a pure runtime with external I/O and storage not yet composed.
    pub const fn start() -> Self {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: None,
            provider_gateway: None,
            profile_storage_status: ProviderProfileStorageStatus::NotConfigured,
            conversation_repository: None,
            conversation_storage_status: ConversationStorageStatus::NotConfigured,
            chat_generation_adapter: None,
            tool_dispatcher: None,
            skill_service: None,
            orchestration_session: None,
            orchestration_audit_sink: None,
            orchestration_checkpoint_store: None,
            agent_run_definition_store: None,
            agent_run_recovery_notice: None,
            agent_run_restored: false,
            agent_task_executor: None,
            orchestration_runner: None,
            mcp_server_registry: None,
            mcp_tool_catalog: None,
            mcp_discovery: None,
            browser_launch_service: None,
            desktop_observation_service: None,
            desktop_ocr_observation_service: None,
        }
    }

    pub fn with_provider_profile_repository<R>(repository: R) -> Self
    where
        R: ProviderProfileRepository + 'static,
    {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: Some(ProviderProfileRepositoryHandle::new(repository)),
            provider_gateway: None,
            profile_storage_status: ProviderProfileStorageStatus::Ready,
            conversation_repository: None,
            conversation_storage_status: ConversationStorageStatus::NotConfigured,
            chat_generation_adapter: None,
            tool_dispatcher: None,
            skill_service: None,
            orchestration_session: None,
            orchestration_audit_sink: None,
            orchestration_checkpoint_store: None,
            agent_run_definition_store: None,
            agent_run_recovery_notice: None,
            agent_run_restored: false,
            agent_task_executor: None,
            orchestration_runner: None,
            mcp_server_registry: None,
            mcp_tool_catalog: None,
            mcp_discovery: None,
            browser_launch_service: None,
            desktop_observation_service: None,
            desktop_ocr_observation_service: None,
        }
    }

    /// Records a fail-closed provider storage startup failure without creating a fallback.
    pub const fn with_provider_profile_storage_unavailable() -> Self {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: None,
            provider_gateway: None,
            profile_storage_status: ProviderProfileStorageStatus::Unavailable,
            conversation_repository: None,
            conversation_storage_status: ConversationStorageStatus::Unavailable,
            chat_generation_adapter: None,
            tool_dispatcher: None,
            skill_service: None,
            orchestration_session: None,
            orchestration_audit_sink: None,
            orchestration_checkpoint_store: None,
            agent_run_definition_store: None,
            agent_run_recovery_notice: None,
            agent_run_restored: false,
            agent_task_executor: None,
            orchestration_runner: None,
            mcp_server_registry: None,
            mcp_tool_catalog: None,
            mcp_discovery: None,
            browser_launch_service: None,
            desktop_observation_service: None,
            desktop_ocr_observation_service: None,
        }
    }

    pub fn with_provider_gateway<R>(
        repository: R,
        discovery: Arc<dyn ProviderModelDiscoveryAdapter>,
        configuration: Arc<dyn ProviderConfigurationAdapter>,
        connection: Arc<dyn ProviderConnectionAdapter>,
    ) -> Self
    where
        R: ProviderProfileRepository + 'static,
    {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: Some(ProviderProfileRepositoryHandle::new(repository)),
            provider_gateway: Some(ProviderGatewayRuntime::new(
                discovery,
                configuration,
                connection,
            )),
            profile_storage_status: ProviderProfileStorageStatus::Ready,
            conversation_repository: None,
            conversation_storage_status: ConversationStorageStatus::NotConfigured,
            chat_generation_adapter: None,
            tool_dispatcher: None,
            skill_service: None,
            orchestration_session: None,
            orchestration_audit_sink: None,
            orchestration_checkpoint_store: None,
            agent_run_definition_store: None,
            agent_run_recovery_notice: None,
            agent_run_restored: false,
            agent_task_executor: None,
            orchestration_runner: None,
            mcp_server_registry: None,
            mcp_tool_catalog: None,
            mcp_discovery: None,
            browser_launch_service: None,
            desktop_observation_service: None,
            desktop_ocr_observation_service: None,
        }
    }

    pub fn with_provider_gateway_and_conversation_repository<R, C>(
        provider_repository: R,
        conversation_repository: C,
        discovery: Arc<dyn ProviderModelDiscoveryAdapter>,
        configuration: Arc<dyn ProviderConfigurationAdapter>,
        connection: Arc<dyn ProviderConnectionAdapter>,
        chat_generation: Arc<dyn ChatGenerationAdapter>,
    ) -> Self
    where
        R: ProviderProfileRepository + 'static,
        C: conversation::ConversationRepository + 'static,
    {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: Some(ProviderProfileRepositoryHandle::new(provider_repository)),
            provider_gateway: Some(ProviderGatewayRuntime::new(
                discovery,
                configuration,
                connection,
            )),
            profile_storage_status: ProviderProfileStorageStatus::Ready,
            conversation_repository: Some(ConversationRepositoryHandle::new(
                conversation_repository,
            )),
            conversation_storage_status: ConversationStorageStatus::Ready,
            chat_generation_adapter: Some(chat_generation),
            tool_dispatcher: None,
            skill_service: None,
            orchestration_session: None,
            orchestration_audit_sink: None,
            orchestration_checkpoint_store: None,
            agent_run_definition_store: None,
            agent_run_recovery_notice: None,
            agent_run_restored: false,
            agent_task_executor: None,
            orchestration_runner: None,
            mcp_server_registry: None,
            mcp_tool_catalog: None,
            mcp_discovery: None,
            browser_launch_service: None,
            desktop_observation_service: None,
            desktop_ocr_observation_service: None,
        }
    }

    pub fn with_provider_gateway_and_conversation_storage_unavailable<R>(
        provider_repository: R,
        discovery: Arc<dyn ProviderModelDiscoveryAdapter>,
        configuration: Arc<dyn ProviderConfigurationAdapter>,
        connection: Arc<dyn ProviderConnectionAdapter>,
    ) -> Self
    where
        R: ProviderProfileRepository + 'static,
    {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: Some(ProviderProfileRepositoryHandle::new(provider_repository)),
            provider_gateway: Some(ProviderGatewayRuntime::new(
                discovery,
                configuration,
                connection,
            )),
            profile_storage_status: ProviderProfileStorageStatus::Ready,
            conversation_repository: None,
            conversation_storage_status: ConversationStorageStatus::Unavailable,
            chat_generation_adapter: None,
            tool_dispatcher: None,
            skill_service: None,
            orchestration_session: None,
            orchestration_audit_sink: None,
            orchestration_checkpoint_store: None,
            agent_run_definition_store: None,
            agent_run_recovery_notice: None,
            agent_run_restored: false,
            agent_task_executor: None,
            orchestration_runner: None,
            mcp_server_registry: None,
            mcp_tool_catalog: None,
            mcp_discovery: None,
            browser_launch_service: None,
            desktop_observation_service: None,
            desktop_ocr_observation_service: None,
        }
    }

    /// Attaches the local MCP server registry. This service only stores
    /// Disabled/Revoked configuration; it has no transport or activation path.
    pub fn with_mcp_server_registry_store(
        mut self,
        store: Arc<dyn mcp_servers::McpServerRegistryStore>,
    ) -> Self {
        self.mcp_server_registry = Some(mcp_servers::McpServerRegistryService::new(store));
        self
    }

    pub fn mcp_server_registry(&self) -> Option<&mcp_servers::McpServerRegistryService> {
        self.mcp_server_registry.as_ref()
    }

    /// Attaches persistent reviewed tool inventory to the already configured
    /// server registry. If the registry is absent, the catalog remains unavailable.
    pub fn with_mcp_tool_catalog_store(
        mut self,
        store: Arc<dyn mcp_catalog::McpToolCatalogStore>,
    ) -> Self {
        if let Some(servers) = self.mcp_server_registry.clone() {
            self.mcp_tool_catalog = Some(mcp_catalog::McpToolCatalogService::new(store, servers));
        }
        self
    }

    pub fn mcp_tool_catalog(&self) -> Option<&mcp_catalog::McpToolCatalogService> {
        self.mcp_tool_catalog.as_ref()
    }

    /// Attaches the explicit MCP discovery adapter after registry and catalog
    /// persistence have been composed. No discovery runs during composition.
    pub fn with_mcp_discovery_port(
        mut self,
        port: Arc<dyn mcp_discovery::McpDiscoveryPort>,
    ) -> Self {
        if let (Some(registry), Some(catalog)) = (
            self.mcp_server_registry.clone(),
            self.mcp_tool_catalog.clone(),
        ) {
            self.mcp_discovery = Some(mcp_discovery::McpDiscoveryService::new(
                registry, catalog, port,
            ));
        }
        self
    }

    pub fn mcp_discovery(&self) -> Option<&mcp_discovery::McpDiscoveryService> {
        self.mcp_discovery.as_ref()
    }

    /// Attaches the infrastructure adapter for an explicitly requested isolated
    /// browser session. No browser is opened during runtime composition.
    pub fn with_browser_launch_port(mut self, port: Arc<dyn browser::BrowserLaunchPort>) -> Self {
        self.browser_launch_service = Some(browser::BrowserLaunchService::new(port));
        self
    }

    pub fn browser_launch_service(&self) -> Option<&browser::BrowserLaunchService> {
        self.browser_launch_service.as_ref()
    }

    /// Attaches the read-only desktop observation adapter. The runtime gains no input/action API.
    pub fn with_desktop_observation_port(
        mut self,
        port: Arc<dyn computer_use::DesktopObservationPort>,
    ) -> Self {
        self.desktop_observation_service = Some(computer_use::DesktopObservationService::new(port));
        self
    }

    pub fn desktop_observation_service(&self) -> Option<&computer_use::DesktopObservationService> {
        self.desktop_observation_service.as_ref()
    }

    /// Attaches local OCR only when read-only desktop capture has already been composed.
    pub fn with_local_ocr_port_and_audit(
        mut self,
        port: Arc<dyn computer_use::LocalOcrPort>,
        audit: Arc<dyn computer_use::OcrFallbackAuditPort>,
    ) -> Self {
        self.desktop_ocr_observation_service = self
            .desktop_observation_service
            .clone()
            .map(|desktop| computer_use::DesktopOcrObservationService::new(desktop, port, audit));
        self
    }

    pub fn desktop_ocr_observation_service(
        &self,
    ) -> Option<&computer_use::DesktopOcrObservationService> {
        self.desktop_ocr_observation_service.as_ref()
    }

    /// Attaches the backend-enforced tool dispatcher after infrastructure
    /// adapters, policy, approval and audit ports have been composed.
    pub fn with_tool_dispatcher(mut self, dispatcher: ToolDispatcher) -> Self {
        let dispatcher = Arc::new(dispatcher);
        self.skill_service = Some(SkillService::new(Arc::clone(&dispatcher)));
        self.agent_task_executor = self.chat_generation_adapter.as_ref().map(|chat| {
            let gateway: Arc<dyn agent_orchestration::AgentToolGateway> = Arc::new(
                agent_orchestration::DispatcherBackedAgentToolGateway::new(Arc::clone(&dispatcher)),
            );
            Arc::new(AgentTaskExecutor::new(Arc::clone(chat), Some(gateway)))
        });
        self.tool_dispatcher = Some(dispatcher);
        self
    }

    /// Composes the dispatcher and a persistent, fail-closed Skill catalog.
    /// The runtime is not returned when package restoration or validation fails.
    pub fn with_tool_dispatcher_and_skill_catalog_store(
        mut self,
        dispatcher: ToolDispatcher,
        store: Arc<dyn skills::SkillCatalogStore>,
    ) -> Result<Self, skills::SkillServiceFailure> {
        let dispatcher = Arc::new(dispatcher);
        let skill_service = SkillService::new(Arc::clone(&dispatcher)).with_catalog_store(store)?;
        self.skill_service = Some(skill_service);
        self.agent_task_executor = self.chat_generation_adapter.as_ref().map(|chat| {
            let gateway: Arc<dyn agent_orchestration::AgentToolGateway> = Arc::new(
                agent_orchestration::DispatcherBackedAgentToolGateway::new(Arc::clone(&dispatcher)),
            );
            Arc::new(AgentTaskExecutor::new(Arc::clone(chat), Some(gateway)))
        });
        self.tool_dispatcher = Some(dispatcher);
        Ok(self)
    }

    /// Attaches the Infrastructure adapter that reads inert Skill package files.
    /// This keeps filesystem access out of GPUI presentation code.
    pub fn with_skill_package_directory_reader(
        mut self,
        reader: Arc<dyn skills::SkillPackageDirectoryReader>,
    ) -> Self {
        self.skill_service = self
            .skill_service
            .take()
            .map(|service| service.with_package_directory_reader(reader));
        self
    }

    /// Adds an explicit human approval boundary for Skill activation.
    pub fn with_skill_approval_port(
        mut self,
        approval: Arc<dyn skills::SkillApprovalPort>,
    ) -> Self {
        self.skill_service = self
            .skill_service
            .take()
            .map(|service| service.with_approval_port(approval));
        self
    }

    pub fn skill_service(&self) -> Option<&SkillService> {
        self.skill_service.as_ref()
    }

    /// Attaches a live orchestration session for read-only desktop progress projection.
    pub fn with_orchestration_session(
        mut self,
        session: agent_orchestration::OrchestrationSession,
    ) -> Self {
        self.orchestration_session = Some(agent_orchestration::OrchestrationSessionHandle::new(
            session,
        ));
        self
    }

    pub fn with_orchestration_storage(
        mut self,
        audit_sink: Arc<dyn TaskAuditSink>,
        checkpoint_store: Arc<dyn TaskCheckpointStore>,
    ) -> Self {
        self.orchestration_audit_sink = Some(audit_sink);
        self.orchestration_checkpoint_store = Some(checkpoint_store);
        self
    }

    pub fn with_agent_run_definition_store(
        mut self,
        store: Arc<dyn AgentRunDefinitionStore>,
    ) -> Self {
        self.agent_run_definition_store = Some(store);
        self
    }

    /// Restores a persisted run without starting workers or re-granting Agent permissions.
    pub fn restore_agent_run_if_present(&mut self) -> Result<bool, AgentRunStartFailure> {
        let Some(store) = self.agent_run_definition_store.clone() else {
            return Ok(false);
        };
        let Some(definition) = store
            .load_active()
            .map_err(AgentRunStartFailure::DefinitionStore)?
        else {
            return Ok(false);
        };
        let audit_sink = self
            .orchestration_audit_sink
            .clone()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let checkpoint_store = self
            .orchestration_checkpoint_store
            .clone()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;

        // A crash may happen after the active definition is committed but before
        // OrchestrationSession::new has persisted its initial audit event. In that
        // narrow window no worker could have received a start token, so archive the
        // definition instead of leaving a permanently un-restorable active run.
        let latest_audit_sequence =
            audit_sink
                .latest_sequence(definition.run_id())
                .map_err(|error| {
                    AgentRunStartFailure::Session(OrchestrationSessionFailure::Audit(error))
                })?;
        let checkpoint = checkpoint_store
            .load_latest(definition.run_id())
            .map_err(|error| {
                AgentRunStartFailure::Session(OrchestrationSessionFailure::Checkpoint(error))
            })?;
        if latest_audit_sequence == 0 && checkpoint.is_none() {
            let marked_terminal = store
                .mark_terminal(definition.run_id())
                .map_err(AgentRunStartFailure::DefinitionStore)?;
            if !marked_terminal {
                return Err(AgentRunStartFailure::DefinitionStore(
                    AgentRunDefinitionFailure::NotFound,
                ));
            }
            self.agent_run_recovery_notice = Some(
                "Uma execução foi interrompida antes da inicialização do journal. Nenhuma tarefa foi iniciada; o registro foi arquivado e uma nova execução está liberada.".to_owned(),
            );
            return Ok(false);
        }

        let graph = definition.graph().clone();
        let budget = definition.budget();
        let session = OrchestrationSession::restore(
            definition.run_id().to_owned(),
            graph.clone(),
            budget,
            audit_sink,
            checkpoint_store,
        )
        .map_err(AgentRunStartFailure::Session)?;
        let handle = agent_orchestration::OrchestrationSessionHandle::new(session);
        let snapshot = handle.snapshot().map_err(|_| {
            AgentRunStartFailure::Session(OrchestrationSessionFailure::NoRecoveryData)
        })?;
        self.orchestration_session = Some(handle.clone());

        if !snapshot.has_unresolved_tasks() {
            let marked_terminal = store
                .mark_terminal(definition.run_id())
                .map_err(AgentRunStartFailure::DefinitionStore)?;
            if !marked_terminal {
                return Err(AgentRunStartFailure::DefinitionStore(
                    AgentRunDefinitionFailure::NotFound,
                ));
            }
            self.agent_run_recovery_notice = Some(
                "A execução anterior já estava em estado terminal. Ela foi arquivada sem repetir tarefas; uma nova execução está liberada.".to_owned(),
            );
            return Ok(true);
        }

        // Recovery is visible even when the original provider is currently unavailable.
        // The runner and permissions are composed only after an explicit user resume.
        self.agent_run_restored = true;
        self.agent_run_recovery_notice = Some(
            "Uma execução anterior foi recuperada. Nenhuma tarefa foi reiniciada; selecione o perfil original e autorize a retomada para continuar.".to_owned(),
        );
        Ok(true)
    }

    pub fn agent_run_recovery_notice(&self) -> Option<&str> {
        self.agent_run_recovery_notice.as_deref()
    }

    pub const fn agent_run_is_restored(&self) -> bool {
        self.agent_run_restored
    }

    pub fn with_tool_approval_port(
        &self,
        port: Arc<dyn ToolApprovalPort>,
    ) -> Result<(), ToolDispatchFailure> {
        self.tool_dispatcher
            .as_ref()
            .ok_or(ToolDispatchFailure::ExecutorUnavailable)?
            .set_approval_port(port)
            .map_err(ToolDispatchFailure::ApprovalInvalid)
    }

    pub fn set_agent_permissions(
        &self,
        permissions: BTreeSet<ToolPermission>,
    ) -> Result<(), ToolPolicyFailure> {
        self.tool_dispatcher
            .as_ref()
            .ok_or(ToolPolicyFailure::Unavailable)?
            .replace_agent_permissions(permissions)
    }

    /// Starts the original single-task form using the same durable DAG path.
    pub fn start_agent_run(
        &mut self,
        run_id: impl Into<String>,
        objective: impl Into<String>,
        profile_id: &str,
        permissions: BTreeSet<ToolPermission>,
    ) -> Result<(), AgentRunStartFailure> {
        let objective = objective.into();
        let task_id = TaskId::new("task-main").map_err(|_| AgentRunStartFailure::InvalidTask)?;
        let task = TaskDefinition::new(
            task_id,
            None,
            Vec::new(),
            objective.clone(),
            permissions.clone(),
        )
        .map_err(|_| AgentRunStartFailure::InvalidTask)?;
        let graph = TaskGraph::new(vec![task]).map_err(AgentRunStartFailure::TaskGraph)?;
        let budget = TaskBudget::new(0, 1, 1, 300_000, 4096, 16_384)
            .and_then(|budget| budget.with_model_token_budget(8_192))
            .map_err(|_: TaskValueFailure| AgentRunStartFailure::InvalidBudget)?;
        self.start_agent_run_with_graph(run_id, objective, profile_id, permissions, graph, budget)
    }

    /// Starts a bounded, validated task DAG and persists the exact graph for restart recovery.
    pub fn start_agent_run_with_graph(
        &mut self,
        run_id: impl Into<String>,
        objective: impl Into<String>,
        profile_id: &str,
        permissions: BTreeSet<ToolPermission>,
        graph: TaskGraph,
        budget: TaskBudget,
    ) -> Result<(), AgentRunStartFailure> {
        let audit_sink = self
            .orchestration_audit_sink
            .clone()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let checkpoint_store = self
            .orchestration_checkpoint_store
            .clone()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let executor = self
            .agent_task_executor
            .clone()
            .ok_or(AgentRunStartFailure::ExecutorUnavailable)?;
        let repository = self
            .profile_repository
            .as_ref()
            .ok_or(AgentRunStartFailure::InvalidProfile)?;
        let profile_id = ProfileId::new(profile_id.to_owned())
            .map_err(|_| AgentRunStartFailure::InvalidProfile)?;
        let profile = repository
            .find_by_id(&profile_id)
            .map_err(AgentRunStartFailure::ProviderRepository)?
            .filter(|profile| profile.state() == ProviderProfileState::Ready)
            .ok_or(AgentRunStartFailure::InvalidProfile)?;

        let run_id = run_id.into();
        let objective = objective.into();
        let run_store = self
            .agent_run_definition_store
            .clone()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let run_definition = AgentRunDefinition::new_with_graph(
            run_id.clone(),
            objective,
            profile_id.as_str(),
            permissions.clone(),
            budget,
            graph.clone(),
        )
        .map_err(AgentRunStartFailure::DefinitionStore)?;
        run_store
            .create_active(&run_definition)
            .map_err(AgentRunStartFailure::DefinitionStore)?;
        let session = match OrchestrationSession::new(
            run_id.clone(),
            graph.clone(),
            budget,
            audit_sink,
            checkpoint_store,
        ) {
            Ok(session) => session,
            Err(error) => {
                let _ = run_store.mark_terminal(&run_id);
                return Err(AgentRunStartFailure::Session(error));
            }
        };
        let handle = agent_orchestration::OrchestrationSessionHandle::new(session);
        if let Err(error) = handle.refresh_ready() {
            let _ = run_store.mark_terminal(&run_id);
            return Err(AgentRunStartFailure::Session(error));
        }
        if let Err(error) = self.set_agent_permissions(permissions) {
            let _ = run_store.mark_terminal(&run_id);
            return Err(AgentRunStartFailure::Policy(error));
        }
        self.orchestration_runner = Some(AgentOrchestrationRunner::new(
            handle.clone(),
            graph,
            budget,
            profile,
            executor,
        ));
        self.orchestration_session = Some(handle);
        self.agent_run_restored = false;
        self.agent_run_recovery_notice = None;
        Ok(())
    }

    /// Re-enables only the saved delegated permissions after explicit user resume.
    pub fn resume_agent_run(
        &mut self,
        selected_profile_id: &str,
        permissions: BTreeSet<ToolPermission>,
    ) -> Result<(), AgentRunStartFailure> {
        if !self.agent_run_restored {
            return Err(AgentRunStartFailure::StorageUnavailable);
        }
        let definition = self
            .agent_run_definition_store
            .as_ref()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?
            .load_active()
            .map_err(AgentRunStartFailure::DefinitionStore)?
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        if definition.profile_id() != selected_profile_id
            || !permissions.is_subset(definition.permissions())
        {
            return Err(AgentRunStartFailure::InvalidProfile);
        }

        let repository = self
            .profile_repository
            .as_ref()
            .ok_or(AgentRunStartFailure::InvalidProfile)?;
        let profile_id = ProfileId::new(selected_profile_id.to_owned())
            .map_err(|_| AgentRunStartFailure::InvalidProfile)?;
        let profile = repository
            .find_by_id(&profile_id)
            .map_err(AgentRunStartFailure::ProviderRepository)?
            .filter(|profile| profile.state() == ProviderProfileState::Ready)
            .ok_or(AgentRunStartFailure::InvalidProfile)?;
        let executor = self
            .agent_task_executor
            .clone()
            .ok_or(AgentRunStartFailure::ExecutorUnavailable)?;
        let handle = self
            .orchestration_session
            .clone()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let graph = definition.graph().clone();
        let runner =
            AgentOrchestrationRunner::new(handle, graph, definition.budget(), profile, executor);

        self.set_agent_permissions(permissions)
            .map_err(AgentRunStartFailure::Policy)?;
        self.orchestration_runner = Some(runner);
        Ok(())
    }

    /// Records a separate human decision for one task whose approval was pending at restart.
    /// This does not re-enable Agent permissions or start the recovered worker.
    pub fn approve_agent_recovered_task_by_id(
        &self,
        task_id: &str,
    ) -> Result<(), AgentRunStartFailure> {
        if !self.agent_run_restored {
            return Err(AgentRunStartFailure::StorageUnavailable);
        }
        let task_id =
            TaskId::new(task_id.to_owned()).map_err(|_| AgentRunStartFailure::InvalidTask)?;
        let handle = self
            .orchestration_session
            .as_ref()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let snapshot = handle.snapshot().map_err(|_| {
            AgentRunStartFailure::Session(OrchestrationSessionFailure::NoRecoveryData)
        })?;
        if !snapshot
            .task_states
            .iter()
            .any(|task| task.task_id == task_id && task.state == TaskState::WaitingApproval)
        {
            return Err(AgentRunStartFailure::InvalidTask);
        }
        handle
            .approve_recovered_task(&task_id)
            .map_err(AgentRunStartFailure::Session)
    }

    /// Records a separate human denial for one approval pending at restart.
    /// The task becomes Blocked; this neither resumes workers nor grants permissions.
    pub fn deny_agent_recovered_task_by_id(
        &self,
        task_id: &str,
    ) -> Result<(), AgentRunStartFailure> {
        if !self.agent_run_restored {
            return Err(AgentRunStartFailure::StorageUnavailable);
        }
        let task_id =
            TaskId::new(task_id.to_owned()).map_err(|_| AgentRunStartFailure::InvalidTask)?;
        let handle = self
            .orchestration_session
            .as_ref()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let snapshot = handle.snapshot().map_err(|_| {
            AgentRunStartFailure::Session(OrchestrationSessionFailure::NoRecoveryData)
        })?;
        if !snapshot
            .task_states
            .iter()
            .any(|task| task.task_id == task_id && task.state == TaskState::WaitingApproval)
        {
            return Err(AgentRunStartFailure::InvalidTask);
        }
        handle
            .deny_recovered_task(&task_id)
            .map_err(AgentRunStartFailure::Session)
    }

    /// A retry after a process crash/unknown side effect is a separate human decision.
    /// The explicit task ID prevents one approval from silently retrying multiple effects.
    pub fn confirm_agent_task_outcome_unknown_retry(
        &self,
        task_id: &TaskId,
    ) -> Result<(), AgentRunStartFailure> {
        let handle = self
            .orchestration_session
            .as_ref()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let snapshot = handle.snapshot().map_err(|_| {
            AgentRunStartFailure::Session(OrchestrationSessionFailure::NoRecoveryData)
        })?;
        if !snapshot
            .task_states
            .iter()
            .any(|task| &task.task_id == task_id && task.state == TaskState::OutcomeUnknown)
        {
            return Err(AgentRunStartFailure::InvalidTask);
        }

        // A checkpoint is a complete scheduler snapshot. Preserve unresolved side
        // effects for all other tasks; only the explicitly confirmed task becomes retryable.
        let effects = snapshot
            .task_states
            .iter()
            .map(|task| {
                let effect = if &task.task_id == task_id {
                    SideEffectState::NotStarted
                } else {
                    match task.state {
                        TaskState::Succeeded => SideEffectState::Completed,
                        TaskState::Running | TaskState::Cancelling | TaskState::OutcomeUnknown => {
                            SideEffectState::OutcomeUnknown
                        }
                        _ => SideEffectState::NotStarted,
                    }
                };
                (task.task_id.clone(), (effect, RetrySafety::NonIdempotent))
            })
            .collect::<BTreeMap<_, _>>();

        handle
            .confirm_outcome_unknown_retry(task_id, &effects)
            .map_err(AgentRunStartFailure::Session)
    }

    /// Parses a task identifier at the Application boundary for UI callers.
    pub fn confirm_agent_task_outcome_unknown_retry_by_id(
        &self,
        task_id: &str,
    ) -> Result<(), AgentRunStartFailure> {
        let task_id =
            TaskId::new(task_id.to_owned()).map_err(|_| AgentRunStartFailure::InvalidTask)?;
        self.confirm_agent_task_outcome_unknown_retry(&task_id)
    }

    /// Backwards-compatible single-task command. Refuses ambiguous DAGs.
    pub fn confirm_agent_outcome_unknown_retry(&self) -> Result<(), AgentRunStartFailure> {
        let handle = self
            .orchestration_session
            .as_ref()
            .ok_or(AgentRunStartFailure::StorageUnavailable)?;
        let snapshot = handle.snapshot().map_err(|_| {
            AgentRunStartFailure::Session(OrchestrationSessionFailure::NoRecoveryData)
        })?;
        let mut uncertain = snapshot
            .task_states
            .iter()
            .filter(|task| task.state == TaskState::OutcomeUnknown);
        let task_id = uncertain
            .next()
            .map(|task| task.task_id.clone())
            .ok_or(AgentRunStartFailure::InvalidTask)?;
        if uncertain.next().is_some() {
            return Err(AgentRunStartFailure::InvalidTask);
        }
        self.confirm_agent_task_outcome_unknown_retry(&task_id)
    }

    pub fn agent_orchestration_runner(&self) -> Option<AgentOrchestrationRunner> {
        self.orchestration_runner.clone()
    }

    /// Requests cancellation for every task in the active/recovered run.
    /// Running workers remain Cancelling until their executor confirms termination.
    pub fn cancel_agent_run(&self) -> Result<(), AgentRunFailure> {
        self.orchestration_session
            .as_ref()
            .ok_or(AgentRunFailure::InvalidScope)?
            .cancel_run()
            .map_err(AgentRunFailure::Session)
    }

    pub fn run_agent_tasks(&self) -> Result<Vec<AgentTaskResult>, AgentRunFailure> {
        let result = self
            .orchestration_runner
            .as_ref()
            .ok_or(AgentRunFailure::InvalidScope)?
            .run_ready_tasks();
        self.mark_agent_run_terminal_if_safe()?;
        result
    }

    fn mark_agent_run_terminal_if_safe(&self) -> Result<(), AgentRunFailure> {
        let handle = self
            .orchestration_session
            .as_ref()
            .ok_or(AgentRunFailure::InvalidScope)?;
        let snapshot = handle
            .snapshot()
            .map_err(|_| AgentRunFailure::InvalidScope)?;
        let unresolved = snapshot.task_states.iter().any(|task| {
            matches!(
                task.state,
                TaskState::Queued
                    | TaskState::Ready
                    | TaskState::Running
                    | TaskState::WaitingApproval
                    | TaskState::Cancelling
                    | TaskState::OutcomeUnknown
            )
        });
        if !unresolved {
            self.agent_run_definition_store
                .as_ref()
                .ok_or(AgentRunFailure::InvalidScope)?
                .mark_terminal(&snapshot.run_id)
                .map_err(|_| AgentRunFailure::InvalidScope)?;
        }
        Ok(())
    }

    pub fn clear_agent_permissions(&self) -> Result<(), ToolPolicyFailure> {
        self.set_agent_permissions(BTreeSet::new())
    }

    pub fn orchestration_session(
        &self,
    ) -> Option<&agent_orchestration::OrchestrationSessionHandle> {
        self.orchestration_session.as_ref()
    }

    /// Dispatches a model-originated tool invocation through backend policy.
    /// Presentation code cannot choose the principal or bypass approval checks.
    pub fn dispatch_tool(
        &self,
        invocation: ToolInvocation,
        approval_id: Option<&ToolApprovalId>,
        cancellation: &ToolCancellation,
    ) -> Result<capri_domain::tools::ToolValue, ToolDispatchFailure> {
        self.tool_dispatcher
            .as_ref()
            .ok_or(ToolDispatchFailure::ExecutorUnavailable)?
            .dispatch(invocation, approval_id, cancellation)
    }

    pub const fn identity(&self) -> ProductIdentity {
        self.identity
    }

    pub const fn provider_profile_storage_status(&self) -> ProviderProfileStorageStatus {
        self.profile_storage_status
    }

    pub fn provider_profile_repository(&self) -> Option<&ProviderProfileRepositoryHandle> {
        self.profile_repository.as_ref()
    }

    pub fn provider_gateway(&self) -> Option<&ProviderGatewayRuntime> {
        self.provider_gateway.as_ref()
    }

    pub const fn conversation_storage_status(&self) -> ConversationStorageStatus {
        self.conversation_storage_status
    }

    pub fn conversation_repository(&self) -> Option<&ConversationRepositoryHandle> {
        self.conversation_repository.as_ref()
    }

    pub fn conversation_service(&self) -> Option<ConversationService> {
        Some(ConversationService::new(
            self.conversation_repository.clone()?,
            self.chat_generation_adapter.clone()?,
        ))
    }

    pub fn list_conversations(
        &self,
    ) -> Result<Vec<conversation::ConversationSummary>, RepositoryFailure> {
        self.conversation_service()
            .ok_or(RepositoryFailure::Unavailable)?
            .list_conversations()
    }

    pub fn list_conversation_messages(
        &self,
        conversation_id: &str,
    ) -> Result<Vec<conversation::ConversationMessageItem>, RepositoryFailure> {
        self.conversation_service()
            .ok_or(RepositoryFailure::Unavailable)?
            .list_messages(conversation_id)
    }

    /// Resolves an explicit saved profile inside Application so presentation
    /// code never imports or constructs Domain identifiers/entities.
    pub fn send_conversation_message(
        &self,
        conversation_id: &str,
        profile_id: &str,
        content: &str,
        cancellation: &ConversationCancellation,
    ) -> Result<ConversationMessageItem, conversation::ChatGenerationFailure> {
        self.send_conversation_message_with_updates(
            conversation_id,
            profile_id,
            content,
            cancellation,
            &mut |_| {},
        )
    }

    /// Worker-thread send API that reports persisted conversation snapshots.
    pub fn send_conversation_message_with_updates(
        &self,
        conversation_id: &str,
        profile_id: &str,
        content: &str,
        cancellation: &ConversationCancellation,
        on_update: &mut dyn FnMut(ConversationProgressUpdate),
    ) -> Result<ConversationMessageItem, conversation::ChatGenerationFailure> {
        let profile_id = ProfileId::new(profile_id.to_owned())
            .map_err(|_| conversation::ChatGenerationFailure::InvalidProfile)?;
        let profile = self
            .profile_repository
            .as_ref()
            .ok_or(conversation::ChatGenerationFailure::InvalidProfile)?
            .find_by_id(&profile_id)
            .map_err(conversation::ChatGenerationFailure::Persistence)?
            .ok_or(conversation::ChatGenerationFailure::InvalidProfile)?;
        self.conversation_service()
            .ok_or(conversation::ChatGenerationFailure::InvalidProfile)?
            .send_message_with_updates(conversation_id, &profile, content, cancellation, on_update)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_dispatch_is_unavailable_until_backend_dispatcher_is_composed() {
        use capri_domain::tools::{ToolId, ToolValue, ToolVersion};

        let runtime = ApplicationRuntime::start();
        let invocation = ToolInvocation::new(
            ToolId::new("text-metrics").unwrap(),
            ToolVersion::new(1, 0, 0),
            None,
            ToolValue::Null,
        )
        .unwrap();

        assert_eq!(
            runtime.dispatch_tool(invocation, None, &ToolCancellation::new()),
            Err(ToolDispatchFailure::ExecutorUnavailable)
        );
    }

    struct RuntimeToolExecutor;

    impl tools::ToolExecutor for RuntimeToolExecutor {
        fn execute(
            &self,
            _manifest: &capri_domain::tools::ToolManifest,
            _invocation: &ToolInvocation,
            _cancellation: &ToolCancellation,
        ) -> Result<capri_domain::tools::ToolValue, tools::ToolExecutionFailure> {
            Ok(capri_domain::tools::ToolValue::Boolean(true))
        }
    }

    struct RuntimeAudit;

    impl tools::ToolAuditSink for RuntimeAudit {
        fn record(&self, _event: tools::ToolAuditEvent) -> Result<(), tools::ToolAuditFailure> {
            Ok(())
        }
    }

    #[derive(Default)]
    struct RuntimeTaskAudit(std::sync::Mutex<Vec<agent_orchestration::TaskStateTransitionEvent>>);

    impl TaskAuditSink for RuntimeTaskAudit {
        fn append_events(
            &self,
            _run_id: &str,
            events: &[agent_orchestration::TaskStateTransitionEvent],
        ) -> Result<(), agent_orchestration::TaskAuditFailure> {
            let mut stored = self.0.lock().unwrap();
            let first_expected = stored.last().map_or(1, |event| event.sequence + 1);
            for (offset, event) in events.iter().enumerate() {
                let expected = first_expected
                    .checked_add(
                        u64::try_from(offset)
                            .map_err(|_| agent_orchestration::TaskAuditFailure::CorruptData)?,
                    )
                    .ok_or(agent_orchestration::TaskAuditFailure::CorruptData)?;
                if event.sequence != expected {
                    return Err(agent_orchestration::TaskAuditFailure::StaleSequence);
                }
            }
            stored.extend_from_slice(events);
            Ok(())
        }

        fn load_events_after(
            &self,
            _run_id: &str,
            sequence: u64,
        ) -> Result<
            Vec<agent_orchestration::TaskStateTransitionEvent>,
            agent_orchestration::TaskAuditFailure,
        > {
            Ok(self
                .0
                .lock()
                .map_err(|_| agent_orchestration::TaskAuditFailure::Unavailable)?
                .iter()
                .filter(|event| event.sequence > sequence)
                .cloned()
                .collect())
        }

        fn latest_sequence(
            &self,
            _run_id: &str,
        ) -> Result<u64, agent_orchestration::TaskAuditFailure> {
            Ok(self
                .0
                .lock()
                .map_err(|_| agent_orchestration::TaskAuditFailure::Unavailable)?
                .last()
                .map_or(0, |event| event.sequence))
        }
    }

    struct EmptyRuntimeCheckpointStore;

    impl TaskCheckpointStore for EmptyRuntimeCheckpointStore {
        fn save_checkpoint(
            &self,
            _checkpoint: &agent_orchestration::TaskCheckpoint,
        ) -> Result<(), agent_orchestration::CheckpointFailure> {
            Err(agent_orchestration::CheckpointFailure::Unavailable)
        }

        fn load_latest(
            &self,
            _run_id: &str,
        ) -> Result<
            Option<agent_orchestration::TaskCheckpoint>,
            agent_orchestration::CheckpointFailure,
        > {
            Ok(None)
        }
    }

    #[derive(Default)]
    struct MemoryRuntimeCheckpointStore(
        std::sync::Mutex<Option<agent_orchestration::TaskCheckpoint>>,
    );

    impl TaskCheckpointStore for MemoryRuntimeCheckpointStore {
        fn save_checkpoint(
            &self,
            checkpoint: &agent_orchestration::TaskCheckpoint,
        ) -> Result<(), agent_orchestration::CheckpointFailure> {
            let mut stored = self
                .0
                .lock()
                .map_err(|_| agent_orchestration::CheckpointFailure::Unavailable)?;
            if stored
                .as_ref()
                .is_some_and(|previous| previous.sequence() >= checkpoint.sequence())
            {
                return Err(agent_orchestration::CheckpointFailure::StaleSequence);
            }
            *stored = Some(checkpoint.clone());
            Ok(())
        }

        fn load_latest(
            &self,
            _run_id: &str,
        ) -> Result<
            Option<agent_orchestration::TaskCheckpoint>,
            agent_orchestration::CheckpointFailure,
        > {
            self.0
                .lock()
                .map(|stored| stored.clone())
                .map_err(|_| agent_orchestration::CheckpointFailure::Unavailable)
        }
    }

    #[derive(Default)]
    struct RuntimeAgentRunDefinitions(std::sync::Mutex<Option<AgentRunDefinition>>);

    impl AgentRunDefinitionStore for RuntimeAgentRunDefinitions {
        fn create_active(
            &self,
            definition: &AgentRunDefinition,
        ) -> Result<(), AgentRunDefinitionFailure> {
            let mut stored = self
                .0
                .lock()
                .map_err(|_| AgentRunDefinitionFailure::Unavailable)?;
            if stored.is_some() {
                return Err(AgentRunDefinitionFailure::AlreadyActive);
            }
            *stored = Some(definition.clone());
            Ok(())
        }

        fn load_active(&self) -> Result<Option<AgentRunDefinition>, AgentRunDefinitionFailure> {
            self.0
                .lock()
                .map(|stored| stored.clone())
                .map_err(|_| AgentRunDefinitionFailure::Unavailable)
        }

        fn mark_terminal(&self, run_id: &str) -> Result<bool, AgentRunDefinitionFailure> {
            let mut stored = self
                .0
                .lock()
                .map_err(|_| AgentRunDefinitionFailure::Unavailable)?;
            if stored
                .as_ref()
                .is_some_and(|definition| definition.run_id() == run_id)
            {
                *stored = None;
                Ok(true)
            } else {
                Ok(false)
            }
        }
    }

    #[test]
    fn application_runtime_cancel_keeps_running_task_active_until_worker_finishes() {
        use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId, TaskState};
        use capri_domain::tools::ToolPermission;
        use std::collections::BTreeSet;

        let task_id = TaskId::new("task-main").unwrap();
        let graph = TaskGraph::new(vec![
            TaskDefinition::new(
                task_id.clone(),
                None,
                Vec::new(),
                "A running task that receives cancellation",
                BTreeSet::<ToolPermission>::new(),
            )
            .unwrap(),
        ])
        .unwrap();
        let budget = TaskBudget::new(0, 1, 2, 60_000, 4096, 16_384).unwrap();
        let audit = std::sync::Arc::new(RuntimeTaskAudit::default());
        let checkpoints = std::sync::Arc::new(EmptyRuntimeCheckpointStore);
        let mut session =
            OrchestrationSession::new("cancel-run-test", graph, budget, audit, checkpoints)
                .unwrap();
        session.refresh_ready().unwrap();
        session.start_task(&task_id).unwrap();

        let runtime = ApplicationRuntime::start().with_orchestration_session(session);
        runtime.cancel_agent_run().unwrap();

        let handle = runtime.orchestration_session().unwrap();
        let cancelling = handle.snapshot().unwrap();
        assert_eq!(cancelling.progress.active_tasks, 1);
        assert_eq!(cancelling.task_states[0].state, TaskState::Cancelling);

        handle.finish_task(&task_id, TaskState::Cancelled).unwrap();
        let finished = handle.snapshot().unwrap();
        assert_eq!(finished.progress.active_tasks, 0);
        assert_eq!(finished.task_states[0].state, TaskState::Cancelled);
    }

    #[test]
    fn unknown_outcome_retry_is_scoped_to_one_task_and_checkpoints_entire_dag() {
        use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId, TaskState};
        use capri_domain::tools::ToolPermission;
        use std::collections::BTreeSet;

        let first = TaskId::new("task-effect-a").unwrap();
        let second = TaskId::new("task-effect-b").unwrap();
        let permissions = BTreeSet::<ToolPermission>::new();
        let graph = TaskGraph::new(vec![
            TaskDefinition::new(
                first.clone(),
                None,
                Vec::new(),
                "First side effect",
                permissions.clone(),
            )
            .unwrap(),
            TaskDefinition::new(
                second.clone(),
                None,
                Vec::new(),
                "Second side effect",
                permissions,
            )
            .unwrap(),
        ])
        .unwrap();
        let budget = TaskBudget::new(0, 2, 4, 60_000, 4096, 16_384).unwrap();
        let audit = std::sync::Arc::new(RuntimeTaskAudit::default());
        let checkpoints = std::sync::Arc::new(MemoryRuntimeCheckpointStore::default());
        let mut session = OrchestrationSession::new(
            "task-scoped-outcome-unknown",
            graph,
            budget,
            audit,
            checkpoints.clone(),
        )
        .unwrap();
        session.refresh_ready().unwrap();
        session.start_task(&first).unwrap();
        session
            .finish_task(&first, TaskState::OutcomeUnknown)
            .unwrap();
        session.start_task(&second).unwrap();
        session
            .finish_task(&second, TaskState::OutcomeUnknown)
            .unwrap();

        let runtime = ApplicationRuntime::start().with_orchestration_session(session);
        assert_eq!(
            runtime.confirm_agent_outcome_unknown_retry(),
            Err(AgentRunStartFailure::InvalidTask)
        );
        assert_eq!(
            runtime.confirm_agent_task_outcome_unknown_retry_by_id(first.as_str()),
            Ok(())
        );

        let snapshot = runtime
            .orchestration_session()
            .and_then(|handle| handle.snapshot().ok())
            .unwrap();
        assert!(
            snapshot
                .task_states
                .iter()
                .any(|task| { task.task_id == first && task.state == TaskState::Ready })
        );
        assert!(
            snapshot
                .task_states
                .iter()
                .any(|task| { task.task_id == second && task.state == TaskState::OutcomeUnknown })
        );

        let checkpoint = checkpoints
            .load_latest("task-scoped-outcome-unknown")
            .unwrap()
            .unwrap();
        assert_eq!(checkpoint.snapshots().len(), 2);
        assert!(checkpoint.snapshots().iter().any(|task| {
            task.task_id == second
                && task.state == TaskState::OutcomeUnknown
                && task.side_effect_state == SideEffectState::OutcomeUnknown
        }));
    }

    #[test]
    fn restore_archives_definition_if_crash_precedes_initial_journal_event() {
        use capri_domain::tasks::TaskBudget;
        use capri_domain::tools::ToolPermission;
        use std::collections::BTreeSet;

        let definitions = std::sync::Arc::new(RuntimeAgentRunDefinitions::default());
        definitions
            .create_active(
                &AgentRunDefinition::new(
                    "orphan-definition",
                    "An execution interrupted before scheduler creation",
                    "profile-not-needed",
                    BTreeSet::<ToolPermission>::new(),
                    TaskBudget::new(0, 1, 1, 60_000, 4096, 16_384).unwrap(),
                )
                .unwrap(),
            )
            .unwrap();

        let mut runtime = ApplicationRuntime::start()
            .with_orchestration_storage(
                std::sync::Arc::new(RuntimeTaskAudit::default()),
                std::sync::Arc::new(EmptyRuntimeCheckpointStore),
            )
            .with_agent_run_definition_store(definitions.clone());

        assert_eq!(runtime.restore_agent_run_if_present(), Ok(false));
        assert!(!runtime.agent_run_is_restored());
        assert!(runtime.orchestration_session().is_none());
        assert!(definitions.load_active().unwrap().is_none());
        assert!(
            runtime
                .agent_run_recovery_notice()
                .unwrap()
                .contains("antes da inicialização do journal")
        );
    }

    #[test]
    fn restore_keeps_unresolved_run_visible_without_provider_or_executor() {
        use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId};
        use capri_domain::tools::ToolPermission;
        use std::collections::BTreeSet;

        let run_id = "pending-run";
        let objective = "Resume a bounded task";
        let permissions = BTreeSet::<ToolPermission>::new();
        let budget = TaskBudget::new(0, 1, 1, 300_000, 4096, 16_384).unwrap();
        let root_id = TaskId::new("task-research").unwrap();
        let child_id = TaskId::new("task-summary").unwrap();
        let graph = TaskGraph::new(vec![
            TaskDefinition::new(
                child_id.clone(),
                None,
                vec![root_id.clone()],
                "Summarize the research task result",
                permissions.clone(),
            )
            .unwrap(),
            TaskDefinition::new(
                root_id.clone(),
                None,
                Vec::new(),
                objective.to_owned(),
                permissions.clone(),
            )
            .unwrap(),
        ])
        .unwrap();
        let audit = std::sync::Arc::new(RuntimeTaskAudit::default());
        let checkpoints = std::sync::Arc::new(EmptyRuntimeCheckpointStore);
        let definitions = std::sync::Arc::new(RuntimeAgentRunDefinitions::default());
        definitions
            .create_active(
                &AgentRunDefinition::new_with_graph(
                    run_id,
                    objective,
                    "profile-to-reselect",
                    permissions,
                    budget,
                    graph.clone(),
                )
                .unwrap(),
            )
            .unwrap();

        let mut interrupted_session =
            OrchestrationSession::new(run_id, graph, budget, audit.clone(), checkpoints.clone())
                .unwrap();
        assert_eq!(
            interrupted_session.refresh_ready().unwrap(),
            vec![root_id.clone()]
        );
        interrupted_session.start_task(&root_id).unwrap();
        interrupted_session.wait_for_approval(&root_id).unwrap();
        drop(interrupted_session);

        let mut runtime = ApplicationRuntime::start()
            .with_orchestration_storage(audit, checkpoints)
            .with_agent_run_definition_store(definitions.clone());

        assert_eq!(runtime.restore_agent_run_if_present(), Ok(true));
        assert!(runtime.agent_run_is_restored());
        assert!(runtime.agent_orchestration_runner().is_none());
        assert!(definitions.load_active().unwrap().is_some());
        let restored_snapshot = runtime
            .orchestration_session()
            .and_then(|handle| handle.snapshot().ok())
            .unwrap();
        assert!(restored_snapshot.has_unresolved_tasks());
        assert_eq!(restored_snapshot.task_states.len(), 2);
        assert!(
            restored_snapshot.task_states.iter().any(|task| {
                task.task_id == root_id && task.state == TaskState::WaitingApproval
            })
        );
        assert_eq!(
            restored_snapshot.waiting_approval_task_ids(),
            vec!["task-research".to_owned()]
        );
        assert!(
            restored_snapshot
                .task_states
                .iter()
                .any(|task| { task.task_id == child_id && task.state == TaskState::Queued })
        );
        assert!(
            runtime
                .agent_run_recovery_notice()
                .unwrap()
                .contains("selecione o perfil original")
        );

        runtime
            .approve_agent_recovered_task_by_id("task-research")
            .expect("a separate human decision should approve only the selected recovered task");
        let approved_snapshot = runtime
            .orchestration_session()
            .and_then(|handle| handle.snapshot().ok())
            .unwrap();
        assert!(
            approved_snapshot
                .task_states
                .iter()
                .any(|task| { task.task_id == root_id && task.state == TaskState::Ready })
        );
        assert!(approved_snapshot.waiting_approval_task_ids().is_empty());
        assert!(
            runtime.agent_orchestration_runner().is_none(),
            "approving a recovered task must not start workers"
        );
        assert!(matches!(
            runtime.approve_agent_recovered_task_by_id("task-research"),
            Err(AgentRunStartFailure::InvalidTask)
        ));
    }

    #[test]
    fn application_runtime_can_deny_a_recovered_task_without_starting_workers() {
        use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId};
        use capri_domain::tools::ToolPermission;
        use std::collections::BTreeSet;

        let run_id = "pending-denial-run";
        let objective = "Review a task that was awaiting approval";
        let permissions = BTreeSet::<ToolPermission>::new();
        let budget = TaskBudget::new(0, 1, 1, 300_000, 4096, 16_384).unwrap();
        let task_id = TaskId::new("task-review").unwrap();
        let graph = TaskGraph::new(vec![
            TaskDefinition::new(
                task_id.clone(),
                None,
                Vec::new(),
                objective.to_owned(),
                permissions.clone(),
            )
            .unwrap(),
        ])
        .unwrap();
        let audit = std::sync::Arc::new(RuntimeTaskAudit::default());
        let checkpoints = std::sync::Arc::new(EmptyRuntimeCheckpointStore);
        let definitions = std::sync::Arc::new(RuntimeAgentRunDefinitions::default());
        definitions
            .create_active(
                &AgentRunDefinition::new_with_graph(
                    run_id,
                    objective,
                    "profile-to-reselect",
                    permissions,
                    budget,
                    graph.clone(),
                )
                .unwrap(),
            )
            .unwrap();

        let mut interrupted_session =
            OrchestrationSession::new(run_id, graph, budget, audit.clone(), checkpoints.clone())
                .unwrap();
        interrupted_session.refresh_ready().unwrap();
        interrupted_session.start_task(&task_id).unwrap();
        interrupted_session.wait_for_approval(&task_id).unwrap();
        drop(interrupted_session);

        let mut runtime = ApplicationRuntime::start()
            .with_orchestration_storage(audit, checkpoints)
            .with_agent_run_definition_store(definitions);
        assert_eq!(runtime.restore_agent_run_if_present(), Ok(true));
        runtime
            .deny_agent_recovered_task_by_id("task-review")
            .expect("the user should be able to deny this recovered approval explicitly");

        let snapshot = runtime
            .orchestration_session()
            .and_then(|handle| handle.snapshot().ok())
            .unwrap();
        assert_eq!(snapshot.task_states[0].state, TaskState::Blocked);
        assert!(snapshot.waiting_approval_task_ids().is_empty());
        assert!(
            runtime.agent_orchestration_runner().is_none(),
            "denying a recovered approval must not start workers"
        );
        assert!(matches!(
            runtime.deny_agent_recovered_task_by_id("task-review"),
            Err(AgentRunStartFailure::InvalidTask)
        ));
    }

    #[test]
    fn restore_archives_a_terminal_run_without_provider_or_worker() {
        use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId, TaskState};
        use capri_domain::tools::ToolPermission;
        use std::collections::BTreeSet;

        let run_id = "completed-run";
        let objective = "Complete a bounded task";
        let permissions = BTreeSet::<ToolPermission>::new();
        let budget = TaskBudget::new(0, 1, 1, 300_000, 4096, 16_384).unwrap();
        let task_id = TaskId::new("task-main").unwrap();
        let graph = TaskGraph::new(vec![
            TaskDefinition::new(
                task_id.clone(),
                None,
                Vec::new(),
                objective.to_owned(),
                permissions.clone(),
            )
            .unwrap(),
        ])
        .unwrap();
        let audit = std::sync::Arc::new(RuntimeTaskAudit::default());
        let checkpoints = std::sync::Arc::new(EmptyRuntimeCheckpointStore);
        let definitions = std::sync::Arc::new(RuntimeAgentRunDefinitions::default());
        definitions
            .create_active(
                &AgentRunDefinition::new(
                    run_id,
                    objective,
                    "profile-no-longer-needed",
                    permissions,
                    budget,
                )
                .unwrap(),
            )
            .unwrap();

        let mut completed_session =
            OrchestrationSession::new(run_id, graph, budget, audit.clone(), checkpoints.clone())
                .unwrap();
        completed_session.refresh_ready().unwrap();
        completed_session.start_task(&task_id).unwrap();
        completed_session
            .finish_task(&task_id, TaskState::Succeeded)
            .unwrap();
        drop(completed_session);

        let mut runtime = ApplicationRuntime::start()
            .with_orchestration_storage(audit, checkpoints)
            .with_agent_run_definition_store(definitions.clone());

        assert_eq!(runtime.restore_agent_run_if_present(), Ok(true));
        assert!(!runtime.agent_run_is_restored());
        assert!(runtime.agent_orchestration_runner().is_none());
        assert!(definitions.load_active().unwrap().is_none());
        assert!(
            runtime
                .agent_run_recovery_notice()
                .unwrap()
                .contains("estado terminal")
        );
    }

    #[test]
    fn application_runtime_dispatches_only_through_composed_backend() {
        use capri_domain::tools::{
            ToolId, ToolManifest, ToolOrigin, ToolPermission, ToolRisk, ToolSchema, ToolValue,
            ToolVersion,
        };
        use std::collections::BTreeSet;

        let manifest = ToolManifest::new(
            ToolId::new("runtime-test").unwrap(),
            ToolVersion::new(1, 0, 0),
            "Runtime composition test",
            ToolOrigin::BuiltIn,
            ToolRisk::ReadOnly,
            BTreeSet::from([ToolPermission::ReadConversation]),
            ToolSchema::String { max_length: 16 },
            ToolSchema::Boolean,
            1_000,
            128,
            128,
            true,
        )
        .unwrap();
        let mut registry = tools::ToolRegistry::new();
        registry.register(manifest).unwrap();

        let policy = tools::ToolPolicyEngine::new();
        policy
            .grant(
                tools::ToolPrincipal::Model,
                ToolPermission::ReadConversation,
            )
            .unwrap();

        let dispatcher = ToolDispatcher::new(
            registry,
            policy,
            tools::ToolApprovalLedger::new(),
            Arc::new(RuntimeToolExecutor),
            Arc::new(RuntimeAudit),
        );
        let runtime = ApplicationRuntime::start().with_tool_dispatcher(dispatcher);
        let invocation = ToolInvocation::new(
            ToolId::new("runtime-test").unwrap(),
            ToolVersion::new(1, 0, 0),
            None,
            ToolValue::String("bounded input".to_owned()),
        )
        .unwrap();

        assert_eq!(
            runtime.dispatch_tool(invocation, None, &ToolCancellation::new()),
            Ok(ToolValue::Boolean(true))
        );
    }

    #[test]
    fn runtime_starts_with_capri_identity_and_storage_unconfigured() {
        let runtime = ApplicationRuntime::start();
        assert_eq!(runtime.identity().name(), "Capri");
        assert_eq!(
            runtime.provider_profile_storage_status(),
            ProviderProfileStorageStatus::NotConfigured
        );
        assert!(runtime.provider_profile_repository().is_none());
        assert!(runtime.orchestration_session().is_none());
    }

    #[test]
    fn unavailable_provider_storage_is_not_exposed_as_a_repository() {
        let runtime = ApplicationRuntime::with_provider_profile_storage_unavailable();
        assert_eq!(
            runtime.provider_profile_storage_status(),
            ProviderProfileStorageStatus::Unavailable
        );
        assert!(runtime.provider_profile_repository().is_none());
    }

    #[test]
    fn profile_summary_contains_only_non_secret_presentation_metadata() {
        use capri_domain::{
            ModelId, ProfileId, ProviderEndpoint, ProviderId, ProviderModelKey, SecretReference,
        };

        let profile = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("summary-profile").unwrap(),
            "Summary sample",
            ProviderModelKey::new(
                ProviderId::new("test-provider").unwrap(),
                ModelId::new("test-model-v1").unwrap(),
            ),
            ProviderEndpoint::parse("https://private.example.com/v1/tenant-token-marker").unwrap(),
            Some(SecretReference::new("capri/test/secret-marker").unwrap()),
            30,
        )
        .unwrap();

        let summary = ProviderProfileSummary::from(profile);

        assert_eq!(summary.profile_id, "summary-profile");
        assert_eq!(summary.display_name, "Summary sample");
        assert_eq!(summary.provider_id, "test-provider");
        assert_eq!(summary.model_id, "test-model-v1");
        assert_eq!(
            summary.status,
            ProviderProfileStatus::AwaitingConnectionTest
        );
        let debug = format!("{summary:?}");
        assert!(!debug.contains("secret-marker"));
        assert!(!debug.contains("private.example.com"));
        assert!(!debug.contains("tenant-token-marker"));
    }
}
