//! Orquestração de configuração de providers.
//!
//! Este serviço é síncrono e não deve ser chamado na thread de render GPUI.
//! A chamada externa de conectividade é separada da validação local e deve ser
//! iniciada somente por uma ação explícita do usuário.

use crate::provider_connection::{PersistedConnectionEvidence, ProviderConnectionEvidence};
use capri_domain::{
    AuthenticationRequirement, ModelCapabilities, ProfileId, ProviderEndpoint, ProviderId,
    ProviderModelDescriptor, ProviderModelKey, ProviderProfile, ProviderProfileState,
    SecretReference, SupportedModelCatalog,
};
use std::fmt;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderFailureKind {
    Authentication,
    Authorization,
    RateLimit,
    Network,
    Timeout,
    Provider,
    Validation,
    Cancelled,
    CapabilityUnavailable,
    Internal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderFailure {
    kind: ProviderFailureKind,
    retryable: bool,
}

impl ProviderFailure {
    pub const fn new(kind: ProviderFailureKind, retryable: bool) -> Self {
        Self { kind, retryable }
    }

    pub const fn kind(self) -> ProviderFailureKind {
        self.kind
    }
    pub const fn retryable(self) -> bool {
        self.retryable
    }

    pub const fn actionable_message(self) -> &'static str {
        match self.kind {
            ProviderFailureKind::Authentication => {
                "A credencial está ausente, inválida ou expirou. Atualize a credencial no cofre seguro e teste novamente."
            }
            ProviderFailureKind::Authorization => {
                "O provedor recusou esta operação. Confira o acesso concedido à conta e ao modelo."
            }
            ProviderFailureKind::RateLimit => {
                "O limite de solicitações do provedor foi atingido. Aguarde o intervalo indicado antes de tentar novamente."
            }
            ProviderFailureKind::Network => {
                "Não foi possível alcançar o endpoint configurado. Verifique a conexão e o endereço do provedor."
            }
            ProviderFailureKind::Timeout => {
                "O provedor não respondeu dentro do prazo configurado. Verifique o serviço antes de repetir a solicitação."
            }
            ProviderFailureKind::Provider => {
                "O provedor retornou uma falha. Consulte o diagnóstico sanitizado e tente novamente somente se a operação for segura."
            }
            ProviderFailureKind::Validation => {
                "A configuração ou a resposta não corresponde ao contrato esperado. Revise os campos e a versão da API."
            }
            ProviderFailureKind::Cancelled => {
                "A operação foi cancelada. Uma resposta externa tardia ainda pode estar pendente."
            }
            ProviderFailureKind::CapabilityUnavailable => {
                "O modelo não declara suporte verificado para esta capacidade."
            }
            ProviderFailureKind::Internal => {
                "Ocorreu uma falha interna. Consulte o identificador de diagnóstico sem compartilhar credenciais."
            }
        }
    }
}

