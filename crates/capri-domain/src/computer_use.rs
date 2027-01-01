//! Contratos puros para observação do desktop.
//!
//! Este módulo não expõe HWND, objetos COM, operações de input ou métodos de
//! mutação. O identificador de janela é opaco e temporário; snapshots são
//! observações efêmeras e não devem ser persistidos automaticamente.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationValueError(&'static str);

impl fmt::Display for ObservationValueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

impl std::error::Error for ObservationValueError {}

/// Identificador opaco e efêmero de uma janela descoberta pelo backend.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowTargetId(String);

impl WindowTargetId {
    pub fn new(value: impl Into<String>) -> Result<Self, ObservationValueError> {
        let value = value.into();
        if value.is_empty()
            || value.len() > 64
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(ObservationValueError("window target id inválido"));
        }
        Ok(Self(value))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Retângulo em pixels no espaço de coordenadas de tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenRect {
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
}

impl ScreenRect {
    pub const fn new(left: i32, top: i32, width: u32, height: u32) -> Self {
        Self {
            left,
            top,
            width,
            height,
        }
    }
}

/// Metadados mínimos de uma janela top-level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopWindowSnapshot {
    pub target_id: WindowTargetId,
    pub process_id: u32,
    pub title: String,
    pub class_name: String,
    pub bounds: Option<ScreenRect>,
}

/// Nó de árvore de acessibilidade, sem valor de controle ou padrão mutável.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessibilityNodeSnapshot {
    pub id: String,
    pub parent_id: Option<String>,
    pub role: String,
    pub name: Option<String>,
    pub depth: u8,
    pub bounds: Option<ScreenRect>,
    /// True when UIA reports a password/protected input control.
    pub is_password: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInspectionSnapshot {
    pub window: DesktopWindowSnapshot,
    pub nodes: Vec<AccessibilityNodeSnapshot>,
    pub visited_nodes: usize,
    pub truncated: bool,
}

/// Um único frame efêmero em bytes RGBA8 na ordem de canais entregue pelo WGC.
///
/// O alpha é preservado como informado pela API de captura; o contrato não
/// afirma que esteja em formato straight ou premultiplicado. Não contém caminho
/// de arquivo e a camada de observação não persiste o buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedWindowFrame {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

/// Região em pixels relativa ao frame WGC; não é coordenada global de tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRegion {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl FrameRegion {
    pub const fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Um caractere reconhecido e sua caixa, em coordenadas do frame original.
///
/// `match_score` é a similaridade do template (0–1), não uma probabilidade
/// calibrada de acerto.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrCharacterSnapshot {
    pub character: char,
    pub bounds: FrameRegion,
    pub match_score: f32,
}

/// Uma linha reconhecida. Texto e scores são dados não confiáveis.
///
/// `characters` pode estar vazio quando o provider fornece somente a caixa e o
/// score da linha. Não sintetizar caixas individuais a partir da caixa da linha.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrLineSnapshot {
    pub text: String,
    pub bounds: FrameRegion,
    pub match_score: f32,
    pub characters: Vec<OcrCharacterSnapshot>,
}

/// A semantic UIA role explicitly requested by the caller before OCR fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiaSemanticRole {
    Window,
    Text,
    Button,
    Edit,
    ComboBox,
    ListItem,
    MenuItem,
    TabItem,
    Hyperlink,
    CheckBox,
    RadioButton,
}

impl UiaSemanticRole {
    pub const fn as_uia_role(self) -> &'static str {
        match self {
            Self::Window => "Window",
            Self::Text => "Text",
            Self::Button => "Button",
            Self::Edit => "Edit",
            Self::ComboBox => "ComboBox",
            Self::ListItem => "ListItem",
            Self::MenuItem => "MenuItem",
            Self::TabItem => "TabItem",
            Self::Hyperlink => "Hyperlink",
            Self::CheckBox => "CheckBox",
            Self::RadioButton => "RadioButton",
        }
    }

    pub const fn as_audit_code(self) -> &'static str {
        match self {
            Self::Window => "window",
            Self::Text => "text",
            Self::Button => "button",
            Self::Edit => "edit",
            Self::ComboBox => "combo_box",
            Self::ListItem => "list_item",
            Self::MenuItem => "menu_item",
            Self::TabItem => "tab_item",
            Self::Hyperlink => "hyperlink",
            Self::CheckBox => "check_box",
            Self::RadioButton => "radio_button",
        }
    }
}

/// Typed and bounded reason why UIA did not expose the requested semantics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OcrFallbackReason {
    RequestedRoleNotExposed(UiaSemanticRole),
    RequestedNameNotExposed { node_id: String },
}

impl OcrFallbackReason {
    pub fn audit_code(&self) -> &'static str {
        match self {
            Self::RequestedRoleNotExposed(_) => "requested_role_not_exposed",
            Self::RequestedNameNotExposed { .. } => "requested_name_not_exposed",
        }
    }

    pub fn audit_detail(&self) -> &str {
        match self {
            Self::RequestedRoleNotExposed(role) => role.as_audit_code(),
            Self::RequestedNameNotExposed { node_id } => node_id,
        }
    }
}

/// Minimal metadata only. Never includes pixels, recognized text, or control values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcrFallbackAuditEvent {
    pub timestamp_unix_ms: i64,
    pub target_id: WindowTargetId,
    pub region: FrameRegion,
    pub reason: OcrFallbackReason,
    pub uia_visited_nodes: usize,
}

/// Resultado efêmero de OCR local aplicado a uma única região de uma janela.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowOcrObservation {
    pub target_id: WindowTargetId,
    pub frame_width: u32,
    pub frame_height: u32,
    pub requested_region: FrameRegion,
    pub lines: Vec<OcrLineSnapshot>,
    pub mean_match_score: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationFailure {
    InvalidRequest,
    Unavailable,
    WorkerBusy,
    Timeout,
    InvalidTarget,
    StaleTarget,
    AccessDenied,
    Unsupported,
    CaptureUnavailable,
    LowConfidence,
    AuditUnavailable,
    ResourceLimit,
    ProviderFailure,
}
