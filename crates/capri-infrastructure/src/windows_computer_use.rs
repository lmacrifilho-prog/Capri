//! Adapter Windows para observação de janelas.
//!
//! O worker mantém todos os HWNDs privados e inicializa COM como MTA. Somente
//! IDs opacos e snapshots serializados atravessam a fronteira Application.
//! O worker implementa enumeração/revalidação de janelas e inspeção UIA
//! limitada e somente leitura. Captura WGC é limitada a um frame BGRA transitório.

#![cfg(windows)]
#![forbid(unsafe_code)]

use capri_application::computer_use::{
    DesktopAdapterFailure, ObservationContext, ReadOnlyDesktopPort,
};
use capri_domain::computer_use::{
    AutomationElementSnapshot, CapturedFrame, ElementId, HARD_MAX_FRAME_BYTES, MAX_LABEL_BYTES,
    ObservationLimits, ObservedBounds, WindowInspection, WindowSnapshot, WindowTargetId,
};
use std::collections::HashMap;
use std::convert::Infallible;
use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uiautomation::types::Handle as UiaHandle;
use uiautomation::{UIAutomation, UIElement, UITreeWalker};
use windows_capture::capture::{
    Context as WgcContext, GraphicsCaptureApiError, GraphicsCaptureApiHandler,
};
use windows_capture::frame::Frame as WgcFrame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::settings::{
    ColorFormat as WgcColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings as WgcSettings,
    UnsupportedOptionPolicy,
};
use windows_capture::window::Window as WgcWindow;
use winsafe::{self as w, HPROCESS, HWND, co};
use zeroize::Zeroize;

const WORKER_QUEUE_CAPACITY: usize = 1;
const WORKER_START_TIMEOUT: Duration = Duration::from_secs(5);
const WORKER_REPLY_POLL_INTERVAL: Duration = Duration::from_millis(50);
const WINDOWS_FILETIME_UNIX_EPOCH: u64 = 116_444_736_000_000_000;
const WINDOWS_FILETIME_TICKS_PER_MILLISECOND: u64 = 10_000;
const E_POINTER: i32 = 0x8000_4003_u32 as i32;
const UIA_E_ELEMENTNOTAVAILABLE: i32 = 0x8004_0201_u32 as i32;
const UIA_E_TIMEOUT: i32 = 0x8013_1505_u32 as i32;
const E_ACCESSDENIED: i32 = 0x8007_0005_u32 as i32;

type UiaWorkerState = Result<(UIAutomation, UITreeWalker), DesktopAdapterFailure>;

struct WindowRecord {
    hwnd: HWND,
    process_id: u32,
    thread_id: u32,
    process_created_at_100ns: u64,
    snapshot: WindowSnapshot,
}

struct CaptureFlags {
    max_frame_bytes: usize,
    reply: SyncSender<Result<CapturedFrame, DesktopAdapterFailure>>,
}

struct CaptureOneFrame {
    flags: CaptureFlags,
    sent: bool,
}

impl GraphicsCaptureApiHandler for CaptureOneFrame {
    type Flags = CaptureFlags;
    type Error = Infallible;

    fn new(context: WgcContext<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self {
            flags: context.flags,
            sent: false,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut WgcFrame<'_>,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let result = copy_bgra_frame(frame, self.flags.max_frame_bytes);
        let _ = self.flags.reply.try_send(result);
        self.sent = true;
        capture_control.stop();
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        if !self.sent {
            let _ = self
                .flags
                .reply
                .try_send(Err(DesktopAdapterFailure::TargetChanged));
            self.sent = true;
        }
        Ok(())
    }
}

enum WorkerCommand {
    Enumerate {
        limits: ObservationLimits,
        context: ObservationContext,
        reply: Sender<Result<Vec<WindowSnapshot>, DesktopAdapterFailure>>,
    },
    Inspect {
        target: WindowTargetId,
        limits: ObservationLimits,
        context: ObservationContext,
        reply: Sender<Result<WindowInspection, DesktopAdapterFailure>>,
    },
    Capture {
        target: WindowTargetId,
        limits: ObservationLimits,
        context: ObservationContext,
        reply: Sender<Result<CapturedFrame, DesktopAdapterFailure>>,
    },
}

/// Adapter de observação Windows.
///
/// A fila tem capacidade 1. Se uma chamada nativa não responder até seu prazo,
/// a instância entra em estado terminal indisponível. Não há retry automático
/// nem criação de worker substituto, pois uma chamada COM/UIA bloqueada não
/// pode ser cancelada com segurança pelo chamador.
pub struct WindowsReadOnlyDesktopAdapter {
    sender: SyncSender<WorkerCommand>,
    unavailable: Arc<AtomicBool>,
}

impl std::fmt::Debug for WindowsReadOnlyDesktopAdapter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WindowsReadOnlyDesktopAdapter")
            .field("unavailable", &self.unavailable.load(Ordering::Acquire))
            .finish_non_exhaustive()
    }
}

