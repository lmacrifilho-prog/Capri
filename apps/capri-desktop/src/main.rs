//! Composition root e entry point do binário desktop Capri.

#![forbid(unsafe_code)]

use capri_application::ApplicationRuntime;

#[cfg(windows)]
fn create_application_runtime() -> ApplicationRuntime {
    match capri_infrastructure::windows_provider_profile_storage::open_default_repository() {
        Ok(repository) => ApplicationRuntime::with_provider_profile_repository(repository),
        Err(_) => ApplicationRuntime::with_provider_profile_storage_unavailable(),
    }
}

#[cfg(not(windows))]
fn create_application_runtime() -> ApplicationRuntime {
    ApplicationRuntime::with_provider_profile_storage_unavailable()
}

fn main() {
    let runtime = create_application_runtime();
    capri_desktop::run(runtime);
}
