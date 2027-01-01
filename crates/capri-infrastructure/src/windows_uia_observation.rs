//! Windows UI Automation adapter for strictly read-only desktop observation.
//!
//! COM interfaces are created and dropped inside the Application observation worker.
//! This module exposes no HWND, COM pointer, control-pattern, keyboard, mouse or
//! clipboard API to callers.

#![cfg(windows)]

use capri_application::computer_use::DesktopObservationPort;
use capri_domain::computer_use::{
    AccessibilityNodeSnapshot, CapturedWindowFrame, DesktopWindowSnapshot, ObservationFailure,
    ScreenRect, WindowInspectionSnapshot, WindowTargetId,
};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use uiautomation::core::{UIAutomation, UIElement, UITreeWalker};
use uiautomation::types::{ControlType, Rect, UIProperty};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};
use windows_capture::window::Window;
use windows_core::Interface;

const MAX_TOP_LEVEL_ELEMENTS: usize = 128;
const MAX_TREE_NODES: usize = 1_024;
const MAX_TREE_DEPTH: u8 = 16;
const MAX_LABEL_CHARS: usize = 160;
const MAX_WINDOW_DIMENSION: u32 = 32_768;
const MAX_OBSERVATION_PIXELS: u64 = 16_000_000;
const MAX_FRAME_BYTES: usize = 64 * 1024 * 1024;
const E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;

static PROCESS_MTA: OnceLock<Result<(), ObservationFailure>> = OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq)]
struct WindowFingerprint {
    hwnd: isize,
    process_id: u32,
    runtime_id: Vec<i32>,
    class_name: String,
}

/// The registry stores only scalar identifiers, never COM interfaces.
/// A new list request expires all identifiers from the previous list.
pub struct WindowsUiaObservationAdapter {
    targets: Mutex<HashMap<String, WindowFingerprint>>,
    generation: AtomicU64,
}

impl WindowsUiaObservationAdapter {
    pub fn new() -> Self {
        Self {
            targets: Mutex::new(HashMap::new()),
            generation: AtomicU64::new(1),
        }
    }

    fn expire_targets(&self) -> Result<u64, ObservationFailure> {
        self.targets
            .lock()
            .map_err(|_| ObservationFailure::ProviderFailure)?
            .clear();
        Ok(self.generation.fetch_add(1, Ordering::Relaxed))
    }

    fn publish_targets(
        &self,
        targets: HashMap<String, WindowFingerprint>,
    ) -> Result<(), ObservationFailure> {
        *self
            .targets
            .lock()
            .map_err(|_| ObservationFailure::ProviderFailure)? = targets;
        Ok(())
    }

    fn resolve_target(
        &self,
        target: &WindowTargetId,
    ) -> Result<WindowFingerprint, ObservationFailure> {
        self.targets
            .lock()
            .map_err(|_| ObservationFailure::ProviderFailure)?
            .get(target.as_str())
            .cloned()
            .ok_or(ObservationFailure::StaleTarget)
    }

    fn resolve_window_context(
        &self,
        expected: &WindowFingerprint,
        deadline: Instant,
    ) -> Result<(UIAutomation, UITreeWalker, UIElement), ObservationFailure> {
        ensure_before_deadline(deadline)?;
        let automation = create_automation()?;
        let root = automation.get_root_element().map_err(map_uia_error)?;
        let walker = automation
            .get_control_view_walker()
            .map_err(map_uia_error)?;
        let (elements, truncated) =
            bounded_children(&walker, &root, MAX_TOP_LEVEL_ELEMENTS, deadline)?;
        if truncated {
            return Err(ObservationFailure::ResourceLimit);
        }

        for element in elements {
            ensure_before_deadline(deadline)?;
            if element.get_control_type().map_err(map_uia_error)? != ControlType::Window {
                continue;
            }
            if window_fingerprint(&element)? == *expected {
                return Ok((automation, walker, element));
            }
        }

        Err(ObservationFailure::StaleTarget)
    }
}