impl WindowsReadOnlyDesktopAdapter {
    pub fn new() -> Result<Self, DesktopAdapterFailure> {
        let (sender, receiver) = mpsc::sync_channel(WORKER_QUEUE_CAPACITY);
        let (ready_sender, ready_receiver) = mpsc::sync_channel(1);
        let unavailable = Arc::new(AtomicBool::new(false));
        let worker_unavailable = unavailable.clone();

        thread::Builder::new()
            .name("capri-observe-mta".to_owned())
            .spawn(move || {
                let com_guard =
                    w::CoInitializeEx(co::COINIT::MULTITHREADED | co::COINIT::DISABLE_OLE1DDE);
                match com_guard {
                    Ok(_com_guard) => {
                        // UIA is created only after COM MTA initialization and remains
                        // owned by this worker for its entire lifetime.
                        let uia = UIAutomation::new_direct()
                            .map_err(|error| map_uia_error_at("UIAutomation::new_direct", error))
                            .and_then(|automation| {
                                let walker =
                                    automation.get_control_view_walker().map_err(|error| {
                                        map_uia_error_at(
                                            "UIAutomation::get_control_view_walker",
                                            error,
                                        )
                                    })?;
                                Ok((automation, walker))
                            });
                        if ready_sender.send(Ok(())).is_ok() {
                            worker_loop(receiver, uia, worker_unavailable);
                        }
                    }
                    Err(_) => {
                        let _ = ready_sender.send(Err(DesktopAdapterFailure::Unavailable));
                    }
                }
            })
            .map_err(|_| DesktopAdapterFailure::WorkerUnavailable)?;

        match ready_receiver.recv_timeout(WORKER_START_TIMEOUT) {
            Ok(Ok(())) => Ok(Self {
                sender,
                unavailable,
            }),
            Ok(Err(error)) => {
                unavailable.store(true, Ordering::Release);
                Err(error)
            }
            Err(_) => {
                unavailable.store(true, Ordering::Release);
                Err(DesktopAdapterFailure::WorkerUnavailable)
            }
        }
    }

    fn submit<T, F>(
        &self,
        context: &ObservationContext,
        build: F,
    ) -> Result<T, DesktopAdapterFailure>
    where
        T: Send + 'static,
        F: FnOnce(Sender<Result<T, DesktopAdapterFailure>>, ObservationContext) -> WorkerCommand,
    {
        if self.unavailable.load(Ordering::Acquire) {
            return Err(DesktopAdapterFailure::WorkerUnavailable);
        }
        context.check()?;

        let (reply_sender, reply_receiver) = mpsc::channel();
        let command = build(reply_sender, context.clone());

        if let Err(error) = self.sender.try_send(command) {
            return Err(classify_queue_send_error(error, &self.unavailable));
        }

        loop {
            let remaining = match context.remaining() {
                Ok(remaining) => remaining,
                Err(error) => {
                    // The request is already queued. Do not allow another request
                    // while a native call may still be executing.
                    context.cancel();
                    self.unavailable.store(true, Ordering::Release);
                    return Err(error);
                }
            };

            match reply_receiver.recv_timeout(remaining.min(WORKER_REPLY_POLL_INTERVAL)) {
                Ok(result) => return result,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    context.cancel();
                    self.unavailable.store(true, Ordering::Release);
                    return Err(DesktopAdapterFailure::WorkerUnavailable);
                }
            }
        }
    }
}

fn classify_queue_send_error<T>(
    error: TrySendError<T>,
    unavailable: &AtomicBool,
) -> DesktopAdapterFailure {
    match error {
        TrySendError::Full(_) => DesktopAdapterFailure::Busy,
        TrySendError::Disconnected(_) => {
            unavailable.store(true, Ordering::Release);
            DesktopAdapterFailure::WorkerUnavailable
        }
    }
}

/// Maps provider/COM failures into a bounded adapter error. Provider text is
/// intentionally not propagated into logs or Domain snapshots.
fn map_uia_error(error: uiautomation::Error) -> DesktopAdapterFailure {
    map_uia_error_code(error.code())
}

/// Emits numeric COM/UIA diagnostics only in test builds. Provider messages,
/// labels, titles, and element content are intentionally never logged.
fn map_uia_error_at(_stage: &'static str, error: uiautomation::Error) -> DesktopAdapterFailure {
    #[cfg(test)]
    eprintln!(
        "Capri UIA diagnostic: stage={_stage}, code=0x{:08X}",
        error.code() as u32
    );
    map_uia_error(error)
}

fn map_uia_error_code(code: i32) -> DesktopAdapterFailure {
    match code {
        uiautomation::errors::ERR_NOTFOUND => DesktopAdapterFailure::Unavailable,
        UIA_E_ELEMENTNOTAVAILABLE => DesktopAdapterFailure::TargetChanged,
        uiautomation::errors::ERR_TIMEOUT | UIA_E_TIMEOUT => DesktopAdapterFailure::TimedOut,
        E_ACCESSDENIED => DesktopAdapterFailure::AccessDenied,
        _ => DesktopAdapterFailure::Unavailable,
    }
}

/// TreeWalker returns S_OK with a null out-interface when there is no child/sibling.
/// The windows binding turns that null interface into Error::empty(), exposed here
/// as ERR_NONE. This helper is only used for those two TreeWalker navigation calls.
fn is_tree_boundary(error: &uiautomation::Error) -> bool {
    matches!(
        error.code(),
        E_POINTER | uiautomation::errors::ERR_NULL_PTR | uiautomation::errors::ERR_NONE
    )
}

fn inspect_window(
    target: &WindowTargetId,
    limits: ObservationLimits,
    context: &ObservationContext,
    targets: &HashMap<WindowTargetId, WindowRecord>,
    automation: &UIAutomation,
    walker: &UITreeWalker,
) -> Result<WindowInspection, DesktopAdapterFailure> {
    context.check()?;
    validate_target(target, targets)?;
    let record = targets
        .get(target)
        .ok_or(DesktopAdapterFailure::TargetChanged)?;

    let root = automation
        .element_from_handle(UiaHandle::from(record.hwnd.ptr() as isize))
        .map_err(|error| map_uia_error_at("UIAutomation::element_from_handle", error))?;

    let mut elements = Vec::new();
    inspect_element(walker, &root, None, 0, limits, context, &mut elements)?;

    // Revalidate after provider calls to reject a destroyed/recycled HWND.
    context.check()?;
    validate_target(target, targets)?;

    let inspection = WindowInspection::new(record.snapshot.clone(), elements);
    inspection
        .validate_tree(limits.max_elements(), limits.max_depth())
        .map_err(|_| DesktopAdapterFailure::Internal)?;
    Ok(inspection)
}

fn read_element_labels(
    is_password: bool,
    read_labels: impl FnOnce() -> Result<(Option<String>, Option<String>), DesktopAdapterFailure>,
) -> Result<(Option<String>, Option<String>), DesktopAdapterFailure> {
    if is_password {
        return Ok((None, None));
    }

    read_labels()
}

