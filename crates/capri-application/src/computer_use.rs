//! Application port and bounded service for read-only desktop observation.

use capri_domain::computer_use::{
    AccessibilityNodeSnapshot, CapturedWindowFrame, DesktopWindowSnapshot, FrameRegion,
    ObservationFailure, OcrFallbackReason, OcrLineSnapshot, ScreenRect, WindowInspectionSnapshot,
    WindowOcrObservation, WindowTargetId,
};
use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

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
        let worker_target = target.clone();
        let snapshot = self.execute_bounded(timeout, move |port| {
            port.inspect_window(&worker_target, timeout)
        })?;
        validate_inspection(target, &snapshot)?;
        Ok(snapshot)
    }

    pub fn capture_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<CapturedWindowFrame, ObservationFailure> {
        validate_timeout(timeout)?;
        let target = target.clone();
        let frame =
            self.execute_bounded(timeout, move |port| port.capture_window(&target, timeout))?;
        validate_frame(&frame)?;
        Ok(frame)
    }
}

/// Local OCR adapter. The implementation receives a single captured frame and
/// an explicit frame-relative crop; it must not read files, access the network,
/// persist pixels, or inspect pixels outside the requested region.
pub trait LocalOcrPort: Send + Sync {
    fn recognize_region(
        &self,
        frame: &CapturedWindowFrame,
        region: FrameRegion,
    ) -> Result<Vec<OcrLineSnapshot>, ObservationFailure>;
}

/// Audit port for an authorized local OCR fallback. Implementations must persist
/// only a fixed reason code and timestamp, never target, region, image, or OCR text.
pub trait OcrFallbackAuditPort: Send + Sync {
    fn record_attempt(&self, reason: OcrFallbackReason) -> Result<(), OcrFallbackAuditFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OcrFallbackAuditFailure {
    Unavailable,
}

/// Read-only OCR orchestration: capture, crop, local OCR, then revalidate target.
#[derive(Clone)]
pub struct DesktopOcrObservationService {
    desktop: DesktopObservationService,
    port: Arc<dyn LocalOcrPort>,
    audit: Arc<dyn OcrFallbackAuditPort>,
    worker_in_flight: Arc<AtomicBool>,
}

impl std::fmt::Debug for DesktopOcrObservationService {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("DesktopOcrObservationService([local-ocr-port])")
    }
}

