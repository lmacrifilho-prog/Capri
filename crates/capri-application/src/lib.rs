//! Camada de aplicação e composição de casos de uso Capri.
//!
//! O bootstrap inicial é puro e não inicia rede, armazenamento ou processos.

#![forbid(unsafe_code)]

pub mod provider_connection;
pub mod provider_gateway;

use capri_domain::{
    CAPRI_IDENTITY, ProductIdentity, ProfileId, ProviderProfile, ProviderProfileState,
    SupportedModelCatalog,
};
use provider_gateway::{
    ProviderConfigurationAdapter, ProviderProfileDraft, ProviderProfileRepository,
    ProviderSecretStore, ProviderSetupError, ProviderSetupService, RepositoryFailure,
};
use std::sync::{Arc, Mutex, MutexGuard};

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
        A: ProviderConfigurationAdapter,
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

    pub fn set_disabled(&self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
        self.lock()?.set_disabled(profile_id)
    }

    /// Parses a UI-supplied opaque identifier before disabling a pending profile.
    pub fn set_disabled_by_id(&self, profile_id: &str) -> Result<bool, RepositoryFailure> {
        let profile_id =
            ProfileId::new(profile_id).map_err(|_| RepositoryFailure::InvalidState)?;
        self.set_disabled(&profile_id)
    }

    pub fn delete(&self, profile_id: &ProfileId) -> Result<bool, RepositoryFailure> {
        self.lock()?.delete(profile_id)
    }

    /// Removes profile metadata only; credential revocation remains a separate operation.
    pub fn delete_by_id(&self, profile_id: &str) -> Result<bool, RepositoryFailure> {
        let profile_id =
            ProfileId::new(profile_id).map_err(|_| RepositoryFailure::InvalidState)?;
        self.delete(&profile_id)
    }
}

#[derive(Debug, Clone)]
pub struct ApplicationRuntime {
    identity: ProductIdentity,
    profile_repository: Option<ProviderProfileRepositoryHandle>,
    profile_storage_status: ProviderProfileStorageStatus,
}

impl ApplicationRuntime {
    /// Creates a pure runtime with provider-profile storage not yet composed.
    pub const fn start() -> Self {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: None,
            profile_storage_status: ProviderProfileStorageStatus::NotConfigured,
        }
    }

    pub fn with_provider_profile_repository<R>(repository: R) -> Self
    where
        R: ProviderProfileRepository + 'static,
    {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: Some(ProviderProfileRepositoryHandle::new(repository)),
            profile_storage_status: ProviderProfileStorageStatus::Ready,
        }
    }

    /// Records a fail-closed storage startup failure without creating a fallback.
    pub const fn with_provider_profile_storage_unavailable() -> Self {
        Self {
            identity: CAPRI_IDENTITY,
            profile_repository: None,
            profile_storage_status: ProviderProfileStorageStatus::Unavailable,
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_starts_with_capri_identity_and_storage_unconfigured() {
        let runtime = ApplicationRuntime::start();
        assert_eq!(runtime.identity().name(), "Capri");
        assert_eq!(
            runtime.provider_profile_storage_status(),
            ProviderProfileStorageStatus::NotConfigured
        );
        assert!(runtime.provider_profile_repository().is_none());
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