fn inspect_element(
    walker: &UITreeWalker,
    element: &UIElement,
    parent_id: Option<ElementId>,
    depth: u8,
    limits: ObservationLimits,
    context: &ObservationContext,
    elements: &mut Vec<AutomationElementSnapshot>,
) -> Result<(), DesktopAdapterFailure> {
    context.check()?;
    if elements.len() >= limits.max_elements() {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }

    let guid = w::CoCreateGuid().map_err(|_| DesktopAdapterFailure::Internal)?;
    let element_id = ElementId::new(format!("element-{}", guid.to_string().to_ascii_lowercase()))
        .map_err(|_| DesktopAdapterFailure::Internal)?;

    let control_type = element
        .get_localized_control_type()
        .map_err(|error| map_uia_error_at("UIElement::get_localized_control_type", error))?;
    let control_type = bounded_text(&control_type, 96).unwrap_or_else(|| "unknown".to_owned());

    // Password status is queried before both AutomationId and Name. If the
    // provider cannot answer, inspection fails closed without reading either.
    let is_password = element
        .is_password()
        .map_err(|error| map_uia_error_at("UIElement::is_password", error))?;
    let (automation_id, accessible_name) = read_element_labels(is_password, || {
        let automation_id = element
            .get_automation_id()
            .map_err(|error| map_uia_error_at("UIElement::get_automation_id", error))?;
        let accessible_name = element
            .get_name()
            .map_err(|error| map_uia_error_at("UIElement::get_name", error))?;
        Ok((
            bounded_text(&automation_id, MAX_LABEL_BYTES),
            bounded_text(&accessible_name, MAX_LABEL_BYTES),
        ))
    })?;

    let bounds = observed_element_bounds(element)?;
    let is_offscreen = element
        .is_offscreen()
        .map_err(|error| map_uia_error_at("UIElement::is_offscreen", error))?;

    let snapshot = AutomationElementSnapshot::new(
        element_id.clone(),
        parent_id.clone(),
        depth,
        control_type,
        automation_id,
        accessible_name,
        bounds,
        is_password,
        is_offscreen,
    )
    .map_err(|_| DesktopAdapterFailure::Internal)?;
    elements.push(snapshot);

    let first_child = match walker.get_first_child(element) {
        Ok(child) => Some(child),
        Err(error) if is_tree_boundary(&error) => None,
        Err(error) => {
            return Err(map_uia_error_at("UITreeWalker::get_first_child", error));
        }
    };
    let Some(mut child) = first_child else {
        return Ok(());
    };

    if depth >= limits.max_depth() {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }

    loop {
        context.check()?;
        if elements.len() >= limits.max_elements() {
            return Err(DesktopAdapterFailure::LimitExceeded);
        }
        inspect_element(
            walker,
            &child,
            Some(element_id.clone()),
            depth + 1,
            limits,
            context,
            elements,
        )?;

        match walker.get_next_sibling(&child) {
            Ok(next) => child = next,
            Err(error) if is_tree_boundary(&error) => break,
            Err(error) => {
                return Err(map_uia_error_at("UITreeWalker::get_next_sibling", error));
            }
        }
    }

    Ok(())
}

fn observed_element_bounds(
    element: &UIElement,
) -> Result<Option<ObservedBounds>, DesktopAdapterFailure> {
    let rectangle = element
        .get_bounding_rectangle()
        .map_err(|error| map_uia_error_at("UIElement::get_bounding_rectangle", error))?;
    let left = rectangle.get_left();
    let top = rectangle.get_top();
    let width = i64::from(rectangle.get_right()) - i64::from(left);
    let height = i64::from(rectangle.get_bottom()) - i64::from(top);

    if width <= 0 || height <= 0 {
        return Ok(None);
    }
    let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
        return Ok(None);
    };

    Ok(ObservedBounds::new(left, top, width, height).ok())
}

fn bounded_text(value: &str, max_bytes: usize) -> Option<String> {
    let mut output = String::new();
    for character in value.chars() {
        if character.is_control() {
            continue;
        }
        if output.len() + character.len_utf8() > max_bytes {
            break;
        }
        output.push(character);
    }
    if output.is_empty() {
        None
    } else {
        Some(output)
    }
}

fn bounded_bgra_layout(
    width: u32,
    height: u32,
    max_frame_bytes: usize,
) -> Result<(u32, usize), DesktopAdapterFailure> {
    if width == 0 || height == 0 || width > 16_384 || height > 16_384 {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }

    let stride_bytes = width
        .checked_mul(4)
        .ok_or(DesktopAdapterFailure::LimitExceeded)?;
    let byte_len = (stride_bytes as usize)
        .checked_mul(height as usize)
        .ok_or(DesktopAdapterFailure::LimitExceeded)?;
    if byte_len > max_frame_bytes.min(HARD_MAX_FRAME_BYTES) {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }

    Ok((stride_bytes, byte_len))
}

/// Conservatively validates the Win32 outer rectangle before starting a WGC
/// session. The content frame is independently checked in the frame callback.
fn bounded_window_rect_layout(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    max_frame_bytes: usize,
) -> Result<(u32, u32, u32, usize), DesktopAdapterFailure> {
    let width = u32::try_from(i64::from(right) - i64::from(left))
        .map_err(|_| DesktopAdapterFailure::LimitExceeded)?;
    let height = u32::try_from(i64::from(bottom) - i64::from(top))
        .map_err(|_| DesktopAdapterFailure::LimitExceeded)?;
    let (stride_bytes, byte_len) = bounded_bgra_layout(width, height, max_frame_bytes)?;
    Ok((width, height, stride_bytes, byte_len))
}

