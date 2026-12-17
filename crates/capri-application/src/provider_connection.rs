//! Teste explícito de conexão de um perfil de provider.
//!
//! O serviço não implementa transporte HTTP nem escolhe um provider. Um adapter
//! concreto recebe a credencial somente por empréstimo, um deadline monotônico
//! e um token cooperativo de cancelamento. O resultado nunca ativa o perfil.

use crate::provider_gateway::{
    AdapterValidation, ProviderFailure, ProviderFailureKind, ProviderSecretStore,
    SecretStoreFailure,
};
use capri_domain::{
    AuthenticationRequirement, ModelCapabilities, ProviderEndpoint, ProviderId, ProviderModelKey,
    ProviderProfile, ProviderProfileState, SupportedModelCatalog,
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant, SystemTime};

/// Cancelamento cooperativo. O adapter deve consultá-lo durante o I/O.
#[derive(Debug, Clone, Default)]
pub struct ProviderCancellation {
    requested: Arc<AtomicBool>,
}

impl ProviderCancellation {
    pub fn new() -> Self {
        Self::default()
    }

    /// Retorna true somente para a primeira solicitação.
    pub fn request(&self) -> bool {
        !self.requested.swap(true, Ordering::AcqRel)
    }

    pub fn is_requested(&self) -> bool {
        self.requested.load(Ordering::Acquire)
    }
}

/// Adapter efetua um teste de saúde sem enviar conteúdo de conversa.
pub trait ProviderConnectionAdapter: Send + Sync {
    fn provider_id(&self) -> &ProviderId;

    fn check_connection(
        &self,
        endpoint: &ProviderEndpoint,
        model_id: &str,
        secret: Option<&[u8]>,
        deadline: Instant,
        cancellation: &ProviderCancellation,
    ) -> Result<AdapterValidation, ProviderFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionTestError {
    ProfileNotPending,
    ProfileNotFound,
    RepositoryUnavailable,
    DescriptorMismatch,
    AdapterMismatch,
    SecretRequired,
    UnexpectedSecret,
    SecretNotFound,
    SecretStoreUnavailable,
    Timeout,
    Cancelled,
    OutcomeUnknown,
    AdapterFailure(ProviderFailure),
    ApiRevisionMismatch,
    ModelDigestMismatch,
    CapabilityMismatch,
}

impl ConnectionTestError {
    pub const fn actionable_message(self) -> &'static str {
        match self {
            Self::ProfileNotFound => "O perfil solicitado não existe no armazenamento local.",
            Self::RepositoryUnavailable => {
                "Não foi possível consultar o armazenamento local de perfis."
            }
            Self::ProfileNotPending => {
                "Somente perfis aguardando teste de conexão podem ser testados."
            }
            Self::DescriptorMismatch => {
                "O perfil não corresponde ao provider/modelo do catálogo verificado."
            }
            Self::AdapterMismatch => {
                "O adaptador de conexão não corresponde ao provider configurado."
            }
            Self::SecretRequired => "O teste exige uma credencial armazenada no cofre seguro.",
            Self::UnexpectedSecret => {
                "O perfil contém uma credencial não prevista pelo contrato do provider."
            }
            Self::SecretNotFound => "A referência de credencial não existe no cofre seguro.",
            Self::SecretStoreUnavailable => {
                "O cofre seguro está indisponível; o teste foi interrompido sem fallback."
            }
            Self::Timeout => "O teste de conexão excedeu o prazo configurado.",
            Self::Cancelled => {
                "O teste recebeu uma solicitação de cancelamento antes de iniciar a chamada ao provider."
            }
            Self::OutcomeUnknown => {
                "O cancelamento foi solicitado durante o teste, mas o resultado não pôde ser confirmado."
            }
            Self::AdapterFailure(failure) => failure.actionable_message(),
            Self::ApiRevisionMismatch => {
                "A revisão de API retornada não corresponde à revisão verificada no catálogo."
            }
            Self::ModelDigestMismatch => {
                "O conteúdo do modelo mudou desde a descoberta. Faça uma nova descoberta e crie um perfil atualizado."
            }
            Self::CapabilityMismatch => {
                "As capabilities retornadas não correspondem às capabilities verificadas no catálogo."
            }
        }
    }
}

