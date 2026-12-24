//! Composition root e entry point do binário desktop Capri.

#![forbid(unsafe_code)]

use capri_application::ApplicationRuntime;
#[cfg(test)]
use capri_application::provider_gateway::ProviderProfileRepository;
#[cfg(windows)]
use capri_application::tools::{ToolAuditSink, ToolPolicyEngine};
#[cfg(feature = "ci-skill-review-smoke")]
use capri_domain::skills::SkillPackage;
#[cfg(feature = "ci-skill-review-smoke")]
use std::collections::BTreeMap;
#[cfg(windows)]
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
fn create_application_runtime() -> ApplicationRuntime {
    let repository =
        match capri_infrastructure::windows_provider_profile_storage::open_default_repository() {
            Ok(repository) => repository,
            Err(_) => return ApplicationRuntime::with_provider_profile_storage_unavailable(),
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

fn main() {
    let runtime = create_application_runtime();
    #[cfg(feature = "ci-skill-review-smoke")]
    if std::env::var_os("CAPRI_CI_SKILL_REVIEW_SMOKE").is_some() {
        if let Err(error) = seed_ci_skill_review(&runtime) {
            eprintln!("Failed to prepare CI Skill review screenshot: {error}");
            std::process::exit(1);
        }
    }
    capri_desktop::run(runtime);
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
