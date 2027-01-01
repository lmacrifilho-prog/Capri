//! Adapter Windows para observação de janelas.
//!
//! O worker mantém todos os HWNDs privados e inicializa COM como MTA. Somente
//! IDs opacos e snapshots serializados atravessam a fronteira Application.
//! Esta primeira etapa implementa enumeração e revalidação; UIA e captura
//! continuam explicitamente Unsupported.

#![cfg(windows)]
#![forbid(unsafe_code)]

use capri_application::computer_use::{
    DesktopAdapterFailure, ObservationContext, ReadOnlyDesktopPort,
};
use capri_domain::computer_use::{
    AutomationElementSnapshot, CapturedFrame, ElementId, ObservationLimits, ObservedBounds,
    WindowInspection, WindowSnapshot, WindowTargetId, MAX_LABEL_BYTES,
};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError};
use std::thread;
use std::time::Duration;
use uiautomation::core::{UIAutomation, UIElement};
use uiautomation::errors::Error as UiaError;
use uiautomation::types::{Handle, TreeScope};
use winsafe::{self as w, HPROCESS, HWND, co};

const WORKER_QUEUE_CAPACITY: usize = 1;
const WORKER_START_TIMEOUT: Duration = Duration::from_secs(5);
const WORKER_REPLY_POLL_INTERVAL: Duration = Duration::from_millis(50);
const WINDOWS_FILETIME_UNIX_EPOCH: u64 = 116_444_736_000_000_000;
const WINDOWS_FILETIME_TICKS_PER_MILLISECOND: u64 = 10_000;

struct WindowRecord {
    hwnd: HWND,
    process_id: u32,
    thread_id: u32,
    process_created_at_100ns: u64,
    snapshot: WindowSnapshot,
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