impl std::fmt::Display for ConnectionTestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.actionable_message())
    }
}

impl std::error::Error for ConnectionTestError {}

/// Evidência resultante de um teste bem-sucedido. Não altera o estado do perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderConnectionEvidence {
    profile_id: capri_domain::ProfileId,
    profile_revision: u64,
    key: ProviderModelKey,
    endpoint: ProviderEndpoint,
    api_revision: String,
    model_digest: Option<String>,
    capabilities: ModelCapabilities,
    checked_at: SystemTime,
}

impl ProviderConnectionEvidence {
    pub fn profile_id(&self) -> &capri_domain::ProfileId {
        &self.profile_id
    }

    pub fn profile_revision(&self) -> u64 {
        self.profile_revision
    }

    pub fn key(&self) -> &ProviderModelKey {
        &self.key
    }

    pub fn endpoint(&self) -> &ProviderEndpoint {
        &self.endpoint
    }

    pub fn api_revision(&self) -> &str {
        &self.api_revision
    }

    pub fn model_digest(&self) -> Option<&str> {
        self.model_digest.as_deref()
    }

    pub fn capabilities(&self) -> ModelCapabilities {
        self.capabilities
    }

    pub fn checked_at(&self) -> SystemTime {
        self.checked_at
    }
}

/// Read-only projection of an evidence row already persisted by the repository.
/// This value is deliberately distinct from ProviderConnectionEvidence: it cannot
/// authorize a profile transition to Ready.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistedConnectionEvidence {
    profile_id: capri_domain::ProfileId,
    profile_revision: u64,
    key: ProviderModelKey,
    endpoint: ProviderEndpoint,
    api_revision: String,
    model_digest: String,
    capabilities: ModelCapabilities,
    checked_at: SystemTime,
}

impl PersistedConnectionEvidence {
    #[allow(clippy::too_many_arguments)]
    pub fn from_store(
        profile_id: capri_domain::ProfileId,
        profile_revision: u64,
        key: ProviderModelKey,
        endpoint: ProviderEndpoint,
        api_revision: String,
        model_digest: String,
        capabilities: ModelCapabilities,
        checked_at: SystemTime,
    ) -> Self {
        Self {
            profile_id,
            profile_revision,
            key,
            endpoint,
            api_revision,
            model_digest,
            capabilities,
            checked_at,
        }
    }

    pub fn profile_id(&self) -> &capri_domain::ProfileId {
        &self.profile_id
    }

    pub fn profile_revision(&self) -> u64 {
        self.profile_revision
    }

    pub fn key(&self) -> &ProviderModelKey {
        &self.key
    }

    pub fn endpoint(&self) -> &ProviderEndpoint {
        &self.endpoint
    }

    pub fn api_revision(&self) -> &str {
        &self.api_revision
    }

    pub fn model_digest(&self) -> Option<&str> {
        Some(&self.model_digest)
    }

    pub fn capabilities(&self) -> ModelCapabilities {
        self.capabilities
    }

    pub fn checked_at(&self) -> SystemTime {
        self.checked_at
    }
}

pub struct ProviderConnectionTestService<'a, A: ?Sized, S> {
    catalog: &'a SupportedModelCatalog,
    adapter: &'a A,
    secret_store: &'a S,
}

