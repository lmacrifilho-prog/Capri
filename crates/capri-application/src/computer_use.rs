//! Application port and bounded service for read-only desktop observation.

use capri_domain::computer_use::{
    AccessibilityNodeSnapshot, CapturedWindowFrame, DesktopWindowSnapshot, ObservationFailure,
    WindowInspectionSnapshot, WindowTargetId,
};
use std::sync::Arc;
use std::time::Duration;

const MAX_OBSERVATION_TIMEOUT: Duration = Duration::from_secs(30);

/// Infrastructure contract intentionally exposes only read-only operations.
/// It contains no mouse, keyboard, clipboard-write, UIA action or process-launch API.
pub trait DesktopObservationPort: Send + Sync {
    fn list_windows(
        &self,
        timeout: Duration,
    ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure>;

    fn inspect_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<WindowInspectionSnapshot, ObservationFailure>;

    fn capture_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<CapturedWindowFrame, ObservationFailure>;
}

#[derive(Clone)]
pub struct DesktopObservationService {
    port: Arc<dyn DesktopObservationPort>,
}

impl std::fmt::Debug for DesktopObservationService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DesktopObservationService([read-only-port])")
    }
}

impl DesktopObservationService {
    pub fn new(port: Arc<dyn DesktopObservationPort>) -> Self {
        Self { port }
    }

    pub fn list_windows(
        &self,
        timeout: Duration,
    ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
        validate_timeout(timeout)?;
        self.port.list_windows(timeout)
    }

    pub fn inspect_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
        validate_timeout(timeout)?;
        self.port.inspect_window(target, timeout)
    }

    pub fn capture_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<CapturedWindowFrame, ObservationFailure> {
        validate_timeout(timeout)?;
        self.port.capture_window(target, timeout)
    }
}

fn validate_timeout(timeout: Duration) -> Result<(), ObservationFailure> {
    if timeout.is_zero() || timeout > MAX_OBSERVATION_TIMEOUT {
        return Err(ObservationFailure::InvalidRequest);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::computer_use::{ScreenRect, WindowTargetId};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct RecordingObservationPort {
        calls: AtomicUsize,
    }

    impl DesktopObservationPort for RecordingObservationPort {
        fn list_windows(
            &self,
            _timeout: Duration,
        ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(vec![DesktopWindowSnapshot {
                target_id: WindowTargetId::new("window-1").unwrap(),
                process_id: 42,
                title: "Example".to_owned(),
                class_name: "ExampleWindow".to_owned(),
                bounds: Some(ScreenRect::new(0, 0, 640, 480)),
            }])
        }

        fn inspect_window(
            &self,
            _target: &WindowTargetId,
            _timeout: Duration,
        ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(WindowInspectionSnapshot {
                window: DesktopWindowSnapshot {
                    target_id: WindowTargetId::new("window-1").unwrap(),
                    process_id: 42,
                    title: "Example".to_owned(),
                    class_name: "ExampleWindow".to_owned(),
                    bounds: None,
                },
                nodes: vec![AccessibilityNodeSnapshot {
                    id: "n1".to_owned(),
                    parent_id: None,
                    role: "window".to_owned(),
                    name: Some("Example".to_owned()),
                    depth: 0,
                    bounds: None,
                }],
                visited_nodes: 1,
                truncated: false,
            })
        }

        fn capture_window(
            &self,
            _target: &WindowTargetId,
            _timeout: Duration,
        ) -> Result<CapturedWindowFrame, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(CapturedWindowFrame {
                width: 1,
                height: 1,
                rgba_premultiplied: vec![0, 0, 0, 255],
            })
        }
    }

    #[test]
    fn desktop_observation_is_unavailable_until_an_adapter_is_composed() {
        let runtime = crate::ApplicationRuntime::start();
        assert!(runtime.desktop_observation_service().is_none());
    }

    #[test]
    fn read_only_operations_are_delegated_to_the_port() {
        let port = Arc::new(RecordingObservationPort::default());
        let service = DesktopObservationService::new(port.clone());
        let windows = service.list_windows(Duration::from_secs(3)).unwrap();
        let target = &windows[0].target_id;

        assert_eq!(
            service
                .inspect_window(target, Duration::from_secs(3))
                .unwrap()
                .visited_nodes,
            1
        );
        assert_eq!(
            service
                .capture_window(target, Duration::from_secs(3))
                .unwrap()
                .rgba_premultiplied
                .len(),
            4
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn invalid_timeout_is_rejected_before_infrastructure_is_called() {
        let port = Arc::new(RecordingObservationPort::default());
        let service = DesktopObservationService::new(port.clone());

        assert_eq!(
            service.list_windows(Duration::ZERO),
            Err(ObservationFailure::InvalidRequest)
        );
        assert_eq!(
            service.list_windows(Duration::from_secs(31)),
            Err(ObservationFailure::InvalidRequest)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }
}