impl DesktopOcrObservationService {
    pub fn new(
        desktop: DesktopObservationService,
        port: Arc<dyn LocalOcrPort>,
        audit: Arc<dyn OcrFallbackAuditPort>,
    ) -> Self {
        Self {
            desktop,
            port,
            audit,
            worker_in_flight: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Recognize only a caller-authorized crop of the current window frame.
    ///
    /// The outer service worker remains in-flight after timeout until OCR really
    /// exits. A target revalidation after inference prevents results from being
    /// returned for a closed, replaced, or expired window.
    pub fn recognize_window_region(
        &self,
        target: &WindowTargetId,
        region: FrameRegion,
        reason: OcrFallbackReason,
        timeout: Duration,
    ) -> Result<WindowOcrObservation, ObservationFailure> {
        validate_timeout(timeout)?;
        validate_region_shape(region)?;

        let started = Instant::now();
        let initial_inspection = self
            .desktop
            .inspect_window(target, remaining_timeout(timeout, started)?)?;
        if initial_inspection.window.target_id != *target
            || initial_inspection.truncated
            || initial_inspection.window.bounds.is_none()
        {
            return Err(ObservationFailure::AccessDenied);
        }

        let frame = self
            .desktop
            .capture_window(target, remaining_timeout(timeout, started)?)?;
        validate_frame(&frame)?;
        validate_region_in_frame(region, frame.width, frame.height)?;

        let frame_width = frame.width;
        let frame_height = frame.height;
        let captured_inspection = self
            .desktop
            .inspect_window(target, remaining_timeout(timeout, started)?)?;
        if captured_inspection.window.target_id != *target
            || captured_inspection.truncated
            || captured_inspection.window.bounds != initial_inspection.window.bounds
        {
            return Err(ObservationFailure::StaleTarget);
        }
        validate_password_exclusion(&captured_inspection, region, frame_width, frame_height)?;
        validate_ocr_fallback_reason(
            &captured_inspection,
            region,
            frame_width,
            frame_height,
            reason,
        )?;
        let audit = Arc::clone(&self.audit);
        let lines = self.execute_bounded(remaining_timeout(timeout, started)?, move |port| {
            audit
                .record_attempt(reason)
                .map_err(|_| ObservationFailure::AuditUnavailable)?;
            port.recognize_region(&frame, region)
        })?;

        validate_ocr_lines(&lines, region)?;
        let final_timeout = remaining_timeout(timeout, started)?;
        let final_inspection = self.desktop.inspect_window(target, final_timeout)?;
        if final_inspection.window.target_id != *target
            || final_inspection.truncated
            || final_inspection.window.bounds != captured_inspection.window.bounds
        {
            return Err(ObservationFailure::StaleTarget);
        }
        validate_password_exclusion(&final_inspection, region, frame_width, frame_height)?;
        validate_ocr_fallback_reason(&final_inspection, region, frame_width, frame_height, reason)?;

        let total_characters: usize = lines.iter().map(|line| line.characters.len()).sum();
        let mean_match_score = (total_characters > 0).then(|| {
            lines
                .iter()
                .flat_map(|line| {
                    line.characters
                        .iter()
                        .map(|character| character.match_score)
                })
                .sum::<f32>()
                / total_characters as f32
        });

        Ok(WindowOcrObservation {
            target_id: target.clone(),
            frame_width,
            frame_height,
            requested_region: region,
            lines,
            mean_match_score,
        })
    }

    fn execute_bounded<T, F>(
        &self,
        timeout: Duration,
        operation: F,
    ) -> Result<T, ObservationFailure>
    where
        T: Send + 'static,
        F: FnOnce(Arc<dyn LocalOcrPort>) -> Result<T, ObservationFailure> + Send + 'static,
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
            .name("capri-local-ocr".to_owned())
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
}

fn remaining_timeout(total: Duration, started: Instant) -> Result<Duration, ObservationFailure> {
    total
        .checked_sub(started.elapsed())
        .filter(|remaining| !remaining.is_zero())
        .ok_or(ObservationFailure::Timeout)
}

fn validate_region_shape(region: FrameRegion) -> Result<(), ObservationFailure> {
    if region.width == 0
        || region.height == 0
        || region.width > 4_096
        || region.height > 4_096
        || u64::from(region.width) * u64::from(region.height) > 2_000_000
    {
        return Err(ObservationFailure::ResourceLimit);
    }
    Ok(())
}

fn validate_region_in_frame(
    region: FrameRegion,
    frame_width: u32,
    frame_height: u32,
) -> Result<(), ObservationFailure> {
    let right = region.x.checked_add(region.width);
    let bottom = region.y.checked_add(region.height);
    if right.is_none_or(|right| right > frame_width)
        || bottom.is_none_or(|bottom| bottom > frame_height)
    {
        return Err(ObservationFailure::InvalidRequest);
    }
    Ok(())
}

fn validate_password_exclusion(
    inspection: &WindowInspectionSnapshot,
    region: FrameRegion,
    frame_width: u32,
    frame_height: u32,
) -> Result<(), ObservationFailure> {
    if inspection.truncated {
        // A partial tree cannot prove the requested crop is free of protected controls.
        return Err(ObservationFailure::AccessDenied);
    }

    let window_bounds = inspection
        .window
        .bounds
        .ok_or(ObservationFailure::Unsupported)?;
    let screen_region = frame_region_to_screen(region, frame_width, frame_height, window_bounds)?;

    for node in &inspection.nodes {
        if !node.is_password {
            continue;
        }
        let Some(bounds) = node.bounds else {
            return Err(ObservationFailure::AccessDenied);
        };
        if bounds.width == 0 || bounds.height == 0 || screen_rect_intersects(screen_region, bounds)
        {
            return Err(ObservationFailure::AccessDenied);
        }
    }

    Ok(())
}

fn validate_ocr_fallback_reason(
    inspection: &WindowInspectionSnapshot,
    region: FrameRegion,
    frame_width: u32,
    frame_height: u32,
    reason: OcrFallbackReason,
) -> Result<(), ObservationFailure> {
    if inspection.truncated {
        return Err(ObservationFailure::AccessDenied);
    }
    let window_bounds = inspection
        .window
        .bounds
        .ok_or(ObservationFailure::Unsupported)?;
    let requested_screen_region =
        frame_region_to_screen(region, frame_width, frame_height, window_bounds)?;

    match reason {
        OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion => {
            for node in &inspection.nodes {
                let is_root_window = node.depth == 0 && node.role.eq_ignore_ascii_case("window");
                let has_accessible_name = !is_root_window
                    && node
                        .name
                        .as_deref()
                        .is_some_and(|name| !name.trim().is_empty());
                let exposes_semantic_pattern =
                    node.text_semantics_available || node.value_semantics_available;
                if !has_accessible_name && !exposes_semantic_pattern {
                    continue;
                }

                let bounds = node.bounds.ok_or(ObservationFailure::AccessDenied)?;
                if bounds.width == 0
                    || bounds.height == 0
                    || screen_rect_intersects(requested_screen_region, bounds)
                {
                    return Err(ObservationFailure::AccessDenied);
                }
            }
        }
    }
    Ok(())
}

fn frame_region_to_screen(
    region: FrameRegion,
    frame_width: u32,
    frame_height: u32,
    window_bounds: ScreenRect,
) -> Result<ScreenRect, ObservationFailure> {
    if frame_width == 0
        || frame_height == 0
        || window_bounds.width == 0
        || window_bounds.height == 0
    {
        return Err(ObservationFailure::Unsupported);
    }

    let right = region
        .x
        .checked_add(region.width)
        .filter(|right| *right <= frame_width)
        .ok_or(ObservationFailure::InvalidRequest)?;
    let bottom = region
        .y
        .checked_add(region.height)
        .filter(|bottom| *bottom <= frame_height)
        .ok_or(ObservationFailure::InvalidRequest)?;

    let left_offset = scale_edge(region.x, window_bounds.width, frame_width, false)?;
    let top_offset = scale_edge(region.y, window_bounds.height, frame_height, false)?;
    let right_offset = scale_edge(right, window_bounds.width, frame_width, true)?;
    let bottom_offset = scale_edge(bottom, window_bounds.height, frame_height, true)?;

    let left = i64::from(window_bounds.left) + i64::from(left_offset);
    let top = i64::from(window_bounds.top) + i64::from(top_offset);
    let width = right_offset
        .checked_sub(left_offset)
        .ok_or(ObservationFailure::ResourceLimit)?;
    let height = bottom_offset
        .checked_sub(top_offset)
        .ok_or(ObservationFailure::ResourceLimit)?;

    Ok(ScreenRect::new(
        i32::try_from(left).map_err(|_| ObservationFailure::ResourceLimit)?,
        i32::try_from(top).map_err(|_| ObservationFailure::ResourceLimit)?,
        width,
        height,
    ))
}

fn scale_edge(
    value: u32,
    screen_extent: u32,
    frame_extent: u32,
    round_up: bool,
) -> Result<u32, ObservationFailure> {
    let product = u64::from(value)
        .checked_mul(u64::from(screen_extent))
        .ok_or(ObservationFailure::ResourceLimit)?;
    let numerator = if round_up {
        product
            .checked_add(u64::from(frame_extent) - 1)
            .ok_or(ObservationFailure::ResourceLimit)?
    } else {
        product
    };
    u32::try_from(numerator / u64::from(frame_extent))
        .map_err(|_| ObservationFailure::ResourceLimit)
}

fn screen_rect_intersects(left: ScreenRect, right: ScreenRect) -> bool {
    let left_right = i64::from(left.left) + i64::from(left.width);
    let left_bottom = i64::from(left.top) + i64::from(left.height);
    let right_right = i64::from(right.left) + i64::from(right.width);
    let right_bottom = i64::from(right.top) + i64::from(right.height);

    i64::from(left.left) < right_right
        && left_right > i64::from(right.left)
        && i64::from(left.top) < right_bottom
        && left_bottom > i64::from(right.top)
}

fn validate_ocr_lines(
    lines: &[OcrLineSnapshot],
    region: FrameRegion,
) -> Result<(), ObservationFailure> {
    const MAX_OCR_LINES: usize = 128;
    const MAX_OCR_CHARACTERS: usize = 4_096;
    const MAX_OCR_LINE_LENGTH: usize = 512;

    if lines.len() > MAX_OCR_LINES {
        return Err(ObservationFailure::ResourceLimit);
    }

    let mut total_characters = 0usize;
    for line in lines {
        if line.text.chars().count() > MAX_OCR_LINE_LENGTH
            || line.characters.is_empty() && !line.text.is_empty()
            || !valid_match_score(line.match_score)
            || !region_contains(region, line.bounds)
        {
            return Err(ObservationFailure::ProviderFailure);
        }

        total_characters = total_characters
            .checked_add(line.characters.len())
            .ok_or(ObservationFailure::ResourceLimit)?;
        if total_characters > MAX_OCR_CHARACTERS {
            return Err(ObservationFailure::ResourceLimit);
        }

        for character in &line.characters {
            if character.character.is_control()
                || !valid_match_score(character.match_score)
                || !region_contains(region, character.bounds)
            {
                return Err(ObservationFailure::ProviderFailure);
            }
            // The selected template engine emits its low-confidence sentinel
            // below 0.50. Never return such text as an accepted observation.
            if character.match_score < 0.50 {
                return Err(ObservationFailure::LowConfidence);
            }
        }
    }

    Ok(())
}

fn valid_match_score(score: f32) -> bool {
    score.is_finite() && (0.0..=1.0).contains(&score)
}

fn region_contains(region: FrameRegion, bounds: FrameRegion) -> bool {
    bounds.width > 0
        && bounds.height > 0
        && bounds.x >= region.x
        && bounds.y >= region.y
        && bounds
            .x
            .checked_add(bounds.width)
            .is_some_and(|right| right <= region.x + region.width)
        && bounds
            .y
            .checked_add(bounds.height)
            .is_some_and(|bottom| bottom <= region.y + region.height)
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
        if let Some(parent_id) = node.parent_id.as_deref()
            && !node_ids.contains(parent_id)
        {
            return Err(ObservationFailure::ProviderFailure);
        }
    }
    Ok(())
}

fn validate_node(node: &AccessibilityNodeSnapshot) -> Result<(), ObservationFailure> {
    if node.is_password && node.name.is_some() {
        return Err(ObservationFailure::AccessDenied);
    }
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
    if expected_bytes > MAX_FRAME_BYTES || frame.rgba8.len() != expected_bytes {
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
                        text_semantics_available: false,
                        value_semantics_available: false,
                        is_password: false,
                    }],
                    visited_nodes: 1,
                    truncated: false,
                },
                frame: CapturedWindowFrame {
                    width: 1,
                    height: 1,
                    rgba8: vec![0, 0, 0, 255],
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
                .rgba8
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
        port.frame.rgba8.pop();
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

#[cfg(test)]
mod ocr_observation_tests {
    use super::*;
    use capri_domain::computer_use::OcrCharacterSnapshot;
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct OcrTestDesktopPort {
        inspections: Mutex<VecDeque<WindowInspectionSnapshot>>,
        frame: CapturedWindowFrame,
    }

    impl DesktopObservationPort for OcrTestDesktopPort {
        fn list_windows(
            &self,
            _timeout: Duration,
        ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
            Ok(Vec::new())
        }

        fn inspect_window(
            &self,
            _target: &WindowTargetId,
            _timeout: Duration,
        ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
            self.inspections
                .lock()
                .map_err(|_| ObservationFailure::ProviderFailure)?
                .pop_front()
                .ok_or(ObservationFailure::ProviderFailure)
        }

        fn capture_window(
            &self,
            _target: &WindowTargetId,
            _timeout: Duration,
        ) -> Result<CapturedWindowFrame, ObservationFailure> {
            Ok(self.frame.clone())
        }
    }

    struct FakeLocalOcrPort {
        lines: Vec<OcrLineSnapshot>,
        calls: AtomicUsize,
    }

    #[derive(Default)]
    struct FakeOcrFallbackAuditPort {
        attempts: AtomicUsize,
        should_fail: AtomicBool,
        reasons: Mutex<Vec<OcrFallbackReason>>,
    }

    impl OcrFallbackAuditPort for FakeOcrFallbackAuditPort {
        fn record_attempt(&self, reason: OcrFallbackReason) -> Result<(), OcrFallbackAuditFailure> {
            self.attempts.fetch_add(1, Ordering::SeqCst);
            if self.should_fail.load(Ordering::SeqCst) {
                return Err(OcrFallbackAuditFailure::Unavailable);
            }
            self.reasons
                .lock()
                .map_err(|_| OcrFallbackAuditFailure::Unavailable)?
                .push(reason);
            Ok(())
        }
    }

    impl LocalOcrPort for FakeLocalOcrPort {
        fn recognize_region(
            &self,
            _frame: &CapturedWindowFrame,
            _region: FrameRegion,
        ) -> Result<Vec<OcrLineSnapshot>, ObservationFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.lines.clone())
        }
    }

    fn target() -> WindowTargetId {
        WindowTargetId::new("ocr-window").unwrap()
    }

    fn inspection(
        bounds: ScreenRect,
        nodes: Vec<AccessibilityNodeSnapshot>,
        truncated: bool,
    ) -> WindowInspectionSnapshot {
        WindowInspectionSnapshot {
            window: DesktopWindowSnapshot {
                target_id: target(),
                process_id: 75,
                title: "Test window".to_owned(),
                class_name: "TestWindow".to_owned(),
                bounds: Some(bounds),
            },
            visited_nodes: nodes.len(),
            nodes,
            truncated,
        }
    }

    fn normal_node() -> AccessibilityNodeSnapshot {
        AccessibilityNodeSnapshot {
            id: "root".to_owned(),
            parent_id: None,
            role: "window".to_owned(),
            name: Some("Test window".to_owned()),
            depth: 0,
            bounds: Some(ScreenRect::new(0, 0, 10, 10)),
            text_semantics_available: false,
            value_semantics_available: false,
            is_password: false,
        }
    }

    fn password_node(bounds: Option<ScreenRect>) -> AccessibilityNodeSnapshot {
        AccessibilityNodeSnapshot {
            id: "password".to_owned(),
            parent_id: Some("root".to_owned()),
            role: "edit".to_owned(),
            name: None,
            depth: 1,
            bounds,
            text_semantics_available: false,
            value_semantics_available: false,
            is_password: true,
        }
    }

    fn line(region: FrameRegion, score: f32) -> OcrLineSnapshot {
        OcrLineSnapshot {
            text: "A".to_owned(),
            bounds: region,
            match_score: score,
            characters: vec![OcrCharacterSnapshot {
                character: 'A',
                bounds: region,
                match_score: score,
            }],
        }
    }

    fn service(
        inspections: Vec<WindowInspectionSnapshot>,
        lines: Vec<OcrLineSnapshot>,
    ) -> (
        DesktopOcrObservationService,
        Arc<FakeLocalOcrPort>,
        Arc<FakeOcrFallbackAuditPort>,
    ) {
        let desktop_port = Arc::new(OcrTestDesktopPort {
            inspections: Mutex::new(inspections.into()),
            frame: CapturedWindowFrame {
                width: 10,
                height: 10,
                rgba8: vec![255; 10 * 10 * 4],
            },
        });
        let desktop = DesktopObservationService::new(desktop_port);
        let ocr_port = Arc::new(FakeLocalOcrPort {
            lines,
            calls: AtomicUsize::new(0),
        });
        let audit_port = Arc::new(FakeOcrFallbackAuditPort::default());
        (
            DesktopOcrObservationService::new(desktop, ocr_port.clone(), audit_port.clone()),
            ocr_port,
            audit_port,
        )
    }

    fn stable_inspections() -> Vec<WindowInspectionSnapshot> {
        (0..3)
            .map(|_| inspection(ScreenRect::new(0, 0, 10, 10), vec![normal_node()], false))
            .collect()
    }

    #[test]
    fn application_rejects_password_snapshot_that_contains_a_name() {
        let mut snapshot = inspection(
            ScreenRect::new(0, 0, 10, 10),
            vec![
                normal_node(),
                password_node(Some(ScreenRect::new(2, 2, 1, 1))),
            ],
            false,
        );
        snapshot.nodes[1].name = Some("must never be present".to_owned());

        assert_eq!(
            validate_inspection(&target(), &snapshot),
            Err(ObservationFailure::AccessDenied)
        );
    }

    #[test]
    fn local_ocr_returns_region_bound_results_only_after_three_stable_uia_checks() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let (service, port, audit) = service(stable_inspections(), vec![line(region, 0.95)]);

        let result = service
            .recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            )
            .unwrap();

        assert_eq!(result.target_id, target());
        assert_eq!(result.requested_region, region);
        assert_eq!(result.lines[0].text, "A");
        assert_eq!(result.mean_match_score, Some(0.95));
        assert_eq!(port.calls.load(Ordering::SeqCst), 1);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 1);
        assert_eq!(
            *audit.reasons.lock().unwrap(),
            vec![OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion]
        );
    }

    #[test]
    fn local_ocr_is_blocked_when_uia_already_exposes_text_in_the_requested_region() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let mut text_node = normal_node();
        text_node.id = "text-node".to_owned();
        text_node.parent_id = Some("root".to_owned());
        text_node.role = "Text".to_owned();
        text_node.name = Some("Accessible UIA text".to_owned());
        text_node.bounds = Some(ScreenRect::new(5, 5, 2, 2));
        let nodes = vec![normal_node(), text_node];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_is_blocked_when_fallback_audit_is_unavailable() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let (service, port, audit) = service(stable_inspections(), vec![line(region, 0.95)]);
        audit.should_fail.store(true, Ordering::SeqCst);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AuditUnavailable)
        );
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 1);
        assert!(audit.reasons.lock().unwrap().is_empty());
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_is_blocked_when_root_window_exposes_semantic_pattern_in_requested_region() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let mut root = normal_node();
        root.text_semantics_available = true;
        let nodes = vec![root];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_is_blocked_when_text_pattern_is_available_in_requested_region() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let mut text_node = normal_node();
        text_node.id = "text-pattern-node".to_owned();
        text_node.parent_id = Some("root".to_owned());
        text_node.role = "document".to_owned();
        text_node.name = None;
        text_node.depth = 1;
        text_node.bounds = Some(ScreenRect::new(5, 5, 2, 2));
        text_node.text_semantics_available = true;
        let nodes = vec![normal_node(), text_node];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_is_blocked_when_value_pattern_is_available_in_requested_region() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let mut value_node = normal_node();
        value_node.id = "value-pattern-node".to_owned();
        value_node.parent_id = Some("root".to_owned());
        value_node.role = "edit".to_owned();
        value_node.name = None;
        value_node.depth = 1;
        value_node.bounds = Some(ScreenRect::new(5, 5, 2, 2));
        value_node.value_semantics_available = true;
        let nodes = vec![normal_node(), value_node];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_allows_semantic_uia_patterns_outside_the_requested_region() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let mut outside_node = normal_node();
        outside_node.id = "outside-text-pattern-node".to_owned();
        outside_node.parent_id = Some("root".to_owned());
        outside_node.role = "document".to_owned();
        outside_node.name = None;
        outside_node.depth = 1;
        outside_node.bounds = Some(ScreenRect::new(0, 0, 2, 2));
        outside_node.text_semantics_available = true;
        let nodes = vec![normal_node(), outside_node];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, audit) = service(checks, vec![line(region, 0.95)]);

        let result = service
            .recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            )
            .unwrap();
        assert_eq!(result.requested_region, region);
        assert_eq!(port.calls.load(Ordering::SeqCst), 1);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn local_ocr_fails_closed_when_semantic_uia_pattern_has_no_bounds() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let mut text_node = normal_node();
        text_node.id = "unbounded-text-pattern-node".to_owned();
        text_node.parent_id = Some("root".to_owned());
        text_node.role = "document".to_owned();
        text_node.name = None;
        text_node.depth = 1;
        text_node.bounds = None;
        text_node.text_semantics_available = true;
        let nodes = vec![normal_node(), text_node];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
        assert_eq!(audit.attempts.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_is_blocked_when_password_control_intersects_crop() {
        let region = FrameRegion::new(1, 1, 3, 3);
        let nodes = vec![
            normal_node(),
            password_node(Some(ScreenRect::new(2, 2, 1, 1))),
        ];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
        ];
        let (service, port, _audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_fails_closed_when_a_password_control_has_no_bounds() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let nodes = vec![normal_node(), password_node(None)];
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), nodes.clone(), false),
            inspection(ScreenRect::new(0, 0, 10, 10), nodes, false),
        ];
        let (service, port, _audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_fails_closed_when_ui_tree_is_truncated() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let checks = vec![inspection(
            ScreenRect::new(0, 0, 10, 10),
            vec![normal_node()],
            true,
        )];
        let (service, port, _audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::AccessDenied)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn local_ocr_rejects_low_similarity_without_returning_text() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let (service, port, _audit) = service(stable_inspections(), vec![line(region, 0.49)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::LowConfidence)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn local_ocr_rejects_results_outside_the_authorized_region() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let outside = FrameRegion::new(0, 0, 2, 2);
        let (service, _, _audit) = service(stable_inspections(), vec![line(outside, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::ProviderFailure)
        );
    }

    #[test]
    fn local_ocr_discards_results_when_window_geometry_changes() {
        let region = FrameRegion::new(5, 5, 2, 2);
        let checks = vec![
            inspection(ScreenRect::new(0, 0, 10, 10), vec![normal_node()], false),
            inspection(ScreenRect::new(0, 0, 11, 10), vec![normal_node()], false),
        ];
        let (service, port, _audit) = service(checks, vec![line(region, 0.95)]);

        assert_eq!(
            service.recognize_window_region(
                &target(),
                region,
                OcrFallbackReason::NoAccessibleNameTextOrValuePatternInRegion,
                Duration::from_secs(2),
            ),
            Err(ObservationFailure::StaleTarget)
        );
        assert_eq!(port.calls.load(Ordering::SeqCst), 0);
    }
}