impl<'a, A: ?Sized, S> ProviderConnectionTestService<'a, A, S>
where
    A: ProviderConnectionAdapter,
    S: ProviderSecretStore,
{
    pub fn new(catalog: &'a SupportedModelCatalog, adapter: &'a A, secret_store: &'a S) -> Self {
        Self {
            catalog,
            adapter,
            secret_store,
        }
    }

    /// Testa somente conectividade/identidade do modelo, sem enviar mensagens.
    ///
    /// O timeout do perfil começa a contar quando este método é invocado.
    /// O chamador deve despachá-lo em um worker fora da thread de render GPUI; o
    /// tempo de fila anterior à invocação ainda não é contabilizado.
    pub fn test_connection(
        &self,
        profile: &ProviderProfile,
        cancellation: &ProviderCancellation,
    ) -> Result<ProviderConnectionEvidence, ConnectionTestError> {
        let timeout = Duration::from_secs(u64::from(profile.request_timeout_seconds()));
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(ConnectionTestError::Timeout)?;
        self.test_connection_until(profile, deadline, cancellation)
    }

    fn test_connection_until(
        &self,
        profile: &ProviderProfile,
        deadline: Instant,
        cancellation: &ProviderCancellation,
    ) -> Result<ProviderConnectionEvidence, ConnectionTestError> {
        if profile.state() != ProviderProfileState::AwaitingConnectionTest {
            return Err(ConnectionTestError::ProfileNotPending);
        }
        let descriptor = self
            .catalog
            .get(profile.key())
            .ok_or(ConnectionTestError::DescriptorMismatch)?;
        if self.adapter.provider_id() != profile.key().provider_id() {
            return Err(ConnectionTestError::AdapterMismatch);
        }
        if profile.model_digest() != descriptor.model_digest() {
            return Err(ConnectionTestError::DescriptorMismatch);
        }
        if cancellation.is_requested() {
            return Err(ConnectionTestError::Cancelled);
        }
        if Instant::now() >= deadline {
            return Err(ConnectionTestError::Timeout);
        }

        let validation = match (descriptor.authentication(), profile.secret_reference()) {
            (AuthenticationRequirement::None, None) => invoke_adapter(
                self.adapter,
                profile.endpoint(),
                profile.key().model_id().as_str(),
                None,
                deadline,
                cancellation,
            )?,
            (AuthenticationRequirement::None, Some(_)) => {
                return Err(ConnectionTestError::UnexpectedSecret);
            }
            (AuthenticationRequirement::SecretReferenceRequired, None) => {
                return Err(ConnectionTestError::SecretRequired);
            }
            (AuthenticationRequirement::SecretReferenceRequired, Some(reference)) => self
                .secret_store
                .with_secret(reference, |secret| {
                    invoke_adapter(
                        self.adapter,
                        profile.endpoint(),
                        profile.key().model_id().as_str(),
                        Some(secret),
                        deadline,
                        cancellation,
                    )
                })
                .map_err(map_secret_store_failure)??,
        };

        // A late success after a cancellation request is not promoted to
        // successful evidence: the transport may have completed ambiguously.
        if cancellation.is_requested() {
            return Err(ConnectionTestError::OutcomeUnknown);
        }
        if Instant::now() >= deadline {
            return Err(ConnectionTestError::Timeout);
        }
        if validation.api_revision != descriptor.api_revision() {
            return Err(ConnectionTestError::ApiRevisionMismatch);
        }
        if validation.model_digest.as_deref() != descriptor.model_digest() {
            return Err(ConnectionTestError::ModelDigestMismatch);
        }
        if validation.capabilities != descriptor.capabilities() {
            return Err(ConnectionTestError::CapabilityMismatch);
        }

        Ok(ProviderConnectionEvidence {
            profile_id: profile.id().clone(),
            profile_revision: profile.revision(),
            key: profile.key().clone(),
            endpoint: profile.endpoint().clone(),
            api_revision: validation.api_revision,
            model_digest: validation.model_digest,
            capabilities: validation.capabilities,
            checked_at: SystemTime::now(),
        })
    }
}

