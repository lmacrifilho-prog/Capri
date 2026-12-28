//! Caso de uso para abrir uma sessão de navegação isolada.
//!
//! A camada de apresentação declara a intenção; somente um adaptador aprovado
//! pode criar a sessão. A UI não recebe handles, caminhos nem objetos WebView2.

use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserLaunchFailure {
    NotConfigured,
    InvalidOrUnsafeUrl,
    PrivateStorageUnavailable,
    NetworkPolicyUnavailable,
    BrowserThreadUnavailable,
}

/// Port de Infrastructure para abrir uma sessão privada, isolada e explícita.
pub trait BrowserLaunchPort: Send + Sync {
    fn launch_isolated_session(&self, initial_url: &str) -> Result<(), BrowserLaunchFailure>;
}

#[derive(Clone)]
pub struct BrowserLaunchService {
    port: Arc<dyn BrowserLaunchPort>,
}

impl std::fmt::Debug for BrowserLaunchService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("BrowserLaunchService([isolated-browser-port])")
    }
}

impl BrowserLaunchService {
    pub fn new(port: Arc<dyn BrowserLaunchPort>) -> Self {
        Self { port }
    }

    /// Delega uma intenção explícita; validação final e controles do browser
    /// permanecem obrigatórios no adaptador Windows.
    pub fn launch_isolated_session(&self, initial_url: &str) -> Result<(), BrowserLaunchFailure> {
        if initial_url.trim().is_empty() {
            return Err(BrowserLaunchFailure::InvalidOrUnsafeUrl);
        }
        self.port.launch_isolated_session(initial_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ApplicationRuntime;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct RecordingBrowserPort {
        calls: AtomicUsize,
        last_url: Mutex<Option<String>>,
    }

    impl BrowserLaunchPort for RecordingBrowserPort {
        fn launch_isolated_session(&self, initial_url: &str) -> Result<(), BrowserLaunchFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            *self.last_url.lock().unwrap() = Some(initial_url.to_owned());
            Ok(())
        }
    }

    #[test]
    fn browser_is_unavailable_until_an_adapter_is_composed() {
        let runtime = ApplicationRuntime::start();
        assert!(runtime.browser_launch_service().is_none());
    }

    #[test]
    fn explicit_launch_is_delegated_through_the_application_port() {
        let port = Arc::new(RecordingBrowserPort::default());
        let runtime = ApplicationRuntime::start().with_browser_launch_port(port.clone());
        let service = runtime
            .browser_launch_service()
            .expect("the composed browser port should be exposed by Application");

        service
            .launch_isolated_session("https://example.com/")
            .unwrap();

        assert_eq!(port.calls.load(Ordering::SeqCst), 1);
        assert_eq!(
            port.last_url.lock().unwrap().as_deref(),
            Some("https://example.com/")
        );
    }

    #[test]
    fn empty_address_is_rejected_before_the_adapter_is_called() {
        let port = Arc::new(RecordingBrowserPort::default());
        let runtime = ApplicationRuntime::start().with_browser_launch_port(port.clone());
        let service = runtime.browser_launch_service().unwrap();

        assert_eq!(
            service.launch_isolated_session("  "),
            Err(BrowserLaunchFailure::InvalidOrUnsafeUrl)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }

    struct NetworkPolicyUnavailablePort;

    impl BrowserLaunchPort for NetworkPolicyUnavailablePort {
        fn launch_isolated_session(&self, _initial_url: &str) -> Result<(), BrowserLaunchFailure> {
            Err(BrowserLaunchFailure::NetworkPolicyUnavailable)
        }
    }

    #[test]
    fn network_policy_startup_failure_is_propagated_to_the_caller() {
        let runtime = ApplicationRuntime::start()
            .with_browser_launch_port(Arc::new(NetworkPolicyUnavailablePort));
        let service = runtime.browser_launch_service().unwrap();

        assert_eq!(
            service.launch_isolated_session("https://example.com/"),
            Err(BrowserLaunchFailure::NetworkPolicyUnavailable)
        );
    }
}
