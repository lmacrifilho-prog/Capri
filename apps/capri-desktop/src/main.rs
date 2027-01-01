//! Composition root e entry point do binário desktop Capri.

#![forbid(unsafe_code)]

use capri_application::ApplicationRuntime;
#[cfg(feature = "ci-agent-recovery-smoke")]
use capri_application::agent_orchestration::{
    AgentRunDefinition, AgentRunDefinitionStore, OrchestrationSession,
};
#[cfg(test)]
use capri_application::provider_gateway::ProviderProfileRepository;
#[cfg(windows)]
use capri_application::tools::{ToolAuditSink, ToolPolicyEngine};
#[cfg(feature = "ci-skill-review-smoke")]
use capri_domain::skills::SkillPackage;
#[cfg(feature = "ci-agent-recovery-smoke")]
use capri_domain::tasks::{TaskBudget, TaskDefinition, TaskGraph, TaskId};
#[cfg(feature = "ci-agent-recovery-smoke")]
use capri_domain::tools::ToolPermission;
#[cfg(feature = "ci-agent-recovery-smoke")]
use capri_infrastructure::sqlite_agent_run_store::SqliteAgentRunDefinitionStore;
#[cfg(feature = "ci-agent-recovery-smoke")]
use capri_infrastructure::sqlite_task_audit_sink::SqliteTaskAuditSink;
#[cfg(feature = "ci-agent-recovery-smoke")]
use capri_infrastructure::sqlite_task_checkpoint_store::SqliteTaskCheckpointStore;
#[cfg(feature = "ci-skill-review-smoke")]
use std::collections::BTreeMap;
#[cfg(feature = "ci-agent-recovery-smoke")]
use std::collections::BTreeSet;
#[cfg(any(windows, feature = "ci-agent-recovery-smoke"))]
use std::sync::Arc;

#[cfg(test)]
fn compose_runtime<R, E>(open_repository: impl FnOnce() -> Result<R, E>) -> ApplicationRuntime
where
    R: ProviderProfileRepository + 'static,
{
    match open_repository() {
        Ok(repository) => ApplicationRuntime::with_provider_profile_repository(repository),
        Err(_) => ApplicationRuntime::with_provider_profile_storage_unavailable(),
    }
}

#[cfg(windows)]
fn attach_tool_runtime(runtime: ApplicationRuntime) -> ApplicationRuntime {
    let skill_store =
        match capri_infrastructure::windows_provider_profile_storage::open_default_skill_catalog_store()
        {
            Ok(store) => Arc::new(store),
            Err(_) => return runtime,
        };
    let audit_sink =
        match capri_infrastructure::windows_provider_profile_storage::open_default_tool_audit_sink()
        {
            Ok(sink) => sink,
            Err(_) => return runtime,
        };
    let audit_port: Arc<dyn ToolAuditSink> = Arc::new(audit_sink);

    // No grants are created here: the dispatcher is composed, but policy remains deny-by-default.
    // The persistent catalog restores packages as inactive and fails closed on corrupt storage.
    match capri_infrastructure::builtin_tool_executor::text_metrics_dispatcher(
        ToolPolicyEngine::new(),
        audit_port,
    ) {
        Ok(dispatcher) => runtime
            .clone()
            .with_tool_dispatcher_and_skill_catalog_store(dispatcher, skill_store)
            .map(|runtime| {
                runtime.with_skill_package_directory_reader(Arc::new(
                    capri_infrastructure::skill_package_directory_reader::FileSystemSkillPackageDirectoryReader,
                ))
            })
            .unwrap_or(runtime),
        Err(_) => runtime,
    }
}

#[cfg(windows)]
fn attach_desktop_observation(runtime: ApplicationRuntime) -> ApplicationRuntime {
    let runtime = runtime.with_desktop_observation_port(Arc::new(
        capri_infrastructure::windows_uia_observation::WindowsUiaObservationAdapter::new(),
    ));

    match capri_infrastructure::local_template_ocr::LocalTemplateOcrAdapter::new(2) {
        Ok(adapter) => {
            match capri_infrastructure::windows_provider_profile_storage::open_default_tool_audit_sink() {
                Ok(audit) => runtime.with_local_ocr_port_and_audit(
                    Arc::new(adapter),
                    Arc::new(audit),
                ),
                Err(_) => runtime,
            }
        }
        Err(_) => runtime,
    }
}