fn pack_bgra_rows(
    raw_buffer: &[u8],
    height: u32,
    stride_bytes: u32,
    row_pitch_bytes: u32,
    expected_bytes: usize,
) -> Result<Vec<u8>, DesktopAdapterFailure> {
    if height == 0 || stride_bytes == 0 || row_pitch_bytes < stride_bytes {
        return Err(DesktopAdapterFailure::Internal);
    }

    let expected_tight_bytes = (stride_bytes as usize)
        .checked_mul(height as usize)
        .ok_or(DesktopAdapterFailure::LimitExceeded)?;
    if expected_tight_bytes != expected_bytes || expected_bytes > HARD_MAX_FRAME_BYTES {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }

    let source_bytes = (row_pitch_bytes as usize)
        .checked_mul(height as usize)
        .ok_or(DesktopAdapterFailure::LimitExceeded)?;
    if source_bytes > HARD_MAX_FRAME_BYTES.saturating_mul(2) {
        return Err(DesktopAdapterFailure::LimitExceeded);
    }
    if raw_buffer.len() < source_bytes {
        return Err(DesktopAdapterFailure::Internal);
    }

    let row_pitch = row_pitch_bytes as usize;
    let row_bytes = stride_bytes as usize;
    let mut pixels = Vec::with_capacity(expected_bytes);
    for row in raw_buffer[..source_bytes].chunks_exact(row_pitch) {
        pixels.extend_from_slice(&row[..row_bytes]);
    }

    if pixels.len() != expected_bytes {
        pixels.zeroize();
        return Err(DesktopAdapterFailure::Internal);
    }

    Ok(pixels)
}

fn copy_bgra_frame(
    frame: &mut WgcFrame<'_>,
    max_frame_bytes: usize,
) -> Result<CapturedFrame, DesktopAdapterFailure> {
    if frame.color_format() != WgcColorFormat::Bgra8 {
        return Err(DesktopAdapterFailure::Unsupported);
    }

    let width = frame.width();
    let height = frame.height();
    let (stride_bytes, expected_bytes) = bounded_bgra_layout(width, height, max_frame_bytes)?;

    let captured_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| u64::try_from(elapsed.as_millis()).ok())
        .filter(|timestamp| *timestamp > 0)
        .ok_or(DesktopAdapterFailure::Internal)?;

    let mut buffer = frame
        .buffer()
        .map_err(|_| DesktopAdapterFailure::Unavailable)?;
    if buffer.color_format() != WgcColorFormat::Bgra8
        || buffer.width() != width
        || buffer.height() != height
        || buffer.row_pitch() < stride_bytes
    {
        return Err(DesktopAdapterFailure::Internal);
    }

    let row_pitch_bytes = buffer.row_pitch();
    let pixels = pack_bgra_rows(
        buffer.as_raw_buffer(),
        height,
        stride_bytes,
        row_pitch_bytes,
        expected_bytes,
    )?;

    CapturedFrame::new(width, height, stride_bytes, captured_at_ms, pixels)
        .map_err(|_| DesktopAdapterFailure::Internal)
}

fn map_wgc_start_error(error: GraphicsCaptureApiError<Infallible>) -> DesktopAdapterFailure {
    match error {
        GraphicsCaptureApiError::GraphicsCaptureApiError(
            windows_capture::graphics_capture_api::Error::Unsupported,
        ) => DesktopAdapterFailure::Unsupported,
        GraphicsCaptureApiError::GraphicsCaptureApiError(
            windows_capture::graphics_capture_api::Error::CursorConfigUnsupported
            | windows_capture::graphics_capture_api::Error::BorderConfigUnsupported
            | windows_capture::graphics_capture_api::Error::SecondaryWindowsUnsupported
            | windows_capture::graphics_capture_api::Error::MinimumUpdateIntervalUnsupported
            | windows_capture::graphics_capture_api::Error::DirtyRegionUnsupported,
        ) => DesktopAdapterFailure::CaptureOptionUnsupported,
        _ => DesktopAdapterFailure::Unavailable,
    }
}

fn capture_one_frame(
    raw_hwnd: usize,
    limits: ObservationLimits,
    context: ObservationContext,
) -> Result<CapturedFrame, DesktopAdapterFailure> {
    context.check()?;

    let (frame_sender, frame_receiver) = mpsc::sync_channel(1);
    let item = WgcWindow::from_raw_hwnd(raw_hwnd as *mut c_void);
    let bounds = item
        .rect()
        .map_err(|_| DesktopAdapterFailure::TargetChanged)?;
    let _preflight_layout = bounded_window_rect_layout(
        bounds.left,
        bounds.top,
        bounds.right,
        bounds.bottom,
        limits.max_frame_bytes(),
    )?;
    let settings = WgcSettings::new(
        item,
        CursorCaptureSettings::WithoutCursor,
        DrawBorderSettings::Default,
        SecondaryWindowSettings::Exclude,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        WgcColorFormat::Bgra8,
        CaptureFlags {
            max_frame_bytes: limits.max_frame_bytes(),
            reply: frame_sender,
        },
    )
    .unsupported_option_policy(UnsupportedOptionPolicy::Error);

    let control = CaptureOneFrame::start_free_threaded(settings).map_err(map_wgc_start_error)?;

    let remaining = match context.remaining() {
        Ok(remaining) => remaining,
        Err(error) => {
            return match control.stop() {
                Ok(()) => Err(error),
                Err(_) => Err(DesktopAdapterFailure::WorkerUnavailable),
            };
        }
    };

    let frame_result = match frame_receiver.recv_timeout(remaining) {
        Ok(result) => {
            control
                .wait()
                .map_err(|_| DesktopAdapterFailure::WorkerUnavailable)?;
            result
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            let failure = match context.check() {
                Err(error) => error,
                Ok(()) => DesktopAdapterFailure::TimedOut,
            };
            return match control.stop() {
                Ok(()) => Err(failure),
                Err(_) => Err(DesktopAdapterFailure::WorkerUnavailable),
            };
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            let _ = control.stop();
            return Err(DesktopAdapterFailure::WorkerUnavailable);
        }
    };

    context.check()?;
    frame_result
}