        thread::Builder::new()
            .name("capri-observe-mta".to_owned())
            .spawn(move || {
                let com_guard =
                    w::CoInitializeEx(co::COINIT::MULTITHREADED | co::COINIT::DISABLE_OLE1DDE);
                match com_guard {
                    Ok(_com_guard) => {
                        if ready_sender.send(Ok(())).is_ok() {
                            worker_loop(receiver);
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

        match self.sender.try_send(command) {
            Ok(()) => {}
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.unavailable.store(true, Ordering::Release);
                return Err(DesktopAdapterFailure::WorkerUnavailable);
            }
        }

        loop {
            let remaining = match context.remaining() {
                Ok(remaining) => remaining,
                Err(error) => {
                    // The request is already queued. Do not allow another request
                    // while a native call may still be executing.
                    self.unavailable.store(true, Ordering::Release);
                    return Err(error);
                }
            };

            match reply_receiver.recv_timeout(remaining.min(WORKER_REPLY_POLL_INTERVAL)) {
                Ok(result) => return result,
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.unavailable.store(true, Ordering::Release);
                    return Err(DesktopAdapterFailure::WorkerUnavailable);
                }
            }
        }
    }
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

fn worker_loop(receiver: Receiver<WorkerCommand>) {
    let mut targets = HashMap::<WindowTargetId, WindowRecord>::new();
    // UIA objects are !Send/!Sync and remain confined to this COM MTA worker.
    let mut automation = None::<UIAutomation>;
    let mut automation_failure = None::<DesktopAdapterFailure>;

    while let Ok(command) = receiver.recv() {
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
                    if automation.is_none() && automation_failure.is_none() {
                        match UIAutomation::new_direct() {
                            Ok(instance) => automation = Some(instance),
                            Err(error) => automation_failure = Some(map_uia_error(error)),
                        }
                    }

                    match automation.as_ref() {
                        Some(instance) => inspect_window_uia(
                            instance,
                            &target,
                            limits,
                            &context,
                            &targets,
                        ),
                        None => Err(automation_failure
                            .unwrap_or(DesktopAdapterFailure::Unavailable)),
                    }
                });
                let _ = reply.send(result);
            }
            WorkerCommand::Capture {
                target,
                limits: _limits,
                context,
                reply,
            } => {
                let result = context
                    .check()
                    .and_then(|()| validate_target(&target, &targets).map(|_| ()))
                    .and(Err(DesktopAdapterFailure::Unsupported));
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

        if snapshots.len() > limits.max_windows() {
            reached_limit = true;
            return false;
        }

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

fn filetime_to_unix_milliseconds(filetime_100ns: u64) -> Option<u64> {
    filetime_100ns
        .checked_sub(WINDOWS_FILETIME_UNIX_EPOCH)
        .map(|unix_100ns| unix_100ns / WINDOWS_FILETIME_TICKS_PER_MILLISECOND)
        .filter(|timestamp| *timestamp > 0)
}

fn validate_target<'a>(
    target: &WindowTargetId,
    targets: &'a HashMap<WindowTargetId, WindowRecord>,
) -> Result<&'a WindowRecord, DesktopAdapterFailure> {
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

    Ok(record)
}

struct PendingUiaElement {
    element: UIElement,
    element_id: ElementId,
    parent_id: Option<ElementId>,
    depth: u8,
}

fn inspect_window_uia(
    automation: &UIAutomation,
    target: &WindowTargetId,
    limits: ObservationLimits,
    context: &ObservationContext,
    targets: &HashMap<WindowTargetId, WindowRecord>,
) -> Result<WindowInspection, DesktopAdapterFailure> {
    context.check()?;
    let record = validate_target(target, targets)?;
    let expected_hwnd = record.hwnd.ptr() as isize;
    let root = automation
        .element_from_handle(Handle::from(expected_hwnd))
        .map_err(map_uia_error)?;

    // Bind the UIA root to the same process and HWND identity we enumerated.
    let root_process_id = root.get_process_id().map_err(map_uia_error)?;
    let root_hwnd: isize = root
        .get_native_window_handle()
        .map_err(map_uia_error)?
        .into();
    if root_process_id != record.process_id || root_hwnd != expected_hwnd {
        return Err(DesktopAdapterFailure::TargetChanged);
    }

    let all_children = automation.create_true_condition().map_err(map_uia_error)?;
    let root_id = new_element_id()?;
    let mut pending = VecDeque::from([PendingUiaElement {
        element: root,
        element_id: root_id,
        parent_id: None,
        depth: 0,
    }]);
    let mut elements = Vec::new();

    while let Some(current) = pending.pop_front() {
        context.check()?;

        let control_type = current
            .element
            .get_localized_control_type()
            .map_err(map_uia_error)?;
        let is_password = current.element.is_password().map_err(map_uia_error)?;
        let is_offscreen = current.element.is_offscreen().map_err(map_uia_error)?;
        let accessible_name = read_accessible_name(&current.element, is_password)?;

        let snapshot = AutomationElementSnapshot::new(
            current.element_id.clone(),
            current.parent_id,
            current.depth,
            control_type,
            None,
            accessible_name,
            None,
            is_password,
            is_offscreen,
        )
        .map_err(|_| DesktopAdapterFailure::Internal)?;
        elements.push(snapshot);

        // FindAll(Children) returns a complete sibling collection or an error.
        // Do not use UITreeWalker::get_children: that helper can silently return
        // a partial list when advancing between siblings fails.
        let children = current
            .element
            .find_all(TreeScope::Children, &all_children)
            .map_err(map_uia_error)?;
        context.check()?;

        if children.is_empty() {
            continue;
        }
        if current.depth >= limits.max_depth() {
            return Err(DesktopAdapterFailure::InvalidRequest);
        }

        let projected_count = elements
            .len()
            .checked_add(pending.len())
            .and_then(|count| count.checked_add(children.len()))
            .ok_or(DesktopAdapterFailure::InvalidRequest)?;
        if projected_count > limits.max_elements() {
            return Err(DesktopAdapterFailure::InvalidRequest);
        }

        let child_depth = current
            .depth
            .checked_add(1)
            .ok_or(DesktopAdapterFailure::InvalidRequest)?;
        for child in children {
            context.check()?;
            pending.push_back(PendingUiaElement {
                element: child,
                element_id: new_element_id()?,
                parent_id: Some(current.element_id.clone()),
                depth: child_depth,
            });
        }
    }

    context.check()?;
    let window = validate_target(target, targets)?.snapshot.clone();
    context.check()?;
    Ok(WindowInspection::new(window, elements))
}

fn read_accessible_name(
    element: &UIElement,
    is_password: bool,
) -> Result<Option<String>, DesktopAdapterFailure> {
    if is_password {
        // Do not even request the name for a password element.
        return Ok(None);
    }

    match element.get_name() {
        Ok(name)
            if !name.trim().is_empty()
                && name.len() <= MAX_LABEL_BYTES
                && !name.chars().any(char::is_control) =>
        {
            Ok(Some(name))
        }
        Ok(_) => Ok(None),
        Err(error) if uia_error_code(&error) == UIA_E_NOTSUPPORTED => Ok(None),
        Err(error) => Err(map_uia_error(error)),
    }
}

fn new_element_id() -> Result<ElementId, DesktopAdapterFailure> {
    let guid = w::CoCreateGuid().map_err(|_| DesktopAdapterFailure::Internal)?;
    ElementId::new(format!("element-{guid}")).map_err(|_| DesktopAdapterFailure::Internal)
}

const UIA_E_ACCESSDENIED: i32 = 0x8007_0005u32 as i32;
const UIA_E_ELEMENTNOTAVAILABLE: i32 = 0x8004_0201u32 as i32;
const UIA_E_NOTSUPPORTED: i32 = 0x8004_0204u32 as i32;
const UIA_E_TIMEOUT: i32 = 0x8013_1505u32 as i32;

fn uia_error_code(error: &UiaError) -> i32 {
    error
        .result()
        .map(|result| result.0)
        .unwrap_or_else(|| error.code())
}

fn map_uia_error(error: UiaError) -> DesktopAdapterFailure {
    match uia_error_code(&error) {
        UIA_E_ACCESSDENIED => DesktopAdapterFailure::AccessDenied,
        UIA_E_ELEMENTNOTAVAILABLE => DesktopAdapterFailure::TargetChanged,
        UIA_E_NOTSUPPORTED => DesktopAdapterFailure::Unsupported,
        UIA_E_TIMEOUT => DesktopAdapterFailure::TimedOut,
        _ => DesktopAdapterFailure::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}


#[cfg(test)]
mod uia_error_tests {
    use super::*;

    #[test]
    fn uia_hresult_failures_map_to_explicit_fail_closed_states() {
        assert_eq!(
            map_uia_error(UiaError::new(UIA_E_ACCESSDENIED, "access denied")),
            DesktopAdapterFailure::AccessDenied
        );
        assert_eq!(
            map_uia_error(UiaError::new(
                UIA_E_ELEMENTNOTAVAILABLE,
                "element unavailable"
            )),
            DesktopAdapterFailure::TargetChanged
        );
        assert_eq!(
            map_uia_error(UiaError::new(UIA_E_NOTSUPPORTED, "unsupported")),
            DesktopAdapterFailure::Unsupported
        );
        assert_eq!(
            map_uia_error(UiaError::new(UIA_E_TIMEOUT, "timeout")),
            DesktopAdapterFailure::TimedOut
        );
    }
}
