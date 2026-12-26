//! Shell e composition root da aplicação desktop Capri.
//!
//! O bootstrap instancia adaptadores antes do loop de UI. As views apresentam
//! estado e navegação; não executam I/O nem chamam adapters durante a renderização.

#![forbid(unsafe_code)]

use capri_application::ApplicationRuntime;
use capri_application::ProviderCapabilityStatus;
use capri_application::ProviderModelCandidate;
use capri_application::ProviderProfileStatus;
use capri_application::ProviderProfileStorageStatus;
use capri_application::ProviderProfileSummary;
use capri_application::agent_orchestration::{
    OrchestrationSessionHandleFailure, OrchestrationSessionSnapshot,
};
use capri_application::browser::BrowserLaunchFailure;
use capri_application::conversation::{
    ChatGenerationFailure, ConversationCancellation, ConversationMessageItem,
    ConversationMessageRole, ConversationMessageStatus, ConversationProgressUpdate,
    ConversationSummary,
};
use capri_application::mcp_catalog::{
    McpDiscoveredResourceSummary, McpDiscoveredToolSummary, McpToolReviewDisplayState,
};
use capri_application::mcp_servers::{McpServerDisplayState, McpServerSummary};
use capri_application::provider_connection::ProviderCancellation;
use capri_application::skills::{
    SkillActivationReview, SkillApprovalDecision, SkillApprovalPort, SkillCatalogEntry,
    SkillServiceFailure, SkillStatus,
};
use capri_application::tools::{
    ToolApprovalDecision, ToolApprovalFailure, ToolApprovalId, ToolApprovalPort,
    ToolApprovalRequest, ToolCancellation, ToolPermission, ToolValue,
};
use gpui::prelude::*;
use gpui::{
    App, Bounds, Context, Div, ElementInputHandler, Entity, EntityInputHandler, FocusHandle,
    KeyBinding, PathPromptOptions, Pixels, Point, QuitMode, Render, Role, ScrollHandle,
    SharedString, TitlebarOptions, UTF16Selection, Window, WindowBounds, WindowOptions, canvas,
    div, px, rgb, size,
};
use std::collections::VecDeque;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

gpui::actions!(
    capri_shell,
    [
        FocusNext,
        FocusPrevious,
        ActivateFocusedRoute,
        ComposerBackspace,
        ComposerDelete,
        ComposerMoveLeft,
        ComposerMoveRight,
        ComposerSelectAll,
        ComposerNewline,
        ComposerSend
    ]
);

const NAVIGATION_KEY_CONTEXT: &str = "CapriNavigation";
const COMPOSER_KEY_CONTEXT: &str = "CapriComposer";

/// Tokens visuais usados pela apresentação. Os valores correspondem a
/// docs/M0006_SHELL_NAVIGATION.md e são protegidos por testes WCAG AA.
mod design_tokens {
    pub const SIDEBAR_WIDTH: f32 = 252.0;
    pub const WINDOW_MIN_WIDTH: f32 = 760.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 520.0;

    pub const CANVAS: u32 = 0x0C1118;
    pub const SIDEBAR: u32 = 0x121A24;
    pub const SURFACE: u32 = 0x182330;
    pub const SURFACE_ACTIVE: u32 = 0x25394A;
    pub const ACCENT: u32 = 0x55C4B0;
    pub const TEXT_PRIMARY: u32 = 0xEDF2F7;
    pub const TEXT_SECONDARY: u32 = 0x9BA8B8;
    pub const NAV_TEXT: u32 = 0xA9B5C3;
    pub const MUTED: u32 = 0x7F91A4;
    pub const GROUP_LABEL: u32 = 0x738397;
    pub const CARD_META: u32 = 0x8191A2;
    pub const BORDER: u32 = 0x263342;
    pub const WARNING: u32 = 0xD9A85E;
    pub const ERROR: u32 = 0xD97777;
    pub const ERROR_SURFACE: u32 = 0x342326;
    pub const FOCUS_RING: u32 = ACCENT;
    pub const NAV_MARKER: u32 = 0x344252;
    pub const NAV_BADGE_TEXT: u32 = 0xC4CFDA;
    pub const ENVIRONMENT_TITLE: u32 = 0xDCE5ED;
    pub const ENVIRONMENT_DESCRIPTION: u32 = 0x91A0B1;
    pub const TOP_BAR_SURFACE: u32 = 0x0F151E;
    pub const TOP_BAR_EYEBROW: u32 = 0x74869A;
    pub const TOP_BAR_TEXT: u32 = 0xE8EEF4;
    pub const STATUS_SURFACE: u32 = 0x182A2E;
    pub const STATUS_TEXT: u32 = 0x79D5C3;
    pub const PAGE_EYEBROW: u32 = 0x70BEB3;
    pub const PAGE_DESCRIPTION: u32 = 0xA0ADBB;
    pub const CARD_TITLE: u32 = 0xE6EDF4;
    pub const EMPTY_ACCENT: u32 = 0x8EA5BC;
    pub const LOADING_SURFACE: u32 = 0x1D2C36;
    pub const LOADING_ACCENT: u32 = PAGE_EYEBROW;
    pub const FEEDBACK_TITLE: u32 = TOP_BAR_TEXT;
    pub const FEEDBACK_DESCRIPTION: u32 = 0xA7B4C1;
    pub const OVERVIEW_SURFACE: u32 = 0x1A2B32;
    pub const OVERVIEW_ACCENT: u32 = 0x75CBBB;
    pub const OVERVIEW_TEXT: u32 = 0xA6B7C2;
    pub const SECTION_TITLE: u32 = 0xD7E0E9;
    pub const SECTION_DESCRIPTION: u32 = 0x8F9EAD;
    pub const PLANNED_DESCRIPTION: u32 = 0xB3C1CD;
    pub const NEUTRAL_ACCENT: u32 = 0x8FA5C1;

    #[cfg(test)]
    mod tests {
        fn relative_luminance(color: u32) -> f64 {
            let channels = [
                ((color >> 16) & 0xFF) as f64 / 255.0,
                ((color >> 8) & 0xFF) as f64 / 255.0,
                (color & 0xFF) as f64 / 255.0,
            ];
            let linear = channels.map(|channel| {
                if channel <= 0.04045 {
                    channel / 12.92
                } else {
                    ((channel + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
        }

        fn contrast_ratio(foreground: u32, background: u32) -> f64 {
            let foreground = relative_luminance(foreground);
            let background = relative_luminance(background);
            (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05)
        }

        #[test]
        fn documented_text_and_status_pairs_meet_wcag_aa() {
            use super::*;

            let pairs = [
                ("primary text / canvas", TEXT_PRIMARY, CANVAS),
                ("secondary text / canvas", TEXT_SECONDARY, CANVAS),
                ("navigation text / sidebar", NAV_TEXT, SIDEBAR),
                (
                    "navigation badge / neutral marker",
                    NAV_BADGE_TEXT,
                    NAV_MARKER,
                ),
                ("muted navigation / sidebar", MUTED, SIDEBAR),
                ("group label / sidebar", GROUP_LABEL, SIDEBAR),
                ("footer text / sidebar", TEXT_SECONDARY, SIDEBAR),
                ("navigation text / focused item", NAV_TEXT, SURFACE_ACTIVE),
                (
                    "navigation detail / focused item",
                    TEXT_SECONDARY,
                    SURFACE_ACTIVE,
                ),
                ("focus ring / sidebar", FOCUS_RING, SIDEBAR),
                ("focus ring / selected item", FOCUS_RING, SURFACE_ACTIVE),
                ("environment title / surface", ENVIRONMENT_TITLE, SURFACE),
                (
                    "environment description / surface",
                    ENVIRONMENT_DESCRIPTION,
                    SURFACE,
                ),
                (
                    "top bar eyebrow / top bar",
                    TOP_BAR_EYEBROW,
                    TOP_BAR_SURFACE,
                ),
                ("top bar title / top bar", TOP_BAR_TEXT, TOP_BAR_SURFACE),
                (
                    "connection status / status surface",
                    STATUS_TEXT,
                    STATUS_SURFACE,
                ),
                ("page eyebrow / canvas", PAGE_EYEBROW, CANVAS),
                ("page description / canvas", PAGE_DESCRIPTION, CANVAS),
                ("card metadata / surface", CARD_META, SURFACE),
                ("card title / surface", CARD_TITLE, SURFACE),
                ("card description / surface", TEXT_SECONDARY, SURFACE),
                ("empty state / surface", EMPTY_ACCENT, SURFACE),
                (
                    "loading state / loading surface",
                    LOADING_ACCENT,
                    LOADING_SURFACE,
                ),
                ("error state / error surface", ERROR, ERROR_SURFACE),
                (
                    "error description / error surface",
                    FEEDBACK_DESCRIPTION,
                    ERROR_SURFACE,
                ),
                (
                    "overview accent / overview surface",
                    OVERVIEW_ACCENT,
                    OVERVIEW_SURFACE,
                ),
                (
                    "overview description / overview surface",
                    OVERVIEW_TEXT,
                    OVERVIEW_SURFACE,
                ),
                ("section title / canvas", SECTION_TITLE, CANVAS),
                ("section description / canvas", SECTION_DESCRIPTION, CANVAS),
                (
                    "planned route description / status surface",
                    PLANNED_DESCRIPTION,
                    STATUS_SURFACE,
                ),
                ("warning / surface", WARNING, SURFACE),
                ("error / error surface", ERROR, ERROR_SURFACE),
                ("accent / canvas", ACCENT, CANVAS),
                (
                    "selected text / active surface",
                    TEXT_PRIMARY,
                    SURFACE_ACTIVE,
                ),
            ];

            for (name, foreground, background) in pairs {
                let ratio = contrast_ratio(foreground, background);
                assert!(
                    ratio >= 4.5,
                    "{name} contrast ratio {ratio:.2}:1 is below WCAG AA 4.5:1"
                );
            }
        }

        #[test]
        fn ui_design_system_documents_all_color_tokens_and_aliases() {
            use super::*;

            let document = include_str!("../../../docs/UI_DESIGN_SYSTEM.md");
            let mut documented = std::collections::HashMap::new();

            for line in document.lines().filter(|line| line.starts_with('|')) {
                let cells: Vec<_> = line.split('|').map(str::trim).collect();
                if cells.len() < 4 {
                    continue;
                }

                let Some(hex) = cells[2].strip_prefix('#') else {
                    continue;
                };
                let Ok(value) = u32::from_str_radix(hex, 16) else {
                    continue;
                };

                for name in cells[1].split('/') {
                    documented.insert(name.trim(), value);
                }
            }

            let expected = [
                ("ACCENT", ACCENT),
                ("BORDER", BORDER),
                ("CANVAS", CANVAS),
                ("CARD_META", CARD_META),
                ("CARD_TITLE", CARD_TITLE),
                ("EMPTY_ACCENT", EMPTY_ACCENT),
                ("ENVIRONMENT_DESCRIPTION", ENVIRONMENT_DESCRIPTION),
                ("ENVIRONMENT_TITLE", ENVIRONMENT_TITLE),
                ("ERROR", ERROR),
                ("ERROR_SURFACE", ERROR_SURFACE),
                ("FEEDBACK_DESCRIPTION", FEEDBACK_DESCRIPTION),
                ("FEEDBACK_TITLE", FEEDBACK_TITLE),
                ("FOCUS_RING", FOCUS_RING),
                ("GROUP_LABEL", GROUP_LABEL),
                ("LOADING_ACCENT", LOADING_ACCENT),
                ("LOADING_SURFACE", LOADING_SURFACE),
                ("MUTED", MUTED),
                ("NAV_BADGE_TEXT", NAV_BADGE_TEXT),
                ("NAV_MARKER", NAV_MARKER),
                ("NAV_TEXT", NAV_TEXT),
                ("NEUTRAL_ACCENT", NEUTRAL_ACCENT),
                ("OVERVIEW_ACCENT", OVERVIEW_ACCENT),
                ("OVERVIEW_SURFACE", OVERVIEW_SURFACE),
                ("OVERVIEW_TEXT", OVERVIEW_TEXT),
                ("PAGE_DESCRIPTION", PAGE_DESCRIPTION),
                ("PAGE_EYEBROW", PAGE_EYEBROW),
                ("PLANNED_DESCRIPTION", PLANNED_DESCRIPTION),
                ("SECTION_DESCRIPTION", SECTION_DESCRIPTION),
                ("SECTION_TITLE", SECTION_TITLE),
                ("SIDEBAR", SIDEBAR),
                ("STATUS_SURFACE", STATUS_SURFACE),
                ("STATUS_TEXT", STATUS_TEXT),
                ("SURFACE", SURFACE),
                ("SURFACE_ACTIVE", SURFACE_ACTIVE),
                ("TEXT_PRIMARY", TEXT_PRIMARY),
                ("TEXT_SECONDARY", TEXT_SECONDARY),
                ("TOP_BAR_EYEBROW", TOP_BAR_EYEBROW),
                ("TOP_BAR_SURFACE", TOP_BAR_SURFACE),
                ("TOP_BAR_TEXT", TOP_BAR_TEXT),
                ("WARNING", WARNING),
            ];

            for (name, value) in expected {
                assert_eq!(
                    documented.get(name),
                    Some(&value),
                    "design-system token {name} is missing or differs from the Rust source"
                );
            }
            assert_eq!(
                documented.len(),
                expected.len(),
                "the design-system token table contains unexpected or duplicate names"
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppRoute {
    Overview,
    Conversations,
    Providers,
    McpServers,
    Tools,
    Skills,
    Agents,
    ComputerUse,
    Operations,
}

impl AppRoute {
    const ALL: [Self; 9] = [
        Self::Overview,
        Self::Conversations,
        Self::Providers,
        Self::McpServers,
        Self::Tools,
        Self::Skills,
        Self::Agents,
        Self::ComputerUse,
        Self::Operations,
    ];

    const fn index(self) -> usize {
        match self {
            Self::Overview => 0,
            Self::Conversations => 1,
            Self::Providers => 2,
            Self::McpServers => 3,
            Self::Tools => 4,
            Self::Skills => 5,
            Self::Agents => 6,
            Self::ComputerUse => 7,
            Self::Operations => 8,
        }
    }

    /// Child index inside the flat scrollable navigation column.
    const fn navigation_item_index(self) -> usize {
        match self {
            Self::Overview => 1,
            Self::Conversations => 2,
            Self::Providers => 4,
            Self::McpServers => 5,
            Self::Tools => 7,
            Self::Skills => 8,
            Self::Agents => 9,
            Self::ComputerUse => 10,
            Self::Operations => 12,
        }
    }

    const fn id(self) -> &'static str {
        match self {
            Self::Overview => "navigation-overview",
            Self::Conversations => "navigation-conversations",
            Self::Providers => "navigation-providers",
            Self::McpServers => "navigation-mcp-servers",
            Self::Tools => "navigation-tools",
            Self::Skills => "navigation-skills",
            Self::Agents => "navigation-agents",
            Self::ComputerUse => "navigation-computer-use",
            Self::Operations => "navigation-operations",
        }
    }

    const fn code(self) -> &'static str {
        match self {
            Self::Overview => "OV",
            Self::Conversations => "CV",
            Self::Providers => "PV",
            Self::McpServers => "MC",
            Self::Tools => "TL",
            Self::Skills => "SK",
            Self::Agents => "AG",
            Self::ComputerUse => "CU",
            Self::Operations => "OP",
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Visão geral",
            Self::Conversations => "Conversas",
            Self::Providers => "Provedores",
            Self::McpServers => "Servidores MCP",
            Self::Tools => "Ferramentas",
            Self::Skills => "Skills",
            Self::Agents => "Agentes",
            Self::ComputerUse => "Computer Use",
            Self::Operations => "Painel operacional",
        }
    }

    const fn owner_mission(self) -> Option<&'static str> {
        match self {
            Self::Overview => None,
            Self::Conversations => Some("M0008"),
            Self::Providers => Some("M0007"),
            Self::McpServers => Some("M0012"),
            Self::Tools => Some("M0009"),
            Self::Skills => Some("M0010"),
            Self::Agents => Some("M0011"),
            Self::ComputerUse => Some("M0013/M0014"),
            Self::Operations => Some("M0015"),
        }
    }

    const fn description(self) -> &'static str {
        match self {
            Self::Overview => "Um ponto de partida claro para trabalhar com a Capri.",
            Self::Conversations => "Conversas, contexto e histórico local em um único espaço.",
            Self::Providers => "Configure e acompanhe os provedores de modelos suportados.",
            Self::McpServers => {
                "Inventarie servidores MCP e revogue integrações explicitamente; nenhuma conexão é iniciada nesta tela."
            }
            Self::Tools => {
                "Inspecione ferramentas, contratos e permissões antes de qualquer execução."
            }
            Self::Skills => "Organize Skills com origem, manifesto e capacidades explícitas.",
            Self::Agents => "Acompanhe tarefas e delegações com limites definidos.",
            Self::ComputerUse => {
                "Observe e, quando autorizado, interaja com o desktop de forma controlada."
            }
            Self::Operations => "Acompanhe o estado operacional e os diagnósticos da aplicação.",
        }
    }
}

#[derive(Debug, Clone)]
enum McpServerInventory {
    NotConfigured,
    Loading,
    Loaded(Vec<McpServerSummary>),
    Unavailable,
}

#[derive(Debug, Clone)]
enum McpToolInventory {
    NotConfigured,
    NotRequested,
    Loading {
        server_id: String,
    },
    Loaded {
        server_id: String,
        tools: Vec<McpDiscoveredToolSummary>,
    },
    Unavailable {
        server_id: String,
    },
}

#[derive(Debug, Clone)]
enum McpResourceInventory {
    NotConfigured,
    NotRequested,
    Loading {
        server_id: String,
    },
    Loaded {
        server_id: String,
        resources: Vec<McpDiscoveredResourceSummary>,
    },
    Unavailable {
        server_id: String,
    },
}

#[derive(Debug, Clone)]
enum ProviderProfileInventory {
    NotConfigured,
    Loading,
    Loaded(Vec<ProviderProfileSummary>),
    Unavailable,
}

#[derive(Debug, Clone)]
enum ConversationInventory {
    NotConfigured,
    Loading,
    Loaded(Vec<ConversationSummary>),
    Unavailable,
}

#[derive(Debug, Clone)]
enum ProviderModelDiscoveryState {
    NotAvailable,
    NotRequested,
    Loading,
    Loaded(Vec<ProviderModelCandidate>),
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// The Loading/Error variants remain available for real operations in later missions.
// This shell intentionally does not simulate service activity.
#[allow(dead_code)]
enum ViewState {
    Empty,
    Loading,
    Error,
}

impl ViewState {
    const fn copy(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Empty => (
                "AINDA SEM CONTEÚDO",
                "Esta área ainda não possui informações.",
                "A capacidade será habilitada na missão correspondente. Nenhum serviço foi conectado nesta etapa.",
            ),
            Self::Loading => (
                "CARREGANDO",
                "Estamos buscando as informações.",
                "O estado de carregamento só deve aparecer enquanto uma consulta real estiver em andamento.",
            ),
            Self::Error => (
                "NÃO FOI POSSÍVEL CARREGAR",
                "Esta área não pôde ser atualizada.",
                "Verifique a operação e tente novamente somente quando houver uma ação segura de recuperação disponível.",
            ),
        }
    }
}

fn utf8_offset_to_utf16(text: &str, byte_offset: usize) -> usize {
    let byte_offset = byte_offset.min(text.len());
    text.char_indices()
        .take_while(|(index, _)| *index < byte_offset)
        .map(|(_, character)| character.len_utf16())
        .sum()
}

fn utf16_offset_to_utf8(text: &str, utf16_offset: usize) -> usize {
    let mut utf16_cursor = 0usize;
    for (byte_index, character) in text.char_indices() {
        if utf16_cursor >= utf16_offset {
            return byte_index;
        }
        let next_utf16_cursor = utf16_cursor + character.len_utf16();
        if utf16_offset < next_utf16_cursor {
            // Clamp offsets inside a surrogate pair to a Unicode scalar boundary.
            return byte_index;
        }
        utf16_cursor = next_utf16_cursor;
        if utf16_cursor == utf16_offset {
            return byte_index + character.len_utf8();
        }
    }
    text.len()
}

fn utf8_range_to_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    utf8_offset_to_utf16(text, range.start)..utf8_offset_to_utf16(text, range.end)
}

fn utf16_range_to_utf8(text: &str, range: &Range<usize>) -> Range<usize> {
    utf16_offset_to_utf8(text, range.start)..utf16_offset_to_utf8(text, range.end)
}

#[derive(Clone, Default)]
struct UiSkillApprovalPort {
    approved_review: Arc<Mutex<Option<(SkillActivationReview, Instant)>>>,
}

impl UiSkillApprovalPort {
    fn authorize_once(&self, review: SkillActivationReview) -> bool {
        let Ok(mut approved_review) = self.approved_review.lock() else {
            return false;
        };
        if approved_review.is_some() {
            return false;
        }
        let Some(expires_at) = Instant::now().checked_add(Duration::from_secs(30)) else {
            return false;
        };
        *approved_review = Some((review, expires_at));
        true
    }

    fn clear(&self) {
        if let Ok(mut approved_review) = self.approved_review.lock() {
            *approved_review = None;
        }
    }
}

impl SkillApprovalPort for UiSkillApprovalPort {
    fn request_activation(
        &self,
        review: &SkillActivationReview,
    ) -> Result<SkillApprovalDecision, SkillServiceFailure> {
        let mut approved_review = self
            .approved_review
            .lock()
            .map_err(|_| SkillServiceFailure::ApprovalFailed)?;
        let Some((approved, expires_at)) = approved_review.take() else {
            return Err(SkillServiceFailure::ApprovalUnavailable);
        };
        if Instant::now() >= expires_at || approved != *review {
            return Err(SkillServiceFailure::ApprovalDenied);
        }
        Ok(SkillApprovalDecision::Approved)
    }
}

struct PendingSkillActivationReview {
    id: String,
    version: String,
    review: SkillActivationReview,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PendingToolApprovalDisplay {
    id: String,
    tool_id: String,
    version: String,
    description: String,
    risk: String,
    permissions: Vec<String>,
    target: Option<String>,
    input_summary: String,
    input_preview_complete: bool,
}

struct PendingToolApproval {
    display: PendingToolApprovalDisplay,
    response: SyncSender<bool>,
}

#[derive(Clone, Default)]
struct UiToolApprovalPort {
    pending: Arc<Mutex<VecDeque<PendingToolApproval>>>,
    next_id: Arc<AtomicU64>,
}

impl UiToolApprovalPort {
    fn pending_summaries(&self) -> Vec<PendingToolApprovalDisplay> {
        self.pending
            .lock()
            .map(|pending| pending.iter().map(|item| item.display.clone()).collect())
            .unwrap_or_default()
    }

    fn respond(&self, id: &str, approved: bool) -> bool {
        let pending = self.pending.lock().ok().and_then(|mut queue| {
            let position = queue.iter().position(|item| item.display.id == id)?;
            queue.remove(position)
        });
        pending.is_some_and(|item| item.response.send(approved).is_ok())
    }

    fn remove_pending(&self, id: &str) {
        if let Ok(mut pending) = self.pending.lock() {
            pending.retain(|item| item.display.id != id);
        }
    }
}

impl UiToolApprovalPort {
    fn request_approval_inner(
        &self,
        request: &ToolApprovalRequest,
        cancellation: Option<&ToolCancellation>,
    ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
        if cancellation.is_some_and(ToolCancellation::is_requested) {
            return Err(ToolApprovalFailure::Cancelled);
        }
        let sequence = self.next_id.fetch_add(1, Ordering::Relaxed);
        let request_id = format!("capri-tool-approval-{sequence:016x}");
        let approval_id =
            ToolApprovalId::new(request_id.clone()).map_err(|_| ToolApprovalFailure::InvalidId)?;
        let (sender, receiver) = mpsc::sync_channel(1);
        let manifest = &request.manifest;
        let target = request.invocation.target().map(sanitize_approval_target);
        let (input_summary, input_preview_complete) =
            summarize_tool_value(request.invocation.input(), 0);
        let display = PendingToolApprovalDisplay {
            id: request_id.clone(),
            tool_id: manifest.id().as_str().to_owned(),
            version: format!(
                "{}.{}.{}",
                manifest.version().major(),
                manifest.version().minor(),
                manifest.version().patch()
            ),
            description: manifest.description().to_owned(),
            risk: format!("{:?}", manifest.risk()),
            permissions: manifest
                .permissions()
                .iter()
                .map(|permission| format!("{permission:?}"))
                .collect(),
            target,
            input_summary,
            input_preview_complete,
        };
        self.pending
            .lock()
            .map_err(|_| ToolApprovalFailure::Unavailable)?
            .push_back(PendingToolApproval {
                display,
                response: sender,
            });

        let max_wait = Duration::from_secs(120);
        let poll_interval = Duration::from_millis(100);
        let started = Instant::now();
        loop {
            if cancellation.is_some_and(ToolCancellation::is_requested) {
                self.remove_pending(&request_id);
                return Err(ToolApprovalFailure::Cancelled);
            }
            let elapsed = started.elapsed();
            if elapsed >= max_wait {
                self.remove_pending(&request_id);
                return Err(ToolApprovalFailure::Unavailable);
            }
            let remaining = max_wait - elapsed;
            match receiver.recv_timeout(remaining.min(poll_interval)) {
                Ok(approved) => {
                    if cancellation.is_some_and(ToolCancellation::is_requested) {
                        self.remove_pending(&request_id);
                        return Err(ToolApprovalFailure::Cancelled);
                    }
                    return if approved {
                        Ok(ToolApprovalDecision::Approved {
                            approval_id,
                            valid_for: Duration::from_secs(30),
                        })
                    } else {
                        Ok(ToolApprovalDecision::Denied)
                    };
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.remove_pending(&request_id);
                    return Err(ToolApprovalFailure::Unavailable);
                }
            }
        }
    }
}

impl ToolApprovalPort for UiToolApprovalPort {
    fn request_approval(
        &self,
        request: &ToolApprovalRequest,
    ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
        self.request_approval_inner(request, None)
    }

    fn request_approval_with_cancellation(
        &self,
        request: &ToolApprovalRequest,
        cancellation: &ToolCancellation,
    ) -> Result<ToolApprovalDecision, ToolApprovalFailure> {
        self.request_approval_inner(request, Some(cancellation))
    }
}

fn sanitize_approval_target(target: &str) -> String {
    if let Some((path, _query)) = target.split_once('?') {
        format!("{path}?[parâmetros ocultos]")
    } else {
        target.to_owned()
    }
}

fn summarize_tool_value(value: &ToolValue, depth: usize) -> (String, bool) {
    const MAX_PREVIEW_CHARS: usize = 16_384;
    fn render(value: &ToolValue, depth: usize) -> (String, bool) {
        if depth > 16 {
            return ("[profundidade excedida]".to_owned(), false);
        }
        match value {
            ToolValue::Null => ("null".to_owned(), true),
            ToolValue::Boolean(value) => (value.to_string(), true),
            ToolValue::Integer(value) => (value.to_string(), true),
            ToolValue::String(value) => (format!("{value:?}"), true),
            ToolValue::Array(values) => {
                let mut complete = true;
                let parts = values
                    .iter()
                    .map(|item| {
                        let (preview, item_complete) = render(item, depth + 1);
                        complete &= item_complete;
                        preview
                    })
                    .collect::<Vec<_>>();
                (format!("[{}]", parts.join(", ")), complete)
            }
            ToolValue::Object(values) => {
                let mut complete = true;
                let parts = values
                    .iter()
                    .map(|(key, item)| {
                        let normalized = key.to_ascii_lowercase().replace('-', "_");
                        let sensitive = [
                            "password",
                            "passwd",
                            "secret",
                            "token",
                            "api_key",
                            "apikey",
                            "authorization",
                            "cookie",
                            "credential",
                        ]
                        .iter()
                        .any(|marker| normalized.contains(marker));
                        let (preview, item_complete) = if sensitive {
                            ("[valor ocultado]".to_owned(), false)
                        } else {
                            render(item, depth + 1)
                        };
                        complete &= item_complete;
                        (format!("{key:?}: {preview}"), item_complete)
                    })
                    .collect::<Vec<_>>();
                (
                    format!(
                        "{{{}}}",
                        parts
                            .into_iter()
                            .map(|(part, _)| part)
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    complete,
                )
            }
        }
    }

    let (preview, complete) = render(value, depth);
    if preview.chars().count() > MAX_PREVIEW_CHARS {
        let clipped = preview.chars().take(MAX_PREVIEW_CHARS).collect::<String>();
        (format!("{clipped}… [prévia truncada]"), false)
    } else {
        (preview, complete)
    }
}

/// View raiz responsável pela apresentação e estado interativo do shell.
fn upsert_conversation_message(
    messages: &mut Vec<ConversationMessageItem>,
    message: ConversationMessageItem,
) {
    if let Some(existing) = messages
        .iter_mut()
        .find(|existing| existing.id == message.id)
    {
        *existing = message;
    } else {
        messages.push(message);
    }
    messages.sort_by_key(|message| message.sequence);
}

fn apply_conversation_progress_update_to_messages(
    messages: &mut Vec<ConversationMessageItem>,
    update: ConversationProgressUpdate,
) {
    match update {
        ConversationProgressUpdate::Message(message) => {
            upsert_conversation_message(messages, message);
        }
        ConversationProgressUpdate::TextDelta { message_id, text } => {
            if let Some(message) = messages.iter_mut().find(|message| message.id == message_id)
                && message.status == ConversationMessageStatus::Streaming
            {
                message.content.push_str(&text);
            }
        }
    }
}

struct BrowserAddressEditor {
    text: String,
    selection: Range<usize>,
    marked_range: Option<Range<usize>>,
    focus: FocusHandle,
}

impl BrowserAddressEditor {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            text: String::new(),
            selection: 0..0,
            marked_range: None,
            focus: cx.focus_handle().tab_index(12).tab_stop(true),
        }
    }

    fn replacement_range(&self, range_utf16: Option<Range<usize>>) -> Range<usize> {
        match range_utf16 {
            Some(range) => utf16_range_to_utf8(&self.text, &range),
            None => self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.selection.clone()),
        }
    }

    fn backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut range = self.selection.clone();
        if range.is_empty() && range.start > 0 {
            let previous = self.text[..range.start]
                .char_indices()
                .next_back()
                .map(|(index, _)| index)
                .unwrap_or(0);
            range = previous..range.start;
        }
        if !range.is_empty() {
            let start = range.start;
            self.text.replace_range(range, "");
            self.selection = start..start;
            self.marked_range = None;
            window.notify_text_input_changed(&self.focus);
            cx.notify();
        }
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut range = self.selection.clone();
        if range.is_empty() && range.end < self.text.len() {
            let next = self.text[range.end..]
                .char_indices()
                .next()
                .map(|(index, character)| range.end + index + character.len_utf8())
                .unwrap_or(self.text.len());
            range = range.end..next;
        }
        if !range.is_empty() {
            let start = range.start;
            self.text.replace_range(range, "");
            self.selection = start..start;
            self.marked_range = None;
            window.notify_text_input_changed(&self.focus);
            cx.notify();
        }
    }

    fn move_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = if self.selection.is_empty() {
            self.text[..self.selection.start]
                .char_indices()
                .next_back()
                .map(|(index, _)| index)
                .unwrap_or(0)
        } else {
            self.selection.start
        };
        self.selection = cursor..cursor;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn move_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = if self.selection.is_empty() {
            self.text[self.selection.end..]
                .char_indices()
                .next()
                .map(|(index, character)| self.selection.end + index + character.len_utf8())
                .unwrap_or(self.text.len())
        } else {
            self.selection.end
        };
        self.selection = cursor..cursor;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.selection = 0..self.text.len();
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }
}

impl EntityInputHandler for BrowserAddressEditor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range_utf8 = self.replacement_range(Some(range));
        *adjusted_range = Some(utf8_range_to_utf16(&self.text, &range_utf8));
        self.text.get(range_utf8).map(str::to_owned)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: utf8_range_to_utf16(&self.text, &self.selection),
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| utf8_range_to_utf16(&self.text, range))
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        cx.notify();
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.selection = utf16_range_to_utf8(&self.text, &range_utf16);
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf8_offset_to_utf16(&self.text, self.text.len()))
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replacement = self.replacement_range(range);
        let start = replacement.start;
        self.text.replace_range(replacement, text);
        let cursor = start + text.len();
        self.selection = cursor..cursor;
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replacement = self.replacement_range(range);
        let start = replacement.start;
        self.text.replace_range(replacement, new_text);
        let end = start + new_text.len();
        self.marked_range = Some(start..end);
        self.selection = match new_selected_range {
            Some(selection) => {
                let selected = utf16_range_to_utf8(new_text, &selection);
                (start + selected.start)..(start + selected.end)
            }
            None => end..end,
        };
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf8_offset_to_utf16(&self.text, self.text.len()))
    }
}