impl fmt::Display for ProviderFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.actionable_message())
    }
}
impl std::error::Error for ProviderFailure {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretStoreFailure {
    Unavailable,
    AccessDenied,
    CorruptEntry,
    InvalidSecretLength,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoryFailure {
    Unavailable,
    Conflict,
    ReadFailed,
    CorruptData,
    InvalidState,
    WriteFailed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderSetupError {
    UnsupportedProviderModel,
    AdapterMismatch,
    InvalidConfiguration,
    SecretRequired,
    UnexpectedSecret,
    SecretNotFound,
    SecretStoreUnavailable,
    ProviderRejectedConfiguration(ProviderFailureKind),
    RepositoryUnavailable,
    RepositoryConflict,
    RepositoryReadFailed,
    RepositoryCorruptData,
    RepositoryInvalidState,
    RepositoryWriteFailed,
}

impl ProviderSetupError {
    pub const fn actionable_message(self) -> &'static str {
        match self {
            Self::UnsupportedProviderModel => {
                "Este par provedor/modelo não está no catálogo verificado. Não é possível ativá-lo como suportado."
            }
            Self::AdapterMismatch => {
                "O adaptador registrado não corresponde ao provedor/modelo configurado."
            }
            Self::InvalidConfiguration => {
                "A configuração não passou pela validação local e não foi salva."
            }
            Self::SecretRequired => {
                "Este provedor exige uma referência a uma credencial armazenada no cofre seguro."
            }
            Self::UnexpectedSecret => {
                "Este provedor não exige credencial; remova a referência de segredo desnecessária."
            }
            Self::SecretNotFound => {
                "A referência informada não existe no cofre seguro. A configuração não foi salva."
            }
            Self::SecretStoreUnavailable => {
                "O cofre seguro está indisponível ou negou acesso. Nenhum fallback em texto puro será usado."
            }
            Self::ProviderRejectedConfiguration(_) => {
                "O adaptador rejeitou a configuração. Revise o contrato e a revisão da API."
            }
            Self::RepositoryUnavailable => "O armazenamento local de perfis está indisponível.",
            Self::RepositoryConflict => {
                "Já existe um perfil com esse identificador. Escolha outro identificador."
            }
            Self::RepositoryReadFailed => {
                "Não foi possível ler os perfis salvos. O estado persistido não foi alterado."
            }
            Self::RepositoryCorruptData => {
                "O armazenamento contém um perfil incompatível ou inválido. A operação foi bloqueada."
            }
            Self::RepositoryInvalidState => {
                "O estado do perfil não permite esta operação. Nenhuma alteração foi persistida."
            }
            Self::RepositoryWriteFailed => {
                "Não foi possível persistir o perfil validado. Nenhum estado ativo foi criado."
            }
        }
    }
}

impl fmt::Display for ProviderSetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.actionable_message())
    }
}
impl std::error::Error for ProviderSetupError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderProfileDraft {
    pub id: ProfileId,
    pub display_name: String,
    pub key: ProviderModelKey,
    pub model_digest: Option<String>,
    pub endpoint: ProviderEndpoint,
    pub secret_reference: Option<SecretReference>,
    pub request_timeout_seconds: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterValidation {
    pub api_revision: String,
    pub model_digest: Option<String>,
    pub capabilities: ModelCapabilities,
}

pub trait ProviderConfigurationAdapter: Send + Sync {
    fn provider_id(&self) -> &ProviderId;

    /// Validação local; não deve enviar dados à rede nem testar conectividade.
    fn validate_configuration(
        &self,
        endpoint: &ProviderEndpoint,
        model_id: &str,
        timeout: Duration,
    ) -> Result<AdapterValidation, ProviderFailure>;
}

/// Descobre modelos disponíveis sem presumir nomes nem capabilities.
/// Chamadores devem executar descoberta fora da thread de renderização GPUI.
pub trait ProviderModelDiscoveryAdapter: Send + Sync {
    fn provider_id(&self) -> &ProviderId;

    fn discover_models(
        &self,
        endpoint: &ProviderEndpoint,
        timeout: Duration,
    ) -> Result<Vec<ProviderModelDescriptor>, ProviderFailure>;
}

pub trait ProviderSecretStore {
    fn contains(&self, reference: &SecretReference) -> Result<bool, SecretStoreFailure>;

    fn store(&self, reference: &SecretReference, secret: &[u8]) -> Result<(), SecretStoreFailure>;

    /// Disponibiliza o segredo somente durante o callback. Implementações devem
    /// limpar o buffer temporário após o retorno e nunca registrá-lo em logs.
    fn with_secret<R, F>(
        &self,
        reference: &SecretReference,
        consume: F,
    ) -> Result<R, SecretStoreFailure>
    where
        F: FnOnce(&[u8]) -> R,
        Self: Sized;

    fn delete(&self, reference: &SecretReference) -> Result<(), SecretStoreFailure>;
}

pub trait ProviderProfileRepository: Send {
    /// Insere um perfil novo somente no estado pendente; não substitui registros.
    fn save_awaiting_connection_test(
        &mut self,
        profile: &ProviderProfile,
    ) -> Result<(), RepositoryFailure>;