#[cfg(windows)]
fn create_application_runtime() -> ApplicationRuntime {
    create_application_runtime_without_browser().with_browser_launch_port(Arc::new(
        capri_infrastructure::browser_webview::WebView2BrowserAdapter,
    ))
}

#[cfg(windows)]
fn create_application_runtime_without_browser() -> ApplicationRuntime {
    let repository =
        match capri_infrastructure::windows_provider_profile_storage::open_default_repository() {
            Ok(repository) => repository,
            Err(_) => {
                return attach_desktop_observation(
                    ApplicationRuntime::with_provider_profile_storage_unavailable(),
                );
            }
        };
    let adapter = std::sync::Arc::new(
        capri_infrastructure::ollama_local_provider_adapter::OllamaLocalProviderAdapter::new(),
    );

    let chat_adapter = Arc::new(
        capri_infrastructure::ollama_chat_generation_adapter::OllamaChatGenerationAdapter::new(),
    );
    let runtime =
        match capri_infrastructure::windows_provider_profile_storage::open_default_conversation_repository() {
            Ok(conversation_repository) => {
                ApplicationRuntime::with_provider_gateway_and_conversation_repository(
                    repository,
                    conversation_repository,
                    adapter.clone(),
                    adapter.clone(),
                    adapter,
                    chat_adapter,
                )
            }
            Err(_) => {
                ApplicationRuntime::with_provider_gateway_and_conversation_storage_unavailable(
                    repository,
                    adapter.clone(),
                    adapter.clone(),
                    adapter,
                )
            }
        };
    let runtime = attach_desktop_observation(runtime);
    let runtime = attach_tool_runtime(runtime);
    let audit_sink =
        match capri_infrastructure::windows_provider_profile_storage::open_default_task_audit_sink()
        {
            Ok(sink) => Arc::new(sink),
            Err(_) => return runtime,
        };
    let checkpoint_store = match capri_infrastructure::windows_provider_profile_storage::open_default_task_checkpoint_store() {
        Ok(store) => Arc::new(store),
        Err(_) => return runtime,
    };
    let run_definition_store =
        match capri_infrastructure::windows_provider_profile_storage::open_default_agent_run_definition_store() {
            Ok(store) => Arc::new(store),
            Err(_) => return runtime,
        };
    let mut runtime = runtime
        .with_orchestration_storage(audit_sink, checkpoint_store)
        .with_agent_run_definition_store(run_definition_store);
    if let Err(error) = runtime.restore_agent_run_if_present() {
        eprintln!(
            "Não foi possível restaurar a execução do agente; ela permanece bloqueada: {error:?}"
        );
    }
    if let Ok(server_store) =
        capri_infrastructure::windows_provider_profile_storage::open_default_mcp_server_registry()
    {
        runtime = runtime.with_mcp_server_registry_store(Arc::new(server_store));
        if let Ok(catalog_store) =
            capri_infrastructure::windows_provider_profile_storage::open_default_mcp_tool_catalog_store()
        {
            runtime = runtime.with_mcp_tool_catalog_store(Arc::new(catalog_store));
            if runtime.mcp_tool_catalog().is_some()
                && let Ok(discovery_adapter) =
                    capri_infrastructure::mcp_streamable_http::TokioMcpStreamableHttpDiscoveryAdapter::new()
            {
                runtime = runtime.with_mcp_discovery_port(Arc::new(discovery_adapter));
            }
        }
    }
    runtime
}

#[cfg(not(windows))]
fn create_application_runtime() -> ApplicationRuntime {
    ApplicationRuntime::with_provider_profile_storage_unavailable()
}

