//! Application port and bounded service for read-only desktop observation.

use capri_domain::computer_use::{
    AccessibilityNodeSnapshot, CapturedWindowFrame, DesktopWindowSnapshot, ObservationFailure,
    ScreenRect, WindowInspectionSnapshot, WindowTargetId,
};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const MAX_OBSERVATION_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_WINDOWS: usize = 128;
const MAX_TREE_NODES: usize = 1_024;
const MAX_TREE_DEPTH: u8 = 16;
const MAX_NODE_ID_CHARS: usize = 64;
const MAX_ROLE_CHARS: usize = 64;
const MAX_LABEL_CHARS: usize = 160;
const MAX_FRAME_PIXELS: u64 = 16_000_000;
const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;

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
    worker_in_flight: Arc<AtomicBool>,
}

impl std::fmt::Debug for DesktopObservationService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DesktopObservationService([read-only-port])")
    }
}

impl DesktopObservationService {
    pub fn new(port: Arc<dyn DesktopObservationPort>) -> Self {
        Self {
            port,
            worker_in_flight: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Runs one native observation worker at a time.
    ///
    /// A timed-out operation keeps the slot occupied until its worker really
    /// exits. This prevents repeated timeouts from creating unbounded blocked
    /// COM/capture threads. A worker panic also releases the slot.
    fn execute_bounded<T, F>(
        &self,
        timeout: Duration,
        operation: F,
    ) -> Result<T, ObservationFailure>
    where
        T: Send + 'static,
        F: FnOnce(Arc<dyn DesktopObservationPort>) -> Result<T, ObservationFailure>
            + Send
            + 'static,
    {
        if self
            .worker_in_flight
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(ObservationFailure::WorkerBusy);
        }

        let worker_slot = Arc::clone(&self.worker_in_flight);
        let port = Arc::clone(&self.port);
        let (sender, receiver) = mpsc::sync_channel(1);
        let spawn = thread::Builder::new()
            .name("capri-desktop-observation".to_owned())
            .spawn(move || {
                let release = InFlightGuard(worker_slot);
                let result = operation(port);
                drop(release);
                let _ = sender.send(result);
            });

        if spawn.is_err() {
            self.worker_in_flight.store(false, Ordering::Release);
            return Err(ObservationFailure::Unavailable);
        }
        drop(spawn);

        match receiver.recv_timeout(timeout) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => Err(ObservationFailure::Timeout),
            Err(RecvTimeoutError::Disconnected) => Err(ObservationFailure::ProviderFailure),
        }
    }

    pub fn list_windows(
        &self,
        timeout: Duration,
    ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
        validate_timeout(timeout)?;
        let windows = self.execute_bounded(timeout, move |port| port.list_windows(timeout))?;
        validate_windows(&windows)?;
        Ok(windows)
    }

    pub fn inspect_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
        validate_timeout(timeout)?;
        let target = target.clone();
        let snapshot = self.execute_bounded(timeout, move |port| {
            port.inspect_window(&target, timeout)
        })?;
        validate_inspection(&target, &snapshot)?;
        Ok(snapshot)
    }

    pub fn capture_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<CapturedWindowFrame, ObservationFailure> {
        validate_timeout(timeout)?;
        let target = target.clone();
        let frame = self.execute_bounded(timeout, move |port| {
            port.capture_window(&target, timeout)
        })?;
        validate_frame(&frame)?;
        Ok(frame)
    }
}

struct InFlightGuard(Arc<AtomicBool>);

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn validate_timeout(timeout: Duration) -> Result<(), ObservationFailure> {
    if timeout.is_zero() || timeout > MAX_OBSERVATION_TIMEOUT {
        return Err(ObservationFailure::InvalidRequest);
    }
    Ok(())
}

fn validate_windows(windows: &[DesktopWindowSnapshot]) -> Result<(), ObservationFailure> {
    if windows.len() > MAX_WINDOWS {
        return Err(ObservationFailure::ResourceLimit);
    }

    let mut target_ids = HashSet::with_capacity(windows.len());
    for window in windows {
        if !target_ids.insert(window.target_id.as_str()) {
            return Err(ObservationFailure::ProviderFailure);
        }
        if window.title.chars().count() > MAX_LABEL_CHARS
            || window.class_name.chars().count() > MAX_LABEL_CHARS
            || window.bounds.is_some_and(|bounds| !valid_rect(bounds))
        {
            return Err(ObservationFailure::ResourceLimit);
        }
    }
    Ok(())
}