impl Default for WindowsUiaObservationAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl DesktopObservationPort for WindowsUiaObservationAdapter {
    fn list_windows(
        &self,
        timeout: Duration,
    ) -> Result<Vec<DesktopWindowSnapshot>, ObservationFailure> {
        let generation = self.expire_targets()?;
        let deadline = Instant::now() + timeout;
        let automation = create_automation()?;
        let root = automation.get_root_element().map_err(map_uia_error)?;
        let walker = automation
            .get_control_view_walker()
            .map_err(map_uia_error)?;
        let (elements, truncated) =
            bounded_children(&walker, &root, MAX_TOP_LEVEL_ELEMENTS, deadline)?;
        if truncated {
            return Err(ObservationFailure::ResourceLimit);
        }

        let mut snapshots = Vec::new();
        let mut targets = HashMap::new();
        for element in elements {
            ensure_before_deadline(deadline)?;
            if element.get_control_type().map_err(map_uia_error)? != ControlType::Window {
                continue;
            }

            let fingerprint = window_fingerprint(&element)?;
            let target_id = create_target_id(generation, &fingerprint)?;
            let snapshot = window_snapshot(target_id.clone(), &element, &fingerprint)?;
            if targets
                .insert(target_id.as_str().to_owned(), fingerprint)
                .is_some()
            {
                return Err(ObservationFailure::ProviderFailure);
            }
            snapshots.push(snapshot);
            if snapshots.len() > MAX_TOP_LEVEL_ELEMENTS {
                return Err(ObservationFailure::ResourceLimit);
            }
        }

        ensure_before_deadline(deadline)?;
        self.publish_targets(targets)?;
        Ok(snapshots)
    }

    fn inspect_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<WindowInspectionSnapshot, ObservationFailure> {
        let expected = self.resolve_target(target)?;
        let deadline = Instant::now() + timeout;
        let (_automation, walker, window_element) =
            self.resolve_window_context(&expected, deadline)?;
        let window = window_snapshot(target.clone(), &window_element, &expected)?;
        let (nodes, visited_nodes, truncated) =
            inspect_accessibility_tree(&walker, &window_element, deadline)?;

        Ok(WindowInspectionSnapshot {
            window,
            nodes,
            visited_nodes,
            truncated,
        })
    }

    fn capture_window(
        &self,
        target: &WindowTargetId,
        timeout: Duration,
    ) -> Result<CapturedWindowFrame, ObservationFailure> {
        let expected = self.resolve_target(target)?;
        let deadline = Instant::now() + timeout;

        // Bind capture to the same current UIA fingerprint used for target
        // inspection. Window::is_valid is an additional WGC suitability gate.
        let (_automation, _walker, _window_element) =
            self.resolve_window_context(&expected, deadline)?;
        let capture_timeout = remaining_until(deadline)?;
        let frame = capture_one_frame(expected.hwnd, capture_timeout)?;

        // Discard the pixels if the HWND was destroyed/reused or its UIA
        // identity changed while the capture session was starting.
        ensure_before_deadline(deadline)?;
        let (_automation, _walker, _window_element) =
            self.resolve_window_context(&expected, deadline)?;
        ensure_before_deadline(deadline)?;
        Ok(frame)
    }
}

type CaptureSender = SyncSender<Result<CapturedWindowFrame, ObservationFailure>>;

struct OneFrameCapture {
    sender: Option<CaptureSender>,
}

impl GraphicsCaptureApiHandler for OneFrameCapture {
    type Flags = CaptureSender;
    type Error = Infallible;