impl ReadOnlyDesktopPort for WindowsReadOnlyDesktopAdapter {
    fn enumerate_windows(
        &self,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure> {
        self.submit(context, |reply, context| WorkerCommand::Enumerate {
            limits,
            context,
            reply,
        })
    }

    fn inspect_window(
        &self,
        target: &WindowTargetId,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<WindowInspection, DesktopAdapterFailure> {
        self.submit(context, |reply, context| WorkerCommand::Inspect {
            target: target.clone(),
            limits,
            context,
            reply,
        })
    }

    fn capture_window(
        &self,
        target: &WindowTargetId,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<CapturedFrame, DesktopAdapterFailure> {
        self.submit(context, |reply, context| WorkerCommand::Capture {
            target: target.clone(),
            limits,
            context,
            reply,
        })
    }
}

fn worker_loop(
    receiver: Receiver<WorkerCommand>,
    uia: UiaWorkerState,
    unavailable: Arc<AtomicBool>,
) {
    let mut targets = HashMap::<WindowTargetId, WindowRecord>::new();

    while let Ok(command) = receiver.recv() {
        if unavailable.load(Ordering::Acquire) {
            match command {
                WorkerCommand::Enumerate { reply, .. } => {
                    let _ = reply.send(Err(DesktopAdapterFailure::WorkerUnavailable));
                }
                WorkerCommand::Inspect { reply, .. } => {
                    let _ = reply.send(Err(DesktopAdapterFailure::WorkerUnavailable));
                }
                WorkerCommand::Capture { reply, .. } => {
                    let _ = reply.send(Err(DesktopAdapterFailure::WorkerUnavailable));
                }
            }
            continue;
        }

        match command {
            WorkerCommand::Enumerate {
                limits,
                context,
                reply,
            } => {
                let result = enumerate_windows(limits, &context, &mut targets);
                let _ = reply.send(result);
            }
            WorkerCommand::Inspect {
                target,
                limits,
                context,
                reply,
            } => {
                let result = context.check().and_then(|()| {
                    let (automation, walker) = uia.as_ref().map_err(|error| *error)?;
                    inspect_window(&target, limits, &context, &targets, automation, walker)
                });
                let _ = reply.send(result);
            }
            WorkerCommand::Capture {
                target,
                limits,
                context,
                reply,
            } => {
                let result = (|| {
                    context.check()?;
                    validate_target(&target, &targets)?;
                    let raw_hwnd = targets
                        .get(&target)
                        .ok_or(DesktopAdapterFailure::TargetChanged)?
                        .hwnd
                        .ptr() as usize;

                    let (capture_reply, capture_result) = mpsc::sync_channel(1);
                    let capture_context = context.clone();
                    thread::Builder::new()
                        .name("capri-window-capture-supervisor".to_owned())
                        .spawn(move || {
                            let result = capture_one_frame(raw_hwnd, limits, capture_context);
                            let _ = capture_reply.send(result);
                        })
                        .map_err(|_| DesktopAdapterFailure::WorkerUnavailable)?;

                    let remaining = match context.remaining() {
                        Ok(remaining) => remaining,
                        Err(error) => {
                            context.cancel();
                            unavailable.store(true, Ordering::Release);
                            return Err(error);
                        }
                    };

                    let frame = match capture_result.recv_timeout(remaining) {
                        Ok(Ok(frame)) => frame,
                        Ok(Err(error)) => return Err(error),
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            context.cancel();
                            unavailable.store(true, Ordering::Release);
                            return match context.check() {
                                Err(error) => Err(error),
                                Ok(()) => Err(DesktopAdapterFailure::TimedOut),
                            };
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => {
                            context.cancel();
                            unavailable.store(true, Ordering::Release);
                            return Err(DesktopAdapterFailure::WorkerUnavailable);
                        }
                    };

                    context.check()?;
                    validate_target(&target, &targets)?;
                    Ok(frame)
                })();
                let _ = reply.send(result);
            }
        }
    }
}
fn enumerate_windows(
    limits: ObservationLimits,
    context: &ObservationContext,
    targets: &mut HashMap<WindowTargetId, WindowRecord>,
) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure> {
    context.check()?;

    let mut snapshots = Vec::new();
    let mut staged_targets = HashMap::new();
    let mut callback_failure = None;
    let mut reached_limit = false;

    let enumeration = w::EnumWindows(|hwnd| {
        if let Err(error) = context.check() {
            callback_failure = Some(error);
            return false;
        }

        if !hwnd.IsWindow() || !hwnd.IsWindowVisible() {
            return true;
        }
        if window_limit_reached(snapshots.len(), limits.max_windows()) {
            reached_limit = true;
            return false;
        }

        let (thread_id, process_id) = hwnd.GetWindowThreadProcessId();
        if thread_id == 0 || process_id == 0 {
            return true;
        }

        let Ok(process) =
            HPROCESS::OpenProcess(co::PROCESS::QUERY_LIMITED_INFORMATION, false, process_id)
        else {
            // Não exponha alvo cujo processo não possa ser identificado com segurança.
            return true;
        };

        let Ok((created_at, _, _, _)) = process.GetProcessTimes() else {
            return true;
        };
        let process_created_at_100ns = u64::from(created_at);
        let Some(process_started_at_ms) = filetime_to_unix_milliseconds(process_created_at_100ns)
        else {
            return true;
        };

        let Ok(rect) = hwnd.GetWindowRect() else {
            return true;
        };
        let width = i64::from(rect.right) - i64::from(rect.left);
        let height = i64::from(rect.bottom) - i64::from(rect.top);
        let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
            return true;
        };
        let Ok(bounds) = ObservedBounds::new(rect.left, rect.top, width, height) else {
            return true;
        };

        let Ok(guid) = w::CoCreateGuid() else {
            callback_failure = Some(DesktopAdapterFailure::Internal);
            return false;
        };
        let Ok(target_id) = WindowTargetId::new(format!("window-{guid}")) else {
            callback_failure = Some(DesktopAdapterFailure::Internal);
            return false;
        };

        let Ok(snapshot) = WindowSnapshot::new(
            target_id.clone(),
            process_id,
            Some(process_started_at_ms),
            format!("process-{process_id}"),
            None,
            Some(bounds),
            true,
            hwnd.IsIconic(),
        ) else {
            return true;
        };

        staged_targets.insert(
            target_id,
            WindowRecord {
                hwnd,
                process_id,
                thread_id,
                process_created_at_100ns,
                snapshot: snapshot.clone(),
            },
        );
        snapshots.push(snapshot);
        true
    });

    if let Some(error) = callback_failure {
        return Err(error);
    }
    if enumeration.is_err() && !reached_limit {
        return Err(DesktopAdapterFailure::Unavailable);
    }
    context.check()?;

    // IDs anteriores tornam-se stale após nova enumeração; nenhum HWND sai do worker.
    *targets = staged_targets;
    Ok(snapshots)
}

fn window_limit_reached(snapshot_count: usize, max_windows: usize) -> bool {
    snapshot_count >= max_windows
}

fn filetime_to_unix_milliseconds(filetime_100ns: u64) -> Option<u64> {
    filetime_100ns
        .checked_sub(WINDOWS_FILETIME_UNIX_EPOCH)
        .map(|unix_100ns| unix_100ns / WINDOWS_FILETIME_TICKS_PER_MILLISECOND)
        .filter(|timestamp| *timestamp > 0)
}

fn validate_target(
    target: &WindowTargetId,
    targets: &HashMap<WindowTargetId, WindowRecord>,
) -> Result<(), DesktopAdapterFailure> {
    let record = targets
        .get(target)
        .ok_or(DesktopAdapterFailure::TargetChanged)?;

    if !record.hwnd.IsWindow() {
        return Err(DesktopAdapterFailure::TargetChanged);
    }

    let (thread_id, process_id) = record.hwnd.GetWindowThreadProcessId();
    if thread_id != record.thread_id || process_id != record.process_id {
        return Err(DesktopAdapterFailure::TargetChanged);
    }

    let process = HPROCESS::OpenProcess(co::PROCESS::QUERY_LIMITED_INFORMATION, false, process_id)
        .map_err(|_| DesktopAdapterFailure::TargetChanged)?;
    let (created_at, _, _, _) = process
        .GetProcessTimes()
        .map_err(|_| DesktopAdapterFailure::TargetChanged)?;
    if u64::from(created_at) != record.process_created_at_100ns {
        return Err(DesktopAdapterFailure::TargetChanged);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::computer_use::PixelFormat;

    #[test]
    fn uia_error_mapping_keeps_timeout_and_stale_target_explicit() {
        assert_eq!(
            map_uia_error(uiautomation::Error::new(2, "timeout")),
            DesktopAdapterFailure::TimedOut
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(UIA_E_TIMEOUT, "UIA timeout")),
            DesktopAdapterFailure::TimedOut
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(
                uiautomation::errors::ERR_NOTFOUND,
                "not found"
            )),
            DesktopAdapterFailure::Unavailable
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(UIA_E_ELEMENTNOTAVAILABLE, "stale")),
            DesktopAdapterFailure::TargetChanged
        );
        assert_eq!(
            map_uia_error(uiautomation::Error::new(E_ACCESSDENIED, "denied")),
            DesktopAdapterFailure::AccessDenied
        );
    }