#[cfg(feature = "ci-skill-review-smoke")]
fn seed_ci_skill_review(runtime: &ApplicationRuntime) -> Result<(), String> {
    let service = runtime
        .skill_service()
        .ok_or_else(|| "Skill service is unavailable in the CI capture runtime.".to_owned())?;
    if service.inspect_version("ci-review-smoke", "1.0.0").is_ok() {
        return Ok(());
    }
    let files = BTreeMap::from([(
        "SKILL.md".to_owned(),
        "# CI Skills review fixture\nDeclarative test content; never executed.".to_owned(),
    )]);
    let content_hash = SkillPackage::compute_content_hash(&files);
    let manifest = format!(
        r#"{{"schema_version":1,"id":"ci-review-smoke","version":"1.0.0","name":"CI Review Screenshot","description":"A harmless declarative fixture used only for the Windows CI review screenshot.","author":"Capri CI","license":"MIT","origin":"local","sha256":"{}","capabilities":[{{"tool_id":"text-metrics","tool_version":"1.0.0"}}],"dependencies":[]}}"#,
        content_hash
    );
    service
        .import(&manifest, files)
        .map(|_| ())
        .map_err(|failure| failure.to_string())
}

#[cfg(feature = "ci-agent-recovery-smoke")]
fn create_ci_agent_recovery_runtime() -> Result<ApplicationRuntime, String> {
    let directory = std::env::var_os("CAPRI_CI_AGENT_RECOVERY_DIR")
        .map(std::path::PathBuf::from)
        .ok_or_else(|| "CI recovery fixture directory was not configured.".to_owned())?;
    if directory.exists() {
        std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    }
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;

    let run_id = "ci-agent-recovery-run";
    let task_id = TaskId::new("task-review").map_err(|error| format!("{error:?}"))?;
    let permissions = BTreeSet::<ToolPermission>::new();
    let budget =
        TaskBudget::new(0, 1, 1, 300_000, 4096, 16_384).map_err(|error| format!("{error:?}"))?;
    let task = TaskDefinition::new(
        task_id.clone(),
        None,
        Vec::new(),
        "Review a task recovered after restart",
        permissions.clone(),
    )
    .map_err(|error| format!("{error:?}"))?;
    let graph = TaskGraph::new(vec![task]).map_err(|error| format!("{error:?}"))?;

    let audit = Arc::new(
        SqliteTaskAuditSink::open(directory.join("task-audit.sqlite3"))
            .map_err(|error| format!("Task audit SQLite: {error:?}"))?,
    );
    let checkpoints = Arc::new(
        SqliteTaskCheckpointStore::open(directory.join("task-checkpoints.sqlite3"))
            .map_err(|error| format!("Task checkpoint SQLite: {error:?}"))?,
    );
    let definitions = Arc::new(
        SqliteAgentRunDefinitionStore::open(directory.join("agent-runs.sqlite3"))
            .map_err(|error| format!("Agent run definition SQLite: {error:?}"))?,
    );
    let definition = AgentRunDefinition::new_with_graph(
        run_id,
        "Review a task recovered after restart",
        "ci-profile-to-reselect",
        permissions,
        budget,
        graph.clone(),
    )
    .map_err(|error| format!("Agent run definition: {error:?}"))?;
    definitions
        .create_active(&definition)
        .map_err(|error| format!("Persist active agent run: {error:?}"))?;

    let mut interrupted =
        OrchestrationSession::new(run_id, graph, budget, audit.clone(), checkpoints.clone())
            .map_err(|error| format!("Create interrupted session: {error:?}"))?;
    let ready = interrupted
        .refresh_ready()
        .map_err(|error| format!("Refresh task readiness: {error:?}"))?;
    if ready != vec![task_id.clone()] {
        return Err("CI recovery fixture did not produce exactly one ready task.".to_owned());
    }
    let _cancellation = interrupted
        .start_task(&task_id)
        .map_err(|error| format!("Start interrupted task: {error:?}"))?;
    interrupted
        .wait_for_approval(&task_id)
        .map_err(|error| format!("Persist pending approval: {error:?}"))?;
    drop(interrupted);

    let mut runtime = ApplicationRuntime::start()
        .with_orchestration_storage(audit, checkpoints)
        .with_agent_run_definition_store(definitions);
    if !runtime
        .restore_agent_run_if_present()
        .map_err(|error| format!("Restore CI agent run: {error:?}"))?
    {
        return Err("CI agent recovery fixture did not restore.".to_owned());
    }
    let snapshot = runtime
        .orchestration_session()
        .and_then(|handle| handle.snapshot().ok())
        .ok_or_else(|| "Restored CI agent run has no presentation snapshot.".to_owned())?;
    if snapshot.waiting_approval_task_ids() != vec![task_id.as_str().to_owned()]
        || runtime.agent_orchestration_runner().is_some()
    {
        return Err(
            "Restored CI fixture is not waiting for one human decision without a worker."
                .to_owned(),
        );
    }

    eprintln!(
        "CI M0011 fixture ready: run={run_id}, task={}, state=WaitingApproval, workers=0.",
        task_id.as_str()
    );
    Ok(runtime)
}