    fn new(context: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self {
            sender: Some(context.flags),
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let result = copy_wgc_frame(frame);
        if let Some(sender) = self.sender.take() {
            let _ = sender.send(result);
        }
        capture_control.stop();
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        if let Some(sender) = self.sender.take() {
            let _ = sender.send(Err(ObservationFailure::StaleTarget));
        }
        Ok(())
    }
}

fn capture_one_frame(
    hwnd: isize,
    timeout: Duration,
) -> Result<CapturedWindowFrame, ObservationFailure> {
    let window = Window::from_raw_hwnd(hwnd as *mut c_void);
    if !window.is_valid() {
        return Err(ObservationFailure::InvalidTarget);
    }

    let (sender, receiver) = mpsc::sync_channel(1);
    let settings = Settings::new(
        window,
        CursorCaptureSettings::WithoutCursor,
        DrawBorderSettings::WithBorder,
        SecondaryWindowSettings::Exclude,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Rgba8,
        sender,
    );
    let control = OneFrameCapture::start_free_threaded(settings)
        .map_err(|_| ObservationFailure::CaptureUnavailable)?;

    // Always request stop and join, including timeout and closed-window paths.
    // The Application worker slot remains held until this native operation exits.
    let received = receiver.recv_timeout(timeout);
    control
        .stop()
        .map_err(|_| ObservationFailure::ProviderFailure)?;

    match received {
        Ok(result) => result,
        Err(RecvTimeoutError::Timeout) => Err(ObservationFailure::Timeout),
        Err(RecvTimeoutError::Disconnected) => Err(ObservationFailure::CaptureUnavailable),
    }
}

fn copy_wgc_frame(frame: &mut Frame) -> Result<CapturedWindowFrame, ObservationFailure> {
    let width = frame.width();
    let height = frame.height();
    let expected_bytes = frame_byte_length(width, height)?;

    let mut scratch = Vec::new();
    let pixel_bytes = {
        let buffer = frame
            .buffer()
            .map_err(|_| ObservationFailure::ProviderFailure)?;
        buffer.as_nopadding_buffer(&mut scratch).to_vec()
    };
    if pixel_bytes.len() != expected_bytes {
        return Err(ObservationFailure::ProviderFailure);
    }

    Ok(CapturedWindowFrame {
        width,
        height,
        rgba8: pixel_bytes,
    })
}

fn frame_byte_length(width: u32, height: u32) -> Result<usize, ObservationFailure> {
    if width == 0 || height == 0 || width > MAX_WINDOW_DIMENSION || height > MAX_WINDOW_DIMENSION {
        return Err(ObservationFailure::ResourceLimit);
    }

    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if pixels > MAX_OBSERVATION_PIXELS {
        return Err(ObservationFailure::ResourceLimit);
    }

    let bytes = usize::try_from(pixels)
        .ok()
        .and_then(|count| count.checked_mul(4))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if bytes > MAX_FRAME_BYTES {
        return Err(ObservationFailure::ResourceLimit);
    }
    Ok(bytes)
}

fn remaining_until(deadline: Instant) -> Result<Duration, ObservationFailure> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|remaining| !remaining.is_zero())
        .ok_or(ObservationFailure::Timeout)
}

fn create_automation() -> Result<UIAutomation, ObservationFailure> {
    (*PROCESS_MTA
        .get_or_init(|| windows_core::init_mta().map_err(|_| ObservationFailure::Unavailable)))?;
    UIAutomation::new_direct().map_err(map_uia_error)
}

fn map_uia_error(error: uiautomation::Error) -> ObservationFailure {
    let code = error.code();
    if code == uiautomation::errors::ERR_TIMEOUT {
        ObservationFailure::Timeout
    } else if code == E_ACCESSDENIED {
        ObservationFailure::AccessDenied
    } else {
        ObservationFailure::ProviderFailure
    }
}

fn ensure_before_deadline(deadline: Instant) -> Result<(), ObservationFailure> {
    if Instant::now() >= deadline {
        Err(ObservationFailure::Timeout)
    } else {
        Ok(())
    }
}

/// A null UIA interface marks the normal end of a child/sibling sequence.
/// All non-null COM failures remain errors and are propagated.
fn is_null_element(element: &UIElement) -> bool {
    element.as_ref().as_raw().is_null()
}

fn bounded_children(
    walker: &UITreeWalker,
    parent: &UIElement,
    maximum: usize,
    deadline: Instant,
) -> Result<(Vec<UIElement>, bool), ObservationFailure> {
    ensure_before_deadline(deadline)?;
    let mut current = walker.get_first_child(parent).map_err(map_uia_error)?;
    if is_null_element(&current) {
        ensure_before_deadline(deadline)?;
        return Ok((Vec::new(), false));
    }

    let mut children = Vec::new();
    loop {
        ensure_before_deadline(deadline)?;
        if children.len() >= maximum {
            return Ok((children, true));
        }

        children.push(current);
        let Some(previous) = children.last() else {
            return Err(ObservationFailure::ProviderFailure);
        };
        let next = walker.get_next_sibling(previous).map_err(map_uia_error)?;
        if is_null_element(&next) {
            break;
        }
        current = next;
    }

    ensure_before_deadline(deadline)?;
    Ok((children, false))
}