fn invoke_adapter<A: ProviderConnectionAdapter + ?Sized>(
    adapter: &A,
    endpoint: &ProviderEndpoint,
    model_id: &str,
    secret: Option<&[u8]>,
    deadline: Instant,
    cancellation: &ProviderCancellation,
) -> Result<AdapterValidation, ConnectionTestError> {
    if cancellation.is_requested() {
        return Err(ConnectionTestError::Cancelled);
    }
    if Instant::now() >= deadline {
        return Err(ConnectionTestError::Timeout);
    }

    let result = adapter.check_connection(endpoint, model_id, secret, deadline, cancellation);

    // An adapter may report an unrelated failure after the request deadline.
    // Deadline/cancellation state takes precedence over a late transport result.
    if cancellation.is_requested() {
        return Err(ConnectionTestError::OutcomeUnknown);
    }
    if Instant::now() >= deadline {
        return Err(ConnectionTestError::Timeout);
    }

    result.map_err(map_adapter_failure)
}

fn map_adapter_failure(failure: ProviderFailure) -> ConnectionTestError {
    match failure.kind() {
        ProviderFailureKind::Timeout => ConnectionTestError::Timeout,
        ProviderFailureKind::Cancelled => ConnectionTestError::Cancelled,
        _ => ConnectionTestError::AdapterFailure(failure),
    }
}

