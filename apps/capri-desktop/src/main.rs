//! Composition root e entry point do binário desktop Capri.

#![forbid(unsafe_code)]

use capri_application::{
    ApplicationRuntime,
    provider_gateway::ProviderProfileRepository,
};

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
    use capri_application::provider_gateway::RepositoryFailure;
    use capri_application::ProviderProfileStorageStatus;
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

    #[test]
    fn startup_composes_and_exposes_the_durable_profile_repository() {
        let path = unique_database_path();

        {
            let runtime = compose_runtime(|| SqliteProviderProfileRepository::open(&path));
            assert_eq!(
                runtime.provider_profile_storage_status(),
                ProviderProfileStorageStatus::Ready
            );

            let repository = runtime
                .provider_profile_repository()
                .expect("a successful storage open must be exposed by the runtime");
            assert!(
                repository
                    .list_profiles()
                    .expect("the composed repository should be readable")
                    .is_empty()
            );
        }

        let reopened = SqliteProviderProfileRepository::open(&path)
            .expect("the runtime database should remain reopenable");
        assert!(
            reopened
                .list_profiles()
                .expect("the reopened database should be readable")
                .is_empty()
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