    /// Lê um perfil sem expor credenciais; retorna None quando não existe.
    fn find_by_id(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<ProviderProfile>, RepositoryFailure>;

    /// Lista perfis em ordem estável para apresentação e reconciliação.
    fn list_profiles(&self) -> Result<Vec<ProviderProfile>, RepositoryFailure>;

    /// Replaces profile metadata without changing its immutable ID.
    /// Implementations must clear prior connection evidence and persist as pending.
    fn update_awaiting_connection_test(
        &mut self,
        profile: &ProviderProfile,
    ) -> Result<bool, RepositoryFailure>;

    /// Atomically persists validated evidence and moves the matching pending
    /// profile to Ready. Evidence must be bound to the same profile ID, model,
    /// endpoint and digest. Implementations must reject stale or mismatched evidence.
    fn persist_connection_evidence_and_mark_ready(
        &mut self,
        profile_id: &ProfileId,
        evidence: &ProviderConnectionEvidence,
    ) -> Result<bool, RepositoryFailure>;

    /// Returns the persisted evidence for a Ready profile, if present.
    fn connection_evidence(
        &self,
        profile_id: &ProfileId,
    ) -> Result<Option<PersistedConnectionEvidence>, RepositoryFailure>;

    /// Desabilita um perfil pendente. Não habilita nem marca qualquer perfil Ready.
    fn set_disabled(&mut self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure>;

    /// Remove somente os metadados do perfil. A revogação do segredo é uma operação
    /// separada do caso de uso, pois uma SecretReference pode ser compartilhada.
    fn delete(&mut self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure>;
}

pub struct ProviderSetupService<'a, A: ?Sized, S, R: ?Sized> {
    catalog: &'a SupportedModelCatalog,
    adapter: &'a A,
    secret_store: &'a S,
    repository: &'a mut R,
}

impl<'a, A: ?Sized, S, R: ?Sized> ProviderSetupService<'a, A, S, R>
where
    A: ProviderConfigurationAdapter,
    S: ProviderSecretStore,
    R: ProviderProfileRepository,
{
    pub fn new(
        catalog: &'a SupportedModelCatalog,
        adapter: &'a A,
        secret_store: &'a S,
        repository: &'a mut R,
    ) -> Self {
        Self {
            catalog,
            adapter,
            secret_store,
            repository,
        }
    }

    /// Valida tudo antes de persistir. O perfil permanece aguardando teste de
    /// conectividade; esta função não envia conteúdo nem marca o provedor Ready.
    pub fn configure(
        &mut self,
        draft: ProviderProfileDraft,
    ) -> Result<ProviderProfile, ProviderSetupError> {
        self.validate_draft(draft, None)
    }

    /// Edits a profile only after validating the replacement model identity,
    /// endpoint, authentication reference and provider configuration.
    pub fn edit(
        &mut self,
        profile_id: &ProfileId,
        mut draft: ProviderProfileDraft,
    ) -> Result<ProviderProfile, ProviderSetupError> {
        let existing = self
            .repository
            .find_by_id(profile_id)
            .map_err(map_repository_failure)?
            .ok_or(ProviderSetupError::RepositoryConflict)?;
        if existing.state() == ProviderProfileState::Disabled {
            return Err(ProviderSetupError::InvalidConfiguration);
        }
        let edited = existing
            .edited_awaiting_connection_test(
                draft.display_name.clone(),
                draft.key.clone(),
                draft.endpoint.clone(),
                draft.model_digest.clone(),
                draft.secret_reference.clone(),
                draft.request_timeout_seconds,
            )
            .map_err(|_| ProviderSetupError::InvalidConfiguration)?;
        draft.id = edited.id().clone();
        self.validate_draft(draft, Some(profile_id))
    }

    fn validate_draft(
        &mut self,
        draft: ProviderProfileDraft,
        update_id: Option<&ProfileId>,
    ) -> Result<ProviderProfile, ProviderSetupError> {
        // Validate profile fields and timeouts before touching the secret store
        // or invoking an adapter. Invalid local input must have no side effects.
        let model_digest = draft.model_digest.clone();
        let profile = ProviderProfile::new_awaiting_connection_test(
            draft.id,
            draft.display_name,
            draft.key,
            draft.endpoint,
            draft.secret_reference,
            draft.request_timeout_seconds,
        )
        .map_err(|_| ProviderSetupError::InvalidConfiguration)?
        .with_model_digest(model_digest)
        .map_err(|_| ProviderSetupError::InvalidConfiguration)?;

        let descriptor = self
            .catalog
            .get(profile.key())
            .ok_or(ProviderSetupError::UnsupportedProviderModel)?;

        if self.adapter.provider_id() != profile.key().provider_id() {
            return Err(ProviderSetupError::AdapterMismatch);
        }

        if descriptor.model_digest() != profile.model_digest() {
            return Err(ProviderSetupError::InvalidConfiguration);
        }

        validate_secret_reference(descriptor, profile.secret_reference(), self.secret_store)?;

        let validation = self
            .adapter
            .validate_configuration(
                profile.endpoint(),
                profile.key().model_id().as_str(),
                Duration::from_secs(u64::from(profile.request_timeout_seconds())),
            )
            .map_err(|failure| ProviderSetupError::ProviderRejectedConfiguration(failure.kind()))?;

        if validation.api_revision != descriptor.api_revision()
            || validation.model_digest.as_deref() != descriptor.model_digest()
            || validation.capabilities != descriptor.capabilities()
        {
            return Err(ProviderSetupError::InvalidConfiguration);
        }

        if let Some(profile_id) = update_id {
            if profile.id() != profile_id {
                return Err(ProviderSetupError::InvalidConfiguration);
            }
            let updated = self
                .repository
                .update_awaiting_connection_test(&profile)
                .map_err(map_repository_failure)?;
            if !updated {
                return Err(ProviderSetupError::RepositoryConflict);
            }
        } else {
            self.repository
                .save_awaiting_connection_test(&profile)
                .map_err(map_repository_failure)?;
        }

        Ok(profile)
    }
}

fn validate_secret_reference<S: ProviderSecretStore>(
    descriptor: &ProviderModelDescriptor,
    secret_reference: Option<&SecretReference>,
    secret_store: &S,
) -> Result<(), ProviderSetupError> {
    match (descriptor.authentication(), secret_reference) {
        (AuthenticationRequirement::None, None) => Ok(()),
        (AuthenticationRequirement::None, Some(_)) => Err(ProviderSetupError::UnexpectedSecret),
        (AuthenticationRequirement::SecretReferenceRequired, None) => {
            Err(ProviderSetupError::SecretRequired)
        }
        (AuthenticationRequirement::SecretReferenceRequired, Some(reference)) => {
            match secret_store.contains(reference) {
                Ok(true) => Ok(()),
                Ok(false) => Err(ProviderSetupError::SecretNotFound),
                Err(_) => Err(ProviderSetupError::SecretStoreUnavailable),
            }
        }
    }
}

const fn map_repository_failure(failure: RepositoryFailure) -> ProviderSetupError {
    match failure {
        RepositoryFailure::Unavailable => ProviderSetupError::RepositoryUnavailable,
        RepositoryFailure::Conflict => ProviderSetupError::RepositoryConflict,
        RepositoryFailure::ReadFailed => ProviderSetupError::RepositoryReadFailed,
        RepositoryFailure::CorruptData => ProviderSetupError::RepositoryCorruptData,
        RepositoryFailure::InvalidState => ProviderSetupError::RepositoryInvalidState,
        RepositoryFailure::WriteFailed => ProviderSetupError::RepositoryWriteFailed,
    }
}

impl From<RepositoryFailure> for ProviderSetupError {
    fn from(failure: RepositoryFailure) -> Self {
        map_repository_failure(failure)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancellationState {
    NotRequested,
    Requested,
    Confirmed,
    OutcomeUnknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderOperationStatus {
    pub cancellation: CancellationState,
    pub terminal_failure: Option<ProviderFailureKind>,
}

impl ProviderOperationStatus {
    pub const fn new() -> Self {
        Self {
            cancellation: CancellationState::NotRequested,
            terminal_failure: None,
        }
    }

    pub fn request_cancellation(&mut self) {
        if self.cancellation == CancellationState::NotRequested {
            self.cancellation = CancellationState::Requested;
        }
    }

    pub fn confirm_cancellation(&mut self) {
        self.cancellation = CancellationState::Confirmed;
    }

    pub fn mark_outcome_unknown(&mut self) {
        self.cancellation = CancellationState::OutcomeUnknown;
    }
}
impl Default for ProviderOperationStatus {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::{
        CapabilityStatus, ModelCapabilities, ModelId, ProfileId, ProviderEndpoint, ProviderId,
        ProviderModelDescriptor, ProviderModelKey, ProviderProfileState, SecretReference,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct FakeAdapter {
        provider_id: ProviderId,
        validation: Result<AdapterValidation, ProviderFailure>,
        validation_calls: AtomicUsize,
    }

    impl ProviderConfigurationAdapter for FakeAdapter {
        fn provider_id(&self) -> &ProviderId {
            &self.provider_id
        }

        fn validate_configuration(
            &self,
            _endpoint: &ProviderEndpoint,
            _model_id: &str,
            _timeout: Duration,
        ) -> Result<AdapterValidation, ProviderFailure> {
            self.validation_calls.fetch_add(1, Ordering::SeqCst);
            self.validation.clone()
        }
    }

    struct FakeSecretStore {
        exists: bool,
        failure: bool,
    }

    impl ProviderSecretStore for FakeSecretStore {
        fn contains(&self, _reference: &SecretReference) -> Result<bool, SecretStoreFailure> {
            if self.failure {
                Err(SecretStoreFailure::Unavailable)
            } else {
                Ok(self.exists)
            }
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
            Err(SecretStoreFailure::Unavailable)
        }
    }

    #[derive(Default)]
    struct FakeRepository {
        writes: AtomicUsize,
        last_state: Option<ProviderProfileState>,
        profile: Option<ProviderProfile>,
        failure: Option<RepositoryFailure>,
    }

    impl ProviderProfileRepository for FakeRepository {
        fn save_awaiting_connection_test(
            &mut self,
            profile: &ProviderProfile,
        ) -> Result<(), RepositoryFailure> {
            self.writes.fetch_add(1, Ordering::SeqCst);
            if let Some(failure) = self.failure {
                return Err(failure);
            }
            self.last_state = Some(profile.state());
            self.profile = Some(profile.clone());
            Ok(())
        }

        fn find_by_id(
            &self,
            profile_id: &ProfileId,
        ) -> Result<Option<ProviderProfile>, RepositoryFailure> {
            Ok(self
                .profile
                .as_ref()
                .filter(|stored| stored.id() == profile_id)
                .cloned())
        }

        fn list_profiles(&self) -> Result<Vec<ProviderProfile>, RepositoryFailure> {
            Ok(self.profile.iter().cloned().collect())
        }

        fn update_awaiting_connection_test(
            &mut self,
            profile: &ProviderProfile,
        ) -> Result<bool, RepositoryFailure> {
            if let Some(failure) = self.failure {
                return Err(failure);
            }
            let Some(existing) = self.profile.as_ref() else {
                return Ok(false);
            };
            if existing.id() != profile.id()
                || existing.state() == ProviderProfileState::Disabled
                || profile.state() != ProviderProfileState::AwaitingConnectionTest
            {
                return Ok(false);
            }
            self.writes.fetch_add(1, Ordering::SeqCst);
            self.last_state = Some(profile.state());
            self.profile = Some(profile.clone());
            Ok(true)
        }

        fn persist_connection_evidence_and_mark_ready(
            &mut self,
            _profile_id: &ProfileId,
            _evidence: &ProviderConnectionEvidence,
        ) -> Result<bool, RepositoryFailure> {
            Ok(false)
        }

        fn connection_evidence(
            &self,
            _profile_id: &ProfileId,
        ) -> Result<Option<PersistedConnectionEvidence>, RepositoryFailure> {
            Ok(None)
        }

        fn set_disabled(&mut self, _profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
            Ok(false)
        }

        fn delete(&mut self, _profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
            Ok(false)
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

    fn catalog() -> SupportedModelCatalog {
        let provider_id = ProviderId::new("test-provider").unwrap();
        let model_id = ModelId::new("test-model-v1").unwrap();
        let key = ProviderModelKey::new(provider_id, model_id);
        let descriptor = ProviderModelDescriptor::new(
            key,
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-16",
            AuthenticationRequirement::SecretReferenceRequired,
            capabilities(),
        )
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        catalog
    }

    fn catalog_without_authentication() -> SupportedModelCatalog {
        let key = ProviderModelKey::new(
            ProviderId::new("test-provider").unwrap(),
            ModelId::new("test-model-v1").unwrap(),
        );
        let descriptor = ProviderModelDescriptor::new(
            key,
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-16",
            AuthenticationRequirement::None,
            capabilities(),
        )
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        catalog
    }

    fn draft() -> ProviderProfileDraft {
        ProviderProfileDraft {
            id: ProfileId::new("test-profile").unwrap(),
            display_name: "Test provider".to_owned(),
            key: ProviderModelKey::new(
                ProviderId::new("test-provider").unwrap(),
                ModelId::new("test-model-v1").unwrap(),
            ),
            endpoint: ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            secret_reference: Some(SecretReference::new("capri/test/provider").unwrap()),
            model_digest: None,
            request_timeout_seconds: 30,
        }
    }

    fn adapter() -> FakeAdapter {
        FakeAdapter {
            provider_id: ProviderId::new("test-provider").unwrap(),
            validation: Ok(AdapterValidation {
                api_revision: "api-v1".to_owned(),
                capabilities: capabilities(),
                model_digest: None,
            }),
            validation_calls: AtomicUsize::new(0),
        }
    }

    fn profile_with_digest(digest: &str) -> ProviderProfile {
        let draft = draft();
        ProviderProfile::new_awaiting_connection_test(
            draft.id,
            draft.display_name,
            draft.key,
            draft.endpoint,
            draft.secret_reference,
            draft.request_timeout_seconds,
        )
        .unwrap()
        .with_model_digest(Some(digest.to_owned()))
        .unwrap()
    }

    fn catalog_with_second_model(digest: &str) -> SupportedModelCatalog {
        let key = ProviderModelKey::new(
            ProviderId::new("test-provider").unwrap(),
            ModelId::new("test-model-v2").unwrap(),
        );
        let descriptor = ProviderModelDescriptor::new(
            key,
            "api-v1",
            "https://docs.example.com/provider",
            "2026-12-17",
            AuthenticationRequirement::SecretReferenceRequired,
            capabilities(),
        )
        .unwrap()
        .with_model_digest(Some(digest.to_owned()))
        .unwrap();
        let mut catalog = SupportedModelCatalog::default();
        catalog.insert(descriptor).unwrap();
        catalog
    }

    #[test]
    fn edit_changes_model_identity_but_preserves_profile_id_and_requires_retest() {
        let old_digest = format!("sha256:{}", "a".repeat(64));
        let new_digest = format!("sha256:{}", "b".repeat(64));
        let catalog = catalog_with_second_model(&new_digest);
        let adapter = FakeAdapter {
            provider_id: ProviderId::new("test-provider").unwrap(),
            validation: Ok(AdapterValidation {
                api_revision: "api-v1".to_owned(),
                capabilities: capabilities(),
                model_digest: Some(new_digest.clone()),
            }),
            validation_calls: AtomicUsize::new(0),
        };
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut existing = profile_with_digest(&old_digest);
        existing.mark_ready_after_verified_connection().unwrap();
        let profile_id = existing.id().clone();
        let mut repository = FakeRepository {
            profile: Some(existing.clone()),
            ..FakeRepository::default()
        };
        let mut updated_draft = draft();
        updated_draft.display_name = "Updated provider".to_owned();
        updated_draft.key = ProviderModelKey::new(
            ProviderId::new("test-provider").unwrap(),
            ModelId::new("test-model-v2").unwrap(),
        );
        updated_draft.model_digest = Some(new_digest.clone());

        let edited = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.edit(&profile_id, updated_draft).unwrap()
        };

        assert_eq!(edited.id(), &profile_id);
        assert_eq!(edited.key().model_id().as_str(), "test-model-v2");
        assert_eq!(edited.model_digest(), Some(new_digest.as_str()));
        assert_eq!(edited.display_name(), "Updated provider");
        assert_eq!(edited.state(), ProviderProfileState::AwaitingConnectionTest);
        assert_eq!(repository.profile, Some(edited.clone()));
        assert_eq!(repository.last_state, Some(ProviderProfileState::AwaitingConnectionTest));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 1);
        assert_eq!(adapter.validation_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn invalid_edit_is_not_persisted_and_keeps_existing_profile_unchanged() {
        let old_digest = format!("sha256:{}", "a".repeat(64));
        let new_digest = format!("sha256:{}", "b".repeat(64));
        let catalog = catalog_with_second_model(&new_digest);
        let adapter = FakeAdapter {
            provider_id: ProviderId::new("test-provider").unwrap(),
            validation: Ok(AdapterValidation {
                api_revision: "api-v1".to_owned(),
                capabilities: capabilities(),
                model_digest: Some(format!("sha256:{}", "c".repeat(64))),
            }),
            validation_calls: AtomicUsize::new(0),
        };
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut existing = profile_with_digest(&old_digest);
        existing.mark_ready_after_verified_connection().unwrap();
        let profile_id = existing.id().clone();
        let mut repository = FakeRepository {
            profile: Some(existing.clone()),
            ..FakeRepository::default()
        };
        let mut updated_draft = draft();
        updated_draft.key = ProviderModelKey::new(
            ProviderId::new("test-provider").unwrap(),
            ModelId::new("test-model-v2").unwrap(),
        );
        updated_draft.model_digest = Some(new_digest);

        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.edit(&profile_id, updated_draft)
        };

        assert_eq!(result, Err(ProviderSetupError::InvalidConfiguration));
        assert_eq!(repository.profile, Some(existing));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
        assert_eq!(adapter.validation_calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn invalid_unknown_model_is_not_persisted() {
        let catalog = SupportedModelCatalog::default();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository::default();
        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };
        assert_eq!(result, Err(ProviderSetupError::UnsupportedProviderModel));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn invalid_profile_timeout_is_rejected_before_adapter_or_repository_access() {
        let catalog = catalog();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository::default();
        let mut invalid_draft = draft();
        invalid_draft.request_timeout_seconds = 0;

        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(invalid_draft)
        };

        assert_eq!(result, Err(ProviderSetupError::InvalidConfiguration));
        assert_eq!(adapter.validation_calls.load(Ordering::SeqCst), 0);
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn missing_secret_is_not_persisted() {
        let catalog = catalog();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: false,
            failure: false,
        };
        let mut repository = FakeRepository::default();
        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };
        assert_eq!(result, Err(ProviderSetupError::SecretNotFound));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn unavailable_secret_store_fails_closed() {
        let catalog = catalog();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: false,
            failure: true,
        };
        let mut repository = FakeRepository::default();
        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };
        assert_eq!(result, Err(ProviderSetupError::SecretStoreUnavailable));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn adapter_revision_or_capability_mismatch_is_not_persisted() {
        let catalog = catalog();
        let mut adapter = adapter();
        adapter.validation = Ok(AdapterValidation {
            api_revision: "api-unverified".to_owned(),
            capabilities: ModelCapabilities::unknown(),
            model_digest: None,
        });
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository::default();
        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };
        assert_eq!(result, Err(ProviderSetupError::InvalidConfiguration));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn adapter_mismatch_is_rejected_before_validation_or_persistence() {
        let catalog = catalog();
        let mut adapter = adapter();
        adapter.provider_id = ProviderId::new("other-provider").unwrap();
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository::default();

        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };

        assert_eq!(result, Err(ProviderSetupError::AdapterMismatch));
        assert_eq!(adapter.validation_calls.load(Ordering::SeqCst), 0);
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn unexpected_secret_for_no_auth_provider_is_rejected_before_adapter_or_persistence() {
        let catalog = catalog_without_authentication();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: true,
            failure: true,
        };
        let mut repository = FakeRepository::default();

        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };

        assert_eq!(result, Err(ProviderSetupError::UnexpectedSecret));
        assert_eq!(adapter.validation_calls.load(Ordering::SeqCst), 0);
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn repository_write_failure_does_not_return_or_activate_a_profile() {
        let catalog = catalog();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository {
            failure: Some(RepositoryFailure::WriteFailed),
            ..FakeRepository::default()
        };

        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };

        assert_eq!(result, Err(ProviderSetupError::RepositoryWriteFailed));
        assert_eq!(repository.writes.load(Ordering::SeqCst), 1);
        assert_eq!(repository.last_state, None);
    }

    #[test]
    fn profile_is_persisted_only_after_validation_and_remains_pending() {
        let catalog = catalog();
        let adapter = adapter();
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository::default();
        let profile = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft()).unwrap()
        };
        assert_eq!(
            profile.state(),
            ProviderProfileState::AwaitingConnectionTest
        );
        assert_eq!(repository.writes.load(Ordering::SeqCst), 1);
        assert_eq!(
            repository.last_state,
            Some(ProviderProfileState::AwaitingConnectionTest)
        );
    }

    #[test]
    fn adapter_failure_maps_to_safe_actionable_error() {
        let catalog = catalog();
        let mut adapter = adapter();
        adapter.validation = Err(ProviderFailure::new(
            ProviderFailureKind::Authentication,
            false,
        ));
        let secrets = FakeSecretStore {
            exists: true,
            failure: false,
        };
        let mut repository = FakeRepository::default();
        let result = {
            let mut setup =
                ProviderSetupService::new(&catalog, &adapter, &secrets, &mut repository);
            setup.configure(draft())
        };
        assert_eq!(
            result,
            Err(ProviderSetupError::ProviderRejectedConfiguration(
                ProviderFailureKind::Authentication
            ))
        );
        assert_eq!(repository.writes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn failure_messages_do_not_embed_provider_payloads() {
        for kind in [
            ProviderFailureKind::Authentication,
            ProviderFailureKind::Authorization,
            ProviderFailureKind::RateLimit,
            ProviderFailureKind::Network,
            ProviderFailureKind::Timeout,
            ProviderFailureKind::Provider,
            ProviderFailureKind::Validation,
            ProviderFailureKind::Cancelled,
            ProviderFailureKind::CapabilityUnavailable,
            ProviderFailureKind::Internal,
        ] {
            let message = ProviderFailure::new(kind, false).actionable_message();
            assert!(!message.contains("Bearer "));
            assert!(!message.contains("api_key="));
        }
    }

    #[test]
    fn cancellation_is_not_reported_as_confirmed_before_acknowledgement() {
        let mut status = ProviderOperationStatus::new();
        status.request_cancellation();
        assert_eq!(status.cancellation, CancellationState::Requested);
        status.mark_outcome_unknown();
        assert_eq!(status.cancellation, CancellationState::OutcomeUnknown);
        status.confirm_cancellation();
        assert_eq!(status.cancellation, CancellationState::Confirmed);
    }
}