#[cfg(all(windows, feature = "ci-mcp-discovery-smoke"))]
fn seed_ci_mcp_discovery_fixture(runtime: &ApplicationRuntime) -> Result<(), String> {
    if runtime.mcp_discovery().is_none() {
        return Err("MCP discovery adapter is not composed in the CI desktop runtime.".to_owned());
    }
    let registry = runtime.mcp_server_registry().ok_or_else(|| {
        "MCP server registry is unavailable in the CI desktop runtime.".to_owned()
    })?;
    let server_id = "ci-mcp-discovery";
    let expected_endpoint = "https://mcp.example.invalid/mcp";
    let server = match registry.get_server_summary(server_id) {
        Ok(Some(server)) => server,
        Ok(None) => registry
            .register_disabled_from_values(server_id, "CI MCP discovery fixture", expected_endpoint)
            .map_err(|error| format!("Could not seed the MCP screenshot fixture: {error:?}"))?,
        Err(error) => {
            return Err(format!(
                "Could not read the MCP screenshot fixture: {error:?}"
            ));
        }
    };
    if server.state != capri_application::mcp_servers::McpServerDisplayState::Disabled
        || server.endpoint != expected_endpoint
    {
        return Err(
            "Existing MCP screenshot fixture is not the expected Disabled endpoint.".to_owned(),
        );
    }
    eprintln!(
        "CI M0012 fixture ready: server={}, state=Disabled, network=not started.",
        server.server_id
    );
    Ok(())
}

#[cfg(all(windows, feature = "ci-browser-session-smoke"))]
fn start_ci_browser_session_smoke(runtime: &ApplicationRuntime) -> Result<(), String> {
    let service = runtime.browser_launch_service().ok_or_else(|| {
        "Browser launch port is not configured in the Windows CI runtime.".to_owned()
    })?;
    service
        .launch_isolated_session("https://example.com/")
        .map_err(|failure| {
            format!("Could not start the isolated WebView2 CI fixture: {failure:?}")
        })?;
    eprintln!(
        "CI M0012 Browser fixture requested: isolated WebView2 session for https://example.com/."
    );
    Ok(())
}

