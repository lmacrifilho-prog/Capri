//! Adapter Windows para observação de janelas.
//!
//! O worker mantém todos os HWNDs privados e inicializa COM como MTA. Somente
//! IDs opacos e snapshots serializados atravessam a fronteira Application.
//! Esta primeira etapa implementa enumeração e revalidação; UIA e captura
//! continuam explicitamente Unsupported.

#![cfg(windows)]
#![forbid(unsafe_code)]

use crate::windows_uia_readonly;
use capri_application::computer_use::{
    DesktopAdapterFailure, ObservationContext, ReadOnlyDesktopPort,
};
use capri_domain::computer_use::{
    CapturedFrame, ObservationLimits, ObservedBounds, WindowInspection, WindowSnapshot,
    WindowTargetId,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError};
use std::thread;
use std::time::Duration;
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

        if let Err(error) = self.sender.try_send(command) {
            return Err(classify_queue_send_error(error, &self.unavailable));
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
                let result = context
                    .check()
                    .and_then(|()| validate_target(&target, &targets))
                    .and_then(|()| {
                        let record = targets
                            .get(&target)
                            .ok_or(DesktopAdapterFailure::TargetChanged)?;
                        let inspection = windows_uia_readonly::inspect_window(
                            record.hwnd,
                            record.snapshot.clone(),
                            limits,
                            &context,
                        )?;
                        context.check()?;
                        validate_target(&target, &targets)?;
                        Ok(inspection)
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
                    .and_then(|()| validate_target(&target, &targets))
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

    #[test]
    fn uia_read_only_module_has_no_mutating_calls() {
        let source = include_str!("windows_uia_readonly.rs");
        for forbidden in [
            ".click(",
            ".double_click(",
            ".drag_to(",
            ".right_click(",
            ".hold_click(",
            ".hold_send_keys(",
            ".send_keys(",
            ".send_text(",
            ".send_text_by_clipboard(",
            ".set_focus(",
            ".try_focus(",
            ".show_context_menu(",
            ".set_value(",
            ".invoke(",
            ".select(",
            ".toggle(",
            ".expand(",
            ".collapse(",
        ] {
            assert!(
                !source.contains(forbidden),
                "mutating UI Automation API found in read-only adapter: {forbidden}"
            );
        }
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