struct CapriRootView {
    runtime: ApplicationRuntime,
    skill_approval_port: Arc<UiSkillApprovalPort>,
    tool_approval_port: Arc<UiToolApprovalPort>,
    pending_tool_approvals: Vec<PendingToolApprovalDisplay>,
    agent_snapshot: Option<OrchestrationSessionSnapshot>,
    agent_run_active: bool,
    agent_run_notice: Option<String>,
    agent_run_output: Option<String>,
    agent_read_conversation: bool,
    pending_skill_activation_review: Option<PendingSkillActivationReview>,
    skill_activation_notice: Option<String>,
    provider_profile_inventory: ProviderProfileInventory,
    mcp_server_inventory: McpServerInventory,
    mcp_tool_inventory: McpToolInventory,
    mcp_resource_inventory: McpResourceInventory,
    mcp_tool_notice: Option<String>,
    pending_mcp_revocation: Option<String>,
    mcp_server_notice: Option<String>,
    browser_notice: Option<String>,
    browser_address_editor: Entity<BrowserAddressEditor>,
    provider_model_discovery: ProviderModelDiscoveryState,
    pending_profile_deletion: Option<String>,
    pending_profile_edit: Option<String>,
    provider_profile_notice: Option<String>,
    active_provider_connection_test: Option<(String, ProviderCancellation)>,
    conversation_inventory: ConversationInventory,
    conversation_messages: Vec<ConversationMessageItem>,
    selected_conversation_id: Option<String>,
    pending_conversation_deletion: Option<String>,
    editing_conversation_id: Option<String>,
    conversation_rename_in_progress: bool,
    rename_composer_backup: Option<(String, Range<usize>, Option<Range<usize>>)>,
    selected_profile_id: Option<String>,
    conversation_notice: Option<String>,
    active_conversation_generation: Option<(String, ConversationCancellation)>,
    composer_text: String,
    composer_selection: Range<usize>,
    composer_marked_range: Option<Range<usize>>,
    composer_focus: FocusHandle,
    active_route: AppRoute,
    view_state: ViewState,
    navigation_focus: [FocusHandle; 9],
    content_focus: FocusHandle,
    navigation_scroll: ScrollHandle,
    content_scroll: ScrollHandle,
    focused_route: Option<AppRoute>,
}

