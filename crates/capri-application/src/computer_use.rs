//! Casos de uso de observação read-only do desktop.
//!
//! O port expõe somente enumeração, inspeção e captura. Não existem operações
//! de teclado, mouse, Invoke, Select, SetValue ou qualquer mutação. Chamadores
//! devem executar este serviço fora do thread de apresentação GPUI.

#![forbid(unsafe_code)]

pub use capri_domain::computer_use::{
    CapturedFrame, ComputerUseFailure, ObservationLimits, WindowInspection, WindowSnapshot,
    WindowTargetId,
};
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopAdapterFailure {
    Unavailable,
    AccessDenied,
    Unsupported,
    CaptureOptionUnsupported,
    TimedOut,
    Cancelled,
    WorkerUnavailable,
    Busy,
    LimitExceeded,
    InvalidRequest,
    TargetChanged,
    Internal,
}

/// Contexto de uma única observação, com prazo monotônico e cancelamento cooperativo.
///
/// O adapter nativo deve encaminhar o prazo ao worker e usar espera limitada.
/// Se uma chamada COM/UIA bloquear além do prazo, o worker deve ser marcado como
/// indisponível; não se deve criar threads substitutas nem repetir a chamada às cegas.
#[derive(Debug, Clone)]
pub struct ObservationContext {
    deadline: Instant,
    cancelled: Arc<AtomicBool>,
}