fn window_fingerprint(element: &UIElement) -> Result<WindowFingerprint, ObservationFailure> {
    let handle = element.get_native_window_handle().map_err(map_uia_error)?;
    if handle.is_invalid() {
        return Err(ObservationFailure::InvalidTarget);
    }
    let hwnd: isize = handle.into();
    let process_id = element.get_process_id().map_err(map_uia_error)?;
    let runtime_id = element.get_runtime_id().map_err(map_uia_error)?;
    let class_name = sanitize_label(&element.get_classname().map_err(map_uia_error)?);

    if hwnd == 0 || process_id == 0 || runtime_id.is_empty() {
        return Err(ObservationFailure::InvalidTarget);
    }

    Ok(WindowFingerprint {
        hwnd,
        process_id,
        runtime_id,
        class_name,
    })
}

fn create_target_id(
    generation: u64,
    fingerprint: &WindowFingerprint,
) -> Result<WindowTargetId, ObservationFailure> {
    let mut digest = Sha256::new();
    digest.update(generation.to_le_bytes());
    digest.update(fingerprint.hwnd.to_le_bytes());
    digest.update(fingerprint.process_id.to_le_bytes());
    digest.update((fingerprint.runtime_id.len() as u64).to_le_bytes());
    for part in &fingerprint.runtime_id {
        digest.update(part.to_le_bytes());
    }
    digest.update(fingerprint.class_name.as_bytes());

    let encoded = digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    WindowTargetId::new(encoded).map_err(|_| ObservationFailure::ProviderFailure)
}

fn window_snapshot(
    target_id: WindowTargetId,
    element: &UIElement,
    fingerprint: &WindowFingerprint,
) -> Result<DesktopWindowSnapshot, ObservationFailure> {
    let title = sanitize_label(&element.get_name().map_err(map_uia_error)?);
    let bounds = screen_rect(element.get_bounding_rectangle().map_err(map_uia_error)?)?;

    Ok(DesktopWindowSnapshot {
        target_id,
        process_id: fingerprint.process_id,
        title,
        class_name: fingerprint.class_name.clone(),
        bounds,
    })
}