impl CapriRootView {
    /// Cria a view e prepara a ordem de foco dos itens de navegação.
    pub fn new(mut runtime: ApplicationRuntime, cx: &mut Context<Self>) -> Self {
        let skill_approval_port = Arc::new(UiSkillApprovalPort::default());
        runtime = runtime.with_skill_approval_port(skill_approval_port.clone());
        let tool_approval_port = Arc::new(UiToolApprovalPort::default());
        let _ = runtime.with_tool_approval_port(tool_approval_port.clone());
        let repository = runtime.provider_profile_repository().cloned();
        let mcp_server_registry = runtime.mcp_server_registry().cloned();
        let mcp_server_inventory = if mcp_server_registry.is_some() {
            McpServerInventory::Loading
        } else {
            McpServerInventory::NotConfigured
        };
        let mcp_tool_inventory = if runtime.mcp_tool_catalog().is_some() {
            McpToolInventory::NotRequested
        } else {
            McpToolInventory::NotConfigured
        };
        let mcp_resource_inventory = if runtime.mcp_tool_catalog().is_some() {
            McpResourceInventory::NotRequested
        } else {
            McpResourceInventory::NotConfigured
        };
        let provider_profile_inventory = if repository.is_some() {
            ProviderProfileInventory::Loading
        } else {
            match runtime.provider_profile_storage_status() {
                ProviderProfileStorageStatus::Unavailable => ProviderProfileInventory::Unavailable,
                ProviderProfileStorageStatus::NotConfigured
                | ProviderProfileStorageStatus::Ready => ProviderProfileInventory::NotConfigured,
            }
        };

        let provider_model_discovery = if runtime.provider_gateway().is_some() {
            ProviderModelDiscoveryState::NotRequested
        } else {
            ProviderModelDiscoveryState::NotAvailable
        };
        let conversation_storage_configured = runtime.conversation_service().is_some();
        let agent_run_notice = runtime.agent_run_recovery_notice().map(str::to_owned);
        let agent_snapshot = runtime
            .orchestration_session()
            .and_then(|handle| handle.snapshot().ok());

        let browser_address_editor = cx.new(BrowserAddressEditor::new);
        cx.observe(&browser_address_editor, |_, _, cx| cx.notify())
            .detach();
        let view = Self {
            runtime,
            skill_approval_port,
            tool_approval_port: Arc::clone(&tool_approval_port),
            pending_tool_approvals: Vec::new(),
            agent_snapshot,
            agent_run_active: false,
            agent_run_notice,
            agent_run_output: None,
            agent_read_conversation: false,
            pending_skill_activation_review: None,
            skill_activation_notice: None,
            provider_profile_inventory,
            mcp_server_inventory,
            mcp_tool_inventory,
            mcp_resource_inventory,
            mcp_tool_notice: None,
            pending_mcp_revocation: None,
            mcp_server_notice: None,
            browser_notice: None,
            browser_address_editor,
            provider_model_discovery,
            pending_profile_deletion: None,
            pending_profile_edit: None,
            provider_profile_notice: None,
            active_provider_connection_test: None,
            conversation_inventory: if conversation_storage_configured {
                ConversationInventory::Loading
            } else {
                ConversationInventory::NotConfigured
            },
            conversation_messages: Vec::new(),
            selected_conversation_id: None,
            pending_conversation_deletion: None,
            editing_conversation_id: None,
            conversation_rename_in_progress: false,
            rename_composer_backup: None,
            selected_profile_id: None,
            conversation_notice: None,
            active_conversation_generation: None,
            composer_text: String::new(),
            composer_selection: 0..0,
            composer_marked_range: None,
            composer_focus: cx.focus_handle().tab_index(11).tab_stop(true),
            active_route: AppRoute::Overview,
            view_state: ViewState::Empty,
            navigation_focus: std::array::from_fn(|index| {
                cx.focus_handle()
                    .tab_index(index as isize + 1)
                    .tab_stop(true)
            }),
            content_focus: cx.focus_handle().tab_index(10).tab_stop(true),
            navigation_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            focused_route: Some(AppRoute::Overview),
        };

        #[cfg(any(
            feature = "ci-skill-review-smoke",
            feature = "ci-agent-recovery-smoke",
            feature = "ci-mcp-discovery-smoke"
        ))]
        let mut view = view;
        #[cfg(feature = "ci-skill-review-smoke")]
        if std::env::var_os("CAPRI_CI_SKILL_REVIEW_SMOKE").is_some() {
            view.active_route = AppRoute::Skills;
            if let Some(service) = view.runtime.skill_service() {
                if let Ok(entry) = service.inspect_version("ci-review-smoke", "1.0.0") {
                    if entry.status == SkillStatus::ImportedInactive {
                        view.pending_skill_activation_review = Some(PendingSkillActivationReview {
                            id: "ci-review-smoke".to_owned(),
                            version: "1.0.0".to_owned(),
                            review: entry.review,
                        });
                    }
                }
            }
        }

        #[cfg(feature = "ci-agent-recovery-smoke")]
        if std::env::var_os("CAPRI_CI_AGENT_RECOVERY_SMOKE").is_some() {
            view.active_route = AppRoute::Agents;
        }

        #[cfg(feature = "ci-mcp-discovery-smoke")]
        if std::env::var_os("CAPRI_CI_MCP_DISCOVERY_SMOKE").is_some() {
            view.active_route = AppRoute::McpServers;
        }

        let approval_port_for_poll = Arc::clone(&tool_approval_port);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(150))
                    .await;
                let pending = approval_port_for_poll.pending_summaries();
                if this
                    .update(cx, |view, cx| {
                        let mut changed = false;
                        if view.pending_tool_approvals != pending {
                            view.pending_tool_approvals = pending;
                            changed = true;
                        }
                        if let Some(snapshot) = view
                            .runtime
                            .orchestration_session()
                            .and_then(|handle| handle.snapshot().ok())
                            && view.agent_snapshot.as_ref() != Some(&snapshot)
                        {
                            view.agent_snapshot = Some(snapshot);
                            changed = true;
                        }
                        if changed {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();

        if let Some(repository) = repository {
            let load_task = cx
                .background_executor()
                .spawn(async move { repository.list_profile_summaries() });

            cx.spawn(async move |this, cx| {
                let inventory = match load_task.await {
                    Ok(profiles) => ProviderProfileInventory::Loaded(profiles),
                    Err(_) => ProviderProfileInventory::Unavailable,
                };
                let _ = this.update(cx, |view, cx| {
                    view.provider_profile_inventory = inventory;
                    cx.notify();
                });
            })
            .detach();
        }

        if let Some(registry) = mcp_server_registry {
            let load_task = cx
                .background_executor()
                .spawn(async move { registry.list_server_summaries() });

            cx.spawn(async move |this, cx| {
                let inventory = match load_task.await {
                    Ok(servers) => McpServerInventory::Loaded(servers),
                    Err(_) => McpServerInventory::Unavailable,
                };
                let _ = this.update(cx, |view, cx| {
                    view.mcp_server_inventory = inventory;
                    cx.notify();
                });
            })
            .detach();
        }

        if let Some(service) = view.runtime.conversation_service() {
            let load_task = cx
                .background_executor()
                .spawn(async move { service.list_conversations() });
            cx.spawn(async move |this, cx| {
                let inventory = match load_task.await {
                    Ok(conversations) => ConversationInventory::Loaded(conversations),
                    Err(_) => ConversationInventory::Unavailable,
                };
                let _ = this.update(cx, |view, cx| {
                    view.conversation_inventory = inventory;
                    cx.notify();
                });
            })
            .detach();
        }

        view
    }

    fn product_name(&self) -> &'static str {
        self.runtime.identity().name()
    }

    fn product_version(&self) -> &'static str {
        self.runtime.identity().version()
    }

    fn refresh_conversation_inventory(&mut self, cx: &mut Context<Self>) {
        let Some(service) = self.runtime.conversation_service() else {
            self.conversation_inventory = ConversationInventory::NotConfigured;
            self.conversation_notice =
                Some("O armazenamento ou o adaptador de conversa não está disponível.".to_owned());
            cx.notify();
            return;
        };

        self.conversation_inventory = ConversationInventory::Loading;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move { service.list_conversations() });
        cx.spawn(async move |this, cx| {
            let inventory = match task.await {
                Ok(conversations) => ConversationInventory::Loaded(conversations),
                Err(_) => ConversationInventory::Unavailable,
            };
            let _ = this.update(cx, |view, cx| {
                view.conversation_inventory = inventory;
                cx.notify();
            });
        })
        .detach();
    }

    fn request_conversation_deletion(&mut self, conversation_id: String, cx: &mut Context<Self>) {
        if self.active_conversation_generation.is_some() {
            self.conversation_notice =
                Some("Finalize ou cancele a geração antes de excluir esta conversa.".to_owned());
            cx.notify();
            return;
        }
        if self.editing_conversation_id.is_some() {
            self.conversation_notice =
                Some("Salve ou cancele a renomeação antes de excluir a conversa.".to_owned());
            cx.notify();
            return;
        }
        if self.selected_conversation_id.as_deref() != Some(conversation_id.as_str()) {
            self.conversation_notice =
                Some("Selecione novamente a conversa que deseja excluir.".to_owned());
            cx.notify();
            return;
        }
        self.pending_conversation_deletion = Some(conversation_id);
        self.conversation_notice = None;
        cx.notify();
    }

    fn request_conversation_rename(
        &mut self,
        conversation_id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_conversation_generation.is_some() {
            self.conversation_notice =
                Some("Finalize ou cancele a geração ativa antes de renomear.".to_owned());
            cx.notify();
            return;
        }
        if self.selected_conversation_id.as_deref() != Some(conversation_id.as_str()) {
            self.conversation_notice =
                Some("Selecione novamente a conversa que deseja renomear.".to_owned());
            cx.notify();
            return;
        }
        let title = match &self.conversation_inventory {
            ConversationInventory::Loaded(conversations) => conversations
                .iter()
                .find(|conversation| conversation.id.as_str() == conversation_id.as_str())
                .map(|conversation| conversation.title.clone()),
            _ => None,
        };
        let Some(title) = title else {
            self.conversation_notice =
                Some("Não foi possível carregar o título atual da conversa.".to_owned());
            cx.notify();
            return;
        };

        self.pending_conversation_deletion = None;
        self.rename_composer_backup = Some((
            self.composer_text.clone(),
            self.composer_selection.clone(),
            self.composer_marked_range.clone(),
        ));
        self.editing_conversation_id = Some(conversation_id);
        self.conversation_rename_in_progress = false;
        self.composer_text = title;
        self.composer_selection = 0..self.composer_text.len();
        self.composer_marked_range = None;
        self.conversation_notice = Some(
            "Digite o novo título. Ctrl+Enter salva; Cancelar descarta a alteração.".to_owned(),
        );
        window.notify_text_input_changed(&self.composer_focus);
        window.focus(&self.composer_focus, cx);
        cx.notify();
    }

    fn restore_composer_after_rename(&mut self) {
        if let Some((text, selection, marked_range)) = self.rename_composer_backup.take() {
            self.composer_text = text;
            self.composer_selection = selection;
            self.composer_marked_range = marked_range;
        }
    }

    fn cancel_conversation_rename(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.conversation_rename_in_progress {
            self.conversation_notice =
                Some("Aguarde o salvamento do novo título antes de cancelar.".to_owned());
            cx.notify();
            return;
        }
        self.editing_conversation_id = None;
        self.restore_composer_after_rename();
        self.conversation_notice = Some("Renomeação cancelada.".to_owned());
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn save_conversation_rename(&mut self, cx: &mut Context<Self>) {
        let Some(conversation_id) = self.editing_conversation_id.clone() else {
            return;
        };
        if self.conversation_rename_in_progress {
            return;
        }
        if self.active_conversation_generation.is_some() {
            self.conversation_notice =
                Some("Aguarde ou cancele a geração antes de renomear.".to_owned());
            cx.notify();
            return;
        }
        let title = self.composer_text.clone();
        let Some(service) = self.runtime.conversation_service() else {
            self.conversation_notice =
                Some("O serviço de conversa não está disponível.".to_owned());
            cx.notify();
            return;
        };

        self.conversation_rename_in_progress = true;
        self.conversation_notice = Some("Salvando novo título no histórico local...".to_owned());
        cx.notify();
        let task_conversation_id = conversation_id.clone();
        let task = cx.background_executor().spawn(async move {
            let renamed = service.rename_conversation(&task_conversation_id, &title);
            let inventory = service.list_conversations();
            (renamed, inventory)
        });
        cx.spawn(async move |this, cx| {
            let (renamed, inventory) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.conversation_inventory = match inventory {
                    Ok(conversations) => ConversationInventory::Loaded(conversations),
                    Err(_) => ConversationInventory::Unavailable,
                };
                view.conversation_rename_in_progress = false;
                match renamed {
                    Ok(true) => {
                        view.editing_conversation_id = None;
                        view.restore_composer_after_rename();
                        view.conversation_notice =
                            Some("Conversa renomeada e salva no histórico local.".to_owned());
                    }
                    Ok(false) => {
                        view.editing_conversation_id = None;
                        view.restore_composer_after_rename();
                        view.conversation_notice =
                            Some("A conversa não existe mais no histórico local.".to_owned());
                    }
                    Err(_) => {
                        view.conversation_notice = Some(
                            "Não foi possível renomear. Use um título não vazio, sem quebras de linha, e tente novamente."
                                .to_owned(),
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn cancel_conversation_deletion(&mut self, cx: &mut Context<Self>) {
        self.pending_conversation_deletion = None;
        cx.notify();
    }

    fn confirm_conversation_deletion(&mut self, conversation_id: String, cx: &mut Context<Self>) {
        if self.active_conversation_generation.is_some() {
            self.pending_conversation_deletion = None;
            self.conversation_notice =
                Some("Não é possível excluir enquanto uma geração estiver ativa.".to_owned());
            cx.notify();
            return;
        }
        if self.selected_conversation_id.as_deref() != Some(conversation_id.as_str()) {
            self.pending_conversation_deletion = None;
            self.conversation_notice = Some(
                "A conversa selecionada mudou. Selecione-a novamente para excluir.".to_owned(),
            );
            cx.notify();
            return;
        }
        let Some(service) = self.runtime.conversation_service() else {
            self.pending_conversation_deletion = None;
            self.conversation_notice =
                Some("O armazenamento local de conversas não está disponível.".to_owned());
            cx.notify();
            return;
        };

        self.conversation_notice =
            Some("Excluindo conversa e mensagens do banco local...".to_owned());
        cx.notify();
        let deletion_conversation_id = conversation_id.clone();
        let task = cx.background_executor().spawn(async move {
            let deletion = service.delete_conversation(&deletion_conversation_id);
            let inventory = service.list_conversations();
            (deletion, inventory)
        });

        cx.spawn(async move |this, cx| {
            let (deletion, inventory) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.conversation_inventory = match inventory {
                    Ok(conversations) => ConversationInventory::Loaded(conversations),
                    Err(_) => ConversationInventory::Unavailable,
                };
                view.pending_conversation_deletion = None;
                match deletion {
                    Ok(true) => {
                        if view.selected_conversation_id.as_deref()
                            == Some(conversation_id.as_str())
                        {
                            view.selected_conversation_id = None;
                            view.conversation_messages.clear();
                        }
                        view.conversation_notice = Some(
                            "Conversa e mensagens removidas do armazenamento local.".to_owned(),
                        );
                    }
                    Ok(false) => {
                        view.conversation_notice =
                            Some("A conversa já não existe no armazenamento local.".to_owned());
                    }
                    Err(_) => {
                        view.conversation_notice = Some(
                            "Não foi possível excluir. Verifique se há uma geração ativa e tente novamente."
                                .to_owned(),
                        );
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn create_conversation(&mut self, cx: &mut Context<Self>) {
        if self.editing_conversation_id.is_some() {
            self.conversation_notice =
                Some("Salve ou cancele a renomeação antes de criar outra conversa.".to_owned());
            cx.notify();
            return;
        }
        if self.active_conversation_generation.is_some() {
            self.conversation_notice = Some(
                "Finalize ou cancele a geração ativa antes de criar outra conversa.".to_owned(),
            );
            cx.notify();
            return;
        }
        let Some(service) = self.runtime.conversation_service() else {
            self.conversation_notice =
                Some("O serviço de conversa não está disponível.".to_owned());
            cx.notify();
            return;
        };

        self.pending_conversation_deletion = None;
        self.conversation_notice = Some("Criando conversa local...".to_owned());
        let task = cx
            .background_executor()
            .spawn(async move { service.create_conversation("Nova conversa") });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(conversation) => {
                        view.selected_conversation_id = Some(conversation.id.clone());
                        view.conversation_messages.clear();
                        if let ConversationInventory::Loaded(conversations) =
                            &mut view.conversation_inventory
                        {
                            conversations.push(conversation);
                            conversations.sort_by_key(|item| std::cmp::Reverse(item.updated_at_unix_ms));
                        } else {
                            view.conversation_inventory =
                                ConversationInventory::Loaded(vec![conversation]);
                        }
                        view.conversation_notice = Some(
                            "Conversa criada e armazenada localmente. Selecione um perfil pronto para enviar mensagens.".to_owned(),
                        );
                    }
                    Err(_) => {
                        view.conversation_notice =
                            Some("Não foi possível criar a conversa no armazenamento local.".to_owned());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn select_conversation(&mut self, conversation_id: String, cx: &mut Context<Self>) {
        if self.editing_conversation_id.is_some() {
            self.conversation_notice =
                Some("Salve ou cancele a renomeação antes de trocar de conversa.".to_owned());
            cx.notify();
            return;
        }
        if self.active_conversation_generation.is_some() {
            self.conversation_notice =
                Some("Aguarde ou cancele a geração ativa antes de trocar de conversa.".to_owned());
            cx.notify();
            return;
        }
        let Some(service) = self.runtime.conversation_service() else {
            self.conversation_notice =
                Some("O serviço de conversa não está disponível.".to_owned());
            cx.notify();
            return;
        };

        self.selected_conversation_id = Some(conversation_id.clone());
        self.pending_conversation_deletion = None;
        self.conversation_messages.clear();
        self.conversation_notice = Some("Carregando histórico local...".to_owned());
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async move { service.list_messages(&conversation_id) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(messages) => {
                        view.conversation_messages = messages;
                        view.conversation_notice = None;
                    }
                    Err(_) => {
                        view.conversation_notice =
                            Some("Não foi possível ler as mensagens desta conversa.".to_owned());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn select_conversation_profile(&mut self, profile_id: String, cx: &mut Context<Self>) {
        if self.active_conversation_generation.is_some() {
            self.conversation_notice = Some(
                "Aguarde ou cancele a geração ativa antes de trocar o perfil. A nova seleção será usada na próxima mensagem."
                    .to_owned(),
            );
            cx.notify();
            return;
        }
        self.selected_profile_id = Some(profile_id);
        self.conversation_notice = Some(
            "Perfil selecionado explicitamente. A geração usa este perfil sem trocar o modelo durante a requisição.".to_owned(),
        );
        cx.notify();
    }

    fn cancel_conversation_generation(&mut self, cx: &mut Context<Self>) {
        let Some((_, cancellation)) = self.active_conversation_generation.as_ref() else {
            return;
        };
        if cancellation.request() {
            self.conversation_notice = Some(
                "Cancelamento solicitado. A resposta parcial não será marcada como concluída."
                    .to_owned(),
            );
        } else {
            self.conversation_notice =
                Some("O cancelamento desta geração já foi solicitado.".to_owned());
        }
        cx.notify();
    }

    fn apply_conversation_progress_update(&mut self, update: ConversationProgressUpdate) {
        apply_conversation_progress_update_to_messages(&mut self.conversation_messages, update);
    }

    fn send_conversation_message(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing_conversation_id.is_some() {
            self.save_conversation_rename(cx);
            return;
        }
        if self.pending_conversation_deletion.is_some() {
            self.conversation_notice =
                Some("Cancele a confirmação de exclusão antes de enviar uma mensagem.".to_owned());
            cx.notify();
            return;
        }
        if self.active_conversation_generation.is_some() {
            self.conversation_notice =
                Some("Já existe uma geração ativa. Cancele-a ou aguarde sua conclusão.".to_owned());
            cx.notify();
            return;
        }
        let Some(conversation_id) = self.selected_conversation_id.clone() else {
            self.conversation_notice =
                Some("Crie ou selecione uma conversa antes de enviar.".to_owned());
            cx.notify();
            return;
        };
        let Some(profile_id_text) = self.selected_profile_id.clone() else {
            self.conversation_notice = Some(
                "Selecione explicitamente um perfil Ollama pronto antes de enviar.".to_owned(),
            );
            cx.notify();
            return;
        };
        let content = self.composer_text.clone();
        if content.trim().is_empty() {
            return;
        }
        if self.runtime.conversation_service().is_none()
            || self.runtime.provider_profile_repository().is_none()
        {
            self.conversation_notice = Some(
                "O serviço de conversa ou o repositório de perfis não está disponível.".to_owned(),
            );
            cx.notify();
            return;
        }
        let runtime = self.runtime.clone();

        let cancellation = ConversationCancellation::new();
        self.active_conversation_generation = Some((conversation_id.clone(), cancellation.clone()));
        self.composer_text.clear();
        self.composer_selection = 0..0;
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        self.conversation_notice = Some("Enviando mensagem ao perfil selecionado...".to_owned());
        cx.notify();

        let (progress_sender, progress_receiver) =
            mpsc::channel::<Option<ConversationProgressUpdate>>();
        let task = cx.background_executor().spawn(async move {
            let generation = runtime.send_conversation_message_with_updates(
                &conversation_id,
                &profile_id_text,
                &content,
                &cancellation,
                &mut |message| {
                    let _ = progress_sender.send(Some(message));
                },
            );
            let _ = progress_sender.send(None);
            let messages = runtime.list_conversation_messages(&conversation_id);
            let conversations = runtime.list_conversations();
            (generation, messages, conversations)
        });

        cx.spawn(async move |this, cx| {
            let mut stream_finished = false;
            while !stream_finished {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                loop {
                    match progress_receiver.try_recv() {
                        Ok(Some(message)) => {
                            let _ = this.update(cx, |view, cx| {
                                view.apply_conversation_progress_update(message);
                                cx.notify();
                            });
                        }
                        Ok(None) | Err(TryRecvError::Disconnected) => {
                            stream_finished = true;
                            break;
                        }
                        Err(TryRecvError::Empty) => break,
                    }
                }
            }
            let (generation, messages, conversations) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.active_conversation_generation = None;
                match messages {
                    Ok(messages) => view.conversation_messages = messages,
                    Err(_) => {
                        view.conversation_notice =
                            Some("A geração terminou, mas o histórico não pôde ser atualizado.".to_owned());
                    }
                }
                if let Ok(conversations) = conversations {
                    view.conversation_inventory = ConversationInventory::Loaded(conversations);
                }
                view.conversation_notice = Some(match generation {
                    Ok(message) if message.status == ConversationMessageStatus::Completed => {
                        "Resposta concluída e salva no histórico local.".to_owned()
                    }
                    Ok(_) => "A geração terminou com estado não conclusivo.".to_owned(),
                    Err(ChatGenerationFailure::Cancelled) => {
                        "Geração cancelada. O conteúdo parcial foi preservado e não será reutilizado no contexto.".to_owned()
                    }
                    Err(ChatGenerationFailure::IncompleteStream) => {
                        "O provider não concluiu o stream. A resposta parcial foi marcada como falha.".to_owned()
                    }
                    Err(ChatGenerationFailure::InvalidProfile) => {
                        "O perfil não está pronto ou mudou desde a seleção. Nenhuma geração foi iniciada.".to_owned()
                    }
                    Err(ChatGenerationFailure::InvalidMessage) => {
                        "A mensagem é inválida ou excede o limite permitido.".to_owned()
                    }
                    Err(ChatGenerationFailure::Persistence(_)) => {
                        "O armazenamento local falhou durante a geração. Consulte o estado do histórico antes de tentar novamente.".to_owned()
                    }
                    Err(ChatGenerationFailure::Provider(_)) => {
                        "O provider Ollama falhou. A resposta parcial, se houver, foi preservada como falha.".to_owned()
                    }
                    Err(ChatGenerationFailure::ConversationNotFound) => {
                        "A conversa selecionada não existe mais.".to_owned()
                    }
                    Err(ChatGenerationFailure::ContextInvalid) => {
                        "O contexto da conversa não passou na validação.".to_owned()
                    }
                    Err(ChatGenerationFailure::ContextTooLarge) => {
                        "A mensagem mais recente excede o limite de contexto de 3.072 unidades. Reduza o texto e tente novamente.".to_owned()
                    }
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn composer_replacement_range(&self, range_utf16: Option<Range<usize>>) -> Range<usize> {
        match range_utf16 {
            Some(range) => utf16_range_to_utf8(&self.composer_text, &range),
            None => self
                .composer_marked_range
                .clone()
                .unwrap_or_else(|| self.composer_selection.clone()),
        }
    }

    fn composer_insert_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let range = self.composer_selection.clone();
        let start = range.start;
        self.composer_text.replace_range(range, text);
        let caret = start + text.len();
        self.composer_selection = caret..caret;
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn composer_backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut range = self.composer_selection.clone();
        if range.is_empty() && range.start > 0 {
            let previous = self.composer_text[..range.start]
                .char_indices()
                .next_back()
                .map(|(index, _)| index)
                .unwrap_or(0);
            range = previous..range.start;
        }
        if !range.is_empty() {
            let start = range.start;
            self.composer_text.replace_range(range, "");
            self.composer_selection = start..start;
            self.composer_marked_range = None;
            window.notify_text_input_changed(&self.composer_focus);
            cx.notify();
        }
    }

    fn composer_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut range = self.composer_selection.clone();
        if range.is_empty() && range.end < self.composer_text.len() {
            let next = self.composer_text[range.end..]
                .char_indices()
                .next()
                .map(|(index, character)| range.end + index + character.len_utf8())
                .unwrap_or(self.composer_text.len());
            range = range.end..next;
        }
        if !range.is_empty() {
            let start = range.start;
            self.composer_text.replace_range(range, "");
            self.composer_selection = start..start;
            self.composer_marked_range = None;
            window.notify_text_input_changed(&self.composer_focus);
            cx.notify();
        }
    }

    fn composer_move_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = if self.composer_selection.is_empty() {
            self.composer_text[..self.composer_selection.start]
                .char_indices()
                .next_back()
                .map(|(index, _)| index)
                .unwrap_or(0)
        } else {
            self.composer_selection.start
        };
        self.composer_selection = cursor..cursor;
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn composer_move_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cursor = if self.composer_selection.is_empty() {
            self.composer_text[self.composer_selection.end..]
                .char_indices()
                .next()
                .map(|(index, character)| {
                    self.composer_selection.end + index + character.len_utf8()
                })
                .unwrap_or(self.composer_text.len())
        } else {
            self.composer_selection.end
        };
        self.composer_selection = cursor..cursor;
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn composer_select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.composer_selection = 0..self.composer_text.len();
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn select_route(&mut self, route: AppRoute, cx: &mut Context<Self>) {
        self.active_route = route;
        self.view_state = ViewState::Empty;
        self.navigation_scroll
            .scroll_to_item(route.navigation_item_index());
        cx.notify();
    }

    #[cfg(test)]
    fn set_view_state(&mut self, state: ViewState) {
        self.view_state = state;
    }

    #[cfg(test)]
    fn set_provider_profile_inventory(&mut self, inventory: ProviderProfileInventory) {
        self.provider_profile_inventory = inventory;
    }

    #[cfg(test)]
    fn set_pending_profile_deletion(&mut self, profile_id: Option<String>) {
        self.pending_profile_deletion = profile_id;
    }

    fn focused_navigation_route(&self, window: &Window) -> Option<AppRoute> {
        AppRoute::ALL
            .iter()
            .copied()
            .find(|route| self.navigation_focus[route.index()].is_focused(window))
    }

    fn reveal_focused_route(&mut self, window: &Window) {
        self.focused_route = self.focused_navigation_route(window);
        if let Some(route) = self.focused_route {
            self.navigation_scroll
                .scroll_to_item(route.navigation_item_index());
        }
    }

    fn activate_focused_route(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some(route) = self.focused_navigation_route(window) {
            self.select_route(route, cx);
        }
    }

    fn nav_item(&self, route: AppRoute, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.active_route == route;
        let background = if selected {
            design_tokens::SURFACE_ACTIVE
        } else {
            design_tokens::SIDEBAR
        };
        let foreground = if selected {
            design_tokens::TEXT_PRIMARY
        } else {
            design_tokens::NAV_TEXT
        };
        let marker = if selected {
            design_tokens::ACCENT
        } else {
            design_tokens::NAV_MARKER
        };
        let accessible_label = if selected {
            format!("{} — página atual", route.label())
        } else {
            route.label().to_owned()
        };

        div()
            .id(route.id())
            .debug_selector(|| route.id().to_string())
            .accessibility_id(SharedString::from(format!(
                "capri.navigation.{}",
                route.id()
            )))
            .role(Role::Button)
            .track_focus(&self.navigation_focus[route.index()])
            .tab_stop(true)
            .focus_visible(|style| {
                style
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .border_2()
                    .border_color(rgb(design_tokens::FOCUS_RING))
            })
            .aria_label(accessible_label)
            .aria_keyshortcuts("Enter Space")
            .on_click(cx.listener(move |view, _event, _window, cx| {
                view.select_route(route, cx);
            }))
            .flex()
            .items_center()
            .gap_3()
            .w_full()
            .px_3()
            .py_2()
            .rounded_lg()
            .bg(rgb(background))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(30.))
                    .h(px(28.))
                    .rounded_md()
                    .bg(rgb(marker))
                    .text_size(px(10.))
                    .text_color(rgb(if selected {
                        design_tokens::CANVAS
                    } else {
                        design_tokens::NAV_BADGE_TEXT
                    }))
                    .child(route.code()),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(foreground))
                            .child(route.label()),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(design_tokens::TEXT_SECONDARY))
                            .child(route.owner_mission().unwrap_or("Área principal")),
                    ),
            )
    }

    fn nav_group_label(title: &'static str) -> Div {
        div()
            .px_3()
            .pt_3()
            .pb_2()
            .text_size(px(10.))
            .text_color(rgb(design_tokens::GROUP_LABEL))
            .child(title)
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("sidebar")
            .debug_selector(|| "sidebar".to_string())
            .flex()
            .flex_col()
            .w(px(design_tokens::SIDEBAR_WIDTH))
            .h_full()
            .p_4()
            .gap_4()
            .bg(rgb(design_tokens::SIDEBAR))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_2()
                    .py_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(38.))
                            .h(px(38.))
                            .rounded_lg()
                            .bg(rgb(design_tokens::ACCENT))
                            .text_size(px(19.))
                            .text_color(rgb(design_tokens::CANVAS))
                            .child("C"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(self.product_name()),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .text_color(rgb(design_tokens::MUTED))
                                    .child("DESKTOP WORKSPACE"),
                            ),
                    ),
            )
            .child(div().h(px(1.)).w_full().bg(rgb(design_tokens::BORDER)))
            .child(
                div()
                    .id("primary-navigation")
                    .debug_selector(|| "primary-navigation".to_string())
                    .role(Role::Navigation)
                    .accessibility_id("capri.navigation")
                    .aria_label("Navegação principal")
                    .key_context(NAVIGATION_KEY_CONTEXT)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.navigation_scroll)
                    .w_full()
                    .gap_1()
                    .child(Self::nav_group_label("WORKSPACE"))
                    .child(self.nav_item(AppRoute::Overview, cx))
                    .child(self.nav_item(AppRoute::Conversations, cx))
                    .child(Self::nav_group_label("INTEGRAÇÕES"))
                    .child(self.nav_item(AppRoute::Providers, cx))
                    .child(self.nav_item(AppRoute::McpServers, cx))
                    .child(Self::nav_group_label("CAPACIDADES"))
                    .child(self.nav_item(AppRoute::Tools, cx))
                    .child(self.nav_item(AppRoute::Skills, cx))
                    .child(self.nav_item(AppRoute::Agents, cx))
                    .child(self.nav_item(AppRoute::ComputerUse, cx))
                    .child(Self::nav_group_label("SISTEMA"))
                    .child(self.nav_item(AppRoute::Operations, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(design_tokens::SURFACE))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::ENVIRONMENT_TITLE))
                            .child("AMBIENTE LOCAL"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(design_tokens::ENVIRONMENT_DESCRIPTION))
                            .child("Integrações externas permanecem desligadas."),
                    ),
            )
            .child(
                div()
                    .px_2()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!("Capri {} · Preview", self.product_version())),
            )
    }

    fn top_bar(&self) -> impl IntoElement {
        div()
            .id("context-panel")
            .debug_selector(|| "context-panel".to_string())
            .role(Role::Complementary)
            .accessibility_id("capri.context")
            .aria_label("Contexto da tela")
            .flex()
            .items_center()
            .justify_between()
            .w_full()
            .px_8()
            .py_4()
            .bg(rgb(design_tokens::TOP_BAR_SURFACE))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(design_tokens::TOP_BAR_EYEBROW))
                            .child("CAPRI  /  WORKSPACE"),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(rgb(design_tokens::TOP_BAR_TEXT))
                            .child(self.active_route.label()),
                    ),
            )
            .child(
                div()
                    .px_3()
                    .py_2()
                    .rounded_lg()
                    .bg(rgb(design_tokens::STATUS_SURFACE))
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::STATUS_TEXT))
                    .child("LOCAL · SEM CONEXÕES"),
            )
    }

    fn page_heading(eyebrow: &'static str, title: &'static str, description: &'static str) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::PAGE_EYEBROW))
                    .child(eyebrow),
            )
            .child(
                div()
                    .text_size(px(29.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(rgb(design_tokens::PAGE_DESCRIPTION))
                    .child(description),
            )
    }

    fn info_card(
        eyebrow: impl Into<SharedString>,
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        accent: u32,
    ) -> Div {
        let eyebrow = eyebrow.into();
        let title = title.into();
        let description = description.into();
        div()
            .flex_1()
            .min_w(px(240.))
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(div().w(px(28.)).h(px(3.)).rounded_lg().bg(rgb(accent)))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child(eyebrow),
            )
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(rgb(design_tokens::CARD_TITLE))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(description),
            )
    }

    fn begin_profile_edit(&mut self, profile_id: String, cx: &mut Context<Self>) {
        if self.active_provider_connection_test.is_some() {
            self.provider_profile_notice = Some(
                "A edição está bloqueada enquanto um teste de conexão está em andamento."
                    .to_owned(),
            );
            cx.notify();
            return;
        }
        if !matches!(
            self.provider_model_discovery,
            ProviderModelDiscoveryState::Loaded(_)
        ) {
            self.provider_profile_notice = Some(
                "Faça uma descoberta atual do Ollama antes de selecionar o novo modelo.".to_owned(),
            );
            cx.notify();
            return;
        }
        let exists = matches!(
            &self.provider_profile_inventory,
            ProviderProfileInventory::Loaded(profiles)
                if profiles.iter().any(|profile| profile.profile_id == profile_id
                    && profile.status != ProviderProfileStatus::Disabled)
        );
        if !exists {
            self.provider_profile_notice =
                Some("O perfil não existe mais ou está desativado.".to_owned());
            cx.notify();
            return;
        }
        self.pending_profile_edit = Some(profile_id);
        self.provider_profile_notice = Some(
            "Selecione um modelo descoberto para atualizar este perfil. A identidade do perfil será preservada e a conexão precisará ser testada novamente.".to_owned(),
        );
        cx.notify();
    }

    fn cancel_profile_edit(&mut self, cx: &mut Context<Self>) {
        self.pending_profile_edit = None;
        self.provider_profile_notice =
            Some("Edição cancelada; nenhum dado foi alterado.".to_owned());
        cx.notify();
    }

    fn apply_profile_edit(
        &mut self,
        profile_id: String,
        candidate: ProviderModelCandidate,
        cx: &mut Context<Self>,
    ) {
        let Some(repository) = self.runtime.provider_profile_repository().cloned() else {
            self.provider_profile_notice =
                Some("O armazenamento local de perfis está indisponível.".to_owned());
            cx.notify();
            return;
        };
        let Some(gateway) = self.runtime.provider_gateway().cloned() else {
            self.provider_profile_notice =
                Some("O serviço de configuração de providers não está disponível.".to_owned());
            cx.notify();
            return;
        };
        let Some(display_name) = (match &self.provider_profile_inventory {
            ProviderProfileInventory::Loaded(profiles) => profiles
                .iter()
                .find(|profile| profile.profile_id == profile_id)
                .filter(|profile| profile.status != ProviderProfileStatus::Disabled)
                .map(|profile| profile.display_name.clone()),
            _ => None,
        }) else {
            self.provider_profile_notice =
                Some("O perfil não existe mais ou está desativado.".to_owned());
            cx.notify();
            return;
        };

        self.provider_profile_inventory = ProviderProfileInventory::Loading;
        self.provider_profile_notice = Some(
            "Validando o novo modelo e atualizando o perfil. A evidência anterior será invalidada."
                .to_owned(),
        );
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let result = gateway.edit_profile(&repository, &profile_id, &candidate, display_name);
            let profiles = repository.list_profile_summaries();
            (result, profiles)
        });

        cx.spawn(async move |this, cx| {
            let (result, profiles) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.provider_profile_inventory = match profiles {
                    Ok(profiles) => ProviderProfileInventory::Loaded(profiles),
                    Err(_) => ProviderProfileInventory::Unavailable,
                };
                if result.is_ok() {
                    view.pending_profile_edit = None;
                }
                view.provider_profile_notice = Some(match result {
                    Ok(profile) => format!(
                        "Perfil {} atualizado. O identificador foi preservado; faça um novo teste de conexão para retornar a Pronto.",
                        profile.display_name()
                    ),
                    Err(error) => error.actionable_message().to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn disable_provider_profile(&mut self, profile_id: String, cx: &mut Context<Self>) {
        let Some(repository) = self.runtime.provider_profile_repository().cloned() else {
            self.provider_profile_notice =
                Some("O armazenamento local não está disponível.".to_owned());
            cx.notify();
            return;
        };

        self.provider_profile_inventory = ProviderProfileInventory::Loading;
        self.provider_profile_notice = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let action = repository.set_disabled_by_id(&profile_id);
            let profiles = repository.list_profile_summaries();
            (action, profiles)
        });

        cx.spawn(async move |this, cx| {
            let (action, profiles) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.provider_profile_inventory = match profiles {
                    Ok(profiles) => ProviderProfileInventory::Loaded(profiles),
                    Err(_) => ProviderProfileInventory::Unavailable,
                };
                view.provider_profile_notice = Some(match action {
                    Ok(true) => "Perfil desativado.".to_owned(),
                    Ok(false) => "O perfil não está pendente ou já não existe.".to_owned(),
                    Err(_) => "Não foi possível desativar o perfil.".to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn discover_local_models(&mut self, cx: &mut Context<Self>) {
        let Some(gateway) = self.runtime.provider_gateway().cloned() else {
            self.provider_profile_notice = Some(
                "A descoberta local de providers não está composta neste ambiente.".to_owned(),
            );
            cx.notify();
            return;
        };

        self.provider_model_discovery = ProviderModelDiscoveryState::Loading;
        self.provider_profile_notice =
            Some("Consultando somente o Ollama local em 127.0.0.1:11434.".to_owned());
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            gateway.discover_models_at("http://127.0.0.1:11434", std::time::Duration::from_secs(8))
        });

        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(models) => {
                        let count = models.len();
                        view.provider_model_discovery =
                            ProviderModelDiscoveryState::Loaded(models);
                        view.provider_profile_notice = Some(if count == 0 {
                            "Ollama respondeu, mas não há modelos locais instalados.".to_owned()
                        } else {
                            format!("{count} modelo(s) local(is) encontrado(s). Eles são candidatos observados, não aprovação automática para a versão 1.0.")
                        });
                    }
                    Err(error) => {
                        view.provider_model_discovery = ProviderModelDiscoveryState::Failed;
                        view.provider_profile_notice =
                            Some(error.actionable_message().to_owned());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn profile_id_for_local_model(model_id: &str, model_digest: Option<&str>) -> Option<String> {
        let digest = model_digest?.strip_prefix("sha256:")?;
        if digest.len() != 64
            || !digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return None;
        }

        let mut value = String::from("ollama-");
        let mut separator_pending = false;
        for character in model_id.chars() {
            if value.len() >= 66 {
                break;
            }
            if character.is_ascii_alphanumeric() {
                value.push(character.to_ascii_lowercase());
                separator_pending = false;
            } else if !separator_pending && value.len() > 7 {
                value.push('-');
                separator_pending = true;
            }
        }
        while value.ends_with('-') {
            value.pop();
        }
        if value.len() <= 7 {
            return None;
        }
        value.push('-');
        value.push_str(&digest[..10]);
        Some(value)
    }

    fn create_local_provider_profile(
        &mut self,
        candidate: ProviderModelCandidate,
        cx: &mut Context<Self>,
    ) {
        let Some(repository) = self.runtime.provider_profile_repository().cloned() else {
            self.provider_profile_notice =
                Some("O armazenamento local de perfis está indisponível.".to_owned());
            cx.notify();
            return;
        };
        let Some(gateway) = self.runtime.provider_gateway().cloned() else {
            self.provider_profile_notice =
                Some("O serviço de configuração de providers não está disponível.".to_owned());
            cx.notify();
            return;
        };

        let model_id = candidate.model_id().to_owned();
        let Some(profile_id) =
            Self::profile_id_for_local_model(&model_id, candidate.model_digest())
        else {
            self.provider_profile_notice = Some(
                "Não foi possível gerar um identificador local seguro para este modelo.".to_owned(),
            );
            cx.notify();
            return;
        };
        let display_suffix: String = model_id.chars().take(108).collect();
        let display_name = format!("Ollama - {display_suffix}");

        self.provider_profile_inventory = ProviderProfileInventory::Loading;
        self.provider_profile_notice =
            Some("Salvando perfil local como pendente de teste.".to_owned());
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let result =
                gateway.configure_candidate(&repository, &candidate, &profile_id, display_name, 45);
            let profiles = repository.list_profile_summaries();
            (result, profiles)
        });

        cx.spawn(async move |this, cx| {
            let (result, profiles) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.provider_profile_inventory = match profiles {
                    Ok(profiles) => ProviderProfileInventory::Loaded(profiles),
                    Err(_) => ProviderProfileInventory::Unavailable,
                };
                view.provider_profile_notice = Some(match result {
                    Ok(profile) => format!(
                        "Perfil {} criado como Aguardando teste. Nenhum modelo foi ativado.",
                        profile.display_name()
                    ),
                    Err(error) => error.actionable_message().to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn test_provider_profile(&mut self, profile_id: String, cx: &mut Context<Self>) {
        if self.active_provider_connection_test.is_some() {
            self.provider_profile_notice =
                Some("Já existe um teste de conexão em andamento. Aguarde ou cancele-o antes de iniciar outro.".to_owned());
            cx.notify();
            return;
        }

        let Some(repository) = self.runtime.provider_profile_repository().cloned() else {
            self.provider_profile_notice =
                Some("O armazenamento local de perfis está indisponível.".to_owned());
            cx.notify();
            return;
        };
        let Some(gateway) = self.runtime.provider_gateway().cloned() else {
            self.provider_profile_notice =
                Some("O serviço de teste de providers não está disponível.".to_owned());
            cx.notify();
            return;
        };

        let cancellation = ProviderCancellation::new();
        self.active_provider_connection_test = Some((profile_id.clone(), cancellation.clone()));
        self.provider_profile_notice = Some(
            "Testando somente a identidade do endpoint/modelo; nenhuma mensagem será enviada. É possível cancelar a leitura da resposta.".to_owned(),
        );
        cx.notify();

        let task_profile_id = profile_id.clone();
        let task_cancellation = cancellation.clone();
        let task = cx.background_executor().spawn(async move {
            let result = gateway.test_connection(&repository, &task_profile_id, &task_cancellation);
            let profiles = repository.list_profile_summaries();
            (result, profiles)
        });

        cx.spawn(async move |this, cx| {
            let (result, profiles) = task.await;
            let _ = this.update(cx, |view, cx| {
                if view
                    .active_provider_connection_test
                    .as_ref()
                    .is_some_and(|(active_id, _)| active_id == &profile_id)
                {
                    view.active_provider_connection_test = None;
                }
                view.provider_profile_inventory = match profiles {
                    Ok(profiles) => ProviderProfileInventory::Loaded(profiles),
                    Err(_) => ProviderProfileInventory::Unavailable,
                };
                view.provider_profile_notice = Some(match result {
                    Ok(evidence) => format!(
                        "Conexão verificada ({}). Evidência persistida e perfil marcado como Pronto.",
                        evidence.api_revision()
                    ),
                    Err(error) => error.actionable_message().to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn cancel_provider_profile_test(&mut self, profile_id: String, cx: &mut Context<Self>) {
        let Some((active_id, cancellation)) = self.active_provider_connection_test.as_ref() else {
            return;
        };
        if active_id != &profile_id {
            return;
        }

        if cancellation.request() {
            self.provider_profile_notice = Some(
                "Cancelamento solicitado. A operação será encerrada quando o adapter alcançar o próximo ponto de verificação.".to_owned(),
            );
        } else {
            self.provider_profile_notice =
                Some("O cancelamento deste teste já foi solicitado.".to_owned());
        }
        cx.notify();
    }

    fn request_profile_deletion(&mut self, profile_id: String, cx: &mut Context<Self>) {
        self.pending_profile_deletion = Some(profile_id);
        self.provider_profile_notice = None;
        cx.notify();
    }

    fn cancel_profile_deletion(&mut self, cx: &mut Context<Self>) {
        self.pending_profile_deletion = None;
        cx.notify();
    }

    fn confirm_profile_deletion(&mut self, profile_id: String, cx: &mut Context<Self>) {
        let Some(repository) = self.runtime.provider_profile_repository().cloned() else {
            self.provider_profile_notice =
                Some("O armazenamento local não está disponível.".to_owned());
            self.pending_profile_deletion = None;
            cx.notify();
            return;
        };

        self.provider_profile_inventory = ProviderProfileInventory::Loading;
        self.provider_profile_notice = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let action = repository.delete_by_id(&profile_id);
            let profiles = repository.list_profile_summaries();
            (action, profiles)
        });

        cx.spawn(async move |this, cx| {
            let (action, profiles) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.provider_profile_inventory = match profiles {
                    Ok(profiles) => ProviderProfileInventory::Loaded(profiles),
                    Err(_) => ProviderProfileInventory::Unavailable,
                };
                view.pending_profile_deletion = None;
                view.provider_profile_notice = Some(match action {
                    Ok(true) => {
                        "Metadados do perfil removidos. A credencial do cofre não foi revogada."
                            .to_owned()
                    }
                    Ok(false) => "O perfil não existe mais.".to_owned(),
                    Err(_) => "Não foi possível remover os metadados do perfil.".to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn provider_profile_row(
        &self,
        profile: &ProviderProfileSummary,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let profile_id = profile.profile_id.clone();
        let is_delete_pending =
            self.pending_profile_deletion.as_deref() == Some(profile_id.as_str());

        let mut row = div()
            .id(SharedString::from(format!("p-{profile_id}")))
            .role(Role::Group)
            .aria_label(format!(
                "Perfil {}. Provedor {}. Modelo {}. Estado {}.",
                profile.display_name,
                profile.provider_id,
                profile.model_id,
                profile.status.label()
            ))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::STATUS_SURFACE))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(profile.display_name.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!(
                        "{} / {} — {}",
                        profile.provider_id,
                        profile.model_id,
                        profile.status.label()
                    )),
            );

        if profile.status == ProviderProfileStatus::AwaitingConnectionTest {
            match self.active_provider_connection_test.as_ref() {
                Some((active_id, cancellation)) if active_id == &profile_id => {
                    if cancellation.is_requested() {
                        row = row.child(
                            div()
                                .id(SharedString::from(format!("pt-cancelling-{profile_id}")))
                                .role(Role::Group)
                                .aria_label("Cancelando teste; aguardando o adapter alcançar o próximo ponto de verificação")
                                .text_size(px(11.))
                                .text_color(rgb(design_tokens::WARNING))
                                .child("Cancelando teste..."),
                        );
                    } else {
                        let cancel_id = profile_id.clone();
                        row = row.child(
                            div()
                                .id(SharedString::from(format!("pt-cancel-{profile_id}")))
                                .role(Role::Button)
                                .focusable()
                                .tab_stop(true)
                                .aria_label(format!(
                                    "Cancelar teste de conexão do perfil {}",
                                    profile.display_name
                                ))
                                .on_click(cx.listener(move |view, _event, _window, cx| {
                                    view.cancel_provider_profile_test(cancel_id.clone(), cx);
                                }))
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(rgb(design_tokens::SURFACE))
                                .text_size(px(11.))
                                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                .child("Cancelar teste"),
                        );
                    }
                }
                Some(_) => {
                    row = row.child(
                        div()
                            .id(SharedString::from(format!("pt-blocked-{profile_id}")))
                            .role(Role::Group)
                            .aria_label("Outro teste de conexão está em andamento")
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::TEXT_SECONDARY))
                            .child("Outro teste de conexão está em andamento."),
                    );
                }
                None => {
                    let test_id = profile_id.clone();
                    row = row.child(
                        div()
                            .id(SharedString::from(format!("pt-{profile_id}")))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .aria_label(format!(
                                "Testar conexão do perfil {}",
                                profile.display_name
                            ))
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.test_provider_profile(test_id.clone(), cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(design_tokens::SURFACE))
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child("Testar conexão"),
                    );

                    let disable_id = profile_id.clone();
                    row = row.child(
                        div()
                            .id(SharedString::from(format!("pd-{profile_id}")))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .aria_label(format!("Desativar perfil {}", profile.display_name))
                            .aria_keyshortcuts("Enter Space")
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.disable_provider_profile(disable_id.clone(), cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(design_tokens::SURFACE))
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child("Desativar"),
                    );
                }
            }
        }

        if self.pending_profile_edit.as_deref() == Some(profile_id.as_str()) {
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "providers.profile.edit-cancel.{profile_id}"
                    )))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label("Cancelar edição do perfil")
                    .on_click(cx.listener(|view, _event, _window, cx| {
                        view.cancel_profile_edit(cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Cancelar edição"),
            );
        } else if profile.status != ProviderProfileStatus::Disabled {
            let edit_id = profile_id.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "providers.profile.edit.{profile_id}"
                    )))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Editar modelo do perfil {}", profile.display_name))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.begin_profile_edit(edit_id.clone(), cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Editar modelo"),
            );
        }

        if is_delete_pending {
            let confirm_id = profile_id.clone();
            row = row
                .child(
                    div()
                        .id(SharedString::from(format!("providers.profile.delete-confirm.{}", profile_id)))
                        .role(Role::Group)
                        .aria_label("Confirmar remoção apenas dos metadados do perfil")
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .id("profile-delete-warning")
                                .role(Role::Group)
                                .aria_label(
                                    "A remoção apaga somente os metadados locais. A credencial no Windows Credential Manager não será apagada, pois sua referência pode ser compartilhada.",
                                )
                                .text_size(px(11.))
                                .text_color(rgb(design_tokens::WARNING))
                                .child(
                                    "A remoção apaga somente os metadados locais. A credencial no Windows Credential Manager não será apagada, pois sua referência pode ser compartilhada.",
                                ),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("providers.profile.delete-cancel.{}", profile_id)))
                                .role(Role::Button)
                                .focusable()
                                .tab_stop(true)
                                .aria_label("Cancelar remoção do perfil")
                                .on_click(cx.listener(|view, _event, _window, cx| {
                                    view.cancel_profile_deletion(cx);
                                }))
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(rgb(design_tokens::SURFACE))
                                .child("Cancelar"),
                        )
                        .child(
                            div()
                                .id(SharedString::from(format!("providers.profile.delete-submit.{}", profile_id)))
                                .role(Role::Button)
                                .focusable()
                                .tab_stop(true)
                                .aria_label(format!(
                                    "Confirmar remoção dos metadados de {}",
                                    profile.display_name
                                ))
                                .on_click(cx.listener(move |view, _event, _window, cx| {
                                    view.confirm_profile_deletion(confirm_id.clone(), cx);
                                }))
                                .px_3()
                                .py_2()
                                .rounded_md()
                                .bg(rgb(design_tokens::WARNING))
                                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                .child("Confirmar remoção"),
                        ),
                );
        } else {
            let request_id = profile_id.clone();
            let display_name = profile.display_name.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!("pr-{profile_id}")))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Remover metadados do perfil {}", display_name))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.request_profile_deletion(request_id.clone(), cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Remover metadados"),
            );
        }

        row
    }

    fn capability_status_label(status: ProviderCapabilityStatus) -> &'static str {
        match status {
            ProviderCapabilityStatus::Unknown => "não verificado",
            ProviderCapabilityStatus::Supported => "suportado",
            ProviderCapabilityStatus::Unsupported => "não suportado",
        }
    }

    fn provider_model_candidate_row(
        &self,
        candidate: &ProviderModelCandidate,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let provider_id = candidate.provider_id().to_owned();
        let model_id = candidate.model_id().to_owned();
        let api_revision = candidate.api_revision().to_owned();
        let model_digest = candidate
            .model_digest()
            .map(|digest| digest.chars().take(18).collect::<String>())
            .unwrap_or_else(|| "digest indisponível".to_owned());
        let tool_calling = candidate.tool_calling();
        let multimodal_input = candidate.multimodal_input();
        let create_candidate = candidate.clone();
        let row_id = Self::profile_id_for_local_model(&model_id, candidate.model_digest())
            .unwrap_or_else(|| "invalid-model".to_owned());

        let mut row = div()
            .id(SharedString::from(format!("providers-candidate-{row_id}")))
            .role(Role::Group)
            .aria_label(format!(
                "Modelo candidato {provider_id} {model_id}. Revisão {api_revision}. Digest {model_digest}. Ferramentas {}. Visão {}.",
                Self::capability_status_label(tool_calling),
                Self::capability_status_label(multimodal_input)
            ))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::STATUS_SURFACE))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(format!("{provider_id} / {model_id}")),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!(
                        "API {api_revision} · Digest {model_digest} · Ferramentas: {} · Visão: {}",
                        Self::capability_status_label(tool_calling),
                        Self::capability_status_label(multimodal_input)
                    )),
            )
            .child(
                div()
                    .id(SharedString::from(format!("providers-candidate-create-{row_id}")))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Criar perfil pendente para {model_id}"))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.create_local_provider_profile(create_candidate.clone(), cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Criar perfil pendente"),
            );

        if let Some(profile_id) = self.pending_profile_edit.clone() {
            let selected_candidate = candidate.clone();
            let target_id = profile_id.clone();
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "providers-candidate-apply-edit-{row_id}"
                    )))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!(
                        "Atualizar perfil existente {profile_id} para o modelo {model_id}"
                    ))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.apply_profile_edit(target_id.clone(), selected_candidate.clone(), cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Atualizar perfil selecionado"),
            );
        }
        row
    }

    fn provider_model_discovery_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .id("providers-local-model-discovery")
            .role(Role::Group)
            .accessibility_id("capri.providers.local-model-discovery")
            .aria_label("Descoberta sob demanda de modelos Ollama locais")
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child("MODELOS LOCAIS"),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(rgb(design_tokens::CARD_TITLE))
                    .child("Descoberta do Ollama"),
            );

        match &self.provider_model_discovery {
            ProviderModelDiscoveryState::NotAvailable => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Este ambiente não compôs o adaptador local Ollama."),
                );
            }
            ProviderModelDiscoveryState::NotRequested => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Nenhuma consulta foi iniciada. Ao solicitar, a Capri consulta somente 127.0.0.1:11434; não há descoberta automática no startup."),
                );
            }
            ProviderModelDiscoveryState::Loading => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Consultando o servidor local e verificando individualmente os modelos instalados..."),
                );
            }
            ProviderModelDiscoveryState::Loaded(models) if models.is_empty() => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("O Ollama respondeu, mas não informou modelos locais instalados."),
                );
            }
            ProviderModelDiscoveryState::Loaded(models) => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!(
                            "{} modelo(s) encontrado(s). A descoberta não aprova automaticamente o catálogo da Capri 1.0.",
                            models.len()
                        )),
                );
                for descriptor in models {
                    panel = panel.child(self.provider_model_candidate_row(descriptor, cx));
                }
            }
            ProviderModelDiscoveryState::Failed => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child(
                            "A consulta anterior falhou. Nenhum modelo foi adicionado ao catálogo.",
                        ),
                );
            }
        }

        if self.runtime.provider_gateway().is_some() {
            panel = panel.child(
                div()
                    .id("providers-local-model-discover")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label("Descobrir modelos no Ollama local em 127.0.0.1:11434")
                    .on_click(cx.listener(|view, _event, _window, cx| {
                        view.discover_local_models(cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Descobrir modelos locais no Ollama"),
            );
        }

        panel
    }

    fn request_mcp_revocation(&mut self, server_id: String, cx: &mut Context<Self>) {
        self.pending_mcp_revocation = Some(server_id);
        self.mcp_server_notice = None;
        cx.notify();
    }

    fn cancel_mcp_revocation(&mut self, cx: &mut Context<Self>) {
        self.pending_mcp_revocation = None;
        cx.notify();
    }

    fn confirm_mcp_revocation(&mut self, server_id: String, cx: &mut Context<Self>) {
        let Some(registry) = self.runtime.mcp_server_registry().cloned() else {
            self.pending_mcp_revocation = None;
            self.mcp_server_notice =
                Some("O registro local de servidores MCP está indisponível.".to_owned());
            cx.notify();
            return;
        };
        self.mcp_server_inventory = McpServerInventory::Loading;
        self.mcp_server_notice = None;
        cx.notify();

        let task = cx.background_executor().spawn(async move {
            let action = registry.revoke_by_id(&server_id);
            let servers = registry.list_server_summaries();
            (action, servers)
        });

        cx.spawn(async move |this, cx| {
            let (action, servers) = task.await;
            let _ = this.update(cx, |view, cx| {
                view.mcp_server_inventory = match servers {
                    Ok(servers) => McpServerInventory::Loaded(servers),
                    Err(_) => McpServerInventory::Unavailable,
                };
                view.pending_mcp_revocation = None;
                view.mcp_server_notice = Some(match action {
                    Ok(true) => {
                        "Servidor revogado permanentemente. Nenhuma reativação está disponível."
                            .to_owned()
                    }
                    Ok(false) => "O servidor já estava revogado.".to_owned(),
                    Err(_) => "Não foi possível revogar o servidor; o registro foi mantido sem alterações.".to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn discover_mcp_server(
        &mut self,
        server_id: String,
        expected_server_revision: u64,
        cx: &mut Context<Self>,
    ) {
        let Some(discovery) = self.runtime.mcp_discovery().cloned() else {
            self.mcp_tool_notice = Some(
                "A descoberta remota MCP não está composta neste runtime. Nenhuma conexão foi aberta."
                    .to_owned(),
            );
            cx.notify();
            return;
        };
        let Some(catalog) = self.runtime.mcp_tool_catalog().cloned() else {
            self.mcp_tool_notice = Some(
                "O catálogo local MCP está indisponível. Nenhuma conexão foi aberta.".to_owned(),
            );
            cx.notify();
            return;
        };

        self.mcp_tool_inventory = McpToolInventory::Loading {
            server_id: server_id.clone(),
        };
        self.mcp_resource_inventory = McpResourceInventory::Loading {
            server_id: server_id.clone(),
        };
        self.mcp_tool_notice = Some(
            "Conexão explícita em andamento. A descoberta registra somente metadados pendentes."
                .to_owned(),
        );
        cx.notify();

        let task_server_id = server_id.clone();
        let task = cx.background_executor().spawn(async move {
            // The adapter owns its managed Tokio runtime. This blocking boundary
            // runs on GPUI's background executor, never on the render thread.
            let result = discovery.discover_server(&task_server_id, expected_server_revision);
            let tools = catalog.list_tool_summaries_by_server_id(&task_server_id);
            let resources = catalog.list_resource_summaries_by_server_id(&task_server_id);
            (result, tools, resources)
        });

        cx.spawn(async move |this, cx| {
            let (result, tools, resources) = task.await;
            let _ = this.update(cx, |view, cx| {
                let tools_request_is_current = matches!(
                    &view.mcp_tool_inventory,
                    McpToolInventory::Loading { server_id: current } if current == &server_id
                );
                let resources_request_is_current = matches!(
                    &view.mcp_resource_inventory,
                    McpResourceInventory::Loading { server_id: current } if current == &server_id
                );
                if !tools_request_is_current || !resources_request_is_current {
                    return;
                }

                view.mcp_tool_inventory = match tools {
                    Ok(tools) => McpToolInventory::Loaded {
                        server_id: server_id.clone(),
                        tools,
                    },
                    Err(_) => McpToolInventory::Unavailable {
                        server_id: server_id.clone(),
                    },
                };
                view.mcp_resource_inventory = match resources {
                    Ok(resources) => McpResourceInventory::Loaded {
                        server_id: server_id.clone(),
                        resources,
                    },
                    Err(_) => McpResourceInventory::Unavailable {
                        server_id: server_id.clone(),
                    },
                };
                view.mcp_tool_notice = Some(match result {
                    Ok(summary) => format!(
                        "Descoberta concluída: {} ferramenta(s) e {} recurso(s) em revisão. Nenhuma ferramenta foi executada; conteúdo de recursos não foi lido.",
                        summary.tools_discovered, summary.resources_discovered
                    ),
                    Err(_) => {
                        "A descoberta MCP falhou ou foi rejeitada pela política. Nenhuma capacidade de execução foi criada.".to_owned()
                    }
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn load_mcp_tool_inventory(&mut self, server_id: String, cx: &mut Context<Self>) {
        let Some(catalog) = self.runtime.mcp_tool_catalog().cloned() else {
            self.mcp_tool_inventory = McpToolInventory::NotConfigured;
            self.mcp_tool_notice =
                Some("O catálogo local de tools MCP não está configurado.".to_owned());
            cx.notify();
            return;
        };

        self.mcp_tool_inventory = McpToolInventory::Loading {
            server_id: server_id.clone(),
        };
        self.mcp_tool_notice = None;
        cx.notify();

        let task_server_id = server_id.clone();
        let task = cx
            .background_executor()
            .spawn(async move { catalog.list_tool_summaries_by_server_id(&task_server_id) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                let is_current_request = matches!(
                    &view.mcp_tool_inventory,
                    McpToolInventory::Loading { server_id: current } if current == &server_id
                );
                if !is_current_request {
                    return;
                }
                view.mcp_tool_inventory = match result {
                    Ok(tools) => McpToolInventory::Loaded {
                        server_id: server_id.clone(),
                        tools,
                    },
                    Err(_) => McpToolInventory::Unavailable {
                        server_id: server_id.clone(),
                    },
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn load_mcp_resource_inventory(&mut self, server_id: String, cx: &mut Context<Self>) {
        let Some(catalog) = self.runtime.mcp_tool_catalog().cloned() else {
            self.mcp_resource_inventory = McpResourceInventory::NotConfigured;
            self.mcp_tool_notice =
                Some("O catálogo local de recursos MCP não está configurado.".to_owned());
            cx.notify();
            return;
        };

        self.mcp_resource_inventory = McpResourceInventory::Loading {
            server_id: server_id.clone(),
        };
        self.mcp_tool_notice = None;
        cx.notify();

        let task_server_id = server_id.clone();
        let task = cx
            .background_executor()
            .spawn(async move { catalog.list_resource_summaries_by_server_id(&task_server_id) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                if !matches!(
                    &view.mcp_resource_inventory,
                    McpResourceInventory::Loading { server_id: current } if current == &server_id
                ) {
                    return;
                }
                view.mcp_resource_inventory = match result {
                    Ok(resources) => McpResourceInventory::Loaded {
                        server_id: server_id.clone(),
                        resources,
                    },
                    Err(_) => McpResourceInventory::Unavailable {
                        server_id: server_id.clone(),
                    },
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn review_mcp_resource(
        &mut self,
        server_id: String,
        uri: String,
        entry_revision: u64,
        fingerprint: String,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(catalog) = self.runtime.mcp_tool_catalog().cloned() else {
            self.mcp_tool_notice = Some(
                "O catálogo de recursos MCP está indisponível; nenhuma decisão foi registrada."
                    .to_owned(),
            );
            cx.notify();
            return;
        };
        self.mcp_resource_inventory = McpResourceInventory::Loading {
            server_id: server_id.clone(),
        };
        self.mcp_tool_notice = None;
        cx.notify();

        let task_server_id = server_id.clone();
        let task = cx.background_executor().spawn(async move {
            let decision = catalog.review_resource_by_values(
                &task_server_id,
                &uri,
                entry_revision,
                &fingerprint,
                approve,
            );
            let resources = catalog.list_resource_summaries_by_server_id(&task_server_id);
            (decision, resources)
        });

        cx.spawn(async move |this, cx| {
            let (decision, resources) = task.await;
            let _ = this.update(cx, |view, cx| {
                if !matches!(
                    &view.mcp_resource_inventory,
                    McpResourceInventory::Loading { server_id: current } if current == &server_id
                ) {
                    return;
                }
                view.mcp_resource_inventory = match resources {
                    Ok(resources) => McpResourceInventory::Loaded {
                        server_id: server_id.clone(),
                        resources,
                    },
                    Err(_) => McpResourceInventory::Unavailable {
                        server_id: server_id.clone(),
                    },
                };
                view.mcp_tool_notice = Some(match decision {
                    Ok(summary) if approve && summary.review_state == McpToolReviewDisplayState::Approved =>
                        "Metadados do recurso aprovados localmente. O conteúdo do recurso não foi lido.".to_owned(),
                    Ok(summary) if !approve && summary.review_state == McpToolReviewDisplayState::Rejected =>
                        "Metadados do recurso rejeitados. Nenhum conteúdo foi lido.".to_owned(),
                    Ok(_) => "A decisão do recurso não alterou o estado esperado; atualize o catálogo.".to_owned(),
                    Err(_) => "A revisão do recurso não foi registrada; o catálogo permanece sem alteração autorizada.".to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn review_mcp_tool(
        &mut self,
        server_id: String,
        remote_name: String,
        entry_revision: u64,
        fingerprint: String,
        approve: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(catalog) = self.runtime.mcp_tool_catalog().cloned() else {
            self.mcp_tool_notice = Some(
                "O catálogo MCP está indisponível; nenhuma decisão foi registrada.".to_owned(),
            );
            cx.notify();
            return;
        };
        self.mcp_tool_inventory = McpToolInventory::Loading {
            server_id: server_id.clone(),
        };
        self.mcp_tool_notice = None;
        cx.notify();

        let task_server_id = server_id.clone();
        let task = cx.background_executor().spawn(async move {
            let decision = catalog.review_tool_by_values(
                &task_server_id,
                &remote_name,
                entry_revision,
                &fingerprint,
                approve,
            );
            let tools = catalog.list_tool_summaries_by_server_id(&task_server_id);
            (decision, tools)
        });

        cx.spawn(async move |this, cx| {
            let (decision, tools) = task.await;
            let _ = this.update(cx, |view, cx| {
                let is_current_request = matches!(
                    &view.mcp_tool_inventory,
                    McpToolInventory::Loading { server_id: current } if current == &server_id
                );
                if !is_current_request {
                    return;
                }
                view.mcp_tool_inventory = match tools {
                    Ok(tools) => McpToolInventory::Loaded {
                        server_id: server_id.clone(),
                        tools,
                    },
                    Err(_) => McpToolInventory::Unavailable {
                        server_id: server_id.clone(),
                    },
                };
                view.mcp_tool_notice = Some(match decision {
                    Ok(summary) if approve && summary.review_state == McpToolReviewDisplayState::Approved => {
                        "Revisão aprovada localmente. A ferramenta continua sem manifesto, permissões ou registro no dispatcher.".to_owned()
                    }
                    Ok(summary) if !approve && summary.review_state == McpToolReviewDisplayState::Rejected => {
                        "Revisão rejeitada. Nenhuma capacidade de execução foi criada.".to_owned()
                    }
                    Ok(_) => "A decisão não alterou o estado esperado; atualize o catálogo e tente novamente.".to_owned(),
                    Err(_) => "A revisão não foi registrada; o catálogo permanece sem alteração autorizada.".to_owned(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn mcp_discovered_tool_row(
        &self,
        server_id: &str,
        tool: &McpDiscoveredToolSummary,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state_label = match tool.review_state {
            McpToolReviewDisplayState::Pending => "Pendente de revisão",
            McpToolReviewDisplayState::Approved => "Revisada — ainda não executável",
            McpToolReviewDisplayState::Rejected => "Rejeitada",
        };
        let mut row = div()
            .id(SharedString::from(format!(
                "mcp-tool-row-{}-{}",
                server_id, tool.remote_name
            )))
            .role(Role::Group)
            .aria_label(format!(
                "Ferramenta remota {}. Estado {}. Revisão de catálogo; não executável.",
                tool.remote_name, state_label
            ))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(tool.remote_name.clone()),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-tool-description-{}-{}",
                        server_id, tool.remote_name
                    )))
                    .role(Role::Group)
                    .aria_label(
                        tool.description
                            .clone()
                            .unwrap_or_else(|| "Sem descrição remota.".to_owned()),
                    )
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(
                        tool.description
                            .clone()
                            .unwrap_or_else(|| "Sem descrição remota.".to_owned()),
                    ),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-tool-schema-{}-{}",
                        server_id, tool.remote_name
                    )))
                    .role(Role::Group)
                    .aria_label(format!("Schema JSON completo: {}", tool.input_schema_json))
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!("Schema JSON: {}", tool.input_schema_json)),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child(format!(
                        "Fingerprint {} · servidor rev. {} · item rev. {}",
                        tool.content_fingerprint, tool.server_revision, tool.entry_revision
                    )),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::WARNING))
                    .child(state_label),
            );

        if tool.review_state == McpToolReviewDisplayState::Pending {
            let approve_server = server_id.to_owned();
            let approve_name = tool.remote_name.clone();
            let approve_fingerprint = tool.content_fingerprint.clone();
            let approve_revision = tool.entry_revision;
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-tool-approve-{}-{}",
                        server_id, tool.remote_name
                    )))
                    .debug_selector({
                        let selector =
                            format!("mcp-tool-approve-{}-{}", server_id, tool.remote_name);
                        move || selector.clone()
                    })
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Aprovar revisão de {}", tool.remote_name))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.review_mcp_tool(
                            approve_server.clone(),
                            approve_name.clone(),
                            approve_revision,
                            approve_fingerprint.clone(),
                            true,
                            cx,
                        );
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Aprovar revisão"),
            );

            let reject_server = server_id.to_owned();
            let reject_name = tool.remote_name.clone();
            let reject_fingerprint = tool.content_fingerprint.clone();
            let reject_revision = tool.entry_revision;
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-tool-reject-{}-{}",
                        server_id, tool.remote_name
                    )))
                    .debug_selector({
                        let selector =
                            format!("mcp-tool-reject-{}-{}", server_id, tool.remote_name);
                        move || selector.clone()
                    })
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Rejeitar revisão de {}", tool.remote_name))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.review_mcp_tool(
                            reject_server.clone(),
                            reject_name.clone(),
                            reject_revision,
                            reject_fingerprint.clone(),
                            false,
                            cx,
                        );
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Rejeitar"),
            );
        }
        row
    }

    fn mcp_tool_catalog_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .id("mcp-tool-catalog")
            .role(Role::Group)
            .accessibility_id("capri.mcp-servers.tool-catalog")
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .id("mcp-tool-catalog-heading")
                    .role(Role::Group)
                    .aria_label("CATÁLOGO REMOTO — DADOS NÃO CONFIÁVEIS")
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child("CATÁLOGO REMOTO — DADOS NÃO CONFIÁVEIS"),
            )
            .child(
                div()
                    .id("mcp-tool-catalog-boundary")
                    .role(Role::Group)
                    .aria_label("Aprovar registra somente uma revisão local do conteúdo. Não cria manifesto, permissão, registro no dispatcher nem capacidade de execução.")
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Aprovar registra somente uma revisão local do conteúdo. Não cria manifesto, permissão, registro no dispatcher nem capacidade de execução."),
            );

        match &self.mcp_tool_inventory {
            McpToolInventory::NotConfigured => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Catálogo MCP não configurado neste runtime."),
                );
            }
            McpToolInventory::NotRequested => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Use “Ver ferramentas” em um servidor desativado para carregar seu inventário local."),
                );
            }
            McpToolInventory::Loading { server_id } => {
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!(
                            "mcp-catalog-loading-{server_id}"
                        )))
                        .role(Role::Group)
                        .aria_label(format!("Carregando catálogo MCP do servidor {server_id}."))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Carregando catálogo de {server_id}...")),
                );
            }
            McpToolInventory::Unavailable { server_id } => {
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!("mcp-catalog-unavailable-{server_id}")))
                        .role(Role::Group)
                        .aria_label(format!("Catálogo MCP indisponível para {server_id}."))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("Não foi possível carregar o catálogo. Nenhuma decisão de revisão foi alterada."),
                );
            }
            McpToolInventory::Loaded { server_id, tools } if tools.is_empty() => {
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!("mcp-catalog-empty-{server_id}")))
                        .role(Role::Group)
                        .aria_label(format!("Nenhuma ferramenta encontrada para {server_id}."))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Nenhuma ferramenta catalogada para {server_id}.")),
                );
            }
            McpToolInventory::Loaded { server_id, tools } => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::CARD_META))
                        .child(format!(
                            "Servidor selecionado: {server_id} · {} ferramenta(s)",
                            tools.len()
                        )),
                );
                for tool in tools {
                    panel = panel.child(self.mcp_discovered_tool_row(server_id, tool, cx));
                }
            }
        }

        if let Some(notice) = &self.mcp_tool_notice {
            panel = panel.child(
                div()
                    .id("mcp-tool-review-notice")
                    .role(Role::Group)
                    .aria_label(notice.clone())
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(notice.clone()),
            );
        }
        panel
    }

    fn mcp_discovered_resource_row(
        &self,
        server_id: &str,
        resource: &McpDiscoveredResourceSummary,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let state_label = match resource.review_state {
            McpToolReviewDisplayState::Pending => "Pendente de revisão",
            McpToolReviewDisplayState::Approved => "Metadados revisados — conteúdo não lido",
            McpToolReviewDisplayState::Rejected => "Metadados rejeitados",
        };
        let mut row = div()
            .id(SharedString::from(format!(
                "mcp-resource-row-{server_id}-{}",
                resource.uri
            )))
            .role(Role::Group)
            .aria_label(format!(
                "Recurso remoto {}. URI {}. Estado {}. Somente metadados; conteúdo não lido.",
                resource.name, resource.uri, state_label
            ))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(resource.name.clone()),
            )
            .child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-resource-uri-{server_id}-{}",
                        resource.uri
                    )))
                    .role(Role::Group)
                    .aria_label(format!("URI do recurso: {}", resource.uri))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(resource.uri.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!(
                        "{} · {} · tamanho declarado {:?} bytes",
                        resource.title.as_deref().unwrap_or("Sem título"),
                        resource
                            .mime_type
                            .as_deref()
                            .unwrap_or("MIME não informado"),
                        resource.size_hint
                    )),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child(format!(
                        "Fingerprint {} · servidor rev. {} · item rev. {}",
                        resource.content_fingerprint,
                        resource.server_revision,
                        resource.entry_revision
                    )),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::WARNING))
                    .child(state_label),
            );

        if let Some(description) = &resource.description {
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-resource-description-{server_id}-{}",
                        resource.uri
                    )))
                    .role(Role::Group)
                    .aria_label(description.clone())
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(description.clone()),
            );
        }

        if resource.review_state == McpToolReviewDisplayState::Pending {
            let approve_server = server_id.to_owned();
            let approve_uri = resource.uri.clone();
            let approve_fingerprint = resource.content_fingerprint.clone();
            let approve_revision = resource.entry_revision;
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-resource-approve-{server_id}-{}",
                        resource.uri
                    )))
                    .debug_selector({
                        let selector = format!("mcp-resource-approve-{server_id}-{}", resource.uri);
                        move || selector.clone()
                    })
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Aprovar metadados do recurso {}", resource.name))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.review_mcp_resource(
                            approve_server.clone(),
                            approve_uri.clone(),
                            approve_revision,
                            approve_fingerprint.clone(),
                            true,
                            cx,
                        );
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Aprovar metadados"),
            );

            let reject_server = server_id.to_owned();
            let reject_uri = resource.uri.clone();
            let reject_fingerprint = resource.content_fingerprint.clone();
            let reject_revision = resource.entry_revision;
            row = row.child(
                div()
                    .id(SharedString::from(format!(
                        "mcp-resource-reject-{server_id}-{}",
                        resource.uri
                    )))
                    .debug_selector({
                        let selector = format!("mcp-resource-reject-{server_id}-{}", resource.uri);
                        move || selector.clone()
                    })
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label(format!("Rejeitar metadados do recurso {}", resource.name))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.review_mcp_resource(
                            reject_server.clone(),
                            reject_uri.clone(),
                            reject_revision,
                            reject_fingerprint.clone(),
                            false,
                            cx,
                        );
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Rejeitar metadados"),
            );
        }
        row
    }

    fn mcp_resource_catalog_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .id("mcp-resource-catalog")
            .role(Role::Group)
            .accessibility_id("capri.mcp-servers.resource-catalog")
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .id("mcp-resource-catalog-heading")
                    .role(Role::Group)
                    .aria_label("RECURSOS REMOTOS — METADADOS NÃO CONFIÁVEIS")
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child("RECURSOS REMOTOS — METADADOS NÃO CONFIÁVEIS"),
            )
            .child(
                div()
                    .id("mcp-resource-catalog-boundary")
                    .role(Role::Group)
                    .aria_label("A revisão registra somente metadados locais. A Capri não executa resources/read nem armazena conteúdo remoto.")
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("A revisão registra somente metadados locais. A Capri não executa resources/read nem armazena conteúdo remoto."),
            );

        match &self.mcp_resource_inventory {
            McpResourceInventory::NotConfigured => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Catálogo de recursos MCP não configurado neste runtime."),
                );
            }
            McpResourceInventory::NotRequested => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Use “Ver recursos” em um servidor desativado para carregar somente o inventário de metadados."),
                );
            }
            McpResourceInventory::Loading { server_id } => {
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!(
                            "mcp-resource-loading-{server_id}"
                        )))
                        .role(Role::Group)
                        .aria_label(format!(
                            "Carregando metadados de recursos MCP do servidor {server_id}."
                        ))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!(
                            "Carregando metadados de recursos de {server_id}..."
                        )),
                );
            }
            McpResourceInventory::Unavailable { server_id } => {
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!("mcp-resource-unavailable-{server_id}")))
                        .role(Role::Group)
                        .aria_label(format!("Catálogo de recursos MCP indisponível para {server_id}."))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("Não foi possível carregar metadados de recursos. Nenhum conteúdo foi lido."),
                );
            }
            McpResourceInventory::Loaded {
                server_id,
                resources,
            } if resources.is_empty() => {
                panel = panel.child(
                    div()
                        .id(SharedString::from(format!(
                            "mcp-resource-empty-{server_id}"
                        )))
                        .role(Role::Group)
                        .aria_label(format!("Nenhum recurso catalogado para {server_id}."))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Nenhum recurso catalogado para {server_id}.")),
                );
            }
            McpResourceInventory::Loaded {
                server_id,
                resources,
            } => {
                panel = panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::CARD_META))
                        .child(format!(
                            "Servidor selecionado: {server_id} · {} recurso(s)",
                            resources.len()
                        )),
                );
                for resource in resources {
                    panel = panel.child(self.mcp_discovered_resource_row(server_id, resource, cx));
                }
            }
        }
        panel
    }

    fn mcp_server_row(
        &self,
        server: &McpServerSummary,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let server_id = server.server_id.clone();
        let revoke_pending = self.pending_mcp_revocation.as_deref() == Some(server_id.as_str());
        let state_label = match server.state {
            McpServerDisplayState::Disabled => "Desativado",
            McpServerDisplayState::Revoked => "Revogado",
        };

        let mut row = div()
            .id(SharedString::from(format!("mcp-server-row-{server_id}")))
            .role(Role::Group)
            .aria_label(format!(
                "Servidor MCP {}. Endpoint {}. Estado {}. Revisão {}.",
                server.display_name, server.endpoint, state_label, server.revision
            ))
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::STATUS_SURFACE))
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(server.display_name.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!("{} · revisão {}", server.endpoint, server.revision)),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(if server.state == McpServerDisplayState::Disabled {
                        design_tokens::WARNING
                    } else {
                        design_tokens::MUTED
                    }))
                    .child(state_label),
            );

        if server.state == McpServerDisplayState::Disabled {
            if self.runtime.mcp_discovery().is_some() {
                let discovery_server_id = server_id.clone();
                let discovery_server_revision = server.revision;
                row = row.child(
                    div()
                        .id(SharedString::from(format!(
                            "mcp-server-discover-{server_id}"
                        )))
                        .debug_selector({
                            let selector = format!("mcp-server-discover-{server_id}");
                            move || selector.clone()
                        })
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label(format!(
                            "Conectar explicitamente ao servidor {} e descobrir metadados MCP",
                            server.display_name
                        ))
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            view.discover_mcp_server(
                                discovery_server_id.clone(),
                                discovery_server_revision,
                                cx,
                            );
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE_ACTIVE))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Descobrir / atualizar inventário"),
                );
            }
            if self.runtime.mcp_tool_catalog().is_some() {
                let catalog_server_id = server_id.clone();
                row = row.child(
                    div()
                        .id(SharedString::from(format!("mcp-server-tools-{server_id}")))
                        .debug_selector({
                            let selector = format!("mcp-server-tools-{server_id}");
                            move || selector.clone()
                        })
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label(format!(
                            "Ver ferramentas descobertas do servidor {}",
                            server.display_name
                        ))
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            view.load_mcp_tool_inventory(catalog_server_id.clone(), cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE_ACTIVE))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Ver ferramentas"),
                );
            }
            if self.runtime.mcp_tool_catalog().is_some() {
                let resource_server_id = server_id.clone();
                row = row.child(
                    div()
                        .id(SharedString::from(format!(
                            "mcp-server-resources-{server_id}"
                        )))
                        .debug_selector({
                            let selector = format!("mcp-server-resources-{server_id}");
                            move || selector.clone()
                        })
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label(format!(
                            "Ver metadados de recursos do servidor {}",
                            server.display_name
                        ))
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            view.load_mcp_resource_inventory(resource_server_id.clone(), cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Ver recursos"),
                );
            }
            if revoke_pending {
                let confirm_id = server_id.clone();
                row = row
                    .child(
                        div()
                            .id(SharedString::from(format!("mcp-server-revoke-confirmation-{server_id}")))
                            .role(Role::Group)
                            .aria_label("Confirmação de revogação permanente do servidor MCP")
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .id(SharedString::from(format!("mcp-server-revoke-warning-{server_id}")))
                                    .role(Role::Group)
                                    .aria_label("A revogação é permanente. Permissões de conexão pendentes serão rejeitadas e o servidor não poderá ser reativado.")
                                    .text_size(px(11.))
                                    .text_color(rgb(design_tokens::WARNING))
                                    .child("A revogação é permanente. Permissões de conexão pendentes serão rejeitadas e o servidor não poderá ser reativado."),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("mcp-server-revoke-cancel-{server_id}")))
                                    .role(Role::Button)
                                    .focusable()
                                    .tab_stop(true)
                                    .aria_label("Cancelar revogação do servidor MCP")
                                    .on_click(cx.listener(|view, _event, _window, cx| {
                                        view.cancel_mcp_revocation(cx);
                                    }))
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(design_tokens::SURFACE))
                                    .text_size(px(11.))
                                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                                    .child("Cancelar"),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("mcp-server-revoke-submit-{server_id}")))
                                    .debug_selector({
                                        let selector = format!("mcp-server-revoke-submit-{server_id}");
                                        move || selector.clone()
                                    })
                                    .role(Role::Button)
                                    .focusable()
                                    .tab_stop(true)
                                    .aria_label(format!("Confirmar revogação permanente de {}", server.display_name))
                                    .on_click(cx.listener(move |view, _event, _window, cx| {
                                        view.confirm_mcp_revocation(confirm_id.clone(), cx);
                                    }))
                                    .px_3()
                                    .py_2()
                                    .rounded_md()
                                    .bg(rgb(design_tokens::WARNING))
                                    .text_size(px(11.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child("Confirmar revogação"),
                            ),
                    );
            } else {
                let request_id = server_id.clone();
                row = row.child(
                    div()
                        .id(SharedString::from(format!("mcp-server-revoke-{server_id}")))
                        .debug_selector({
                            let selector = format!("mcp-server-revoke-{server_id}");
                            move || selector.clone()
                        })
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label(format!("Revogar servidor MCP {}", server.display_name))
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            view.request_mcp_revocation(request_id.clone(), cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE))
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Revogar servidor"),
                );
            }
        }

        row
    }

    fn mcp_server_inventory_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, description, accessible) = match &self.mcp_server_inventory {
            McpServerInventory::NotConfigured => (
                "Não configurado",
                "O registro SQLite de servidores MCP não foi composto neste runtime.",
                "Registro de servidores MCP não configurado.",
            ),
            McpServerInventory::Loading => (
                "Carregando",
                "O inventário local está sendo lido fora da thread de renderização.",
                "Carregando inventário MCP.",
            ),
            McpServerInventory::Unavailable => (
                "Indisponível",
                "Não foi possível ler o registro MCP. Nenhum armazenamento alternativo será usado.",
                "Registro MCP indisponível; nenhum fallback foi ativado.",
            ),
            McpServerInventory::Loaded(servers) if servers.is_empty() => (
                "Nenhum servidor cadastrado",
                "Nenhum servidor MCP está registrado. Novas conexões e descobertas não são iniciadas automaticamente.",
                "Nenhum servidor MCP cadastrado.",
            ),
            McpServerInventory::Loaded(_) => (
                "Servidores cadastrados",
                "Todos os servidores permanecem desativados até uma etapa explícita de conexão. A revogação é terminal.",
                "Servidores MCP locais carregados.",
            ),
        };

        let mut panel = div()
            .id("mcp-server-inventory")
            .role(Role::Group)
            .accessibility_id("capri.mcp-servers.inventory")
            .aria_label(accessible)
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child("REGISTRO LOCAL MCP"),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(rgb(design_tokens::CARD_TITLE))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(description),
            );

        if let McpServerInventory::Loaded(servers) = &self.mcp_server_inventory {
            for server in servers {
                panel = panel.child(self.mcp_server_row(server, cx));
            }
        }
        if let Some(notice) = &self.mcp_server_notice {
            panel = panel.child(
                div()
                    .id("mcp-server-notice")
                    .role(Role::Group)
                    .aria_label(notice.clone())
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(notice.clone()),
            );
        }
        panel = panel
            .child(self.mcp_tool_catalog_panel(cx))
            .child(self.mcp_resource_catalog_panel(cx));
        panel
    }

    fn provider_profile_inventory_panel(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (title, description, accessible) = match &self.provider_profile_inventory {
            ProviderProfileInventory::NotConfigured => (
                "Não carregado".to_owned(),
                "O inventário local não foi conectado ao runtime.".to_owned(),
                "Inventário de perfis não configurado.".to_owned(),
            ),
            ProviderProfileInventory::Loading => (
                "Carregando".to_owned(),
                "Os perfis salvos estão sendo consultados fora da thread de renderização."
                    .to_owned(),
                "Carregando perfis locais.".to_owned(),
            ),
            ProviderProfileInventory::Unavailable => (
                "Indisponível".to_owned(),
                "Não foi possível ler os perfis locais. Nenhum armazenamento alternativo será usado."
                    .to_owned(),
                "Inventário de perfis indisponível; nenhum fallback foi ativado.".to_owned(),
            ),
            ProviderProfileInventory::Loaded(profiles) if profiles.is_empty() => (
                "Nenhum perfil salvo".to_owned(),
                "Ainda não há perfis locais cadastrados.".to_owned(),
                "Nenhum perfil local salvo.".to_owned(),
            ),
            ProviderProfileInventory::Loaded(profiles) => {
                let title = format!("{} perfil(is) salvo(s)", profiles.len());
                (
                    title,
                    "Perfis locais carregados. Nenhum perfil é ativado automaticamente.".to_owned(),
                    format!("{} perfil(is) local(is) salvo(s)", profiles.len()),
                )
            }
        };

        let mut panel = div()
            .id("providers-profile-inventory")
            .role(Role::Group)
            .accessibility_id("capri.providers.profile-inventory")
            .aria_label(accessible)
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child("PERFIS LOCAIS"),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .text_color(rgb(design_tokens::CARD_TITLE))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(description),
            );

        if let ProviderProfileInventory::Loaded(profiles) = &self.provider_profile_inventory {
            for profile in profiles {
                panel = panel.child(self.provider_profile_row(profile, cx));
            }
        }

        if let Some(notice) = &self.provider_profile_notice {
            panel = panel.child(
                div()
                    .id("providers-profile-notice")
                    .role(Role::Group)
                    .aria_label(notice.clone())
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(notice.clone()),
            );
        }

        panel
    }

    fn render_feedback(state: ViewState) -> impl IntoElement {
        let (label, title, description) = state.copy();
        let (background, accent) = match state {
            ViewState::Empty => (design_tokens::SURFACE, design_tokens::EMPTY_ACCENT),
            ViewState::Loading => (
                design_tokens::LOADING_SURFACE,
                design_tokens::LOADING_ACCENT,
            ),
            ViewState::Error => (design_tokens::ERROR_SURFACE, design_tokens::ERROR),
        };

        div()
            .id("view-state-panel")
            .debug_selector(|| "view-state-panel".to_string())
            .role(Role::Group)
            .accessibility_id("capri.view-state")
            .aria_label(SharedString::from(title))
            .aria_description(SharedString::from(description))
            .flex()
            .flex_col()
            .gap_3()
            .p_6()
            .rounded_lg()
            .bg(rgb(background))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(accent))
                    .child(label),
            )
            .child(
                div()
                    .text_size(px(17.))
                    .text_color(rgb(design_tokens::FEEDBACK_TITLE))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(rgb(design_tokens::FEEDBACK_DESCRIPTION))
                    .child(description),
            )
    }

    fn conversation_workspace(&mut self, cx: &mut Context<Self>) -> Div {
        let mut conversation_list = div()
            .id("conversation-list")
            .role(Role::Group)
            .aria_label("Histórico de conversas")
            .flex()
            .flex_col()
            .gap_2()
            .w(px(250.))
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::SIDEBAR));

        conversation_list = conversation_list.child(
            div()
                .id("conversation-create")
                .role(Role::Button)
                .focusable()
                .tab_stop(true)
                .aria_label("Criar nova conversa")
                .on_click(cx.listener(|view, _event, _window, cx| {
                    view.create_conversation(cx);
                }))
                .px_3()
                .py_2()
                .rounded_md()
                .bg(rgb(design_tokens::SURFACE_ACTIVE))
                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                .text_size(px(12.))
                .child("+ Nova conversa"),
        );

        conversation_list = conversation_list.child(
            div()
                .id("conversation-refresh")
                .role(Role::Button)
                .focusable()
                .tab_stop(true)
                .aria_label("Atualizar histórico de conversas")
                .on_click(cx.listener(|view, _event, _window, cx| {
                    view.refresh_conversation_inventory(cx);
                }))
                .px_3()
                .py_2()
                .rounded_md()
                .bg(rgb(design_tokens::SURFACE))
                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                .text_size(px(11.))
                .child("Atualizar histórico"),
        );

        match &self.conversation_inventory {
            ConversationInventory::NotConfigured => {
                conversation_list = conversation_list.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Histórico não composto neste runtime."),
                );
            }
            ConversationInventory::Loading => {
                conversation_list = conversation_list.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Carregando conversas..."),
                );
            }
            ConversationInventory::Unavailable => {
                conversation_list = conversation_list.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("O histórico local está indisponível."),
                );
            }
            ConversationInventory::Loaded(conversations) if conversations.is_empty() => {
                conversation_list = conversation_list.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Nenhuma conversa salva."),
                );
            }
            ConversationInventory::Loaded(conversations) => {
                for conversation in conversations {
                    let id = conversation.id.clone();
                    let selected = self.selected_conversation_id.as_deref() == Some(id.as_str());
                    let background = if selected {
                        design_tokens::SURFACE_ACTIVE
                    } else {
                        design_tokens::SIDEBAR
                    };
                    let select_id = id.clone();
                    conversation_list = conversation_list.child(
                        div()
                            .id(SharedString::from(format!("conversation-{id}")))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .aria_label(format!("Abrir conversa {}", conversation.title))
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.select_conversation(select_id.clone(), cx);
                            }))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .w_full()
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(background))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(conversation.title.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                                    .child(format!(
                                        "Atualizada em {}",
                                        conversation.updated_at_unix_ms
                                    )),
                            ),
                    );
                }
            }
        }

        let mut profile_panel = div()
            .id("conversation-profile-picker")
            .role(Role::Group)
            .aria_label("Seleção explícita de perfil de geração")
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE));

        profile_panel = profile_panel.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(design_tokens::SECTION_TITLE))
                .child("PERFIL OLLAMA"),
        );

        match &self.provider_profile_inventory {
            ProviderProfileInventory::Loaded(profiles) => {
                let mut ready_count = 0usize;
                for profile in profiles
                    .iter()
                    .filter(|profile| profile.status == ProviderProfileStatus::Ready)
                {
                    ready_count += 1;
                    let id = profile.profile_id.clone();
                    let selected = self.selected_profile_id.as_deref() == Some(id.as_str());
                    let select_id = id.clone();
                    profile_panel = profile_panel.child(
                        div()
                            .id(SharedString::from(format!("conversation-profile-{id}")))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .aria_label(format!(
                                "Selecionar perfil pronto {} usando {}",
                                profile.display_name, profile.model_id
                            ))
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.select_conversation_profile(select_id.clone(), cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(if selected {
                                design_tokens::SURFACE_ACTIVE
                            } else {
                                design_tokens::SIDEBAR
                            }))
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child(format!("{} — {}", profile.display_name, profile.model_id)),
                    );
                }
                if ready_count == 0 {
                    profile_panel = profile_panel.child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::TEXT_SECONDARY))
                            .child(
                                "Nenhum perfil pronto. Configure e teste um perfil em Provedores.",
                            ),
                    );
                }
            }
            ProviderProfileInventory::Loading => {
                profile_panel = profile_panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Carregando perfis..."),
                );
            }
            ProviderProfileInventory::Unavailable | ProviderProfileInventory::NotConfigured => {
                profile_panel = profile_panel.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("Perfis indisponíveis neste runtime."),
                );
            }
        }

        if let Some(selected_id) = self.selected_profile_id.as_ref() {
            profile_panel = profile_panel.child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                    .child(format!("Perfil selecionado: {selected_id}")),
            );
        }

        profile_panel = profile_panel.child(
            div()
                .id("conversation-context-policy")
                .role(Role::Group)
                .aria_label("Política de contexto da conversa")
                .flex()
                .flex_col()
                .gap_1()
                .p_3()
                .rounded_md()
                .bg(rgb(design_tokens::SIDEBAR))
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                        .child("CONTEXTO ENVIADO"),
                )
                .child(
                    div()
                        .id("conversation-context-policy-description")
                        .role(Role::Group)
                        .aria_label(
                            "Somente mensagens concluídas desta conversa são enviadas ao provider local. Outras conversas, mensagens em geração, canceladas ou com falha, anexos e arquivos ficam fora do contexto. Orçamento conservador: até 3.072 unidades de entrada, dentro de uma janela de 4.096; reserva 768 para a resposta e 256 para o template. Mensagens antigas são removidas primeiro; a mensagem mais recente não é descartada. Reduzir o texto é necessário se ela exceder o limite.",
                        )
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(
                            "Somente mensagens concluídas desta conversa são enviadas ao provider local. Outras conversas, mensagens em geração, canceladas ou com falha, anexos e arquivos ficam fora do contexto.",
                        )
                        .child(
                            "Orçamento conservador: até 3.072 unidades de entrada, dentro de uma janela de 4.096; reserva 768 para a resposta e 256 para o template. Mensagens antigas são removidas primeiro; a mensagem mais recente não é descartada. Reduzir o texto é necessário se ela exceder o limite.",
                        ),
                ),
        );

        let mut message_panel = div()
            .id("conversation-thread")
            .role(Role::Group)
            .aria_label("Mensagens da conversa selecionada")
            .flex()
            .flex_col()
            .gap_3()
            .flex_1()
            .min_w_0()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::CANVAS));

        if let Some(conversation_id) = self.selected_conversation_id.as_ref() {
            let conversation_title = match &self.conversation_inventory {
                ConversationInventory::Loaded(conversations) => conversations
                    .iter()
                    .find(|conversation| conversation.id == *conversation_id)
                    .map(|conversation| conversation.title.clone())
                    .unwrap_or_else(|| format!("ID {conversation_id}")),
                _ => format!("ID {conversation_id}"),
            };
            let mut conversation_heading = div().flex().items_center().gap_3().child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child(format!("CONVERSA {conversation_title}")),
            );
            if self.active_conversation_generation.is_none()
                && self.editing_conversation_id.is_none()
            {
                let rename_id = conversation_id.clone();
                conversation_heading = conversation_heading.child(
                    div()
                        .id("conversation-rename-request")
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label(format!("Renomear conversa {conversation_title}"))
                        .on_click(cx.listener(move |view, _event, window, cx| {
                            view.request_conversation_rename(rename_id.clone(), window, cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Renomear"),
                );
                let delete_id = conversation_id.clone();
                conversation_heading = conversation_heading.child(
                    div()
                        .id("conversation-delete-request")
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label("Solicitar exclusão permanente desta conversa")
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            view.request_conversation_deletion(delete_id.clone(), cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::WARNING))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Excluir conversa"),
                );
            }
            message_panel = message_panel.child(conversation_heading);

            if self.pending_conversation_deletion.as_deref() == Some(conversation_id.as_str()) {
                let confirm_id = conversation_id.clone();
                message_panel = message_panel.child(
                    div()
                        .id("conversation-delete-confirmation")
                        .role(Role::Group)
                        .aria_label(format!(
                            "Confirmação de exclusão permanente da conversa {conversation_title}"
                        ))
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(design_tokens::SIDEBAR))
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::WARNING))
                                .child(format!(
                                    "Excluir a conversa \"{conversation_title}\" e todas as suas mensagens?"
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(design_tokens::TEXT_SECONDARY))
                                .child(
                                    "A exclusão é permanente. Cópias em backups externos, pontos de restauração ou ferramentas de terceiros não são apagadas pela Capri.",
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .id("conversation-delete-confirm")
                                        .role(Role::Button)
                                        .focusable()
                                        .tab_stop(true)
                                        .aria_label(format!(
                                            "Confirmar exclusão permanente da conversa {conversation_title} e de todas as mensagens"
                                        ))
                                        .on_click(cx.listener(
                                            move |view, _event, _window, cx| {
                                                view.confirm_conversation_deletion(
                                                    confirm_id.clone(),
                                                    cx,
                                                );
                                            },
                                        ))
                                        .px_3()
                                        .py_2()
                                        .rounded_md()
                                        .bg(rgb(design_tokens::WARNING))
                                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                        .child("Excluir definitivamente"),
                                )
                                .child(
                                    div()
                                        .id("conversation-delete-cancel")
                                        .role(Role::Button)
                                        .focusable()
                                        .tab_stop(true)
                                        .aria_label("Cancelar exclusão da conversa")
                                        .on_click(cx.listener(|view, _event, _window, cx| {
                                            view.cancel_conversation_deletion(cx);
                                        }))
                                        .px_3()
                                        .py_2()
                                        .rounded_md()
                                        .bg(rgb(design_tokens::SURFACE))
                                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                        .child("Cancelar"),
                                ),
                        ),
                );
            }

            if self.conversation_messages.is_empty() {
                message_panel = message_panel.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child("Esta conversa ainda não possui mensagens."),
                );
            } else {
                for message in &self.conversation_messages {
                    let (speaker, accent) = match message.role {
                        ConversationMessageRole::User => ("Você", design_tokens::TEXT_PRIMARY),
                        ConversationMessageRole::Assistant => {
                            ("Capri", design_tokens::OVERVIEW_ACCENT)
                        }
                    };
                    let status = match message.status {
                        ConversationMessageStatus::Streaming => "Gerando",
                        ConversationMessageStatus::Completed => "Concluída",
                        ConversationMessageStatus::Cancelled => "Cancelada",
                        ConversationMessageStatus::Failed => "Falhou",
                    };
                    message_panel = message_panel.child(
                        div()
                            .id(SharedString::from(format!("message-{}", message.id)))
                            .role(Role::Group)
                            .aria_label(format!(
                                "Mensagem de {speaker}, sequência {}, estado {status}",
                                message.sequence
                            ))
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_3()
                            .rounded_lg()
                            .bg(rgb(design_tokens::SURFACE))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .text_color(rgb(accent))
                                            .child(speaker),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .text_color(rgb(design_tokens::CARD_META))
                                            .child(status),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(message.content.clone()),
                            ),
                    );
                }
            }
        } else {
            message_panel = message_panel.child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Crie uma conversa ou selecione uma existente para ver o histórico."),
            );
        }

        let composer_text = self.composer_text.clone();
        let composer_focus = self.composer_focus.clone();
        let composer_entity = cx.entity();
        let is_renaming_conversation = self.editing_conversation_id.is_some();
        let composer_display = if composer_text.is_empty() {
            if is_renaming_conversation {
                "Digite o novo título da conversa. Ctrl+Enter salva.".to_owned()
            } else {
                "Digite sua mensagem. Enter cria uma linha; Ctrl+Enter envia.".to_owned()
            }
        } else {
            composer_text.clone()
        };
        let mut composer = div()
            .id("conversation-composer")
            .key_context(COMPOSER_KEY_CONTEXT)
            .track_focus(&self.composer_focus)
            .tab_stop(true)
            .aria_label(if is_renaming_conversation {
                "Editor do título da conversa"
            } else {
                "Campo de mensagem da conversa"
            })
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .min_h(px(112.))
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(rgb(design_tokens::BORDER))
            .bg(rgb(design_tokens::SURFACE))
            .on_click(cx.listener(|view, _event, window, cx| {
                window.focus(&view.composer_focus, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerBackspace, window, cx| {
                view.composer_backspace(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerDelete, window, cx| {
                view.composer_delete(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerMoveLeft, window, cx| {
                view.composer_move_left(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerMoveRight, window, cx| {
                view.composer_move_right(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerSelectAll, window, cx| {
                view.composer_select_all(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerNewline, window, cx| {
                view.composer_insert_text("\n", window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerSend, window, cx| {
                view.send_conversation_message(window, cx);
            }))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(if composer_text.is_empty() {
                        design_tokens::TEXT_SECONDARY
                    } else {
                        design_tokens::TEXT_PRIMARY
                    }))
                    .child(composer_display),
            );

        composer = composer.child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, app| {
                    window.handle_input(
                        &composer_focus,
                        ElementInputHandler::new(bounds, composer_entity.clone()),
                        app,
                    );
                },
            )
            .size_full(),
        );

        let mut composer_controls = div().flex().items_center().gap_2();
        if let Some((active_id, cancellation)) = self.active_conversation_generation.as_ref() {
            let _ = active_id;
            let is_requested = cancellation.is_requested();
            composer_controls = composer_controls.child(
                div()
                    .id("conversation-cancel-generation")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label("Solicitar cancelamento da geração ativa")
                    .on_click(cx.listener(|view, _event, _window, cx| {
                        view.cancel_conversation_generation(cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::WARNING))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(if is_requested {
                        "Cancelamento solicitado"
                    } else {
                        "Cancelar geração"
                    }),
            );
        } else if is_renaming_conversation && self.conversation_rename_in_progress {
            composer_controls = composer_controls.child(
                div()
                    .id("conversation-rename-saving")
                    .role(Role::Status)
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("Salvando título..."),
            );
        } else if is_renaming_conversation {
            composer_controls = composer_controls
                .child(
                    div()
                        .id("conversation-rename-save")
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label("Salvar novo título da conversa")
                        .on_click(cx.listener(|view, _event, _window, cx| {
                            view.save_conversation_rename(cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::ACCENT))
                        .text_color(rgb(design_tokens::CANVAS))
                        .child("Salvar nome"),
                )
                .child(
                    div()
                        .id("conversation-rename-cancel")
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label("Cancelar renomeação da conversa")
                        .on_click(cx.listener(|view, _event, window, cx| {
                            view.cancel_conversation_rename(window, cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Cancelar"),
                );
        } else {
            composer_controls = composer_controls.child(
                div()
                    .id("conversation-send")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label("Enviar mensagem ao perfil selecionado")
                    .on_click(cx.listener(|view, _event, window, cx| {
                        view.send_conversation_message(window, cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::ACCENT))
                    .text_color(rgb(design_tokens::CANVAS))
                    .child("Enviar"),
            );
        }

        message_panel = message_panel.child(composer).child(composer_controls);

        if let Some(notice) = self.conversation_notice.as_ref() {
            message_panel = message_panel.child(
                div()
                    .id("conversation-notice")
                    .role(Role::Status)
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::FEEDBACK_DESCRIPTION))
                    .child(notice.clone()),
            );
        }

        div()
            .flex()
            .flex_row()
            .gap_3()
            .w_full()
            .child(conversation_list)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .flex_1()
                    .min_w_0()
                    .child(profile_panel)
                    .child(message_panel),
            )
    }

    fn choose_skill_directory(&mut self, cx: &mut Context<Self>) {
        let Some(service) = self.runtime.skill_service().cloned() else {
            self.skill_activation_notice = Some(
                "Runtime persistente de Skills indisponível; importação bloqueada.".to_owned(),
            );
            cx.notify();
            return;
        };

        self.skill_activation_notice = Some(
            "Selecione uma pasta contendo manifest.json e SKILL.md. O conteúdo será importado inativo."
                .to_owned(),
        );
        cx.notify();
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(SharedString::from("Selecionar pasta da Skill")),
        });

        cx.spawn(async move |this, cx| {
            let outcome = match receiver.await {
                Ok(Ok(Some(paths))) if paths.len() == 1 => {
                    let path = paths[0].clone();
                    let import_task = cx.background_executor().spawn(async move {
                        service
                            .import_from_directory(&path)
                            .map(|entry| entry.review.name)
                            .map_err(|error| error.to_string())
                    });
                    match import_task.await {
                        Ok(name) => Ok(format!(
                            "Skill {name} importada como inativa. Revise suas permissões antes de qualquer ativação."
                        )),
                        Err(error) => Err(format!("Importação recusada: {error}")),
                    }
                }
                Ok(Ok(Some(_))) => {
                    Err("Selecione exatamente uma pasta por importação.".to_owned())
                }
                Ok(Ok(None)) => Ok("Importação cancelada.".to_owned()),
                Ok(Err(_)) | Err(_) => {
                    Err("O seletor de pastas não conseguiu concluir a operação.".to_owned())
                }
            };

            let _ = this.update(cx, |view, cx| {
                view.skill_activation_notice = Some(match outcome {
                    Ok(message) | Err(message) => message,
                });
                cx.notify();
            });
        })
        .detach();
    }

    fn show_skill_activation_review(
        &mut self,
        skill_id: String,
        version: String,
        cx: &mut Context<Self>,
    ) {
        let Some(service) = self.runtime.skill_service() else {
            self.skill_activation_notice = Some("Runtime de Skills indisponível.".to_owned());
            cx.notify();
            return;
        };
        match service.inspect_version(&skill_id, &version) {
            Ok(entry) if entry.status == SkillStatus::ImportedInactive => {
                self.skill_approval_port.clear();
                self.pending_skill_activation_review = Some(PendingSkillActivationReview {
                    id: skill_id,
                    version,
                    review: entry.review,
                });
                self.skill_activation_notice = None;
            }
            Ok(_) => {
                self.skill_activation_notice = Some(
                    "A Skill não está mais aguardando ativação; atualize o catálogo.".to_owned(),
                );
            }
            Err(error) => {
                self.skill_activation_notice =
                    Some(format!("Não foi possível revisar a Skill: {error}"));
            }
        }
        cx.notify();
    }

    fn approve_pending_skill_activation(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = self.pending_skill_activation_review.take() else {
            return;
        };
        let Some(service) = self.runtime.skill_service().cloned() else {
            self.skill_approval_port.clear();
            self.skill_activation_notice = Some("Runtime de Skills indisponível.".to_owned());
            cx.notify();
            return;
        };
        if !self
            .skill_approval_port
            .authorize_once(pending.review.clone())
        {
            self.skill_activation_notice = Some(
                "Não foi possível registrar uma aprovação única. A Skill permanece inativa."
                    .to_owned(),
            );
            cx.notify();
            return;
        }

        self.skill_activation_notice = match service.activate_version(&pending.id, &pending.version)
        {
            Ok(()) => Some(format!(
                "A Skill {} v{} foi ativada. Cada ferramenta continua sujeita à Policy Engine.",
                pending.review.skill_id, pending.review.version
            )),
            Err(error) => Some(format!(
                "A ativação não foi concluída: {error}. A política de ferramentas permanece autoritativa."
            )),
        };
        self.skill_approval_port.clear();
        cx.notify();
    }

    fn deny_pending_skill_activation(&mut self, cx: &mut Context<Self>) {
        self.pending_skill_activation_review = None;
        self.skill_approval_port.clear();
        self.skill_activation_notice =
            Some("Ativação negada. A Skill permanece inativa.".to_owned());
        cx.notify();
    }

    fn revoke_skill(&mut self, skill_id: String, version: String, cx: &mut Context<Self>) {
        let Some(service) = self.runtime.skill_service() else {
            self.skill_activation_notice = Some("Runtime de Skills indisponível.".to_owned());
            cx.notify();
            return;
        };
        self.skill_activation_notice = match service.revoke_version(&skill_id, &version) {
            Ok(cancelled) => Some(format!(
                "Skill revogada. Novas chamadas bloqueadas; cancelamento solicitado para {cancelled} execução(ões) ativa(s)."
            )),
            Err(error) => Some(format!("Não foi possível revogar a Skill: {error}")),
        };
        self.pending_skill_activation_review = None;
        self.skill_approval_port.clear();
        cx.notify();
    }

    fn start_agent_run(&mut self, cx: &mut Context<Self>) {
        if self.agent_run_active {
            return;
        }
        if self.has_pending_agent_recovery() {
            self.agent_run_notice = Some(
                "Há uma execução recuperada pendente. Retome-a explicitamente antes de iniciar outra."
                    .to_owned(),
            );
            cx.notify();
            return;
        }
        let objective = self
            .composer_text
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if objective.is_empty() {
            self.agent_run_notice = Some("Descreva o objetivo antes de iniciar.".to_owned());
            cx.notify();
            return;
        }
        let Some(profile_id) = self.selected_profile_id.clone() else {
            self.agent_run_notice =
                Some("Selecione um perfil de provider validado na área de Conversas.".to_owned());
            cx.notify();
            return;
        };
        let permissions = if self.agent_read_conversation {
            std::collections::BTreeSet::from([ToolPermission::ReadConversation])
        } else {
            std::collections::BTreeSet::new()
        };
        let run_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .map(|duration| duration.as_millis())
            .unwrap_or_default();
        let run_id = format!("agent-run-{run_timestamp}");
        if let Err(error) =
            self.runtime
                .start_agent_run(run_id, objective, &profile_id, permissions)
        {
            let _ = self.runtime.clear_agent_permissions();
            self.agent_run_notice = Some(format!("Não foi possível iniciar a execução: {error:?}"));
            cx.notify();
            return;
        }

        self.composer_text.clear();
        self.composer_selection = 0..0;
        self.composer_marked_range = None;
        self.launch_agent_execution(cx);
    }

    fn has_pending_agent_recovery(&self) -> bool {
        self.runtime.agent_run_is_restored()
            && self
                .agent_snapshot
                .as_ref()
                .is_some_and(|snapshot| snapshot.has_unresolved_tasks())
    }

    fn cancel_agent_run(&mut self, cx: &mut Context<Self>) {
        if !self.agent_run_active {
            return;
        }
        match self.runtime.cancel_agent_run() {
            Ok(()) => {
                self.agent_run_notice = Some(
                    "Cancelamento solicitado. Workers ativos permanecerão em estado Cancelling até confirmarem o término."
                        .to_owned(),
                );
                if let Some(snapshot) = self
                    .runtime
                    .orchestration_session()
                    .and_then(|handle| handle.snapshot().ok())
                {
                    self.agent_snapshot = Some(snapshot);
                }
            }
            Err(error) => {
                self.agent_run_notice = Some(format!(
                    "Não foi possível solicitar o cancelamento: {error:?}"
                ));
            }
        }
        cx.notify();
    }

    fn resume_recovered_agent_run(
        &mut self,
        confirm_unknown_task_id: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if self.agent_run_active {
            return;
        }
        let Some(profile_id) = self.selected_profile_id.clone() else {
            self.agent_run_notice = Some(
                "Selecione o mesmo perfil de provider usado pela execução recuperada.".to_owned(),
            );
            cx.notify();
            return;
        };
        let permissions = if self.agent_read_conversation {
            std::collections::BTreeSet::from([ToolPermission::ReadConversation])
        } else {
            std::collections::BTreeSet::new()
        };
        if let Err(error) = self.runtime.resume_agent_run(&profile_id, permissions) {
            self.agent_run_notice =
                Some(format!("Não foi possível autorizar a retomada: {error:?}"));
            cx.notify();
            return;
        }
        if let Some(task_id) = confirm_unknown_task_id.as_deref()
            && let Err(error) = self
                .runtime
                .confirm_agent_task_outcome_unknown_retry_by_id(task_id)
        {
            let _ = self.runtime.clear_agent_permissions();
            self.agent_run_notice = Some(format!(
                "A repetição da tarefa {task_id} não foi autorizada: {error:?}"
            ));
            cx.notify();
            return;
        }
        self.launch_agent_execution(cx);
    }

    fn approve_recovered_agent_task(&mut self, task_id: String, cx: &mut Context<Self>) {
        match self.runtime.approve_agent_recovered_task_by_id(&task_id) {
            Ok(()) => {
                if let Some(snapshot) = self
                    .runtime
                    .orchestration_session()
                    .and_then(|handle| handle.snapshot().ok())
                {
                    self.agent_snapshot = Some(snapshot);
                }
                self.agent_run_notice = Some(format!(
                    "Aprovação humana registrada para {task_id}. Retome a execução separadamente para continuar."
                ));
            }
            Err(error) => {
                self.agent_run_notice =
                    Some(format!("A tarefa {task_id} não foi aprovada: {error:?}"));
            }
        }
        cx.notify();
    }

    fn deny_recovered_agent_task(&mut self, task_id: String, cx: &mut Context<Self>) {
        match self.runtime.deny_agent_recovered_task_by_id(&task_id) {
            Ok(()) => {
                if let Some(snapshot) = self
                    .runtime
                    .orchestration_session()
                    .and_then(|handle| handle.snapshot().ok())
                {
                    self.agent_snapshot = Some(snapshot);
                }
                self.agent_run_notice = Some(format!(
                    "Aprovação da tarefa {task_id} negada. A tarefa foi bloqueada."
                ));
            }
            Err(error) => {
                self.agent_run_notice = Some(format!(
                    "Não foi possível negar a tarefa {task_id}: {error:?}"
                ));
            }
        }
        cx.notify();
    }

    fn launch_agent_execution(&mut self, cx: &mut Context<Self>) {
        if self.runtime.agent_orchestration_runner().is_none() {
            let _ = self.runtime.clear_agent_permissions();
            self.agent_run_notice = Some("O executor de agentes não foi composto.".to_owned());
            cx.notify();
            return;
        }
        let runtime = self.runtime.clone();
        self.agent_run_active = true;
        self.agent_run_output = None;
        self.agent_run_notice =
            Some("Executando a tarefa no perfil local selecionado...".to_owned());
        cx.notify();

        let task = cx
            .background_executor()
            .spawn(async move { runtime.run_agent_tasks() });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |view, cx| {
                view.agent_run_active = false;
                let _ = view.runtime.clear_agent_permissions();
                if let Some(snapshot) = view
                    .runtime
                    .orchestration_session()
                    .and_then(|handle| handle.snapshot().ok())
                {
                    view.agent_snapshot = Some(snapshot);
                }
                match result {
                    Ok(results) if results.is_empty() => {
                        view.agent_run_notice =
                            Some("A execução terminou sem tarefas concluídas.".to_owned());
                    }
                    Ok(results) => {
                        view.agent_run_output = results.last().map(|result| result.output.clone());
                        view.agent_run_notice = Some(format!(
                            "{} tarefa(s) concluída(s); journal, checkpoint e estado da execução atualizados.",
                            results.len()
                        ));
                    }
                    Err(error) => {
                        view.agent_run_notice = Some(format!("A execução não concluiu: {error:?}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn respond_to_tool_approval(
        &mut self,
        request_id: &str,
        approved: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.tool_approval_port.respond(request_id, approved) {
            self.agent_run_notice = Some(
                "A solicitação expirou ou já foi consumida; a ferramenta não será executada."
                    .to_owned(),
            );
        } else {
            self.agent_run_notice = Some(if approved {
                "Aprovação registrada para esta chamada específica.".to_owned()
            } else {
                "Solicitação negada; a ferramenta não será executada.".to_owned()
            });
        }
        cx.notify();
    }

    fn skills_workspace(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut panel = div()
            .id("skills-catalog")
            .role(Role::Group)
            .accessibility_id("capri.skills.catalog")
            .aria_label(
                "Catálogo de Skills; conteúdo importado permanece inativo até aprovação explícita.",
            )
            .flex()
            .flex_col()
            .gap_4()
            .w_full();

        if let Some(pending) = self.pending_skill_activation_review.as_ref() {
            let review = &pending.review;
            let dependencies = if review.dependencies.is_empty() {
                "Nenhuma".to_owned()
            } else {
                review.dependencies.join(", ")
            };
            let capabilities_accessibility = review
                .capabilities
                .iter()
                .map(|capability| {
                    let permissions = capability
                        .permissions
                        .iter()
                        .map(|permission| format!("{permission:?}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!(
                        "Ferramenta: {} v{}. Nível de risco: {:?}. Permissões requeridas: {}.",
                        capability.tool_id, capability.tool_version, capability.risk, permissions
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");
            let review_accessibility_label = format!(
                "REVISÃO HUMANA OBRIGATÓRIA. Skill: {} v{}. ID: {}. Origem: {}. Autor: {}. Licença: {}. Descrição: {}. Dependências exigidas: {}. SHA-256: {}. {}",
                review.name,
                review.version,
                review.skill_id,
                review.origin,
                review.author,
                review.license,
                review.description,
                dependencies,
                review.content_hash,
                capabilities_accessibility
            );
            let mut review_panel = div()
                .id("skills-activation-review")
                .role(Role::Group)
                .accessibility_id("capri.skills.activation-review")
                .aria_label(SharedString::from(review_accessibility_label))
                .flex()
                .flex_col()
                .gap_3()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(rgb(design_tokens::WARNING))
                .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("REVISÃO HUMANA OBRIGATÓRIA"),
                )
                .child(
                    div()
                        .text_size(px(17.))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child(format!("Ativar {} v{}?", review.name, review.version)),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!(
                            "ID: {} · Origem: {}",
                            review.skill_id, review.origin
                        )),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!(
                            "Autor: {} · Licença: {}",
                            review.author, review.license
                        )),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Descrição: {}", review.description)),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Dependências exigidas: {}", dependencies)),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(design_tokens::MUTED))
                        .child(format!("SHA-256: {}", review.content_hash)),
                );

            for capability in &review.capabilities {
                let permissions = capability
                    .permissions
                    .iter()
                    .map(|permission| format!("{permission:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                review_panel = review_panel.child(
                    div()
                        .id(SharedString::from(format!(
                            "skills-review-capability-{}",
                            capability.tool_id
                        )))
                        .role(Role::Group)
                        .accessibility_id(SharedString::from(format!(
                            "capri.skills.review.{}",
                            capability.tool_id
                        )))
                        .aria_label(SharedString::from(format!(
                            "Ferramenta: {} v{}. Nível de risco: {:?}. Permissões requeridas: {}.",
                            capability.tool_id,
                            capability.tool_version,
                            capability.risk,
                            permissions
                        )))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(design_tokens::SURFACE))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                .child(format!(
                                    "Ferramenta: {} v{}",
                                    capability.tool_id, capability.tool_version
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::WARNING))
                                .child(format!("Nível de risco: {:?}", capability.risk)),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::TEXT_SECONDARY))
                                .child(format!("Permissões requeridas: {}", permissions)),
                        ),
                );
            }
            review_panel = review_panel
                .child(div().text_size(px(11.)).text_color(rgb(design_tokens::WARNING))
                    .child(review.script_execution))
                .child(div().text_size(px(11.)).text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("A aprovação ativa somente esta versão da Skill. Cada chamada continua sujeita à validação independente do ToolDispatcher e da Policy Engine."))
                .child(
                    div().flex().flex_row().gap_2()
                        .child(
                            div().id("skills-activation-approve").debug_selector(|| "skills-activation-approve".to_owned()).role(Role::Button)
                                .focusable().tab_stop(true)
                                .accessibility_id("capri.skills.approve-activation")
                                .aria_label("Aprovar ativação desta versão da Skill após revisar as permissões.")
                                .on_click(cx.listener(|view, _event, _window, cx| {
                                    view.approve_pending_skill_activation(cx);
                                }))
                                .px_3().py_2().rounded_md()
                                .bg(rgb(design_tokens::ACCENT))
                                .text_color(rgb(design_tokens::CANVAS))
                                .child("Aprovar ativação"),
                        )
                        .child(
                            div().id("skills-activation-deny").debug_selector(|| "skills-activation-deny".to_owned()).role(Role::Button)
                                .focusable().tab_stop(true)
                                .accessibility_id("capri.skills.deny-activation")
                                .aria_label("Negar ativação desta Skill.")
                                .on_click(cx.listener(|view, _event, _window, cx| {
                                    view.deny_pending_skill_activation(cx);
                                }))
                                .px_3().py_2().rounded_md()
                                .bg(rgb(design_tokens::SURFACE_ACTIVE))
                                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                .child("Negar"),
                        ),
                );
            panel = panel.child(review_panel);
        }

        if let Some(service) = self.runtime.skill_service() {
            let approval = if service.approval_available() {
                "Aprovação humana conectada. Cada versão exige revisão explícita e aprovação de uso único."
            } else {
                "Ativação bloqueada: aprovação humana não está conectada."
            };
            panel = panel.child(
                div()
                    .id("skills-security-policy")
                    .role(Role::Group)
                    .accessibility_id("capri.skills.security-policy")
                    .aria_label("Importar, listar e inspecionar não executa conteúdo. Scripts são bloqueados.")
                    .flex().flex_col().gap_2().p_4().rounded_lg()
                    .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                    .child(div().text_size(px(10.)).text_color(rgb(design_tokens::WARNING))
                        .child("IMPORTAÇÃO INATIVA · DENY BY DEFAULT"))
                    .child(div().text_size(px(13.)).text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child("Somente Markdown declarativo é aceito. Nenhum script é executado ao importar, listar ou inspecionar uma Skill."))
                    .child(div().text_size(px(12.)).text_color(rgb(design_tokens::OVERVIEW_TEXT)).child(approval)),
            );

            panel = panel.child(
                div()
                    .id("skills-import-toolbar")
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(design_tokens::TEXT_SECONDARY))
                            .child("Importação local de pacotes declarativos"),
                    )
                    .child(
                        div()
                            .id("skills-import-directory")
                            .debug_selector(|| "skills-import-directory".to_owned())
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .accessibility_id("capri.skills.import-directory")
                            .aria_label(
                                "Selecionar uma pasta local para importar uma Skill inativa.",
                            )
                            .on_click(cx.listener(|view, _event, _window, cx| {
                                view.choose_skill_directory(cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(design_tokens::ACCENT))
                            .text_color(rgb(design_tokens::CANVAS))
                            .child("Importar Skill"),
                    ),
            );

            match service.list() {
                Ok(entries) if entries.is_empty() => {
                    panel = panel.child(
                        div().id("skills-empty-state").role(Role::Group)
                            .accessibility_id("capri.skills.empty")
                            .aria_label("Nenhuma Skill importada.")
                            .p_5().rounded_lg().bg(rgb(design_tokens::SURFACE))
                            .child(div().text_size(px(16.)).text_color(rgb(design_tokens::CARD_TITLE))
                                .child("Nenhuma Skill no catálogo"))
                            .child(div().text_size(px(12.)).text_color(rgb(design_tokens::TEXT_SECONDARY))
                                .child("Nenhuma Skill importada. Use Importar Skill para selecionar uma pasta local com manifest.json e SKILL.md. A importação permanece inativa até uma aprovação explícita.")),
                    );
                }
                Ok(entries) => {
                    for entry in entries {
                        panel = panel.child(Self::render_skill_entry(&entry, cx));
                    }
                }
                Err(_) => {
                    panel = panel.child(
                        div()
                            .id("skills-catalog-error")
                            .role(Role::Group)
                            .accessibility_id("capri.skills.error")
                            .aria_label("Catálogo de Skills indisponível.")
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(design_tokens::ERROR_SURFACE))
                            .child("Não foi possível consultar o catálogo de Skills."),
                    );
                }
            }
        } else {
            panel = panel.child(
                div()
                    .id("skills-runtime-unavailable")
                    .role(Role::Group)
                    .accessibility_id("capri.skills.unavailable")
                    .aria_label(
                        "Runtime de ferramentas não configurado; Skills permanecem indisponíveis.",
                    )
                    .p_4()
                    .rounded_lg()
                    .bg(rgb(design_tokens::STATUS_SURFACE))
                    .child(
                        "Runtime de ferramentas não configurado. Nenhuma Skill pode ser ativada.",
                    ),
            );
        }

        if let Some(notice) = self.skill_activation_notice.as_ref() {
            panel = panel.child(
                div()
                    .id("skills-activation-notice")
                    .role(Role::Status)
                    .accessibility_id("capri.skills.activation-notice")
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::FEEDBACK_DESCRIPTION))
                    .child(notice.clone()),
            );
        }
        panel
    }

    fn render_skill_entry(entry: &SkillCatalogEntry, cx: &mut Context<Self>) -> impl IntoElement {
        let review = &entry.review;
        let mut card = div()
            .id(SharedString::from(format!("skill-{}", review.skill_id)))
            .role(Role::Group)
            .accessibility_id(SharedString::from(format!(
                "capri.skills.{}",
                review.skill_id
            )))
            .aria_label(SharedString::from(format!(
                "Skill {} v{}: {}",
                review.name,
                review.version,
                entry.status.label()
            )))
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(rgb(design_tokens::CARD_TITLE))
                    .child(review.name.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::CARD_META))
                    .child(format!(
                        "{} · v{} · {} · {}",
                        review.skill_id,
                        review.version,
                        review.origin,
                        entry.status.label()
                    )),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(review.description.clone()),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(format!(
                        "Autor: {} · Licença: {} · {}",
                        review.author, review.license, review.script_execution
                    )),
            );

        for capability in &review.capabilities {
            let permissions = capability
                .permissions
                .iter()
                .map(|p| format!("{p:?}"))
                .collect::<Vec<_>>()
                .join(", ");
            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child(format!(
                                "{} v{} · risco {:?}",
                                capability.tool_id, capability.tool_version, capability.risk
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(design_tokens::OVERVIEW_TEXT))
                            .child(format!("Permissões requeridas: {}", permissions)),
                    ),
            );
        }
        card = card.child(
            div()
                .text_size(px(10.))
                .text_color(rgb(design_tokens::MUTED))
                .child(format!(
                    "Integridade: {}",
                    &review.content_hash[..review.content_hash.len().min(23)]
                )),
        );

        let skill_id = review.skill_id.clone();
        let version = review.version.clone();
        match entry.status {
            SkillStatus::ImportedInactive => card.child(
                div()
                    .id(SharedString::from(format!("skills-review-{}", skill_id)))
                    .debug_selector({
                        let selector = format!("skills-review-button-{}", skill_id);
                        move || selector.clone()
                    })
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .accessibility_id(SharedString::from(format!(
                        "capri.skills.review-button.{}",
                        skill_id
                    )))
                    .aria_label(SharedString::from(format!(
                        "Revisar permissões para ativar {} v{}",
                        skill_id, version
                    )))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.show_skill_activation_review(skill_id.clone(), version.clone(), cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE_ACTIVE))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Revisar e ativar"),
            ),
            SkillStatus::Active => card.child(
                div()
                    .id(SharedString::from(format!("skills-revoke-{}", skill_id)))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .accessibility_id(SharedString::from(format!(
                        "capri.skills.revoke-button.{}",
                        skill_id
                    )))
                    .aria_label(SharedString::from(format!("Revogar Skill {}", skill_id)))
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.revoke_skill(skill_id.clone(), version.clone(), cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::WARNING))
                    .text_color(rgb(design_tokens::CANVAS))
                    .child("Revogar Skill"),
            ),
            SkillStatus::Revoked => card.child(
                div()
                    .id("skills-revoked-status")
                    .role(Role::Status)
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::MUTED))
                    .child("Skill revogada"),
            ),
        }
    }

    fn agents_workspace(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = div()
            .id("agents-runtime-workspace")
            .role(Role::Group)
            .accessibility_id("capri.agents.runtime-workspace")
            .flex()
            .flex_col()
            .gap_3()
            .w_full();
        let prompt_text = self.composer_text.clone();
        let prompt_focus = self.composer_focus.clone();
        let prompt_entity = cx.entity();
        let prompt_display = if prompt_text.is_empty() {
            "Descreva a tarefa que o agente deve executar. Ctrl+Enter inicia.".to_owned()
        } else {
            prompt_text.clone()
        };
        let mut prompt_editor = div()
            .id("agents-objective-editor")
            .key_context(COMPOSER_KEY_CONTEXT)
            .track_focus(&self.composer_focus)
            .tab_stop(true)
            .aria_label("Objetivo da tarefa do agente")
            .flex()
            .flex_col()
            .gap_2()
            .w_full()
            .min_h(px(104.))
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(rgb(design_tokens::BORDER))
            .bg(rgb(design_tokens::SURFACE))
            .on_click(cx.listener(|view, _event, window, cx| {
                window.focus(&view.composer_focus, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerBackspace, window, cx| {
                view.composer_backspace(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerDelete, window, cx| {
                view.composer_delete(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerMoveLeft, window, cx| {
                view.composer_move_left(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerMoveRight, window, cx| {
                view.composer_move_right(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerSelectAll, window, cx| {
                view.composer_select_all(window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerNewline, window, cx| {
                view.composer_insert_text("\n", window, cx);
            }))
            .on_action(cx.listener(|view, _: &ComposerSend, _window, cx| {
                view.start_agent_run(cx);
            }))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(if prompt_text.is_empty() {
                        design_tokens::TEXT_SECONDARY
                    } else {
                        design_tokens::TEXT_PRIMARY
                    }))
                    .child(prompt_display),
            );
        prompt_editor = prompt_editor.child(
            canvas(
                |_, _, _| {},
                move |bounds, _, window, app| {
                    window.handle_input(
                        &prompt_focus,
                        ElementInputHandler::new(bounds, prompt_entity.clone()),
                        app,
                    );
                },
            )
            .size_full(),
        );
        let run_label = if self.agent_run_active {
            "Execução em andamento"
        } else {
            "Iniciar tarefa"
        };
        let mut panel = panel
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child("OBJETIVO DO AGENTE"),
            )
            .child(prompt_editor)
            .child(
                div()
                    .id("agents-read-conversation-permission")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .accessibility_id("capri.agents.permission.read-conversation")
                    .on_click(cx.listener(|view, _event, _window, cx| {
                        view.agent_read_conversation = !view.agent_read_conversation;
                        cx.notify();
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(if self.agent_read_conversation {
                        design_tokens::SURFACE_ACTIVE
                    } else {
                        design_tokens::SURFACE
                    }))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child(if self.agent_read_conversation {
                        "Permissão concedida: ler conteúdo de conversa local"
                    } else {
                        "Sem permissões de ferramentas (recomendado)"
                    }),
            );
        if self.agent_run_active {
            panel = panel.child(
                div()
                    .id("agents-run-cancel")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .accessibility_id("capri.agents.cancel-run")
                    .on_click(cx.listener(|view, _event, _window, cx| {
                        view.cancel_agent_run(cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::WARNING))
                    .text_color(rgb(design_tokens::CANVAS))
                    .child("Cancelar execução"),
            );
        }
        if self.has_pending_agent_recovery() {
            let waiting_approval_tasks = self
                .agent_snapshot
                .as_ref()
                .map(|snapshot| snapshot.waiting_approval_task_ids())
                .unwrap_or_default();
            if !waiting_approval_tasks.is_empty() {
                panel = panel.child(Self::info_card(
                    "DECISÃO HUMANA PENDENTE",
                    "Aprovação por tarefa",
                    "Retomar a execução não aprova tarefas pendentes. Cada tarefa precisa de uma decisão humana específica antes de poder continuar.",
                    design_tokens::WARNING,
                ));
                for task_id in waiting_approval_tasks {
                    let approved_task_id = task_id.clone();
                    let denied_task_id = task_id.clone();
                    let mut decisions = div()
                        .id(format!("agents-run-recovered-approval-actions-{task_id}"))
                        .flex()
                        .gap_2();
                    decisions = decisions.child(
                        div()
                            .id(format!("agents-run-approve-recovered-{task_id}"))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .accessibility_id(format!(
                                "capri.agents.approve-recovered-task.{task_id}"
                            ))
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.approve_recovered_agent_task(approved_task_id.clone(), cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(design_tokens::WARNING))
                            .text_color(rgb(design_tokens::CANVAS))
                            .child(format!("Aprovar: {task_id}")),
                    );
                    decisions = decisions.child(
                        div()
                            .id(format!("agents-run-deny-recovered-{task_id}"))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .accessibility_id(format!("capri.agents.deny-recovered-task.{task_id}"))
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.deny_recovered_agent_task(denied_task_id.clone(), cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(design_tokens::SURFACE))
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child(format!("Negar: {task_id}")),
                    );
                    panel = panel.child(decisions);
                }
            }
            let outcome_unknown_tasks = self
                .agent_snapshot
                .as_ref()
                .map(|snapshot| snapshot.outcome_unknown_task_ids())
                .unwrap_or_default();
            if !outcome_unknown_tasks.is_empty() {
                panel = panel.child(Self::info_card(
                    "RECUPERAÇÃO",
                    "Efeito incerto",
                    "Cada repetição exige confirmação individual. Verifique o sistema de destino: repetir uma tarefa pode duplicar o efeito já produzido.",
                    design_tokens::WARNING,
                ));
                for task_id in outcome_unknown_tasks {
                    let retry_task_id = task_id.clone();
                    panel = panel.child(
                        div()
                            .id(format!("agents-run-confirm-unknown-retry-{task_id}"))
                            .role(Role::Button)
                            .focusable()
                            .tab_stop(true)
                            .accessibility_id(format!(
                                "capri.agents.confirm-unknown-retry.{task_id}"
                            ))
                            .on_click(cx.listener(move |view, _event, _window, cx| {
                                view.resume_recovered_agent_run(Some(retry_task_id.clone()), cx);
                            }))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(rgb(design_tokens::WARNING))
                            .text_color(rgb(design_tokens::CANVAS))
                            .child(format!("Confirmar repetição: {task_id}")),
                    );
                }
            } else {
                panel = panel.child(
                    div()
                        .id("agents-run-resume")
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .accessibility_id("capri.agents.resume-recovered-run")
                        .on_click(cx.listener(|view, _event, _window, cx| {
                            view.resume_recovered_agent_run(None, cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::ACCENT))
                        .text_color(rgb(design_tokens::CANVAS))
                        .child("Retomar execução recuperada"),
                );
            }
        } else {
            panel = panel.child(
                div()
                    .id("agents-run-start")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .accessibility_id("capri.agents.start-run")
                    .on_click(cx.listener(|view, _event, _window, cx| {
                        view.start_agent_run(cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::ACCENT))
                    .text_color(rgb(design_tokens::CANVAS))
                    .child(run_label),
            );
        }
        if let Some(notice) = self.agent_run_notice.as_ref() {
            panel = panel.child(Self::info_card(
                "EXECUÇÃO",
                if self.agent_run_active {
                    "Ativa"
                } else {
                    "Estado"
                },
                notice.clone(),
                design_tokens::ACCENT,
            ));
        }
        if let Some(output) = self.agent_run_output.as_ref() {
            panel = panel.child(
                div()
                    .id("agents-run-output")
                    .role(Role::Group)
                    .accessibility_id("capri.agents.run-output")
                    .p_3()
                    .rounded_lg()
                    .bg(rgb(design_tokens::SURFACE))
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                            .child("RESULTADO DO AGENTE"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(design_tokens::TEXT_PRIMARY))
                            .child(output.clone()),
                    ),
            );
        }
        for request in &self.pending_tool_approvals {
            let id = request.id.clone();
            let deny_id = id.clone();
            let mut decisions = div().flex().gap_2();
            if request.input_preview_complete {
                let approve_id = id.clone();
                decisions = decisions.child(
                    div()
                        .id(SharedString::from(format!(
                            "agents-approval-allow-{approve_id}"
                        )))
                        .role(Role::Button)
                        .focusable()
                        .tab_stop(true)
                        .aria_label("Aprovar esta chamada de ferramenta")
                        .on_click(cx.listener(move |view, _event, _window, cx| {
                            view.respond_to_tool_approval(&approve_id, true, cx);
                        }))
                        .px_3()
                        .py_2()
                        .rounded_md()
                        .bg(rgb(design_tokens::ACCENT))
                        .text_color(rgb(design_tokens::CANVAS))
                        .child("Aprovar chamada"),
                );
            }
            decisions = decisions.child(
                div()
                    .id(SharedString::from(format!(
                        "agents-approval-deny-{deny_id}"
                    )))
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label("Negar esta chamada de ferramenta")
                    .on_click(cx.listener(move |view, _event, _window, cx| {
                        view.respond_to_tool_approval(&deny_id, false, cx);
                    }))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::SURFACE))
                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                    .child("Negar"),
            );

            let mut approval_card = div()
                .id(SharedString::from(format!("agents-approval-{id}")))
                .role(Role::Group)
                .accessibility_id(SharedString::from(format!("capri.agents.approval.{id}")))
                .flex()
                .flex_col()
                .gap_2()
                .p_3()
                .rounded_lg()
                .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("APROVAÇÃO HUMANA OBRIGATÓRIA"),
                )
                .child(
                    div()
                        .text_size(px(13.))
                        .text_color(rgb(design_tokens::TEXT_PRIMARY))
                        .child(format!(
                            "{} v{} · risco {}",
                            request.tool_id, request.version, request.risk
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(request.description.clone()),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Permissões: {}", request.permissions.join(", "))),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!(
                            "Alvo: {}",
                            request.target.as_deref().unwrap_or("não especificado")
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::TEXT_SECONDARY))
                        .child(format!("Entrada: {}", request.input_summary)),
                );
            if !request.input_preview_complete {
                approval_card = approval_card.child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(design_tokens::WARNING))
                        .child("Prévia incompleta ou com campos sensíveis ocultos. A aprovação foi desabilitada; negue esta solicitação."),
                );
            }
            panel = panel.child(approval_card.child(decisions));
        }
        panel = panel.child(
            div()
                .id("agents-refresh-status")
                .role(Role::Button)
                .focusable()
                .tab_stop(true)
                .accessibility_id("capri.agents.refresh-status")
                .aria_label("Atualizar o snapshot do runtime de orquestração.")
                .on_click(cx.listener(|_view, _event, _window, cx| {
                    cx.notify();
                }))
                .px_3()
                .py_2()
                .rounded_md()
                .bg(rgb(design_tokens::SURFACE_ACTIVE))
                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                .child("Atualizar estado"),
        );

        let Some(session) = self.runtime.orchestration_session() else {
            return panel.child(Self::info_card(
                "RUNTIME DE ORQUESTRAÇÃO",
                "Aguardando tarefa",
                "A sessão persistente será criada quando você iniciar um objetivo com um perfil Ollama validado.",
                design_tokens::WARNING,
            ));
        };

        match session.snapshot() {
            Ok(snapshot) => {
                let progress = snapshot.progress;
                panel = panel
                    .child(
                        div()
                            .id("agents-run-summary")
                            .role(Role::Group)
                            .accessibility_id("capri.agents.run-summary")
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                                    .child("SESSÃO ATIVA"),
                            )
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(format!("Run {}", snapshot.run_id)),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(design_tokens::OVERVIEW_TEXT))
                                    .child(format!(
                                        "Resultado: {:?} · eventos persistidos: {}",
                                        progress.outcome, progress.last_event_sequence
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_3()
                            .child(Self::info_card(
                                "TAREFAS",
                                format!("{}/{}", progress.succeeded, progress.total),
                                format!(
                                    "{} prontas · {} em execução · {} bloqueadas",
                                    progress.ready, progress.running, progress.blocked
                                ),
                                design_tokens::ACCENT,
                            ))
                            .child(Self::info_card(
                                "APROVAÇÃO HUMANA",
                                progress.waiting_approval.to_string(),
                                "Solicitações sensíveis aparecem nesta tela e aguardam sua decisão explícita.",
                                design_tokens::WARNING,
                            ))
                            .child(Self::info_card(
                                "TOKENS DE MODELO",
                                format!("{}/{}", progress.model_tokens_used, progress.model_tokens_limit),
                                format!("{} tentativa(s) contabilizada(s).", progress.total_attempts),
                                design_tokens::NEUTRAL_ACCENT,
                            )),
                    );

                for task in snapshot.task_states {
                    panel = panel.child(
                        div()
                            .id(SharedString::from(format!(
                                "agents-task-{}",
                                task.task_id.as_str()
                            )))
                            .role(Role::Status)
                            .accessibility_id(SharedString::from(format!(
                                "capri.agents.task.{}",
                                task.task_id.as_str()
                            )))
                            .flex()
                            .items_center()
                            .justify_between()
                            .p_3()
                            .rounded_md()
                            .bg(rgb(design_tokens::SURFACE))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                    .child(task.task_id.as_str().to_owned()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                                    .child(format!("{:?}", task.state)),
                            ),
                    );
                }
                panel
            }
            Err(OrchestrationSessionHandleFailure::Busy) => panel.child(Self::info_card(
                "RUNTIME DE ORQUESTRAÇÃO",
                "Ocupado",
                "A sessão está atualizando seu estado durável. A renderização não bloqueou a interface nem inferiu um estado.",
                design_tokens::WARNING,
            )),
            Err(OrchestrationSessionHandleFailure::Unavailable) => panel.child(Self::info_card(
                "RUNTIME DE ORQUESTRAÇÃO",
                "Indisponível",
                "Não foi possível obter um snapshot consistente da sessão.",
                design_tokens::ERROR,
            )),
        }
    }

    fn launch_isolated_browser_from_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let initial_url = self.browser_address_editor.read(cx).text.trim().to_owned();
        if initial_url.is_empty() {
            self.browser_notice =
                Some("Informe uma URL HTTPS completa antes de abrir o navegador.".to_owned());
            cx.notify();
            return;
        }

        #[cfg(windows)]
        {
            let result = self
                .runtime
                .browser_launch_service()
                .ok_or(BrowserLaunchFailure::NotConfigured)
                .and_then(|service| service.launch_isolated_session(&initial_url));
            self.browser_notice = match result {
                Ok(()) => Some(
                    "Solicitação enviada. A sessão abrirá em janela própria, com perfil privado e isolado."
                        .to_owned(),
                ),
                Err(error) => Some(format!(
                    "Não foi possível iniciar a sessão isolada: {error:?}."
                )),
            };
            if result.is_ok() {
                let focus = self.browser_address_editor.read(cx).focus.clone();
                self.browser_address_editor.update(cx, |editor, cx| {
                    editor.text.clear();
                    editor.selection = 0..0;
                    editor.marked_range = None;
                    cx.notify();
                });
                window.notify_text_input_changed(&focus);
            }
        }

        #[cfg(not(windows))]
        {
            self.browser_notice =
                Some("O navegador isolado está disponível somente no build Windows.".to_owned());
        }

        cx.notify();
    }

    fn browser_workspace(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let browser_text = self.browser_address_editor.read(cx).text.clone();
        let browser_focus = self.browser_address_editor.read(cx).focus.clone();
        let browser_focus_for_click = browser_focus.clone();
        let browser_entity = self.browser_address_editor.clone();
        let displayed_address = if browser_text.is_empty() {
            "https://exemplo.com".to_owned()
        } else {
            browser_text.clone()
        };
        let notice = self.browser_notice.clone().unwrap_or_else(|| {
            "A sessão usa um diretório próprio com ACL privada. Cookies pessoais, SSO, extensões, downloads, pop-ups e permissões de sites não são reutilizados."
                .to_owned()
        });

        div()
            .id("mcp-isolated-browser-panel")
            .accessibility_id("capri.browser.isolated-panel")
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .rounded_lg()
            .bg(rgb(design_tokens::SURFACE))
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(rgb(design_tokens::PAGE_EYEBROW))
                    .child("NAVEGAÇÃO WEB"),
            )
            .child(
                div()
                    .text_size(px(16.))
                    .text_color(rgb(design_tokens::CARD_TITLE))
                    .child("Navegador isolado"),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(
                        "Abre uma janela WebView2 separada da Capri. Somente HTTPS; novas origens exigem navegação iniciada pelo usuário e redirecionamentos para origens não aprovadas são bloqueados.",
                    ),
            )
            .child(
                div()
                    .id("browser-address-input")
                    .key_context(COMPOSER_KEY_CONTEXT)
                    .track_focus(&browser_focus)
                    .tab_stop(true)
                    .aria_label("Endereço HTTPS para abrir no navegador isolado")
                    .flex()
                    .w_full()
                    .min_h(px(48.))
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(rgb(design_tokens::BORDER))
                    .bg(rgb(design_tokens::CANVAS))
                    .on_click(cx.listener(move |_view, _event, window, cx| {
                        window.focus(&browser_focus_for_click, cx);
                    }))
                    .on_action(cx.listener(|view, _: &ComposerBackspace, window, cx| {
                        view.browser_address_editor.update(cx, |editor, cx| {
                            editor.backspace(window, cx);
                        });
                    }))
                    .on_action(cx.listener(|view, _: &ComposerDelete, window, cx| {
                        view.browser_address_editor.update(cx, |editor, cx| {
                            editor.delete(window, cx);
                        });
                    }))
                    .on_action(cx.listener(|view, _: &ComposerMoveLeft, window, cx| {
                        view.browser_address_editor.update(cx, |editor, cx| {
                            editor.move_left(window, cx);
                        });
                    }))
                    .on_action(cx.listener(|view, _: &ComposerMoveRight, window, cx| {
                        view.browser_address_editor.update(cx, |editor, cx| {
                            editor.move_right(window, cx);
                        });
                    }))
                    .on_action(cx.listener(|view, _: &ComposerSelectAll, window, cx| {
                        view.browser_address_editor.update(cx, |editor, cx| {
                            editor.select_all(window, cx);
                        });
                    }))
                    .on_action(cx.listener(|view, _: &ComposerNewline, window, cx| {
                        view.launch_isolated_browser_from_input(window, cx);
                    }))
                    .on_action(cx.listener(|view, _: &ComposerSend, window, cx| {
                        view.launch_isolated_browser_from_input(window, cx);
                    }))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(rgb(if browser_text.is_empty() {
                                design_tokens::TEXT_SECONDARY
                            } else {
                                design_tokens::TEXT_PRIMARY
                            }))
                            .child(displayed_address),
                    )
                    .child(canvas(
                        |_, _, _| {},
                        move |bounds, _, window, app| {
                            window.handle_input(
                                &browser_focus,
                                ElementInputHandler::new(bounds, browser_entity.clone()),
                                app,
                            );
                        },
                    ).size_full()),
            )
            .child(
                div()
                    .id("browser-open-session")
                    .accessibility_id("capri.browser.open-isolated-session")
                    .role(Role::Button)
                    .focusable()
                    .tab_stop(true)
                    .aria_label("Abrir navegador em perfil isolado")
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(design_tokens::ACCENT))
                    .text_color(rgb(design_tokens::CANVAS))
                    .on_click(cx.listener(|view, _event, window, cx| {
                        view.launch_isolated_browser_from_input(window, cx);
                    }))
                    .child("Abrir sessão isolada"),
            )
            .child(
                div()
                    .id("browser-isolated-status")
                    .role(Role::Status)
                    .accessibility_id("capri.browser.isolated-status")
                    .text_size(px(11.))
                    .text_color(rgb(design_tokens::TEXT_SECONDARY))
                    .child(notice),
            )
    }

    fn render_content(&mut self, cx: &mut Context<Self>) -> Div {
        let mut page = div().flex().flex_col().gap_6().w_full();

        if self.active_route == AppRoute::Overview {
            page = page
                .child(Self::page_heading(
                    "SEU ESPAÇO DE TRABALHO",
                    "IA com clareza e controle.",
                    "Uma interface local para organizar capacidades, acompanhar operações e manter você no comando.",
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_5()
                        .rounded_lg()
                        .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                                .child("FUNDAÇÃO DO DESKTOP"),
                        )
                        .child(
                            div()
                                .text_size(px(15.))
                                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                .child("A estrutura principal da Capri está sendo construída."),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::OVERVIEW_TEXT))
                                .child("As áreas futuras aparecem na navegação, mas continuam indisponíveis até suas missões implementarem e validarem cada capacidade."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .w_full()
                        .gap_4()
                        .child(Self::info_card(
                            "APLICAÇÃO",
                            "Shell desktop",
                            "Navegação e composição visual em desenvolvimento na M0006.",
                            design_tokens::ACCENT,
                        ))
                        .child(Self::info_card(
                            "INTEGRAÇÕES",
                            "Desligadas",
                            "Nenhum provedor ou serviço externo foi conectado.",
                            design_tokens::WARNING,
                        ))
                        .child(Self::info_card(
                            "AUTORIZAÇÕES",
                            "Sem ações",
                            "Nenhuma ferramenta ou ação externa está habilitada nesta etapa.",
                            design_tokens::NEUTRAL_ACCENT,
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::SECTION_TITLE))
                                .child("PRÓXIMAS ÁREAS"),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::SECTION_DESCRIPTION))
                                .child("Provedores, conversas, ferramentas e automações serão liberados por missões independentes, com validações próprias."),
                        ),
                );
        } else if self.active_route == AppRoute::Providers {
            page = page
                .child(Self::page_heading(
                    "INTEGRAÇÕES",
                    "Provedores",
                    "Configure e acompanhe provedores somente depois que o contrato e as credenciais estiverem aprovados.",
                ))
                .child(
                    div()
                        .id("providers-empty-state")
                        .role(Role::Group)
                        .accessibility_id("capri.providers.empty")
                        .aria_label("Nenhum perfil Ollama configurado")
                        .aria_description("DEC-013 aprova Ollama local como provider inicial da Capri 1.0. Modelos instalados são descobertos sob demanda; nenhum modelo fixo é definido globalmente. A seleção e a troca são feitas por perfil. Capabilities não declaradas permanecem Unknown. O teste local não envia mensagens nem ativa perfis. Outros providers e persistência de credenciais para providers autenticados permanecem fora desta aprovação.")
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_5()
                        .rounded_lg()
                        .bg(rgb(design_tokens::OVERVIEW_SURFACE))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                                .child("NENHUM PERFIL OLLAMA CONFIGURADO"),
                        )
                        .child(
                            div()
                                .text_size(px(17.))
                                .text_color(rgb(design_tokens::TEXT_PRIMARY))
                                .child("Ollama local é o provider inicial aprovado; os modelos instalados são descobertos dinamicamente."),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::OVERVIEW_TEXT))
                                .child("Não há um modelo único fixado: o usuário seleciona entre os modelos retornados pela instalação local e pode alterar o modelo do perfil. Cada capability só é apresentada quando declarada pelo provider; os demais estados permanecem Unknown."),
                        ),
                )
                .child(self.provider_model_discovery_panel(cx))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .w_full()
                        .gap_4()
                        .child(
                            div()
                                .id("providers-catalog-status")
                                .role(Role::Group)
                                .accessibility_id("capri.providers.catalog-status")
                                .aria_label(
                                    "DEC-013: Ollama local aprovado; modelos dinâmicos; capabilities dependem de evidência.",
                                )
                                .child(Self::info_card(
                                    "PROVIDER INICIAL",
                                    "Ollama local aprovado",
                                    "Modelos instalados são candidatos dinâmicos. O servidor e a identidade de cada modelo são verificados na descoberta; capabilities não são presumidas.",
                                    design_tokens::WARNING,
                                )),
                        )
                        .child(
                            div()
                                .id("providers-credential-store-status")
                                .role(Role::Group)
                                .accessibility_id("capri.providers.credential-store-status")
                                .aria_label(
                                    "Windows Credential Manager não configurado; a política de persistência aguarda decisão explícita.",
                                )
                                .child(Self::info_card(
                                    "COFRE DE CREDENCIAIS",
                                    "Não configurado",
                                    "O escopo de persistência do Windows Credential Manager ainda não foi escolhido. Nenhuma credencial foi armazenada.",
                                    design_tokens::NEUTRAL_ACCENT,
                                )),
                        )
                        .child({
                            let (title, description, accessible, accent) =
                                match self.runtime.provider_profile_storage_status() {
                                    ProviderProfileStorageStatus::Ready => (
                                        "Inicializado",
                                        "O SQLite local foi aberto após auditoria do diretório e das ACLs. Criação de perfil pendente, listagem, desativação e remoção estão disponíveis; edição, ativação e persistência de evidências ainda não.",
                                        "Armazenamento local de perfis inicializado; operações sobre perfis pendentes disponíveis.",
                                        design_tokens::NEUTRAL_ACCENT,
                                    ),
                                    ProviderProfileStorageStatus::Unavailable => (
                                        "Indisponível",
                                        "O caminho, a ACL ou o banco não passou na verificação. Nenhum diretório alternativo ou armazenamento em texto puro será usado.",
                                        "Armazenamento local indisponível; nenhum fallback foi ativado.",
                                        design_tokens::WARNING,
                                    ),
                                    ProviderProfileStorageStatus::NotConfigured => (
                                        "Não composto",
                                        "O runtime ainda não recebeu um repositório local de perfis.",
                                        "Armazenamento local de perfis não composto.",
                                        design_tokens::NEUTRAL_ACCENT,
                                    ),
                                };
                            div()
                                .id("providers-profile-storage-status")
                                .role(Role::Group)
                                .accessibility_id("capri.providers.profile-storage-status")
                                .aria_label(accessible)
                                .child(Self::info_card(
                                    "ARMAZENAMENTO LOCAL DE PERFIS",
                                    title,
                                    description,
                                    accent,
                                ))
                        })
                        .child(
                            div()
                                .id("providers-connection-test-status")
                                .role(Role::Group)
                                .accessibility_id("capri.providers.connection-test-status")
                                .aria_label("Teste de conexão local disponível sob demanda; não envia mensagens nem ativa perfis.")
                                .child(Self::info_card(
                                    "TESTE DE CONEXÃO",
                                    "Disponível sob demanda",
                                    "O teste local consulta versão e identidade do modelo sem enviar mensagens. O resultado não é persistido e não ativa o perfil.",
                                    design_tokens::WARNING,
                                )),
                        ),
                )
                .child(self.provider_profile_inventory_panel(cx))
                .child(Self::render_feedback(ViewState::Empty));
        } else if self.active_route == AppRoute::McpServers {
            page = page
                .child(Self::page_heading(
                    "INTEGRAÇÕES",
                    "Servidores MCP",
                    "Gerencie o inventário local, inspecione ferramentas remotas como dados não confiáveis e registre revisões humanas. Revogação é permanente; revisão não habilita execução.",
                ))
                .child(self.mcp_server_inventory_panel(cx))
                .child(self.browser_workspace(cx))
                .child(Self::render_feedback(ViewState::Empty));
        } else if self.active_route == AppRoute::Agents {
            page = page
                .child(Self::page_heading(
                    "ORQUESTRAÇÃO",
                    "Agentes",
                    "Progresso observado diretamente da sessão do orquestrador. A tela não dispara tarefas nem presume aprovações.",
                ))
                .child(self.agents_workspace(cx));
        } else if self.active_route == AppRoute::Skills {
            page = page
                .child(Self::page_heading(
                    "CAPACIDADES DECLARATIVAS",
                    "Skills",
                    "Inspecione origem, manifesto, risco e permissões antes de ativar.",
                ))
                .child(self.skills_workspace(cx));
        } else if self.active_route == AppRoute::Conversations {
            page = page
                .child(Self::page_heading(
                    "WORKSPACE",
                    "Conversas",
                    "Histórico local, contexto explícito e geração vinculada ao perfil selecionado.",
                ))
                .child(self.conversation_workspace(cx));
        } else {
            let mission = self.active_route.owner_mission().unwrap_or("M0006");
            page = page
                .child(Self::page_heading(
                    "ÁREA PLANEJADA",
                    self.active_route.label(),
                    self.active_route.description(),
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .p_4()
                        .rounded_lg()
                        .bg(rgb(design_tokens::STATUS_SURFACE))
                        .child(
                            div()
                                .text_size(px(10.))
                                .text_color(rgb(design_tokens::OVERVIEW_ACCENT))
                                .child(format!("RESPONSABILIDADE: {mission}")),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(rgb(design_tokens::PLANNED_DESCRIPTION))
                                .child("Esta rota faz parte da estrutura de navegação, mas ainda não representa uma funcionalidade disponível."),
                        ),
                )
                .child(Self::render_feedback(self.view_state));
        }

        page
    }
}

impl EntityInputHandler for CapriRootView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range_utf8 = self.composer_replacement_range(Some(range));
        *adjusted_range = Some(utf8_range_to_utf16(&self.composer_text, &range_utf8));
        self.composer_text.get(range_utf8).map(str::to_owned)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: utf8_range_to_utf16(&self.composer_text, &self.composer_selection),
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.composer_marked_range
            .as_ref()
            .map(|range| utf8_range_to_utf16(&self.composer_text, range))
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.composer_marked_range = None;
        cx.notify();
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.composer_selection = utf16_range_to_utf8(&self.composer_text, &range_utf16);
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf8_offset_to_utf16(
            &self.composer_text,
            self.composer_text.len(),
        ))
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replacement = self.composer_replacement_range(range);
        let start = replacement.start;
        self.composer_text.replace_range(replacement, text);
        let cursor = start + text.len();
        self.composer_selection = cursor..cursor;
        self.composer_marked_range = None;
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let replacement = self.composer_replacement_range(range);
        let start = replacement.start;
        self.composer_text.replace_range(replacement, new_text);
        let end = start + new_text.len();
        self.composer_marked_range = Some(start..end);
        self.composer_selection = match new_selected_range {
            Some(selection) => {
                let selection_utf8 = utf16_range_to_utf8(new_text, &selection);
                let selection_start = start + selection_utf8.start;
                let selection_end = start + selection_utf8.end;
                selection_start..selection_end
            }
            None => end..end,
        };
        window.notify_text_input_changed(&self.composer_focus);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf8_offset_to_utf16(
            &self.composer_text,
            self.composer_text.len(),
        ))
    }
}

impl Render for CapriRootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("capri-root")
            .role(Role::Application)
            .accessibility_id("capri.application")
            .aria_label("Capri")
            .size_full()
            .flex()
            .bg(rgb(design_tokens::CANVAS))
            .on_action(cx.listener(|view, _: &FocusNext, window, cx| {
                window.focus_next(cx);
                view.reveal_focused_route(window);
                cx.notify();
            }))
            .on_action(cx.listener(|view, _: &FocusPrevious, window, cx| {
                window.focus_prev(cx);
                view.reveal_focused_route(window);
                cx.notify();
            }))
            .on_action(cx.listener(|view, _: &ActivateFocusedRoute, window, cx| {
                view.activate_focused_route(window, cx);
            }))
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(self.top_bar())
                    .child(
                        div()
                            .id("main-content")
                            .debug_selector(|| "main-content".to_string())
                            .role(Role::Main)
                            .accessibility_id("capri.main")
                            .aria_label("Conteúdo principal")
                            .track_focus(&self.content_focus)
                            .tab_stop(true)
                            .focus_visible(|style| {
                                style
                                    .border_2()
                                    .border_color(rgb(design_tokens::FOCUS_RING))
                            })
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.content_scroll)
                            .p_8()
                            .child(self.render_content(cx)),
                    ),
            )
    }
}