    #[test]
    fn wgc_unsupported_remains_an_explicit_capability_failure() {
        assert_eq!(
            map_wgc_start_error(GraphicsCaptureApiError::GraphicsCaptureApiError(
                windows_capture::graphics_capture_api::Error::Unsupported
            )),
            DesktopAdapterFailure::Unsupported
        );
    }

    #[test]
    fn wgc_required_capture_options_fail_closed_when_unsupported() {
        use windows_capture::graphics_capture_api::Error;

        for error in [
            Error::CursorConfigUnsupported,
            Error::BorderConfigUnsupported,
            Error::SecondaryWindowsUnsupported,
            Error::MinimumUpdateIntervalUnsupported,
            Error::DirtyRegionUnsupported,
        ] {
            assert_eq!(
                map_wgc_start_error(GraphicsCaptureApiError::GraphicsCaptureApiError(error)),
                DesktopAdapterFailure::CaptureOptionUnsupported
            );
        }
    }

    #[test]
    fn password_elements_skip_sensitive_label_provider_calls() {
        let mut provider_calls = 0;
        let labels = read_element_labels(true, || {
            provider_calls += 1;
            Err(DesktopAdapterFailure::AccessDenied)
        })
        .unwrap();

        assert_eq!(labels, (None, None));
        assert_eq!(provider_calls, 0);
    }

    #[test]
    fn non_password_elements_read_sensitive_labels() {
        let mut provider_calls = 0;
        let labels = read_element_labels(false, || {
            provider_calls += 1;
            Ok((
                Some("automation-id".to_owned()),
                Some("accessible label".to_owned()),
            ))
        })
        .unwrap();

        assert_eq!(
            labels,
            (
                Some("automation-id".to_owned()),
                Some("accessible label".to_owned())
            )
        );
        assert_eq!(provider_calls, 1);
    }

    #[test]
    fn only_null_interface_marks_end_of_tree() {
        assert!(is_tree_boundary(&uiautomation::Error::new(
            E_POINTER,
            "null pointer"
        )));
        assert!(is_tree_boundary(&uiautomation::Error::new(
            uiautomation::errors::ERR_NULL_PTR,
            "null interface"
        )));
        assert!(is_tree_boundary(&uiautomation::Error::new(
            uiautomation::errors::ERR_NONE,
            "S_OK with null interface"
        )));
        assert!(!is_tree_boundary(&uiautomation::Error::new(
            0x80004005_u32 as i32,
            "provider"
        )));
    }