fn sanitize_label(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .take(MAX_LABEL_CHARS)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn screen_rect(rect: Rect) -> Result<Option<ScreenRect>, ObservationFailure> {
    let left = rect.get_left();
    let top = rect.get_top();
    // Win32 RECT uses exclusive right/bottom edges: width = right - left.
    let Some(width) = rect.get_right().checked_sub(left) else {
        return Ok(None);
    };
    let Some(height) = rect.get_bottom().checked_sub(top) else {
        return Ok(None);
    };

    if width <= 0 || height <= 0 {
        return Ok(None);
    }
    let width = u32::try_from(width).map_err(|_| ObservationFailure::ResourceLimit)?;
    let height = u32::try_from(height).map_err(|_| ObservationFailure::ResourceLimit)?;
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or(ObservationFailure::ResourceLimit)?;
    if width > MAX_WINDOW_DIMENSION
        || height > MAX_WINDOW_DIMENSION
        || pixels > MAX_OBSERVATION_PIXELS
    {
        return Err(ObservationFailure::ResourceLimit);
    }

    Ok(Some(ScreenRect::new(left, top, width, height)))
}

fn is_pattern_available(
    element: &UIElement,
    property: UIProperty,
) -> Result<bool, ObservationFailure> {
    let value = element
        .get_property_value(property)
        .map_err(map_uia_error)?;
    let available: bool = value.try_into().map_err(map_uia_error)?;
    Ok(available)
}

fn inspect_accessibility_tree(
    walker: &UITreeWalker,
    window: &UIElement,
    deadline: Instant,
) -> Result<(Vec<AccessibilityNodeSnapshot>, usize, bool), ObservationFailure> {
    let mut pending = VecDeque::new();
    pending.push_back((window.clone(), None::<String>, 0_u8));

    let mut nodes = Vec::new();
    let mut truncated = false;

    while let Some((element, parent_id, depth)) = pending.pop_front() {
        ensure_before_deadline(deadline)?;
        if nodes.len() >= MAX_TREE_NODES {
            truncated = true;
            break;
        }

        let control_type = element.get_control_type().map_err(map_uia_error)?;
        let protected = element.is_password().map_err(map_uia_error)?;
        let name = if protected {
            None
        } else {
            let name = sanitize_label(&element.get_name().map_err(map_uia_error)?);
            (!name.is_empty()).then_some(name)
        };
        // Read only UIA capability flags. Never fetch TextRange, Value, or control content.
        let text_semantics_available =
            is_pattern_available(&element, UIProperty::IsTextPatternAvailable)?
                || is_pattern_available(&element, UIProperty::IsTextPattern2Available)?
                || is_pattern_available(&element, UIProperty::IsTextEditPatternAvailable)?
                || is_pattern_available(&element, UIProperty::IsTextChildPatternAvailable)?;
        let value_semantics_available =
            is_pattern_available(&element, UIProperty::IsValuePatternAvailable)?;
        let bounds = screen_rect(element.get_bounding_rectangle().map_err(map_uia_error)?)?;
        let node_id = format!("n{}", nodes.len());

        nodes.push(AccessibilityNodeSnapshot {
            id: node_id.clone(),
            parent_id,
            role: format!("{control_type:?}"),
            name,
            depth,
            bounds,
            text_semantics_available,
            value_semantics_available,
            is_password: protected,
        });

        let remaining = if depth >= MAX_TREE_DEPTH {
            0
        } else {
            MAX_TREE_NODES.saturating_sub(nodes.len() + pending.len())
        };
        let (children, children_truncated) =
            bounded_children(walker, &element, remaining, deadline)?;
        if children_truncated {
            truncated = true;
        }
        if depth >= MAX_TREE_DEPTH {
            continue;
        }

        for child in children {
            pending.push_back((child, Some(node_id.clone()), depth + 1));
        }
    }

    if !pending.is_empty() {
        truncated = true;
    }
    ensure_before_deadline(deadline)?;
    let visited_nodes = nodes.len();
    Ok((nodes, visited_nodes, truncated))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_control_free_and_bounded() {
        let label = sanitize_label(&format!("  Window\r\nTitle{}\u{0007}  ", "x".repeat(200)));
        assert!(!label.chars().any(char::is_control));
        assert!(label.chars().count() <= MAX_LABEL_CHARS);
        assert!(label.starts_with("Window  Title"));
    }

    #[test]
    fn screen_rect_uses_checked_exclusive_right_and_bottom_edges() {
        let rect = Rect::new(-20, -10, 979, 739);
        assert_eq!(
            screen_rect(rect).unwrap(),
            Some(ScreenRect::new(-20, -10, 999, 749))
        );
    }

    #[test]
    fn frame_byte_length_is_checked_before_gpu_to_cpu_copy() {
        assert_eq!(frame_byte_length(1_920, 1_080).unwrap(), 8_294_400);
        assert_eq!(
            frame_byte_length(0, 1),
            Err(ObservationFailure::ResourceLimit)
        );
        assert_eq!(
            frame_byte_length(MAX_WINDOW_DIMENSION + 1, 1),
            Err(ObservationFailure::ResourceLimit)
        );
        assert_eq!(
            frame_byte_length(4_096, 4_096),
            Err(ObservationFailure::ResourceLimit)
        );
    }

    #[test]
    fn target_ids_are_opaque_ascii_hex_values() {
        let fingerprint = WindowFingerprint {
            hwnd: 123,
            process_id: 456,
            runtime_id: vec![1, 2, 3],
            class_name: "TestWindow".to_owned(),
        };
        let first = create_target_id(1, &fingerprint).unwrap();
        let second = create_target_id(2, &fingerprint).unwrap();
        assert_ne!(first, second);
        assert_eq!(first.as_str().len(), 64);
        assert!(first.as_str().bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}
