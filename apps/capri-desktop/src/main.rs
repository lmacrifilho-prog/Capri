//! Composition root e entry point do binário desktop Capri.

#![forbid(unsafe_code)]

use capri_application::{ApplicationRuntime, provider_gateway::ProviderProfileRepository};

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
fn create_application_runtime() -> ApplicationRuntime {
    compose_runtime(|| {
        capri_infrastructure::windows_provider_profile_storage::open_default_repository()
    })
}

#[cfg(not(windows))]
fn create_application_runtime() -> ApplicationRuntime {
    ApplicationRuntime::with_provider_profile_storage_unavailable()
}

fn main() {
    let runtime = create_application_runtime();
    capri_desktop::run(runtime);
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_application::ProviderProfileStorageStatus;
    use capri_application::provider_gateway::RepositoryFailure;
    use capri_domain::{
        ModelId, ProfileId, ProviderEndpoint, ProviderId, ProviderModelKey, ProviderProfile,
    };
    use capri_infrastructure::sqlite_provider_profile_repository::SqliteProviderProfileRepository;
    use std::time::{SystemTime, UNIX_EPOCH};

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

    fn sample_profile() -> ProviderProfile {
        ProviderProfile::new_awaiting_connection_test(
            ProfileId::new("runtime-profile").unwrap(),
            "Runtime integration profile",
            ProviderModelKey::new(
                ProviderId::new("example-provider").unwrap(),
                ModelId::new("example-model-v1").unwrap(),
            ),
            ProviderEndpoint::parse("https://api.example.com/v1").unwrap(),
            None,
            30,
        )
        .expect("the synthetic test profile should be valid")
    }

    #[test]
    fn startup_composes_durable_profile_crud_and_reopens_persisted_state() {
        let path = unique_database_path();
        let profile = sample_profile();
        let mut disabled_profile = profile.clone();

        {
            let runtime = compose_runtime(|| SqliteProviderProfileRepository::open(&path));
            assert_eq!(
                runtime.provider_profile_storage_status(),
                ProviderProfileStorageStatus::Ready
            );

            let repository = runtime
                .provider_profile_repository()
                .expect("a successful storage open must be exposed by the runtime");
            repository
                .save_awaiting_connection_test(&profile)
                .expect("the composed repository should persist a pending profile");
            assert_eq!(
                repository.find_by_id(profile.id()).unwrap(),
                Some(profile.clone())
            );
            assert_eq!(repository.list_profiles().unwrap(), vec![profile.clone()]);

            assert!(
                repository.set_disabled(profile.id()).unwrap(),
                "a pending profile should transition to Disabled"
            );
            disabled_profile.disable();
            assert_eq!(
                repository.find_by_id(profile.id()).unwrap(),
                Some(disabled_profile.clone())
            );
        }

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
                repository.find_by_id(profile.id()).unwrap(),
                Some(disabled_profile)
            );
            assert!(
                repository.delete(profile.id()).unwrap(),
                "the persisted profile should be removable through the runtime handle"
            );
            assert_eq!(repository.find_by_id(profile.id()).unwrap(), None);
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
            Err(RepositoryFailure::Unavailable)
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