    #[test]
    fn bounded_text_removes_controls_and_never_splits_utf8() {
        assert_eq!(bounded_text("A\nB\tC", 16).as_deref(), Some("ABC"));
        assert_eq!(bounded_text("ééé", 4).as_deref(), Some("éé"));
        assert_eq!(bounded_text("\u{0000}\u{0001}", 16), None);
    }

    #[test]
    fn full_worker_queue_rejects_request_without_poisoning_adapter() {
        let (sender, _receiver) = mpsc::sync_channel(1);
        sender.try_send(()).unwrap();
        let unavailable = AtomicBool::new(false);

        let error = sender.try_send(()).unwrap_err();
        assert_eq!(
            classify_queue_send_error(error, &unavailable),
            DesktopAdapterFailure::Busy
        );
        assert!(!unavailable.load(Ordering::Acquire));
    }

    #[test]
    fn disconnected_worker_queue_marks_adapter_unavailable() {
        let (sender, receiver) = mpsc::sync_channel::<()>(1);
        drop(receiver);
        let unavailable = AtomicBool::new(false);

        let error = sender.try_send(()).unwrap_err();
        assert_eq!(
            classify_queue_send_error(error, &unavailable),
            DesktopAdapterFailure::WorkerUnavailable
        );
        assert!(unavailable.load(Ordering::Acquire));
    }

    #[test]
    fn window_limit_is_checked_before_inserting_the_next_snapshot() {
        assert!(!window_limit_reached(0, 1));
        assert!(window_limit_reached(1, 1));
        assert!(!window_limit_reached(63, 64));
        assert!(window_limit_reached(64, 64));
    }

    #[test]
    fn filetime_conversion_rejects_pre_unix_and_zero_timestamps() {
        assert_eq!(filetime_to_unix_milliseconds(0), None);
        assert_eq!(
            filetime_to_unix_milliseconds(WINDOWS_FILETIME_UNIX_EPOCH),
            None
        );
        assert_eq!(
            filetime_to_unix_milliseconds(
                WINDOWS_FILETIME_UNIX_EPOCH + 5 * WINDOWS_FILETIME_TICKS_PER_MILLISECOND
            ),
            Some(5)
        );
    }

    #[test]
    #[ignore = "Requires the native Win32 password fixture; run via test-window-lifecycle.ps1 -UiaReadOnlySmoke."]
    fn live_uia_password_fixture_redacts_sensitive_labels() {
        let pid = std::env::var("CAPRI_UIA_PASSWORD_SMOKE_PID")
            .expect("CAPRI_UIA_PASSWORD_SMOKE_PID must identify the native password fixture host")
            .parse::<u32>()
            .expect("CAPRI_UIA_PASSWORD_SMOKE_PID must be a numeric process ID");
        assert_ne!(pid, 0);

        let limits = ObservationLimits::default();
        let context = ObservationContext::with_timeout(Duration::from_secs(30)).unwrap();
        let adapter = WindowsReadOnlyDesktopAdapter::new().unwrap();
        let windows = adapter.enumerate_windows(limits, &context).unwrap();
        let targets = windows
            .iter()
            .filter(|window| window.process_id() == pid)
            .collect::<Vec<_>>();
        assert!(
            !targets.is_empty(),
            "the native password fixture host must expose a visible top-level window"
        );

        let mut inspected_windows = 0usize;
        let mut password_controls = 0usize;
        for target in &targets {
            let inspection = adapter
                .inspect_window(target.target_id(), limits, &context)
                .expect("UIA must inspect the native password fixture without input");
            inspected_windows += 1;
            for element in inspection
                .elements()
                .iter()
                .filter(|element| element.is_password())
            {
                password_controls += 1;
                assert!(
                    element.automation_id().is_none(),
                    "password controls must redact AutomationId from the snapshot"
                );
                assert!(
                    element.accessible_name().is_none(),
                    "password controls must redact accessible name from the snapshot"
                );
            }
        }

        assert!(
            password_controls > 0,
            "the live Win32 ES_PASSWORD edit control must be reported as a password element"
        );

        if std::env::var("CAPRI_UIA_PASSWORD_FIXTURE_WGC_SMOKE")
            .map(|value| value == "1")
            .unwrap_or(false)
        {
            let target = targets[0];
            let frame = adapter
                .capture_window(target.target_id(), limits, &context)
                .expect("WGC must capture the same bounded native password fixture");
            assert!(frame.width() > 0);
            assert!(frame.height() > 0);
            assert_eq!(frame.pixel_format(), PixelFormat::Bgra8);
            assert_eq!(frame.stride_bytes(), frame.width() * 4);
            assert_eq!(
                frame.byte_len(),
                (frame.stride_bytes() as usize) * (frame.height() as usize)
            );
            assert!(frame.byte_len() > 0);
            assert!(frame.byte_len() <= limits.max_frame_bytes());
            assert!(frame.captured_at_ms() > 0);
            println!(
                "PASS: password fixture WGC returned one {}x{} bounded BGRA frame ({} bytes).",
                frame.width(),
                frame.height(),
                frame.byte_len()
            );
        }

        println!(
            "PASS: live UIA password fixture inspected {inspected_windows} window(s) and redacted {password_controls} password control(s); no input APIs were invoked."
        );
    }

    #[test]
    #[ignore = "Requires a live visible Capri window; run via test-window-lifecycle.ps1 -WgcCaptureSmoke."]
    fn live_uia_inspection_reads_target_pid_without_side_effects() {
        let pid = std::env::var("CAPRI_UIA_SMOKE_PID")
            .expect("CAPRI_UIA_SMOKE_PID must identify the live Capri fixture")
            .parse::<u32>()
            .expect("CAPRI_UIA_SMOKE_PID must be a numeric process ID");
        assert_ne!(pid, 0);

        let limits = ObservationLimits::default();
        let context = ObservationContext::with_timeout(Duration::from_secs(30)).unwrap();
        let adapter = WindowsReadOnlyDesktopAdapter::new().unwrap();
        let windows = adapter.enumerate_windows(limits, &context).unwrap();
        let target = windows
            .iter()
            .find(|window| window.process_id() == pid)
            .expect("the visible Capri fixture PID must be enumerated");

        let inspection = adapter
            .inspect_window(target.target_id(), limits, &context)
            .expect("UIA must inspect the live Capri window without input");
        assert_eq!(inspection.window().process_id(), pid);
        assert!(!inspection.elements().is_empty());
        assert_eq!(
            inspection
                .elements()
                .iter()
                .filter(|element| element.parent_id().is_none() && element.depth() == 0)
                .count(),
            1
        );
        assert!(
            inspection.elements().iter().all(|element| {
                !element.is_password()
                    || (element.automation_id().is_none() && element.accessible_name().is_none())
            }),
            "password elements must never expose AutomationId or accessible name"
        );

        println!(
            "PASS: live UIA inspection observed PID {pid} with {} bounded elements; no input APIs were invoked.",
            inspection.elements().len()
        );
    }