fn main() {
    #[cfg(feature = "ci-agent-recovery-smoke")]
    let runtime = if std::env::var_os("CAPRI_CI_AGENT_RECOVERY_SMOKE").is_some() {
        match create_ci_agent_recovery_runtime() {
            Ok(runtime) => runtime,
            Err(error) => {
                eprintln!("Failed to prepare CI M0011 recovery screenshot: {error}");
                std::process::exit(1);
            }
        }
    } else {
        create_application_runtime()
    };
    #[cfg(not(feature = "ci-agent-recovery-smoke"))]
    let runtime = create_application_runtime();
    #[cfg(all(windows, feature = "ci-mcp-discovery-smoke"))]
    let runtime = if std::env::var_os("CAPRI_CI_MCP_DISCOVERY_SMOKE").is_some() {
        if let Err(error) = seed_ci_mcp_discovery_fixture(&runtime) {
            eprintln!("Failed to prepare CI M0012 MCP discovery screenshot: {error}");
            std::process::exit(1);
        }
        runtime
    } else {
        runtime
    };
    #[cfg(all(windows, feature = "ci-browser-session-smoke"))]
    if std::env::var_os("CAPRI_CI_BROWSER_SESSION_SMOKE").is_some() {
        if let Err(error) = start_ci_browser_session_smoke(&runtime) {
            eprintln!("Failed to start CI M0012 isolated Browser session: {error}");
            std::process::exit(1);
        }
    }
    #[cfg(feature = "ci-agent-recovery-smoke")]
    let recovery_fixture_directory =
        std::env::var_os("CAPRI_CI_AGENT_RECOVERY_DIR").map(std::path::PathBuf::from);
    #[cfg(feature = "ci-skill-review-smoke")]
    if std::env::var_os("CAPRI_CI_SKILL_REVIEW_SMOKE").is_some() {
        if let Err(error) = seed_ci_skill_review(&runtime) {
            eprintln!("Failed to prepare CI Skill review screenshot: {error}");
            std::process::exit(1);
        }
    }
    capri_desktop::run(runtime);
    #[cfg(feature = "ci-agent-recovery-smoke")]
    if let Some(directory) = recovery_fixture_directory {
        let _ = std::fs::remove_dir_all(directory);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_application::ProviderProfileStorageStatus;
    use capri_application::provider_gateway::{
        AdapterValidation, ProviderConfigurationAdapter, ProviderFailure, ProviderProfileDraft,
        ProviderSecretStore, ProviderSetupError, SecretStoreFailure,
    };
    use capri_domain::{
        AuthenticationRequirement, ModelCapabilities, ModelId, ProfileId, ProviderEndpoint,
        ProviderId, ProviderModelDescriptor, ProviderModelKey, ProviderProfileState,
        SecretReference, SupportedModelCatalog,
    };
    use capri_infrastructure::sqlite_provider_profile_repository::SqliteProviderProfileRepository;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    struct StaticProviderAdapter {
        provider_id: ProviderId,
    }

    impl ProviderConfigurationAdapter for StaticProviderAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn validate_configuration(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            _timeout: Duration,
        ) -> Result<AdapterValidation, ProviderFailure> {
            Ok(AdapterValidation {
                api_revision: "api-v1".to_owned(),
                model_digest: None,
                capabilities: ModelCapabilities::unknown(),
            })
        }
    }

    struct NoSecretStore;

    impl ProviderSecretStore for NoSecretStore {
        fn contains(&self, _reference: &SecretReference) -> Result<bool, SecretStoreFailure> {
            Ok(false)
        }

        fn store(
            &self,
            _reference: &SecretReference,
            _secret: &[u8],
        ) -> Result<(), SecretStoreFailure> {
            Err(SecretStoreFailure::Unavailable)
        }

        fn with_secret<R, F>(
            &self,
            _reference: &SecretReference,
            _consume: F,
        ) -> Result<R, SecretStoreFailure>
        where
            F: FnOnce(&[u8]) -> R,
        {
            Err(SecretStoreFailure::Unavailable)
        }

        fn delete(&self, _reference: &SecretReference) -> Result<(), SecretStoreFailure> {
            Ok(())
        }
    }

    fn unique_database_path() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "capri-runtime-provider-profiles-{}-{nonce}.sqlite3",
            std::process::id()
        ))
    }

    struct SetupFixture {
        catalog: SupportedModelCatalog,
        adapter: StaticProviderAdapter,
        secrets: NoSecretStore,
        key: ProviderModelKey,
    }

    fn setup_fixture() -> SetupFixture {
        let provider_id = ProviderId::new("example-provider").unwrap();
        let key = ProviderModelKey::new(
            provider_id.clone(),
            ModelId::new("example-model-v1").unwrap(),
        );
        let descriptor = ProviderModelDescriptor::new(
            key.clone(),
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-17",
            AuthenticationRequirement::None,
            ModelCapabilities::unknown(),
        )
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();

        SetupFixture {
            catalog,
            adapter: StaticProviderAdapter { provider_id },
            secrets: NoSecretStore,
            key,
        }
    }

    fn draft(
        profile_id: &str,
        key: &ProviderModelKey,
        request_timeout_seconds: u16,
    ) -> ProviderProfileDraft {
        ProviderProfileDraft {
            id: ProfileId::new(profile_id).unwrap(),
            display_name: "Runtime integration profile".to_owned(),
            key: key.clone(),
            model_digest: None,
            endpoint: ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            secret_reference: None,
            request_timeout_seconds,
        }
    }

    #[test]
    fn startup_composes_validated_profile_lifecycle_and_reopens_persisted_state() {
        let path = unique_database_path();
        let fixture = setup_fixture();

        let disabled_profile = {
            let runtime = compose_runtime(|| SqliteProviderProfileRepository::open(&path));
            assert_eq!(
                runtime.provider_profile_storage_status(),
                ProviderProfileStorageStatus::Ready
            );

            let repository = runtime
                .provider_profile_repository()
                .expect("a successful storage open must be exposed by the runtime");

            let invalid = repository.configure_profile(
                &fixture.catalog,
                &fixture.adapter,
                &fixture.secrets,
                draft("invalid-timeout", &fixture.key, 0),
            );
            assert_eq!(invalid, Err(ProviderSetupError::InvalidConfiguration));
            assert!(
                repository.list_profiles().unwrap().is_empty(),
                "invalid configuration must not create a persisted profile"
            );

            let saved = repository
                .configure_profile(
                    &fixture.catalog,
                    &fixture.adapter,
                    &fixture.secrets,
                    draft("runtime-profile", &fixture.key, 30),
                )
                .expect("a valid catalogued profile should be saved as pending");
            assert_eq!(saved.state(), ProviderProfileState::AwaitingConnectionTest);
            assert_eq!(
                repository.find_by_id(saved.id()).unwrap(),
                Some(saved.clone())
            );
            assert_eq!(repository.list_profiles().unwrap(), vec![saved.clone()]);
            assert_eq!(
                repository.set_disabled_by_id("invalid!"),
                Err(capri_application::provider_gateway::RepositoryFailure::InvalidState)
            );

            assert!(
                repository.set_disabled_by_id(saved.id().as_str()).unwrap(),
                "a pending profile should transition to Disabled"
            );
            let mut disabled = saved;
            disabled.disable();
            assert_eq!(
                repository.find_by_id(disabled.id()).unwrap(),
                Some(disabled.clone())
            );
            disabled
        };

        {
            let runtime = compose_runtime(|| SqliteProviderProfileRepository::open(&path));
            assert_eq!(
                runtime.provider_profile_storage_status(),
                ProviderProfileStorageStatus::Ready
            );
            let repository = runtime
                .provider_profile_repository()
                .expect("the repository should be composed again after restart");
            assert_eq!(
                repository.find_by_id(disabled_profile.id()).unwrap(),
                Some(disabled_profile.clone())
            );
            assert!(
                repository
                    .delete_by_id(disabled_profile.id().as_str())
                    .unwrap(),
                "the persisted profile should be removable through the runtime handle"
            );
            assert_eq!(repository.find_by_id(disabled_profile.id()).unwrap(), None);
        }

        let reopened = SqliteProviderProfileRepository::open(&path)
            .expect("the database should remain valid after deletion");
        assert!(
            reopened.list_profiles().unwrap().is_empty(),
            "deletion through the runtime handle must survive another database open"
        );
        drop(reopened);
        std::fs::remove_file(path).expect("test database should be removed");
    }

    #[test]
    fn startup_fails_closed_when_profile_storage_cannot_be_opened() {
        let runtime = compose_runtime::<SqliteProviderProfileRepository, _>(|| {
            Err(capri_application::provider_gateway::RepositoryFailure::Unavailable)
        });

        assert_eq!(
            runtime.provider_profile_storage_status(),
            ProviderProfileStorageStatus::Unavailable
        );
        assert!(
            runtime.provider_profile_repository().is_none(),
            "an unavailable repository must never be replaced with a plaintext fallback"
        );
    }
}