fn validate_inspection(
    requested_target: &WindowTargetId,
    snapshot: &WindowInspectionSnapshot,
) -> Result<(), ObservationFailure> {
    if &snapshot.window.target_id != requested_target {
        return Err(ObservationFailure::StaleTarget);
    }
    if snapshot.nodes.len() > MAX_TREE_NODES || snapshot.visited_nodes > MAX_TREE_NODES {
        return Err(ObservationFailure::ResourceLimit);
    }
    if snapshot.visited_nodes < snapshot.nodes.len() {
        return Err(ObservationFailure::ProviderFailure);
    }

    let mut node_ids = HashSet::with_capacity(snapshot.nodes.len());
    for node in &snapshot.nodes {
        validate_node(node)?;
        if !node_ids.insert(node.id.as_str()) {
            return Err(ObservationFailure::ProviderFailure);
        }
    }
    for node in &snapshot.nodes {
        if let Some(parent_id) = node.parent_id.as_deref() {
            if !node_ids.contains(parent_id) {
                return Err(ObservationFailure::ProviderFailure);
            }
        }
    }
    Ok(())
}

fn validate_node(node: &AccessibilityNodeSnapshot) -> Result<(), ObservationFailure> {
    if node.id.is_empty()
        || node.id.chars().count() > MAX_NODE_ID_CHARS
        || node.role.is_empty()
        || node.role.chars().count() > MAX_ROLE_CHARS
        || node.depth > MAX_TREE_DEPTH
        || node.bounds.is_some_and(|bounds| !valid_rect(bounds))
        || node
            .name
            .as_ref()
            .is_some_and(|name| name.chars().count() > MAX_LABEL_CHARS)
        || node
            .parent_id
            .as_ref()
            .is_some_and(|id| id.is_empty() || id.chars().count() > MAX_NODE_ID_CHARS)
    {
        return Err(ObservationFailure::ResourceLimit);
    }
    Ok(())
}

fn valid_rect(rect: ScreenRect) -> bool {
    if rect.width == 0 || rect.height == 0 || rect.width > 32_768 || rect.height > 32_768 {
        return false;
    }
    u64::from(rect.width) * u64::from(rect.height) <= MAX_FRAME_PIXELS
}

