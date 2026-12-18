use super::*;
use capri_application::provider_connection::ProviderConnectionAdapter;
use capri_application::provider_gateway::{
    AdapterValidation, ProviderConfigurationAdapter, ProviderFailure, ProviderFailureKind,
    ProviderModelDiscoveryAdapter,
};
use capri_application::provider_gateway::{
    AuthenticationRequirement, ModelCapabilities, ModelId, ProviderEndpoint, ProviderId,
    ProviderModelDescriptor, ProviderModelKey,
};
use capri_infrastructure::sqlite_provider_profile_repository::SqliteProviderProfileRepository;
use gpui::TestAppContext;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    #[derive(Clone)]
    struct LifecycleTestAdapter {
        provider_id: ProviderId,
        model_digest: String,
    }

    impl LifecycleTestAdapter {
        fn validation(&self) -> AdapterValidation {
            AdapterValidation {
                api_revision: "api-v1".to_owned(),
                model_digest: Some(self.model_digest.clone()),
                capabilities: ModelCapabilities::unknown(),
            }
        }
    }

    impl ProviderModelDiscoveryAdapter for LifecycleTestAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn discover_models(
            &self,
            _endpoint: &ProviderEndpoint,
            _timeout: Duration,
        ) -> Result<Vec<ProviderModelDescriptor>, ProviderFailure> {
            let key = ProviderModelKey::new(
                self.provider_id.clone(),
                ModelId::new("test-model-v1").expect("test model id should be valid"),
            );
            let descriptor = ProviderModelDescriptor::new(
                key,
                "api-v1",
                "https://docs.example.com/ollama",
                "2026-12-17",
                AuthenticationRequirement::None,
                ModelCapabilities::unknown(),
            )
            .and_then(|descriptor| descriptor.with_model_digest(Some(self.model_digest.clone())))
            .map_err(|_| ProviderFailure::new(ProviderFailureKind::Validation, false))?;
            Ok(vec![descriptor])
        }
    }

    impl ProviderConfigurationAdapter for LifecycleTestAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn validate_configuration(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            _timeout: Duration,
        ) -> Result<AdapterValidation, ProviderFailure> {
            Ok(self.validation())
        }
    }

    impl ProviderConnectionAdapter for LifecycleTestAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn check_connection(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            _secret: Option<&[u8]>,
            _deadline: Instant,
            cancellation: &ProviderCancellation,
        ) -> Result<AdapterValidation, ProviderFailure> {
            if cancellation.is_requested() {
                return Err(ProviderFailure::new(ProviderFailureKind::Cancelled, false));
            }
            Ok(self.validation())
        }
    }

    #[gpui::test]
    fn provider_profile_lifecycle_runs_through_gpui_view_and_persistent_runtime(
        cx: &mut TestAppContext,
    ) {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after Unix epoch")
            .as_nanos();
        let database_path = std::env::temp_dir().join(format!(
            "capri-gpui-provider-lifecycle-{}-{nonce}.sqlite3",
            std::process::id()
        ));
        let repository = SqliteProviderProfileRepository::open(&database_path)
            .expect("real file-backed provider repository should open");
        let provider_id = ProviderId::new("ollama").expect("provider id should be valid");
        let adapter = LifecycleTestAdapter {
            provider_id,
            model_digest: format!("sha256:{}", "a".repeat(64)),
        };
        let runtime = ApplicationRuntime::with_provider_gateway(
            repository,
            Arc::new(adapter.clone()),
            Arc::new(adapter.clone()),
            Arc::new(adapter),
        );
        let gateway = runtime
            .provider_gateway()
            .expect("provider gateway should be composed");
        let candidate = gateway
            .discover_models_at("http://127.0.0.1:11434", Duration::from_secs(2))
            .expect("test adapter should discover a model")
            .into_iter()
            .next()
            .expect("one model candidate should be returned");
        let profile_id = CapriRootView::profile_id_for_local_model(
            candidate.model_id(),
            candidate.model_digest(),
        )
        .expect("stable profile id should be generated");

        let runtime_for_view = runtime.clone();
        let (view, cx) = cx.add_window_view(move |_, cx| CapriRootView::new(runtime_for_view, cx));
        cx.simulate_accessibility_activation();

        view.update_in(cx, |view, app| {
            view.active_route = AppRoute::Providers;
            view.provider_model_discovery =
                ProviderModelDiscoveryState::Loaded(vec![candidate.clone()]);
            view.create_local_provider_profile(candidate.clone(), app);
        });
        cx.run_until_parked();

        let repository = runtime
            .provider_profile_repository()
            .expect("profile repository should remain available");
        let created = repository
            .list_profile_summaries()
            .expect("profile inventory should be readable");
        assert_eq!(created.len(), 1);
        assert_eq!(created[0].profile_id, profile_id);
        assert_eq!(
            created[0].status,
            ProviderProfileStatus::AwaitingConnectionTest
        );

        view.update(cx, |view, app| {
            view.test_provider_profile(profile_id.clone(), app);
        });
        cx.run_until_parked();
        let tested = repository
            .list_profile_summaries()
            .expect("tested profile should be readable");
        assert_eq!(tested[0].status, ProviderProfileStatus::Ready);

        view.update(cx, |view, app| {
            view.begin_profile_edit(profile_id.clone(), app);
            view.apply_profile_edit(profile_id.clone(), candidate.clone(), app);
        });
        cx.run_until_parked();
        let edited = repository
            .list_profile_summaries()
            .expect("edited profile should be readable");
        assert_eq!(edited.len(), 1);
        assert_eq!(edited[0].profile_id, profile_id);
        assert_eq!(
            edited[0].status,
            ProviderProfileStatus::AwaitingConnectionTest
        );

        view.update(cx, |view, app| {
            view.test_provider_profile(profile_id.clone(), app);
        });
        cx.run_until_parked();
        let retested = repository
            .list_profile_summaries()
            .expect("retested profile should be readable");
        assert_eq!(retested[0].status, ProviderProfileStatus::Ready);

        view.update(cx, |view, app| {
            view.disable_provider_profile(profile_id.clone(), app);
        });
        cx.run_until_parked();
        let disabled = repository
            .list_profile_summaries()
            .expect("disabled profile should be readable");
        assert_eq!(disabled[0].status, ProviderProfileStatus::Disabled);

        view.update(cx, |view, app| {
            view.request_profile_deletion(profile_id.clone(), app);
            view.confirm_profile_deletion(profile_id.clone(), app);
        });
        cx.run_until_parked();
        assert!(
            repository
                .list_profile_summaries()
                .expect("deleted inventory should be readable")
                .is_empty()
        );

        let reopened = SqliteProviderProfileRepository::open(&database_path)
            .expect("SQLite database should reopen after the full UI lifecycle");
        assert!(
            reopened
                .list_profiles()
                .expect("reopened database should list profiles")
                .is_empty()
        );
        std::fs::remove_file(&database_path)
            .expect("temporary provider lifecycle database should be removed");
    }