    #[test]
    fn filetime_conversion_is_millisecond_precision() {
        assert_eq!(
            filetime_to_unix_milliseconds(
                WINDOWS_FILETIME_UNIX_EPOCH
                    + 12_345 * WINDOWS_FILETIME_TICKS_PER_MILLISECOND
                    + 9_999
            ),
            Some(12_345)
        );
    }
    #[test]
    fn bounded_bgra_layout_checks_dimensions_and_user_byte_budget() {
        assert_eq!(bounded_bgra_layout(10, 20, 800), Ok((40, 800)));
        assert_eq!(
            bounded_bgra_layout(10, 20, 799),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
        assert_eq!(
            bounded_bgra_layout(0, 20, 10_000),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
        assert_eq!(
            bounded_bgra_layout(16_385, 1, HARD_MAX_FRAME_BYTES),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
    }

    #[test]
    fn bounded_window_rect_layout_rejects_invalid_and_oversized_rectangles() {
        assert_eq!(
            bounded_window_rect_layout(0, 0, 10, 20, 800),
            Ok((10, 20, 40, 800))
        );
        assert_eq!(
            bounded_window_rect_layout(0, 0, 10, 20, 799),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
        assert_eq!(
            bounded_window_rect_layout(10, 0, 0, 20, 800),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
        assert_eq!(
            bounded_window_rect_layout(0, 0, 20_000, 20_000, HARD_MAX_FRAME_BYTES),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
    }

    #[test]
    fn pack_bgra_rows_copies_tightly_packed_input_into_owned_pixels() {
        let raw = (0_u8..16).collect::<Vec<_>>();
        let pixels = pack_bgra_rows(&raw, 2, 8, 8, 16).unwrap();

        assert_eq!(pixels, raw);
    }

    #[test]
    fn pack_bgra_rows_removes_row_padding() {
        let raw = vec![
            1, 2, 3, 4, 5, 6, 7, 8, 91, 92, 93, 94, 9, 10, 11, 12, 13, 14, 15, 16, 81, 82, 83, 84,
        ];
        let pixels = pack_bgra_rows(&raw, 2, 8, 12, 16).unwrap();

        assert_eq!(
            pixels,
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
        );
    }

    #[test]
    fn pack_bgra_rows_rejects_truncated_or_excessive_source() {
        assert_eq!(
            pack_bgra_rows(&[0; 23], 2, 8, 12, 16),
            Err(DesktopAdapterFailure::Internal)
        );
        assert_eq!(
            pack_bgra_rows(&[], 1, 8, 7, 8),
            Err(DesktopAdapterFailure::Internal)
        );
        assert_eq!(
            pack_bgra_rows(&[], 1, 8, (HARD_MAX_FRAME_BYTES * 2 + 1) as u32, 8),
            Err(DesktopAdapterFailure::LimitExceeded)
        );
    }

    #[test]
    #[ignore = "Requires a live visible Capri window; run via test-window-lifecycle.ps1 -UiaReadOnlySmoke."]
    fn live_window_capture_returns_bounded_bgra_frame_without_input() {
        let pid = std::env::var("CAPRI_UIA_SMOKE_PID")
            .expect("CAPRI_UIA_SMOKE_PID must identify the live Capri fixture")
            .parse::<u32>()
            .expect("CAPRI_UIA_SMOKE_PID must be a numeric process ID");
        assert_ne!(pid, 0);

        let limits = ObservationLimits::default();
        let context = ObservationContext::with_timeout(Duration::from_secs(30)).unwrap();
        let adapter = WindowsReadOnlyDesktopAdapter::new().unwrap();
        let windows = adapter.enumerate_windows(limits, &context).unwrap();
        let target = windows
            .iter()
            .find(|window| window.process_id() == pid)
            .expect("the visible Capri fixture PID must be enumerated");

        let frame = match adapter.capture_window(target.target_id(), limits, &context) {
            Ok(frame) => frame,
            Err(DesktopAdapterFailure::Unsupported)
                if std::env::var_os("CAPRI_CI_EXPECT_WGC_UNSUPPORTED")
                    .is_some_and(|value| value.to_string_lossy() == "1") =>
            {
                println!(
                    "PASS: Windows Server 2022 CI runner explicitly reports WGC Unsupported; live WGC frame capture remains mandatory in the Windows 11 job."
                );
                return;
            }
            Err(error) => panic!("Windows Graphics Capture failed: {error:?}"),
        };
        assert!(frame.width() > 0);
        assert!(frame.height() > 0);
        assert_eq!(frame.pixel_format(), PixelFormat::Bgra8);
        assert_eq!(frame.stride_bytes(), frame.width() * 4);
        assert_eq!(
            frame.byte_len(),
            (frame.stride_bytes() as usize) * (frame.height() as usize)
        );
        assert!(frame.byte_len() <= limits.max_frame_bytes());
        assert!(frame.captured_at_ms() > 0);

        println!(
            "PASS: live WGC capture returned one {}x{} bounded BGRA frame ({} bytes); no input APIs were invoked.",
            frame.width(),
            frame.height(),
            frame.byte_len()
        );
    }
}