impl ObservationContext {
    pub fn with_timeout(timeout: Duration) -> Result<Self, DesktopAdapterFailure> {
        if timeout.is_zero() {
            return Err(DesktopAdapterFailure::InvalidRequest);
        }
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(DesktopAdapterFailure::InvalidRequest)?;
        Ok(Self {
            deadline,
            cancelled: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    pub fn check(&self) -> Result<(), DesktopAdapterFailure> {
        if self.is_cancelled() {
            return Err(DesktopAdapterFailure::Cancelled);
        }
        if Instant::now() >= self.deadline {
            return Err(DesktopAdapterFailure::TimedOut);
        }
        Ok(())
    }

    pub fn remaining(&self) -> Result<Duration, DesktopAdapterFailure> {
        self.check()?;
        Ok(self.deadline.saturating_duration_since(Instant::now()))
    }
}

/// Fronteira estritamente observacional. Implementações não devem executar
/// UIA patterns mutáveis nem enviar input para a sessão desktop.
/// A implementação nativa deve usar worker limitado e nunca bloquear o thread GPUI.
pub trait ReadOnlyDesktopPort: Send + Sync {
    fn enumerate_windows(
        &self,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure>;

    fn inspect_window(
        &self,
        target: &WindowTargetId,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<WindowInspection, DesktopAdapterFailure>;

    fn capture_window(
        &self,
        target: &WindowTargetId,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<CapturedFrame, DesktopAdapterFailure>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadOnlyDesktopFailure {
    Adapter(DesktopAdapterFailure),
    TooManyWindows,
    DuplicateWindow,
    TargetChanged,
    InvalidTree(ComputerUseFailure),
    FrameTooLarge,
}

impl fmt::Display for ReadOnlyDesktopFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Adapter(DesktopAdapterFailure::Unavailable) => {
                f.write_str("adapter de desktop indisponível")
            }
            Self::Adapter(DesktopAdapterFailure::AccessDenied) => {
                f.write_str("acesso à observação negado")
            }
            Self::Adapter(DesktopAdapterFailure::Unsupported) => {
                f.write_str("API de captura não suportada neste ambiente")
            }
            Self::Adapter(DesktopAdapterFailure::CaptureOptionUnsupported) => {
                f.write_str("opção obrigatória de captura não suportada neste ambiente")
            }
            Self::Adapter(DesktopAdapterFailure::TimedOut) => {
                f.write_str("observação excedeu o prazo")
            }
            Self::Adapter(DesktopAdapterFailure::Cancelled) => f.write_str("observação cancelada"),
            Self::Adapter(DesktopAdapterFailure::WorkerUnavailable) => {
                f.write_str("worker nativo indisponível após falha ou timeout")
            }
            Self::Adapter(DesktopAdapterFailure::Busy) => {
                f.write_str("worker nativo ocupado; solicitação concorrente rejeitada")
            }
            Self::Adapter(DesktopAdapterFailure::LimitExceeded) => {
                f.write_str("inspeção excedeu os limites configurados")
            }
            Self::Adapter(DesktopAdapterFailure::InvalidRequest) => {
                f.write_str("prazo ou contexto de observação inválido")
            }
            Self::Adapter(DesktopAdapterFailure::TargetChanged) => {
                f.write_str("alvo mudou durante a observação")
            }
            Self::Adapter(DesktopAdapterFailure::Internal) => {
                f.write_str("falha interna do adapter")
            }
            Self::TooManyWindows => f.write_str("adapter excedeu o limite de janelas"),
            Self::DuplicateWindow => {
                f.write_str("adapter retornou identificadores de janela duplicados")
            }
            Self::TargetChanged => {
                f.write_str("adapter retornou uma janela diferente do alvo solicitado")
            }
            Self::InvalidTree(error) => write!(f, "árvore de acessibilidade inválida: {error}"),
            Self::FrameTooLarge => f.write_str("captura excedeu o limite configurado"),
        }
    }
}

impl std::error::Error for ReadOnlyDesktopFailure {}

#[derive(Clone)]
pub struct ReadOnlyDesktopService {
    port: Arc<dyn ReadOnlyDesktopPort>,
}

impl fmt::Debug for ReadOnlyDesktopService {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReadOnlyDesktopService([observation port])")
    }
}

impl ReadOnlyDesktopService {
    pub fn new<P>(port: P) -> Self
    where
        P: ReadOnlyDesktopPort + 'static,
    {
        Self {
            port: Arc::new(port),
        }
    }

    pub fn from_shared_port(port: Arc<dyn ReadOnlyDesktopPort>) -> Self {
        Self { port }
    }

    pub fn enumerate_windows(
        &self,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<Vec<WindowSnapshot>, ReadOnlyDesktopFailure> {
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        let result = self.port.enumerate_windows(limits, context);
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        let windows = result.map_err(ReadOnlyDesktopFailure::Adapter)?;
        if windows.len() > limits.max_windows() {
            return Err(ReadOnlyDesktopFailure::TooManyWindows);
        }
        let mut ids = BTreeSet::new();
        for window in &windows {
            if !ids.insert(window.target_id().clone()) {
                return Err(ReadOnlyDesktopFailure::DuplicateWindow);
            }
        }
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        Ok(windows)
    }

    pub fn inspect_window(
        &self,
        target: &WindowTargetId,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<WindowInspection, ReadOnlyDesktopFailure> {
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        let result = self.port.inspect_window(target, limits, context);
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        let inspection = result.map_err(ReadOnlyDesktopFailure::Adapter)?;
        if inspection.window().target_id() != target {
            return Err(ReadOnlyDesktopFailure::TargetChanged);
        }
        inspection
            .validate_tree(limits.max_elements(), limits.max_depth())
            .map_err(ReadOnlyDesktopFailure::InvalidTree)?;
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        Ok(inspection)
    }

    pub fn capture_window(
        &self,
        target: &WindowTargetId,
        limits: ObservationLimits,
        context: &ObservationContext,
    ) -> Result<CapturedFrame, ReadOnlyDesktopFailure> {
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        let result = self.port.capture_window(target, limits, context);
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        let frame = result.map_err(ReadOnlyDesktopFailure::Adapter)?;
        if frame.byte_len() > limits.max_frame_bytes() {
            return Err(ReadOnlyDesktopFailure::FrameTooLarge);
        }
        context.check().map_err(ReadOnlyDesktopFailure::Adapter)?;
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use capri_domain::computer_use::{
        AutomationElementSnapshot, ElementId, ObservedBounds, WindowSnapshot,
    };
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn context() -> ObservationContext {
        ObservationContext::with_timeout(Duration::from_secs(5)).unwrap()
    }

    struct ObservationOnlyFake {
        windows: Vec<WindowSnapshot>,
        inspection: WindowInspection,
        frame: Mutex<Option<CapturedFrame>>,
        calls: AtomicUsize,
    }

    impl ObservationOnlyFake {
        fn new() -> Self {
            let target = WindowTargetId::new("window-0123456789").unwrap();
            let window = WindowSnapshot::new(
                target.clone(),
                123,
                Some(1_700_000_000_000),
                "test-app",
                None,
                Some(ObservedBounds::new(0, 0, 320, 200).unwrap()),
                true,
                false,
            )
            .unwrap();
            let root = ElementId::new("element-root-0001").unwrap();
            let child = ElementId::new("element-child-001").unwrap();
            let inspection = WindowInspection::new(
                window.clone(),
                vec![
                    AutomationElementSnapshot::new(
                        root.clone(),
                        None,
                        0,
                        "Window",
                        None,
                        None,
                        None,
                        false,
                        false,
                    )
                    .unwrap(),
                    AutomationElementSnapshot::new(
                        child,
                        Some(root),
                        1,
                        "Text",
                        None,
                        Some("visible label".to_owned()),
                        None,
                        false,
                        false,
                    )
                    .unwrap(),
                ],
            );
            Self {
                windows: vec![window.clone()],
                inspection,
                frame: Mutex::new(Some(CapturedFrame::new(2, 2, 8, 1, vec![0; 16]).unwrap())),
                calls: AtomicUsize::new(0),
            }
        }

        fn call_count(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl ReadOnlyDesktopPort for ObservationOnlyFake {
        fn enumerate_windows(
            &self,
            _limits: ObservationLimits,
            _context: &ObservationContext,
        ) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.windows.clone())
        }

        fn inspect_window(
            &self,
            _target: &WindowTargetId,
            _limits: ObservationLimits,
            _context: &ObservationContext,
        ) -> Result<WindowInspection, DesktopAdapterFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(self.inspection.clone())
        }

        fn capture_window(
            &self,
            _target: &WindowTargetId,
            _limits: ObservationLimits,
            _context: &ObservationContext,
        ) -> Result<CapturedFrame, DesktopAdapterFailure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.frame
                .lock()
                .map_err(|_| DesktopAdapterFailure::Internal)?
                .take()
                .ok_or(DesktopAdapterFailure::Unavailable)
        }
    }

    #[test]
    fn service_exposes_only_three_observation_operations() {
        let fake = Arc::new(ObservationOnlyFake::new());
        let service = ReadOnlyDesktopService::from_shared_port(fake.clone());
        let limits = ObservationLimits::default();
        let target = WindowTargetId::new("window-0123456789").unwrap();
        let context = context();

        assert_eq!(
            service.enumerate_windows(limits, &context).unwrap().len(),
            1
        );
        assert_eq!(
            service
                .inspect_window(&target, limits, &context)
                .unwrap()
                .elements()
                .len(),
            2
        );
        assert_eq!(
            service
                .capture_window(&target, limits, &context)
                .unwrap()
                .byte_len(),
            16
        );
        assert_eq!(fake.call_count(), 3);
    }

    #[test]
    fn service_rejects_adapter_returning_a_different_target() {
        let fake = ObservationOnlyFake::new();
        let service = ReadOnlyDesktopService::new(fake);
        let unknown = WindowTargetId::new("window-9876543210").unwrap();

        assert_eq!(
            service.inspect_window(&unknown, ObservationLimits::default(), &context()),
            Err(ReadOnlyDesktopFailure::TargetChanged)
        );
    }

    #[test]
    fn service_rejects_duplicate_window_ids() {
        let mut fake = ObservationOnlyFake::new();
        fake.windows.push(fake.windows[0].clone());
        let service = ReadOnlyDesktopService::new(fake);

        assert_eq!(
            service.enumerate_windows(ObservationLimits::default(), &context()),
            Err(ReadOnlyDesktopFailure::DuplicateWindow)
        );
    }

    #[test]
    fn service_rejects_trees_over_the_requested_limit() {
        let mut fake = ObservationOnlyFake::new();
        let target = fake.inspection.window().target_id().clone();
        let elements = (0..3)
            .map(|index| {
                let id = ElementId::new(format!("element-node-{index:04}")).unwrap();
                AutomationElementSnapshot::new(id, None, 0, "Pane", None, None, None, false, false)
                    .unwrap()
            })
            .collect::<Vec<_>>();
        fake.inspection = WindowInspection::new(fake.windows[0].clone(), elements);
        let service = ReadOnlyDesktopService::new(fake);
        let limits = ObservationLimits::new(4, 2, 8, 1024).unwrap();
        assert_eq!(
            service.inspect_window(&target, limits, &context()),
            Err(ReadOnlyDesktopFailure::InvalidTree(
                ComputerUseFailure::InvalidLimits
            ))
        );
    }

    #[test]
    fn service_rejects_frames_over_the_requested_limit() {
        let mut fake = ObservationOnlyFake::new();
        fake.frame = Mutex::new(Some(CapturedFrame::new(2, 2, 8, 1, vec![0; 16]).unwrap()));
        let service = ReadOnlyDesktopService::new(fake);
        let target = WindowTargetId::new("window-0123456789").unwrap();
        let limits = ObservationLimits::new(4, 10, 8, 8).unwrap();

        assert_eq!(
            service.capture_window(&target, limits, &context()),
            Err(ReadOnlyDesktopFailure::FrameTooLarge)
        );
    }

    #[test]
    fn cancelled_context_is_rejected_before_the_adapter_is_called() {
        let fake = Arc::new(ObservationOnlyFake::new());
        let service = ReadOnlyDesktopService::from_shared_port(fake.clone());
        let context = context();
        context.cancel();

        assert_eq!(
            service.enumerate_windows(ObservationLimits::default(), &context),
            Err(ReadOnlyDesktopFailure::Adapter(
                DesktopAdapterFailure::Cancelled
            ))
        );
        assert_eq!(fake.call_count(), 0);
    }

    #[test]
    fn service_discards_success_returned_after_cancellation() {
        struct CancelAfterEnumerate(ObservationOnlyFake);

        impl ReadOnlyDesktopPort for CancelAfterEnumerate {
            fn enumerate_windows(
                &self,
                limits: ObservationLimits,
                context: &ObservationContext,
            ) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure> {
                context.cancel();
                self.0.enumerate_windows(limits, context)
            }

            fn inspect_window(
                &self,
                target: &WindowTargetId,
                limits: ObservationLimits,
                context: &ObservationContext,
            ) -> Result<WindowInspection, DesktopAdapterFailure> {
                self.0.inspect_window(target, limits, context)
            }

            fn capture_window(
                &self,
                target: &WindowTargetId,
                limits: ObservationLimits,
                context: &ObservationContext,
            ) -> Result<CapturedFrame, DesktopAdapterFailure> {
                self.0.capture_window(target, limits, context)
            }
        }

        let service = ReadOnlyDesktopService::new(CancelAfterEnumerate(ObservationOnlyFake::new()));
        let context = context();
        assert_eq!(
            service.enumerate_windows(ObservationLimits::default(), &context),
            Err(ReadOnlyDesktopFailure::Adapter(
                DesktopAdapterFailure::Cancelled
            ))
        );
    }

    #[test]
    fn expired_deadline_is_rejected_before_the_adapter_is_called() {
        let fake = Arc::new(ObservationOnlyFake::new());
        let service = ReadOnlyDesktopService::from_shared_port(fake.clone());
        let context = ObservationContext::with_timeout(Duration::from_nanos(1)).unwrap();

        assert_eq!(
            service.enumerate_windows(ObservationLimits::default(), &context),
            Err(ReadOnlyDesktopFailure::Adapter(
                DesktopAdapterFailure::TimedOut
            ))
        );
        assert_eq!(fake.call_count(), 0);
    }

    #[test]
    fn service_discards_success_returned_after_deadline() {
        struct SlowSuccess(ObservationOnlyFake);

        impl ReadOnlyDesktopPort for SlowSuccess {
            fn enumerate_windows(
                &self,
                limits: ObservationLimits,
                context: &ObservationContext,
            ) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure> {
                std::thread::sleep(Duration::from_millis(20));
                self.0.enumerate_windows(limits, context)
            }

            fn inspect_window(
                &self,
                target: &WindowTargetId,
                limits: ObservationLimits,
                context: &ObservationContext,
            ) -> Result<WindowInspection, DesktopAdapterFailure> {
                self.0.inspect_window(target, limits, context)
            }

            fn capture_window(
                &self,
                target: &WindowTargetId,
                limits: ObservationLimits,
                context: &ObservationContext,
            ) -> Result<CapturedFrame, DesktopAdapterFailure> {
                self.0.capture_window(target, limits, context)
            }
        }

        let service = ReadOnlyDesktopService::new(SlowSuccess(ObservationOnlyFake::new()));
        let context = ObservationContext::with_timeout(Duration::from_millis(1)).unwrap();

        assert_eq!(
            service.enumerate_windows(ObservationLimits::default(), &context),
            Err(ReadOnlyDesktopFailure::Adapter(
                DesktopAdapterFailure::TimedOut
            ))
        );
    }

    #[test]
    fn zero_timeout_is_rejected_as_an_invalid_request() {
        assert!(matches!(
            ObservationContext::with_timeout(Duration::ZERO),
            Err(DesktopAdapterFailure::InvalidRequest)
        ));
    }

    #[test]
    fn adapter_failures_are_preserved_without_permissive_fallback() {
        struct Denied;
        impl ReadOnlyDesktopPort for Denied {
            fn enumerate_windows(
                &self,
                _limits: ObservationLimits,
                _context: &ObservationContext,
            ) -> Result<Vec<WindowSnapshot>, DesktopAdapterFailure> {
                Err(DesktopAdapterFailure::AccessDenied)
            }
            fn inspect_window(
                &self,
                _target: &WindowTargetId,
                _limits: ObservationLimits,
                _context: &ObservationContext,
            ) -> Result<WindowInspection, DesktopAdapterFailure> {
                Err(DesktopAdapterFailure::AccessDenied)
            }
            fn capture_window(
                &self,
                _target: &WindowTargetId,
                _limits: ObservationLimits,
                _context: &ObservationContext,
            ) -> Result<CapturedFrame, DesktopAdapterFailure> {
                Err(DesktopAdapterFailure::AccessDenied)
            }
        }
        let service = ReadOnlyDesktopService::new(Denied);
        assert_eq!(
            service.enumerate_windows(ObservationLimits::default(), &context()),
            Err(ReadOnlyDesktopFailure::Adapter(
                DesktopAdapterFailure::AccessDenied
            ))
        );
    }
}