fn bind_shell_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
        KeyBinding::new("enter", ActivateFocusedRoute, Some(NAVIGATION_KEY_CONTEXT)),
        KeyBinding::new("space", ActivateFocusedRoute, Some(NAVIGATION_KEY_CONTEXT)),
        KeyBinding::new("backspace", ComposerBackspace, Some(COMPOSER_KEY_CONTEXT)),
        KeyBinding::new("delete", ComposerDelete, Some(COMPOSER_KEY_CONTEXT)),
        KeyBinding::new("left", ComposerMoveLeft, Some(COMPOSER_KEY_CONTEXT)),
        KeyBinding::new("right", ComposerMoveRight, Some(COMPOSER_KEY_CONTEXT)),
        KeyBinding::new("ctrl-a", ComposerSelectAll, Some(COMPOSER_KEY_CONTEXT)),
        KeyBinding::new("enter", ComposerNewline, Some(COMPOSER_KEY_CONTEXT)),
        KeyBinding::new("ctrl-enter", ComposerSend, Some(COMPOSER_KEY_CONTEXT)),
    ]);
}

/// Inicia a aplicação usando o runtime já composto pelo ponto de entrada do desktop.
pub fn run(runtime: ApplicationRuntime) {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            bind_shell_keys(cx);

            let runtime = runtime.clone();
            #[cfg(feature = "ci-skill-review-smoke")]
            let initial_size = if std::env::var_os("CAPRI_CI_SKILL_REVIEW_SMOKE").is_some() {
                size(px(1600.0), px(1000.0))
            } else {
                size(px(1200.0), px(800.0))
            };
            #[cfg(not(feature = "ci-skill-review-smoke"))]
            let initial_size = size(px(1200.0), px(800.0));
            let initial_bounds = Bounds::centered(None, initial_size, cx);
            let window_options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(initial_bounds)),
                window_min_size: Some(size(
                    px(design_tokens::WINDOW_MIN_WIDTH),
                    px(design_tokens::WINDOW_MIN_HEIGHT),
                )),
                titlebar: Some(TitlebarOptions {
                    title: Some("Capri".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            cx.open_window(window_options, move |window, cx| {
                cx.new(|cx| {
                    let view = CapriRootView::new(runtime, cx);
                    window.focus(&view.navigation_focus[0], cx);
                    view
                })
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod provider_lifecycle_integration_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestApp, TestAppContext, VisualTestContext};
    use std::collections::HashSet;

    fn sample_skill_review() -> SkillActivationReview {
        SkillActivationReview {
            skill_id: "document-summary".to_owned(),
            version: "1.0.0".to_owned(),
            name: "Document Summary".to_owned(),
            description: "Summarizes selected documents.".to_owned(),
            author: "Capri".to_owned(),
            license: "MIT".to_owned(),
            origin: "Importação local".to_owned(),
            content_hash: format!("sha256:{}", "a".repeat(64)),
            capabilities: Vec::new(),
            dependencies: Vec::new(),
            script_execution: "Bloqueada: Skills 1.0 aceitam apenas Markdown declarativo.",
        }
    }

    #[test]
    fn ui_skill_approval_is_exact_one_time_and_fails_closed() {
        let port = UiSkillApprovalPort::default();
        let review = sample_skill_review();
        assert_eq!(
            port.request_activation(&review),
            Err(SkillServiceFailure::ApprovalUnavailable)
        );
        assert!(port.authorize_once(review.clone()));
        assert_eq!(
            port.request_activation(&review),
            Ok(SkillApprovalDecision::Approved)
        );
        assert_eq!(
            port.request_activation(&review),
            Err(SkillServiceFailure::ApprovalUnavailable)
        );

        assert!(port.authorize_once(review.clone()));
        let mut changed = review.clone();
        changed.content_hash = format!("sha256:{}", "b".repeat(64));
        assert_eq!(
            port.request_activation(&changed),
            Err(SkillServiceFailure::ApprovalDenied)
        );
        assert_eq!(
            port.request_activation(&review),
            Err(SkillServiceFailure::ApprovalUnavailable)
        );
    }

    #[gpui::test]
    fn skills_activation_review_and_approval_are_reachable_through_real_ui_clicks(
        cx: &mut TestAppContext,
    ) {
        let runtime = capri_application::test_support::runtime_with_reviewable_skill();
        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        // The Skills workspace places review actions below several catalog sections.
        // Make the test viewport tall enough that simulated clicks target visible controls.
        cx.simulate_resize(size(px(1600.0), px(1800.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();

        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::Skills;
            window.refresh();
        });
        cx.run_until_parked();

        let status_before_review = view.read_with(cx, |view, _cx| {
            view.runtime
                .skill_service()
                .expect("Skill service should remain connected")
                .inspect_version("document-summary", "1.0.0")
                .expect("imported Skill should remain catalogued")
                .status
        });
        assert_eq!(status_before_review, SkillStatus::ImportedInactive);

        let initial_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose the Skills catalog");
        assert!(initial_tree.contains("Document Summary"));
        assert!(
            cx.debug_bounds("skills-import-directory").is_some(),
            "the visible import control should be rendered and clickable"
        );
        assert!(!initial_tree.contains("REVISÃO HUMANA OBRIGATÓRIA"));

        let review_button = cx
            .debug_bounds("skills-review-button-document-summary")
            .expect("rendered inactive Skill should expose its review button");
        cx.simulate_click(review_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let review_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should render the actual activation review");
        assert!(review_tree.contains("REVISÃO HUMANA OBRIGATÓRIA"));
        assert!(review_tree.contains("text-metrics v1.0.0"));
        assert!(review_tree.contains("Nível de risco: ReadOnly"));
        assert!(review_tree.contains("Permissões requeridas: ReadConversation"));
        assert!(review_tree.contains("Aprovar ativação"));
        assert!(review_tree.contains("Negar"));

        let status_before_approval = view.read_with(cx, |view, _cx| {
            view.runtime
                .skill_service()
                .expect("Skill service should remain connected")
                .inspect_version("document-summary", "1.0.0")
                .expect("reviewed Skill should remain catalogued")
                .status
        });
        assert_eq!(status_before_approval, SkillStatus::ImportedInactive);

        let approve_button = cx
            .debug_bounds("skills-activation-approve")
            .expect("review panel should expose its approval button");
        cx.simulate_click(approve_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let status_after_approval = view.read_with(cx, |view, _cx| {
            view.runtime
                .skill_service()
                .expect("Skill service should remain connected")
                .inspect_version("document-summary", "1.0.0")
                .expect("approved Skill should remain catalogued")
                .status
        });
        assert_eq!(status_after_approval, SkillStatus::Active);
        assert!(
            view.read_with(cx, |view, _cx| view
                .pending_skill_activation_review
                .is_none()),
            "approval should consume and close the pending review"
        );
    }

    #[gpui::test]
    fn skills_activation_review_can_be_denied_through_real_ui_clicks(cx: &mut TestAppContext) {
        let runtime = capri_application::test_support::runtime_with_reviewable_skill();
        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        // The Skills workspace places review actions below several catalog sections.
        // Make the test viewport tall enough that simulated clicks target visible controls.
        cx.simulate_resize(size(px(1600.0), px(1800.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();

        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::Skills;
            window.refresh();
        });
        cx.run_until_parked();

        let review_button = cx
            .debug_bounds("skills-review-button-document-summary")
            .expect("inactive Skill should expose its review action");
        cx.simulate_click(review_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let review_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("actual review panel should be rendered");
        assert!(review_tree.contains("REVISÃO HUMANA OBRIGATÓRIA"));
        assert!(review_tree.contains("Permissões requeridas: ReadConversation"));

        let deny_button = cx
            .debug_bounds("skills-activation-deny")
            .expect("review panel should expose a deny action");
        let viewport = cx.update(|window, _| window.bounds());
        assert!(deny_button.size.width > px(0.0));
        assert!(deny_button.size.height > px(0.0));
        assert!(
            deny_button.origin.y >= viewport.origin.y
                && deny_button.origin.y + deny_button.size.height
                    <= viewport.origin.y + viewport.size.height,
            "deny action must be inside the visible viewport before simulating a click"
        );
        cx.simulate_click(deny_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let status = view.read_with(cx, |view, _cx| {
            view.runtime
                .skill_service()
                .expect("Skill service should remain connected")
                .inspect_version("document-summary", "1.0.0")
                .expect("denied Skill should remain catalogued")
                .status
        });
        assert_eq!(status, SkillStatus::ImportedInactive);
        assert!(
            view.read_with(cx, |view, _cx| view
                .pending_skill_activation_review
                .is_none()),
            "denial should close the review without activating the Skill"
        );
        let denial_notice = view.read_with(cx, |view, _cx| view.skill_activation_notice.clone());
        assert!(
            denial_notice
                .as_deref()
                .is_some_and(|notice| notice.contains("Ativação negada"))
        );
    }

    #[test]
    fn composer_utf16_and_utf8_offsets_round_trip_for_portuguese_and_emoji() {
        let value = "ação 🚀";
        let byte_offset = value.find('🚀').unwrap();
        let utf16_offset = utf8_offset_to_utf16(value, byte_offset);
        assert_eq!(utf16_offset, 5);
        assert_eq!(utf16_offset_to_utf8(value, utf16_offset), byte_offset);
        assert_eq!(utf16_offset_to_utf8(value, utf16_offset + 2), value.len());
        assert_eq!(utf8_range_to_utf16(value, &(0..value.len())), 0..7);
        assert_eq!(utf16_range_to_utf8(value, &(0..7)), 0..value.len());
    }

    #[test]
    fn composer_utf16_offsets_clamp_inside_surrogate_pairs() {
        let value = "a🚀b";
        assert_eq!(utf16_offset_to_utf8(value, 2), 1);
        assert_eq!(utf16_offset_to_utf8(value, 3), 5);
    }

    #[test]
    fn conversation_progress_snapshots_replace_by_id_and_preserve_sequence_order() {
        let mut messages = Vec::new();
        apply_conversation_progress_update_to_messages(
            &mut messages,
            ConversationProgressUpdate::Message(ConversationMessageItem {
                id: "assistant-message".to_owned(),
                sequence: 2,
                role: ConversationMessageRole::Assistant,
                status: ConversationMessageStatus::Streaming,
                content: String::new(),
            }),
        );
        apply_conversation_progress_update_to_messages(
            &mut messages,
            ConversationProgressUpdate::Message(ConversationMessageItem {
                id: "user-message".to_owned(),
                sequence: 1,
                role: ConversationMessageRole::User,
                status: ConversationMessageStatus::Completed,
                content: "pergunta".to_owned(),
            }),
        );
        apply_conversation_progress_update_to_messages(
            &mut messages,
            ConversationProgressUpdate::TextDelta {
                message_id: "assistant-message".to_owned(),
                text: "par".to_owned(),
            },
        );
        apply_conversation_progress_update_to_messages(
            &mut messages,
            ConversationProgressUpdate::TextDelta {
                message_id: "assistant-message".to_owned(),
                text: "cial completa".to_owned(),
            },
        );
        apply_conversation_progress_update_to_messages(
            &mut messages,
            ConversationProgressUpdate::Message(ConversationMessageItem {
                id: "assistant-message".to_owned(),
                sequence: 2,
                role: ConversationMessageRole::Assistant,
                status: ConversationMessageStatus::Completed,
                content: "parcial completa".to_owned(),
            }),
        );
        apply_conversation_progress_update_to_messages(
            &mut messages,
            ConversationProgressUpdate::TextDelta {
                message_id: "assistant-message".to_owned(),
                text: " texto tardio".to_owned(),
            },
        );

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].id, "user-message");
        assert_eq!(messages[1].id, "assistant-message");
        assert_eq!(messages[1].content, "parcial completa");
        assert_eq!(messages[1].status, ConversationMessageStatus::Completed);
    }

    #[gpui::test]
    fn profile_selection_is_rejected_during_generation_and_applied_afterward(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));
        cx.simulate_accessibility_activation();

        view.update_in(cx, |view, _window, cx| {
            view.selected_profile_id = Some("profile-before".to_owned());
            view.active_conversation_generation = Some((
                "conversation-test".to_owned(),
                ConversationCancellation::new(),
            ));
            view.select_conversation_profile("profile-during".to_owned(), cx);
        });

        assert_eq!(
            view.read_with(cx, |view, _| view.selected_profile_id.clone()),
            Some("profile-before".to_owned())
        );
        assert_eq!(
            view.read_with(cx, |view, _| {
                view.conversation_notice.clone().unwrap_or_default()
            }),
            "Aguarde ou cancele a geração ativa antes de trocar o perfil. A nova seleção será usada na próxima mensagem."
        );

        view.update_in(cx, |view, _window, cx| {
            view.active_conversation_generation = None;
            view.select_conversation_profile("profile-after".to_owned(), cx);
        });

        assert_eq!(
            view.read_with(cx, |view, _| view.selected_profile_id.clone()),
            Some("profile-after".to_owned())
        );
    }

    #[gpui::test]
    fn conversation_rename_uses_the_existing_composer_and_can_be_cancelled(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));
        cx.simulate_accessibility_activation();

        view.update_in(cx, |view, window, cx| {
            view.conversation_inventory =
                ConversationInventory::Loaded(vec![ConversationSummary {
                    id: "conversation-test".to_owned(),
                    title: "Teste local".to_owned(),
                    created_at_unix_ms: 100,
                    updated_at_unix_ms: 100,
                }]);
            view.selected_conversation_id = Some("conversation-test".to_owned());
            view.composer_text = "rascunho não enviado".to_owned();
            view.composer_selection = 9.."rascunho não enviado".len();
            view.request_conversation_rename("conversation-test".to_owned(), window, cx);
        });

        assert_eq!(
            view.read_with(cx, |view, _| view.editing_conversation_id.clone()),
            Some("conversation-test".to_owned())
        );
        assert_eq!(
            view.read_with(cx, |view, _| view.composer_text.clone()),
            "Teste local"
        );
        assert_eq!(
            view.read_with(cx, |view, _| view.composer_selection.clone()),
            0.."Teste local".len()
        );
        assert!(!view.read_with(cx, |view, _| view.conversation_rename_in_progress));

        view.update_in(cx, |view, window, cx| {
            view.cancel_conversation_rename(window, cx);
        });
        assert_eq!(
            view.read_with(cx, |view, _| view.editing_conversation_id.clone()),
            None
        );
        assert_eq!(
            view.read_with(cx, |view, _| view.composer_text.clone()),
            "rascunho não enviado"
        );
        assert_eq!(
            view.read_with(cx, |view, _| view.composer_selection.clone()),
            9.."rascunho não enviado".len()
        );
    }

    #[test]
    fn conversation_composer_accepts_text_and_dispatches_keyboard_send_action() {
        let mut app = TestApp::new();
        app.update(bind_shell_keys);

        let mut window = app.open_window(|window, cx| {
            let mut view = CapriRootView::new(ApplicationRuntime::start(), cx);
            view.active_route = AppRoute::Conversations;
            view.selected_conversation_id = Some("conversation-smoke".to_owned());
            view.selected_profile_id = Some("profile-smoke".to_owned());
            view.conversation_inventory =
                ConversationInventory::Loaded(vec![ConversationSummary {
                    id: "conversation-smoke".to_owned(),
                    title: "Teste do composer".to_owned(),
                    created_at_unix_ms: 100,
                    updated_at_unix_ms: 100,
                }]);
            view.provider_profile_inventory =
                ProviderProfileInventory::Loaded(vec![ProviderProfileSummary {
                    profile_id: "profile-smoke".to_owned(),
                    display_name: "Perfil de smoke".to_owned(),
                    provider_id: "ollama".to_owned(),
                    model_id: "qwen2.5:0.5b".to_owned(),
                    status: ProviderProfileStatus::Ready,
                }]);
            window.focus(&view.composer_focus, cx);
            view
        });

        window.simulate_keystrokes("h e l l o");
        assert_eq!(window.read(|view, _| view.composer_text.clone()), "hello");

        window.simulate_keystrokes("ctrl-enter");
        assert_eq!(
            window.read(|view, _| view.composer_text.clone()),
            "hello",
            "the composer must preserve the draft when runtime prerequisites are unavailable"
        );
        assert_eq!(
            window.read(|view, _| view.conversation_notice.clone()),
            Some(
                "O serviço de conversa ou o repositório de perfis não está disponível.".to_owned()
            )
        );
    }

    #[gpui::test]
    fn conversation_route_exposes_local_history_and_explicit_profile_picker(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));
        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _app| {
            view.active_route = AppRoute::Conversations;
            view.conversation_inventory =
                ConversationInventory::Loaded(vec![ConversationSummary {
                    id: "conversation-test".to_owned(),
                    title: "Teste local".to_owned(),
                    created_at_unix_ms: 100,
                    updated_at_unix_ms: 100,
                }]);
            view.provider_profile_inventory =
                ProviderProfileInventory::Loaded(vec![ProviderProfileSummary {
                    profile_id: "profile-test".to_owned(),
                    display_name: "Perfil de teste".to_owned(),
                    provider_id: "ollama".to_owned(),
                    model_id: "fixture-model".to_owned(),
                    status: ProviderProfileStatus::Ready,
                }]);
            view.selected_conversation_id = Some("conversation-test".to_owned());
            view.pending_conversation_deletion = Some("conversation-test".to_owned());
            view.composer_text = "rascunho não enviado".to_owned();
            view.composer_selection = "rascunho não ".len().."rascunho não enviado".len();
            view.conversation_messages = vec![ConversationMessageItem {
                id: "message-test".to_owned(),
                sequence: 1,
                role: ConversationMessageRole::User,
                status: ConversationMessageStatus::Completed,
                content: "mensagem de teste".to_owned(),
            }];
            window.refresh();
        });
        cx.run_until_parked();
        let tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose the Conversations route in the accessibility tree");
        assert!(tree.contains("Histórico de conversas"));
        assert!(tree.contains("Selecionar perfil"));
        assert!(tree.contains("Renomear conversa Teste local"));
        assert!(tree.contains("Política de contexto da conversa"));
        assert!(tree.contains("Somente mensagens concluídas desta conversa"));
        assert!(tree.contains("Orçamento conservador: até 3.072 unidades de entrada"));
        assert!(tree.contains("Confirmação de exclusão permanente da conversa Teste local"));
        assert!(tree.contains(
            "Confirmar exclusão permanente da conversa Teste local e de todas as mensagens"
        ));
        assert!(tree.contains("Cancelar exclusão da conversa"));
        assert_eq!(
            view.read_with(cx, |view, _| view.conversation_messages[0].content.clone()),
            "mensagem de teste"
        );
    }

    #[test]
    fn route_catalog_has_unique_stable_ids() {
        let mut ids = HashSet::new();
        for route in AppRoute::ALL {
            assert!(ids.insert(route.id()));
            assert!(!route.label().is_empty());
        }
        assert_eq!(AppRoute::ALL.len(), 9);
    }

    #[test]
    fn route_catalog_matches_product_area_and_mission_ownership() {
        let expected = [
            (
                AppRoute::Overview,
                "Visão geral",
                "navigation-overview",
                None,
            ),
            (
                AppRoute::Conversations,
                "Conversas",
                "navigation-conversations",
                Some("M0008"),
            ),
            (
                AppRoute::Providers,
                "Provedores",
                "navigation-providers",
                Some("M0007"),
            ),
            (
                AppRoute::McpServers,
                "Servidores MCP",
                "navigation-mcp-servers",
                Some("M0012"),
            ),
            (
                AppRoute::Tools,
                "Ferramentas",
                "navigation-tools",
                Some("M0009"),
            ),
            (
                AppRoute::Skills,
                "Skills",
                "navigation-skills",
                Some("M0010"),
            ),
            (
                AppRoute::Agents,
                "Agentes",
                "navigation-agents",
                Some("M0011"),
            ),
            (
                AppRoute::ComputerUse,
                "Computer Use",
                "navigation-computer-use",
                Some("M0013/M0014"),
            ),
            (
                AppRoute::Operations,
                "Painel operacional",
                "navigation-operations",
                Some("M0015"),
            ),
        ];

        for (route, label, id, owner_mission) in expected {
            assert_eq!(route.label(), label);
            assert_eq!(route.id(), id);
            assert_eq!(route.owner_mission(), owner_mission);
            assert!(!route.description().is_empty());
        }
    }

    #[test]
    fn future_routes_are_assigned_to_a_mission() {
        for route in AppRoute::ALL {
            if route != AppRoute::Overview {
                assert!(route.owner_mission().is_some());
            }
        }
    }

    #[test]
    fn navigation_item_indices_match_the_flat_scroll_content() {
        let expected = [1, 2, 4, 5, 7, 8, 9, 10, 12];
        let mut indices = HashSet::new();

        for (route, expected_index) in AppRoute::ALL.into_iter().zip(expected) {
            assert_eq!(route.navigation_item_index(), expected_index);
            assert!(indices.insert(route.navigation_item_index()));
        }
    }

    #[test]
    fn page_states_have_distinct_user_guidance() {
        let empty = ViewState::Empty.copy();
        let loading = ViewState::Loading.copy();
        let error = ViewState::Error.copy();

        assert_ne!(empty.0, loading.0);
        assert_ne!(loading.0, error.0);
        assert_ne!(empty.1, error.1);
        assert!(!empty.2.is_empty());
        assert!(!loading.2.is_empty());
        assert!(!error.2.is_empty());
    }

    #[gpui::test]
    fn view_state_updates_render_empty_loading_and_error(cx: &mut TestAppContext) {
        let (view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        cx.simulate_accessibility_activation();
        for state in [ViewState::Empty, ViewState::Loading, ViewState::Error] {
            view.update_in(cx, |view, window, _app| {
                view.active_route = AppRoute::Tools;
                view.set_view_state(state);
                window.refresh();
            });
            cx.run_until_parked();
            let tree = cx
                .update(|window, app| {
                    window.draw(app).clear(app);
                    window.debug_a11y_tree_json()
                })
                .expect("GPUI should expose each rendered view state in the accessibility tree");
            assert!(
                tree.contains(state.copy().1),
                "the accessibility tree should announce the {:?} state title",
                state
            );

            assert_eq!(view.read_with(cx, |view, _| view.view_state), state);
            let bounds = cx
                .debug_bounds("view-state-panel")
                .expect("view-state panel should remain rendered");
            assert!(bounds.size.width > px(0.0));
            assert!(bounds.size.height > px(0.0));
        }
    }

    #[gpui::test]
    fn providers_page_renders_application_inventory_without_enabling_external_actions(
        cx: &mut TestAppContext,
    ) {
        let runtime = ApplicationRuntime::start();
        let (view, cx) = cx.add_window_view(move |_, cx| CapriRootView::new(runtime, cx));

        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _app| {
            view.active_route = AppRoute::Providers;
            view.set_provider_profile_inventory(ProviderProfileInventory::Loaded(vec![
                ProviderProfileSummary {
                    profile_id: "inventory-profile".to_owned(),
                    display_name: "Inventory sample".to_owned(),
                    provider_id: "test-provider".to_owned(),
                    model_id: "test-model-v1".to_owned(),
                    status: ProviderProfileStatus::AwaitingConnectionTest,
                },
            ]));
            view.set_pending_profile_deletion(Some("inventory-profile".to_owned()));
            window.refresh();
        });
        cx.run_until_parked();

        let tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose the application profile inventory");

        assert!(tree.contains("Inventory sample"));
        assert!(tree.contains("test-provider"));
        assert!(tree.contains("test-model-v1"));
        assert!(tree.contains("Aguardando teste"));
        assert!(tree.contains("Testar conexão"));
        assert!(tree.contains("Editar modelo"));
        assert!(tree.contains("Desativar"));
        assert!(tree.contains("Confirmar remoção"));
        assert!(tree.contains("credencial no Windows Credential Manager não será apagada"));
        assert!(!tree.contains("Conectar agora"));
        assert!(!tree.contains("Ativar provedor"));
    }

    #[gpui::test]
    fn provider_connection_test_can_be_cancelled_from_profile_row(cx: &mut TestAppContext) {
        let (view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));
        let cancellation = ProviderCancellation::new();

        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _app| {
            view.active_route = AppRoute::Providers;
            view.provider_profile_inventory =
                ProviderProfileInventory::Loaded(vec![ProviderProfileSummary {
                    profile_id: "inventory-profile".to_owned(),
                    display_name: "Inventory sample".to_owned(),
                    provider_id: "ollama".to_owned(),
                    model_id: "candidate-model".to_owned(),
                    status: ProviderProfileStatus::AwaitingConnectionTest,
                }]);
            view.active_provider_connection_test =
                Some(("inventory-profile".to_owned(), cancellation.clone()));
            window.refresh();
        });
        cx.run_until_parked();

        let initial_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose the active provider test cancellation");
        assert!(initial_tree.contains("Cancelar teste"));

        view.update(cx, |view, app| {
            view.cancel_provider_profile_test("inventory-profile".to_owned(), app);
        });
        assert!(cancellation.is_requested());
        cx.run_until_parked();

        let cancelled_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose the pending cancellation state");
        assert!(cancelled_tree.contains("Cancelando teste"));
        assert!(!cancelled_tree.contains("Cancelar teste"));
    }

    #[gpui::test]
    fn providers_page_explains_pending_decisions_without_enabling_external_actions(
        cx: &mut TestAppContext,
    ) {
        let (view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _app| {
            view.active_route = AppRoute::Providers;
            window.refresh();
        });
        cx.run_until_parked();
        let tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose the providers empty state");

        assert!(tree.contains("Nenhum perfil Ollama configurado"));
        assert!(tree.contains(
            "DEC-013: Ollama local aprovado; modelos dinâmicos; capabilities dependem de evidência."
        ));
        assert!(tree.contains("nenhum modelo fixo é definido globalmente"));
        assert!(tree.contains("Windows Credential Manager não configurado"));
        assert!(tree.contains("Descoberta sob demanda de modelos Ollama locais"));
        assert!(!tree.contains("Conectar agora"));
        assert!(!tree.contains("Ativar provedor"));
    }

    #[gpui::test]
    fn accessibility_tree_exposes_shell_landmarks_and_selected_navigation(cx: &mut TestAppContext) {
        let (_view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("GPUI should expose an accessibility tree");

        assert!(tree.contains(r#""role": "Navigation""#));
        assert!(tree.contains(r#""role": "Main""#));
        assert!(tree.contains(r#""role": "Complementary""#));
        assert!(tree.contains(r#""label": "Navegação principal""#));
        assert!(tree.contains(r#""label": "Conteúdo principal""#));
        assert!(tree.contains(r#""label": "Contexto da tela""#));
        assert!(tree.contains(r#""label": "Visão geral — página atual""#));
        assert!(tree.contains(r#""role": "Button""#));
        assert!(tree.contains(r#""keyboard_shortcut": "Enter Space""#));
        assert!(
            !tree.contains(r#""selected": true"#),
            "navigation buttons must expose the current route through their accessible name, not aria-selected"
        );
    }

    fn assert_shell_regions_do_not_overlap(cx: &mut VisualTestContext) {
        let viewport = cx.update(|window, _| window.bounds().size);
        let navigation = cx
            .debug_bounds("primary-navigation")
            .expect("primary navigation bounds should be recorded");
        let content = cx
            .debug_bounds("main-content")
            .expect("main content bounds should be recorded");
        let context = cx
            .debug_bounds("context-panel")
            .expect("context header bounds should be recorded");

        assert!(navigation.size.width > px(0.0));
        assert!(content.size.width > px(0.0));
        assert!(context.size.height > px(0.0));
        assert!(
            navigation.origin.x + navigation.size.width <= viewport.width + px(1.0),
            "navigation extends beyond the viewport width"
        );
        assert!(
            navigation.origin.y + navigation.size.height <= viewport.height + px(1.0),
            "navigation extends beyond the viewport height"
        );
        assert!(
            content.origin.x + content.size.width <= viewport.width + px(1.0),
            "main content extends beyond the viewport width"
        );
        assert!(
            content.origin.y + content.size.height <= viewport.height + px(1.0),
            "main content extends beyond the viewport height"
        );
        assert!(
            context.origin.x + context.size.width <= viewport.width + px(1.0),
            "context panel extends beyond the viewport width"
        );
        assert!(
            navigation.origin.x + navigation.size.width <= content.origin.x + px(1.0),
            "navigation overlaps main content"
        );
        assert!(
            context.origin.y + context.size.height <= content.origin.y + px(1.0),
            "context header overlaps main content"
        );
    }

    #[gpui::test]
    fn shell_layout_reflows_at_minimum_large_and_scaled_sizes(cx: &mut TestAppContext) {
        let (_view, cx) =
            cx.add_window_view(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        cx.simulate_resize(size(
            px(design_tokens::WINDOW_MIN_WIDTH),
            px(design_tokens::WINDOW_MIN_HEIGHT),
        ));
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let minimum_bounds = cx.update(|window, _| window.bounds());
        assert_eq!(
            minimum_bounds.size.width,
            px(design_tokens::WINDOW_MIN_WIDTH)
        );
        assert_eq!(
            minimum_bounds.size.height,
            px(design_tokens::WINDOW_MIN_HEIGHT)
        );
        assert_shell_regions_do_not_overlap(cx);

        cx.simulate_scale_factor_change(1.5);
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let scale_factor = cx.update(|window, _| window.scale_factor());
        assert!(
            (scale_factor - 1.5).abs() < 0.01,
            "expected scale factor 1.5, got {scale_factor}"
        );
        assert_shell_regions_do_not_overlap(cx);

        cx.simulate_resize(size(px(1440.0), px(900.0)));
        cx.run_until_parked();
        cx.update(|window, app| window.draw(app).clear(app));
        let large_bounds = cx.update(|window, _| window.bounds());
        assert_eq!(large_bounds.size.width, px(1440.0));
        assert_eq!(large_bounds.size.height, px(900.0));
        assert_shell_regions_do_not_overlap(cx);
    }

    #[gpui::test]
    fn mcp_server_revocation_requires_explicit_ui_confirmation(cx: &mut TestAppContext) {
        let (runtime, registry) =
            capri_application::test_support::runtime_with_mcp_server_registry();
        let server = registry
            .register_disabled_from_values(
                "mcp-ui-server",
                "MCP UI server",
                "https://mcp.example.com/rpc",
            )
            .unwrap();
        assert_eq!(server.state, McpServerDisplayState::Disabled);

        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        cx.simulate_resize(size(px(1400.0), px(1000.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::McpServers;
            window.refresh();
        });
        cx.run_until_parked();

        let initial_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("MCP registry view should render");
        assert!(initial_tree.contains("MCP UI server"));
        assert!(initial_tree.contains("Desativado"));

        let revoke_button = cx
            .debug_bounds("mcp-server-revoke-mcp-ui-server")
            .expect("disabled server should expose an explicit revoke action");
        cx.simulate_click(revoke_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let confirmation_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("confirmation panel should render");
        assert_eq!(
            view.read_with(cx, |view, _cx| view.pending_mcp_revocation.clone()),
            Some("mcp-ui-server".to_owned()),
            "the first click must place the server in an explicit pending-confirmation state"
        );
        assert!(
            confirmation_tree.contains("A revogação é permanente."),
            "the accessibility tree must expose the irreversible warning"
        );
        assert!(confirmation_tree.contains("Confirmar revogação"));

        let confirm_button = cx
            .debug_bounds("mcp-server-revoke-submit-mcp-ui-server")
            .expect("revocation should require a second explicit action");
        cx.simulate_click(confirm_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let revoked = registry
            .get_server_summary("mcp-ui-server")
            .unwrap()
            .unwrap();
        assert_eq!(revoked.state, McpServerDisplayState::Revoked);
        let final_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("revoked server should remain visible");
        assert!(final_tree.contains("Revogado"));
        assert!(!final_tree.contains("Confirmar revogação"));
        assert!(
            cx.debug_bounds("mcp-server-revoke-mcp-ui-server").is_none(),
            "revoked server must not expose a reactivation/revocation action"
        );
    }

    #[cfg(windows)]
    #[derive(Default)]
    struct RecordingBrowserLaunchPort {
        calls: std::sync::atomic::AtomicUsize,
        last_url: std::sync::Mutex<Option<String>>,
    }

    impl capri_application::browser::BrowserLaunchPort for RecordingBrowserLaunchPort {
        fn launch_isolated_session(&self, initial_url: &str) -> Result<(), BrowserLaunchFailure> {
            self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            *self
                .last_url
                .lock()
                .expect("recording port lock should be available") = Some(initial_url.to_owned());
            Ok(())
        }
    }

    #[cfg(windows)]
    #[gpui::test]
    fn browser_launch_requires_explicit_click_and_delegates_typed_https_url(
        cx: &mut TestAppContext,
    ) {
        let port = Arc::new(RecordingBrowserLaunchPort::default());
        let runtime = ApplicationRuntime::start().with_browser_launch_port(port.clone());
        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        cx.simulate_resize(size(px(1600.0), px(1800.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();

        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::McpServers;
            window.refresh();
        });
        cx.run_until_parked();
        cx.update(|window, app| {
            window.draw(app).clear(app);
        });

        // scroll_to_bottom needs the first layout pass to measure the content extent.
        view.update_in(cx, |view, window, _cx| {
            view.content_scroll.scroll_to_bottom();
            window.refresh();
        });
        cx.run_until_parked();
        cx.update(|window, app| {
            window.draw(app).clear(app);
        });

        assert_eq!(
            port.calls.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "rendering the Browser workspace must not launch a session"
        );

        assert!(
            cx.debug_bounds("mcp-isolated-browser-panel").is_some(),
            "Browser panel should be mounted after navigating to Servidores MCP"
        );
        let open_button = cx
            .debug_bounds("browser-open-session")
            .expect("Browser workspace should expose its explicit launch button");
        cx.simulate_click(open_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            port.calls.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "an empty address must not reach the browser adapter"
        );

        view.update_in(cx, |view, _window, cx| {
            view.browser_address_editor.update(cx, |editor, cx| {
                editor.text = "   \t  ".to_owned();
                editor.selection = editor.text.len()..editor.text.len();
                editor.marked_range = None;
                cx.notify();
            });
        });
        cx.run_until_parked();

        let open_button = cx
            .debug_bounds("browser-open-session")
            .expect("Browser launch action should remain visible for a whitespace-only address");
        cx.simulate_click(open_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        assert_eq!(
            port.calls.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "whitespace-only addresses must not reach the browser adapter"
        );

        view.update_in(cx, |view, _window, cx| {
            view.browser_address_editor.update(cx, |editor, cx| {
                editor.text = "  https://example.com/  ".to_owned();
                editor.selection = editor.text.len()..editor.text.len();
                editor.marked_range = None;
                cx.notify();
            });
        });
        cx.run_until_parked();

        let open_button = cx
            .debug_bounds("browser-open-session")
            .expect("Browser launch action should remain visible after entering the address");
        cx.simulate_click(open_button.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        assert_eq!(
            port.calls.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "one explicit activation must produce exactly one launch request"
        );
        assert_eq!(
            port.last_url
                .lock()
                .expect("recording port lock should be available")
                .as_deref(),
            Some("https://example.com/")
        );
        let (notice, address) = view.read_with(cx, |view, cx| {
            (
                view.browser_notice.clone().unwrap_or_default(),
                view.browser_address_editor.read(cx).text.clone(),
            )
        });
        assert!(notice.contains("Solicitação enviada"));
        assert!(
            address.is_empty(),
            "successful launch should clear the address editor"
        );
    }

    #[gpui::test]
    fn mcp_discovery_requires_explicit_click_and_refreshes_both_inventories(
        cx: &mut TestAppContext,
    ) {
        let (runtime, server_id) =
            capri_application::test_support::runtime_with_reviewable_mcp_tools();
        let (calls, discovery_port) =
            capri_application::test_support::recording_mcp_discovery_port();
        let runtime = runtime.with_mcp_discovery_port(discovery_port);
        let registry = runtime
            .mcp_server_registry()
            .expect("fixture should compose an MCP registry")
            .clone();

        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        cx.simulate_resize(size(px(1600.0), px(1800.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::McpServers;
            window.refresh();
        });
        cx.run_until_parked();

        assert_eq!(
            calls.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "rendering the MCP page must not open a network connection"
        );
        let discover = cx
            .debug_bounds("mcp-server-discover-mcp-review-ui")
            .expect("disabled server should expose explicit discovery action");
        cx.simulate_click(discover.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        let (tools_loaded, resources_loaded, notice) = view.read_with(cx, |view, _cx| {
            let tools_loaded = matches!(
                &view.mcp_tool_inventory,
                McpToolInventory::Loaded { tools, .. } if tools.len() == 2
            );
            let resources_loaded = matches!(
                &view.mcp_resource_inventory,
                McpResourceInventory::Loaded { resources, .. } if resources.len() == 2
            );
            (tools_loaded, resources_loaded, view.mcp_tool_notice.clone())
        });
        assert!(tools_loaded);
        assert!(resources_loaded);
        assert!(
            notice
                .as_deref()
                .is_some_and(|value| value.contains("Descoberta concluída"))
        );
        assert!(
            notice
                .as_deref()
                .is_some_and(|value| value.contains("conteúdo de recursos não foi lido"))
        );
        assert_eq!(
            registry
                .get_server_summary(&server_id)
                .unwrap()
                .unwrap()
                .state,
            McpServerDisplayState::Disabled,
            "discovery must not activate or enable the server"
        );
    }

    #[gpui::test]
    fn mcp_remote_tool_review_requires_human_decision_and_never_enables_execution(
        cx: &mut TestAppContext,
    ) {
        let (runtime, server_id) =
            capri_application::test_support::runtime_with_reviewable_mcp_tools();
        let registry = runtime
            .mcp_server_registry()
            .expect("fixture should compose an MCP server registry")
            .clone();
        let catalog = runtime
            .mcp_tool_catalog()
            .expect("fixture should compose an MCP tool catalogue")
            .clone();
        assert!(runtime.skill_service().is_none());

        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        cx.simulate_resize(size(px(1600.0), px(1800.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::McpServers;
            window.refresh();
        });
        cx.run_until_parked();

        let open_catalog = cx
            .debug_bounds("mcp-server-tools-mcp-review-ui")
            .expect("disabled MCP server should expose its local catalog action");
        cx.simulate_click(open_catalog.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let initial_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("MCP catalog should render");
        assert!(initial_tree.contains("CATÁLOGO REMOTO"));
        assert!(initial_tree.contains("search"));
        assert!(initial_tree.contains("lookup"));
        assert!(initial_tree.contains("Pendente de revisão"));
        assert!(initial_tree.contains("Aprovar revisão"));
        assert!(initial_tree.contains("Rejeitar"));
        assert!(initial_tree.contains("Schema JSON"));

        let approve = cx
            .debug_bounds("mcp-tool-approve-mcp-review-ui-search")
            .expect("pending remote tool should expose a review approval action");
        cx.simulate_click(approve.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let after_approval = catalog
            .list_tool_summaries_by_server_id(&server_id)
            .expect("catalog should remain available");
        let approved = after_approval
            .iter()
            .find(|tool| tool.remote_name == "search")
            .expect("search tool should remain catalogued");
        let pending = after_approval
            .iter()
            .find(|tool| tool.remote_name == "lookup")
            .expect("lookup tool should remain catalogued");
        assert_eq!(approved.review_state, McpToolReviewDisplayState::Approved);
        assert_eq!(pending.review_state, McpToolReviewDisplayState::Pending);

        let reject = cx
            .debug_bounds("mcp-tool-reject-mcp-review-ui-lookup")
            .expect("pending remote tool should expose a rejection action");
        cx.simulate_click(reject.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let after_rejection = catalog
            .list_tool_summaries_by_server_id(&server_id)
            .expect("catalog should remain available");
        assert_eq!(
            after_rejection
                .iter()
                .find(|tool| tool.remote_name == "lookup")
                .unwrap()
                .review_state,
            McpToolReviewDisplayState::Rejected
        );
        assert!(view.read_with(cx, |view, _cx| {
            view.mcp_tool_notice
                .as_deref()
                .is_some_and(|notice| notice.contains("Revisão rejeitada"))
        }));
        assert_eq!(
            registry
                .get_server_summary(&server_id)
                .unwrap()
                .unwrap()
                .state,
            McpServerDisplayState::Disabled,
            "catalog review must not enable or connect the server"
        );
    }

    #[gpui::test]
    fn mcp_remote_resource_review_requires_human_decision_and_never_reads_contents(
        cx: &mut TestAppContext,
    ) {
        let (runtime, server_id) =
            capri_application::test_support::runtime_with_reviewable_mcp_tools();
        let registry = runtime
            .mcp_server_registry()
            .expect("fixture should compose an MCP server registry")
            .clone();
        let catalog = runtime
            .mcp_tool_catalog()
            .expect("fixture should compose an MCP tool catalogue")
            .clone();

        let (view, cx) = cx.add_window_view(|_, cx| CapriRootView::new(runtime, cx));
        cx.simulate_resize(size(px(1600.0), px(1800.0)));
        cx.run_until_parked();
        cx.simulate_accessibility_activation();
        view.update_in(cx, |view, window, _cx| {
            view.active_route = AppRoute::McpServers;
            window.refresh();
        });
        cx.run_until_parked();

        let open_resources = cx
            .debug_bounds("mcp-server-resources-mcp-review-ui")
            .expect("disabled MCP server should expose its resource metadata action");
        cx.simulate_click(open_resources.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let initial_tree = cx
            .update(|window, app| {
                window.draw(app).clear(app);
                window.debug_a11y_tree_json()
            })
            .expect("MCP resource catalogue should render");
        assert!(initial_tree.contains("RECURSOS REMOTOS"));
        assert!(initial_tree.contains("capri://docs/overview"));
        assert!(initial_tree.contains("https://docs.example.test/security"));
        assert!(initial_tree.contains("Pendente de revisão"));
        assert!(initial_tree.contains("Aprovar metadados"));
        assert!(initial_tree.contains("Rejeitar metadados"));
        assert!(initial_tree.contains("resources/read"));
        assert!(!initial_tree.contains("Ler recurso"));

        let approve_id = "mcp-resource-approve-mcp-review-ui-capri://docs/overview";
        let approve = cx
            .debug_bounds(approve_id)
            .expect("pending resource should expose metadata review approval");
        cx.simulate_click(approve.center(), gpui::Modifiers::default());
        cx.run_until_parked();

        let after_approval = catalog
            .list_resource_summaries_by_server_id(&server_id)
            .expect("resource catalogue should remain available");
        let approved = after_approval
            .iter()
            .find(|resource| resource.uri == "capri://docs/overview")
            .expect("resource metadata should remain catalogued");
        let pending = after_approval
            .iter()
            .find(|resource| resource.uri == "https://docs.example.test/security")
            .expect("second resource metadata should remain catalogued");
        assert_eq!(approved.review_state, McpToolReviewDisplayState::Approved);
        assert_eq!(pending.review_state, McpToolReviewDisplayState::Pending);
        assert_eq!(
            registry
                .get_server_summary(&server_id)
                .unwrap()
                .unwrap()
                .state,
            McpServerDisplayState::Disabled,
            "resource metadata review must not connect or enable the server"
        );
        assert!(view.read_with(cx, |view, _cx| {
            view.mcp_tool_notice
                .as_deref()
                .is_some_and(|notice| notice.contains("conteúdo do recurso não foi lido"))
        }));
    }

    #[test]
    fn gpui_can_create_the_capri_shell_root_view() {
        let mut app = TestApp::new();
        let window = app.open_window(|_, cx| CapriRootView::new(ApplicationRuntime::start(), cx));

        assert_eq!(window.read(|view, _| view.product_name()), "Capri");
        assert_eq!(window.read(|view, _| view.product_version()), "0.1.0");
    }

    #[test]
    fn keyboard_focus_traversal_does_not_activate_routes() {
        let mut app = TestApp::new();
        app.update(|cx| {
            cx.bind_keys([
                KeyBinding::new("tab", FocusNext, None),
                KeyBinding::new("shift-tab", FocusPrevious, None),
            ]);
        });

        let mut window = app.open_window(|window, cx| {
            let view = CapriRootView::new(ApplicationRuntime::start(), cx);
            window.focus(&view.navigation_focus[0], cx);
            view
        });

        for expected_route in [
            AppRoute::Conversations,
            AppRoute::Providers,
            AppRoute::McpServers,
            AppRoute::Tools,
            AppRoute::Skills,
            AppRoute::Agents,
            AppRoute::ComputerUse,
            AppRoute::Operations,
        ] {
            window.simulate_keystrokes("tab");
            let (focused_route, active_route) =
                window.read(|view, _| (view.focused_route, view.active_route));
            assert_eq!(focused_route, Some(expected_route));
            assert_eq!(active_route, AppRoute::Overview);
        }
    }

    #[test]
    fn keyboard_navigation_moves_focus_and_activates_routes() {
        let mut app = TestApp::new();
        app.update(bind_shell_keys);

        let mut window = app.open_window(|window, cx| {
            let view = CapriRootView::new(ApplicationRuntime::start(), cx);
            window.focus(&view.navigation_focus[0], cx);
            view
        });

        for expected_route in [
            AppRoute::Conversations,
            AppRoute::Providers,
            AppRoute::McpServers,
            AppRoute::Tools,
            AppRoute::Skills,
            AppRoute::Agents,
            AppRoute::ComputerUse,
            AppRoute::Operations,
        ] {
            window.simulate_keystrokes("tab enter");
            assert_eq!(window.read(|view, _| view.active_route), expected_route);
        }

        for expected_route in [
            AppRoute::ComputerUse,
            AppRoute::Agents,
            AppRoute::Skills,
            AppRoute::Tools,
            AppRoute::McpServers,
            AppRoute::Providers,
            AppRoute::Conversations,
            AppRoute::Overview,
        ] {
            window.simulate_keystrokes("shift-tab space");
            assert_eq!(window.read(|view, _| view.active_route), expected_route);
        }
    }

    #[test]
    fn enter_and_space_do_not_activate_navigation_outside_its_context() {
        let mut app = TestApp::new();
        app.update(bind_shell_keys);

        let mut window = app.open_window(|window, cx| {
            let view = CapriRootView::new(ApplicationRuntime::start(), cx);
            window.focus(&view.content_focus, cx);
            view
        });

        window.simulate_keystrokes("space enter");
        assert_eq!(window.read(|view, _| view.active_route), AppRoute::Overview);
    }
}

#[cfg(test)]
mod ui_tool_approval_cancellation_tests {
    use super::*;
    use capri_application::tools::{ToolApprovalPort, ToolCancellation};
    use capri_application::tools::{
        ToolId, ToolInvocation, ToolManifest, ToolOrigin, ToolRisk, ToolSchema, ToolVersion,
    };
    use std::collections::BTreeSet;
    use std::thread;

    fn request() -> ToolApprovalRequest {
        let manifest = ToolManifest::new(
            ToolId::new("approval-cancel-test").unwrap(),
            ToolVersion::new(1, 0, 0),
            "Cancellation-aware approval test",
            ToolOrigin::BuiltIn,
            ToolRisk::Sensitive,
            BTreeSet::from([ToolPermission::WriteWorkspace]),
            ToolSchema::String { max_length: 64 },
            ToolSchema::Boolean,
            1_000,
            128,
            128,
            true,
        )
        .unwrap();
        let invocation = ToolInvocation::new(
            ToolId::new("approval-cancel-test").unwrap(),
            ToolVersion::new(1, 0, 0),
            Some("workspace:item".to_owned()),
            ToolValue::String("test".to_owned()),
        )
        .unwrap();
        ToolApprovalRequest {
            manifest,
            invocation,
        }
    }

    #[test]
    fn cancelling_waiting_human_approval_removes_prompt_without_issuing_grant() {
        let port = UiToolApprovalPort::default();
        let cancellation = ToolCancellation::new();
        let request = request();
        let worker_port = port.clone();
        let worker_cancellation = cancellation.clone();
        let worker = thread::spawn(move || {
            worker_port.request_approval_with_cancellation(&request, &worker_cancellation)
        });

        let deadline = Instant::now() + Duration::from_secs(2);
        while port.pending_summaries().is_empty() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(port.pending_summaries().len(), 1);

        cancellation.request();
        assert_eq!(worker.join().unwrap(), Err(ToolApprovalFailure::Cancelled));
        assert!(port.pending_summaries().is_empty());
    }
}