fn validate_frame(frame: &CapturedWindowFrame) -> Result<(), ObservationFailure> {
    if frame.width == 0 || frame.height == 0 {
        return Err(ObservationFailure::ResourceLimit);
    }

    let pixels = u64::from(frame.width)
        .checked_mul(u64::from(frame.height))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if pixels > MAX_FRAME_PIXELS {
        return Err(ObservationFailure::ResourceLimit);
    }

    let expected_bytes = usize::try_from(pixels)
        .ok()
        .and_then(|value| value.checked_mul(4))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if expected_bytes > MAX_FRAME_BYTES || frame.rgba_premultiplied.len() != expected_bytes {
        return Err(ObservationFailure::ResourceLimit);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::computer_use::ScreenRect;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TestObservationPort {
        windows: Vec<DesktopWindowSnapshot>,
        inspection: WindowInspectionSnapshot,
        frame: CapturedWindowFrame,
        calls: AtomicUsize,
    }

    impl TestObservationPort {
        fn new() -> Self {
            let target_id = WindowTargetId::new("window-1").unwrap();
            Self {
                windows: vec![DesktopWindowSnapshot {
                    target_id: target_id.clone(),
                    process_id: 42,
                    title: "Example".to_owned(),
                    class_name: "ExampleWindow".to_owned(),
                    bounds: Some(ScreenRect::new(0, 0, 640, 480)),
                }],
                inspection: WindowInspectionSnapshot {
                    window: DesktopWindowSnapshot {
                        target_id,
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
                },
                frame: CapturedWindowFrame {
                    width: 1,
                    height: 1,
                    rgba_premultiplied: vec![0, 0, 0, 255],
                },
                calls: AtomicUsize::new(0),
            }
        }
    }

    impl DesktopObservationPort for TestObservationPort {
        fn list_windows(
            &self,
            _timeout: Duration,
        ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.windows.clone())
        }

        fn inspect_window(
            &self,
            _target: &WindowTargetId,
            _timeout: Duration,
        ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.inspection.clone())
        }

        fn capture_window(
            &self,
            _target: &WindowTargetId,
            _timeout: Duration,
        ) -> Result<CapturedWindowFrame, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.frame.clone())
        }
    }

    struct BlockingObservationPort {
        delegate: TestObservationPort,
        first_call: AtomicBool,
        started: mpsc::Sender<()>,
        release: std::sync::Mutex<mpsc::Receiver<()>>,
    }

    impl BlockingObservationPort {
        fn block_first_call(&self) -> Result<(), ObservationFailure> {
            if self.first_call.swap(false, Ordering::SeqCst) {
                self.started
                    .send(())
                    .map_err(|_| ObservationFailure::ProviderFailure)?;
                self.release
                    .lock()
                    .map_err(|_| ObservationFailure::ProviderFailure)?
                    .recv()
                    .map_err(|_| ObservationFailure::ProviderFailure)?;
            }
            Ok(())
        }
    }

    impl DesktopObservationPort for BlockingObservationPort {
        fn list_windows(
            &self,
            timeout: Duration,
        ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
            self.block_first_call()?;
            self.delegate.list_windows(timeout)
        }

        fn inspect_window(
            &self,
            target: &WindowTargetId,
            timeout: Duration,
        ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
            self.block_first_call()?;
            self.delegate.inspect_window(target, timeout)
        }

        fn capture_window(
            &self,
            target: &WindowTargetId,
            timeout: Duration,
        ) -> Result<CapturedWindowFrame, ObservationFailure> {
            self.block_first_call()?;
            self.delegate.capture_window(target, timeout)
        }
    }

    #[test]
    fn desktop_observation_is_unavailable_until_an_adapter_is_composed() {
        let runtime = crate::ApplicationRuntime::start();
        assert!(runtime.desktop_observation_service().is_none());
    }

    #[test]
    fn read_only_operations_are_delegated_to_the_port() {
        let port = Arc::new(TestObservationPort::new());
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
        let port = Arc::new(TestObservationPort::new());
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

    #[test]
    fn window_list_is_bounded() {
        let mut port = TestObservationPort::new();
        port.windows = (0..=MAX_WINDOWS)
            .map(|index| DesktopWindowSnapshot {
                target_id: WindowTargetId::new(format!("window-{index}")).unwrap(),
                process_id: 42,
                title: "Window".to_owned(),
                class_name: "WindowClass".to_owned(),
                bounds: None,
            })
            .collect();
        let service = DesktopObservationService::new(Arc::new(port));
        assert_eq!(
            service.list_windows(Duration::from_secs(1)),
            Err(ObservationFailure::ResourceLimit)
        );
    }

    #[test]
    fn window_list_rejects_duplicate_target_ids() {
        let mut port = TestObservationPort::new();
        let duplicate = port.windows[0].clone();
        port.windows.push(duplicate);
        let service = DesktopObservationService::new(Arc::new(port));
        assert_eq!(
            service.list_windows(Duration::from_secs(1)),
            Err(ObservationFailure::ProviderFailure)
        );
    }

    #[test]
    fn inspection_rejects_a_stale_or_mismatched_target() {
        let port = TestObservationPort::new();
        let service = DesktopObservationService::new(Arc::new(port));
        let wrong_target = WindowTargetId::new("window-2").unwrap();
        assert_eq!(
            service.inspect_window(&wrong_target, Duration::from_secs(1)),
            Err(ObservationFailure::StaleTarget)
        );
    }

    #[test]
    fn inspection_rejects_excessive_tree_depth_and_oversized_names() {
        let mut port = TestObservationPort::new();
        port.inspection.nodes[0].depth = MAX_TREE_DEPTH + 1;
        let service = DesktopObservationService::new(Arc::new(port));
        let target = WindowTargetId::new("window-1").unwrap();
        assert_eq!(
            service.inspect_window(&target, Duration::from_secs(1)),
            Err(ObservationFailure::ResourceLimit)
        );
    }

    #[test]
    fn captured_frame_requires_exact_bounded_rgba_storage() {
        let mut port = TestObservationPort::new();
        port.frame.rgba_premultiplied.pop();
        let service = DesktopObservationService::new(Arc::new(port));
        let target = WindowTargetId::new("window-1").unwrap();
        assert_eq!(
            service.capture_window(&target, Duration::from_secs(1)),
            Err(ObservationFailure::ResourceLimit)
        );
    }
    #[test]
    fn timed_out_observation_keeps_worker_slot_until_blocking_call_finishes() {
        use std::sync::mpsc;
        use std::time::Instant;

        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let port = Arc::new(BlockingObservationPort {
            delegate: TestObservationPort::new(),
            first_call: AtomicBool::new(true),
            started: started_tx,
            release: std::sync::Mutex::new(release_rx),
        });
        let service = DesktopObservationService::new(port);

        assert_eq!(
            service.list_windows(Duration::from_millis(25)),
            Err(ObservationFailure::Timeout)
        );
        started_rx
            .recv_timeout(Duration::from_secs(1))
            .expect("the native worker should have started");

        assert_eq!(
            service.list_windows(Duration::from_secs(1)),
            Err(ObservationFailure::WorkerBusy),
            "a timeout must not free the slot while the native call is still blocked"
        );

        release_tx
            .send(())
            .expect("the blocked worker should still be waiting");

        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            match service.list_windows(Duration::from_secs(1)) {
                Ok(windows) => {
                    assert_eq!(windows.len(), 1);
                    break;
                }
                Err(ObservationFailure::WorkerBusy) if Instant::now() < deadline => {
                    thread::yield_now();
                }
                other => panic!("unexpected result after releasing the worker: {other:?}"),
            }
        }
    }

}