fn map_secret_store_failure(failure: SecretStoreFailure) -> ConnectionTestError {
    match failure {
        SecretStoreFailure::NotFound => ConnectionTestError::SecretNotFound,
        SecretStoreFailure::Unavailable
        | SecretStoreFailure::AccessDenied
        | SecretStoreFailure::CorruptEntry
        | SecretStoreFailure::InvalidSecretLength => ConnectionTestError::SecretStoreUnavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider_gateway::{ProviderFailureKind, SecretStoreFailure};
    use capri_domain::{
        AuthenticationRequirement, CapabilityStatus, ModelCapabilities, ModelId, ProfileId,
        ProviderEndpoint, ProviderId, ProviderModelDescriptor, ProviderModelKey, SecretReference,
        SupportedModelCatalog,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    struct FakeAdapter {
        provider_id: ProviderId,
        result: Result<AdapterValidation, ProviderFailure>,
        calls: AtomicUsize,
        request_cancel_during_check: bool,
        response_delay: Duration,
    }

    impl ProviderConnectionAdapter for FakeAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn check_connection(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            secret: Option<&[u8]>,
            _deadline: Instant,
            cancellation: &ProviderCancellation,
        ) -> Result<AdapterValidation, ProviderFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if let Some(secret) = secret {
                assert_eq!(secret, b"test-only-provider-secret");
            }
            if self.request_cancel_during_check {
                cancellation.request();
            }
            if !self.response_delay.is_zero() {
                std::thread::sleep(self.response_delay);
            }
            self.result.clone()
        }
    }

    struct FakeSecretStore {
        exists: bool,
        failure: bool,
        reads: AtomicUsize,
    }

    impl ProviderSecretStore for FakeSecretStore {
        fn contains(
            &self,
            _reference: &capri_domain::SecretReference,
        ) -> Result<bool, SecretStoreFailure> {
            Ok(self.exists)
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
            consume: F,
        ) -> Result<R, SecretStoreFailure>
        where
            F: FnOnce(&[u8]) -> R,
        {
            self.reads.fetch_add(1, Ordering::SeqCst);
            if self.failure {
                return Err(SecretStoreFailure::AccessDenied);
            }
            if !self.exists {
                return Err(SecretStoreFailure::NotFound);
            }
            Ok(consume(b"test-only-provider-secret"))
        }

        fn delete(
            &self,
            _reference: &capri_domain::SecretReference,
        ) -> Result<(), SecretStoreFailure> {
            Err(SecretStoreFailure::Unavailable)
        }
    }

    fn capabilities() -> ModelCapabilities {
        ModelCapabilities {
            streaming: CapabilityStatus::Supported,
            tool_calling: CapabilityStatus::Unsupported,
            structured_output: CapabilityStatus::Supported,
            multimodal_input: CapabilityStatus::Unsupported,
            multimodal_output: CapabilityStatus::Unsupported,
            cancellation: CapabilityStatus::Supported,
        }
    }

    fn descriptor() -> ProviderModelDescriptor {
        ProviderModelDescriptor::new(
            ProviderModelKey::new(
                ProviderId::new("test-provider").unwrap(),
                ModelId::new("test-model-v1").unwrap(),
            ),
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-16",
            AuthenticationRequirement::SecretReferenceRequired,
            capabilities(),
        )
        .unwrap()
    }

    fn catalog() -> SupportedModelCatalog {
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor()).unwrap();
        catalog
    }

    fn profile() -> ProviderProfile {
        ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("test-profile").unwrap(),
            "Test provider",
            descriptor().key().clone(),
            ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            Some(SecretReference::new("capri/test/provider").unwrap()),
            30,
        )
        .unwrap()
    }

    fn adapter() -> FakeAdapter {
        FakeAdapter {
            provider_id: ProviderId::new("test-provider").unwrap(),
            result: Ok(AdapterValidation {
                api_revision: "api-v1".to_owned(),
                capabilities: capabilities(),
                model_digest: None,
            }),
            calls: AtomicUsize::new(0),
            request_cancel_during_check: false,
            response_delay: Duration::ZERO,
        }
    }

    fn secret_store() -> FakeSecretStore {
        FakeSecretStore {
            exists: true,
            failure: false,
            reads: AtomicUsize::new(0),
        }
    }

    #[test]
    fn connection_test_returns_evidence_only_after_catalog_match() {
        let catalog = catalog();
        let profile = profile();
        let adapter = adapter();
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let cancellation = ProviderCancellation::new();

        let evidence = service.test_connection(&profile, &cancellation).unwrap();

        assert_eq!(evidence.key(), profile.key());
        assert_eq!(evidence.profile_revision(), profile.revision());
        assert_eq!(evidence.endpoint(), profile.endpoint());
        assert_eq!(evidence.api_revision(), "api-v1");
        assert_eq!(evidence.capabilities(), capabilities());
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 1);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 1);
        assert_eq!(
            profile.state(),
            ProviderProfileState::AwaitingConnectionTest
        );
    }

    #[test]
    fn connection_evidence_is_bound_to_the_exact_profile_endpoint() {
        let catalog = catalog();
        let original = profile();
        let alternate_endpoint =
            ProviderEndpoint::parse("https://alternate.example.com/v1").unwrap();
        let alternate = ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("alternate-profile").unwrap(),
            "Alternate endpoint",
            original.key().clone(),
            alternate_endpoint,
            original.secret_reference().cloned(),
            30,
        )
        .unwrap();
        let adapter = adapter();
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let evidence = service
            .test_connection(&alternate, &ProviderCancellation::new())
            .unwrap();

        assert_eq!(evidence.endpoint(), alternate.endpoint());
    }

    #[test]
    fn unknown_provider_model_is_rejected_before_secret_or_adapter_access() {
        let catalog = SupportedModelCatalog::default();
        let profile = profile();
        let adapter = adapter();
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::DescriptorMismatch));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn expired_deadline_fails_before_secret_or_adapter_access() {
        let catalog = catalog();
        let profile = profile();
        let adapter = adapter();
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let result = service.test_connection_until(
            &profile,
            Instant::now() - Duration::from_secs(1),
            &ProviderCancellation::new(),
        );

        assert_eq!(result, Err(ConnectionTestError::Timeout));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn adapter_success_after_deadline_is_rejected_without_connection_evidence() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.response_delay = Duration::from_millis(600);
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let deadline = Instant::now() + Duration::from_millis(500);

        let result =
            service.test_connection_until(&profile, deadline, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::Timeout));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 1);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 1);
        assert_eq!(
            profile.state(),
            ProviderProfileState::AwaitingConnectionTest
        );
    }

    #[test]
    fn adapter_failure_after_deadline_is_classified_as_timeout() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.result = Err(ProviderFailure::new(ProviderFailureKind::Network, true));
        adapter.response_delay = Duration::from_millis(600);
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let deadline = Instant::now() + Duration::from_millis(500);

        let result =
            service.test_connection_until(&profile, deadline, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::Timeout));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 1);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn cancellation_during_adapter_error_is_reported_as_outcome_unknown() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.result = Err(ProviderFailure::new(ProviderFailureKind::Network, true));
        adapter.request_cancel_during_check = true;
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::OutcomeUnknown));
    }

    #[test]
    fn requested_cancellation_fails_before_secret_or_adapter_access() {
        let catalog = catalog();
        let profile = profile();
        let adapter = adapter();
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let cancellation = ProviderCancellation::new();
        assert!(cancellation.request());

        let result = service.test_connection(&profile, &cancellation);

        assert_eq!(result, Err(ConnectionTestError::Cancelled));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn missing_secret_fails_closed_without_calling_provider() {
        let catalog = catalog();
        let profile = profile();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: false,
            failure: false,
            reads: AtomicUsize::new(0),
        };
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::SecretNotFound));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn unavailable_secret_store_fails_closed_without_calling_provider() {
        let catalog = catalog();
        let profile = profile();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: true,
            failure: true,
            reads: AtomicUsize::new(0),
        };
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::SecretStoreUnavailable));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn adapter_capability_drift_is_rejected() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.result = Ok(AdapterValidation {
            api_revision: "api-v1".to_owned(),
            capabilities: ModelCapabilities::unknown(),
            model_digest: None,
        });
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::CapabilityMismatch));
    }

    #[test]
    fn api_revision_drift_is_rejected() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.result = Ok(AdapterValidation {
            api_revision: "api-v2".to_owned(),
            capabilities: capabilities(),
            model_digest: None,
        });
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::ApiRevisionMismatch));
    }

    #[test]
    fn model_digest_drift_is_rejected_after_connection_recheck() {
        let digest_before = format!("sha256:{}", "a".repeat(64));
        let digest_after = format!("sha256:{}", "b".repeat(64));
        let descriptor = descriptor()
            .with_model_digest(Some(digest_before.clone()))
            .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        let profile = profile().with_model_digest(Some(digest_before)).unwrap();
        let mut adapter = adapter();
        adapter.result = Ok(AdapterValidation {
            api_revision: "api-v1".to_owned(),
            model_digest: Some(digest_after),
            capabilities: capabilities(),
        });
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let result = service.test_connection(&profile, &ProviderCancellation::new());
        assert_eq!(result, Err(ConnectionTestError::ModelDigestMismatch));
    }

    #[test]
    fn disabled_profile_cannot_be_connection_tested_or_reactivated() {
        let catalog = catalog();
        let mut profile = profile();
        profile.disable();
        let adapter = adapter();
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::ProfileNotPending));
        assert_eq!(adapter.calls.load(Ordering::SeqCst), 0);
        assert_eq!(secrets.reads.load(Ordering::SeqCst), 0);
        assert_eq!(profile.state(), ProviderProfileState::Disabled);
    }

    #[test]
    fn cancellation_during_adapter_call_is_reported_as_outcome_unknown() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.request_cancel_during_check = true;
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);

        let result = service.test_connection(&profile, &ProviderCancellation::new());

        assert_eq!(result, Err(ConnectionTestError::OutcomeUnknown));
    }

    #[test]
    fn adapter_timeout_and_authentication_errors_keep_their_categories() {
        let catalog = catalog();
        let profile = profile();
        let mut adapter = adapter();
        adapter.result = Err(ProviderFailure::new(ProviderFailureKind::Timeout, true));
        let secrets = secret_store();
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let timeout_result = service.test_connection(&profile, &ProviderCancellation::new());
        assert_eq!(timeout_result, Err(ConnectionTestError::Timeout));

        adapter.result = Err(ProviderFailure::new(
            ProviderFailureKind::Authentication,
            false,
        ));
        let service = ProviderConnectionTestService::new(&catalog, &adapter, &secrets);
        let auth_result = service.test_connection(&profile, &ProviderCancellation::new());
        assert_eq!(
            auth_result,
            Err(ConnectionTestError::AdapterFailure(ProviderFailure::new(
                ProviderFailureKind::Authentication,
                false,
            )))
        );
    }
}
