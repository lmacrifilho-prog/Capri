//! Shell da aplicação desktop Capri.
//!
//! Esta camada compõe navegação e apresenta estado de interface. Não executa
//! I/O, não chama adapters e não concede permissões de domínio.

use capri_application::ApplicationRuntime;
use gpui::prelude::*;
use gpui::{
    App, Context, Div, FocusHandle, KeyBinding, QuitMode, Render, Role, ScrollHandle,
    TitlebarOptions, Window, WindowOptions, div, px, rgb,
};

gpui::actions!(
    capri_shell,
    [FocusNext, FocusPrevious, ActivateFocusedRoute]
);

/// Tokens visuais usados pela apresentação. Os valores correspondem a
/// docs/M0006_SHELL_NAVIGATION.md e são protegidos por testes WCAG AA.
mod design_tokens {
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
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AppRoute {
    Overview,
    Conversations,
    Providers,
    Tools,
    Skills,
    Agents,
    ComputerUse,
    Operations,
}

impl AppRoute {
    const ALL: [Self; 8] = [
        Self::Overview,
        Self::Conversations,
        Self::Providers,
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
            Self::Tools => 3,
            Self::Skills => 4,
            Self::Agents => 5,
            Self::ComputerUse => 6,
            Self::Operations => 7,
        }
    }

    /// Child index inside the flat scrollable navigation column.
    const fn navigation_item_index(self) -> usize {
        match self {
            Self::Overview => 1,
            Self::Conversations => 2,
            Self::Providers => 4,
            Self::Tools => 6,
            Self::Skills => 7,
            Self::Agents => 8,
            Self::ComputerUse => 9,
            Self::Operations => 11,
        }
    }

    const fn id(self) -> &'static str {
        match self {
            Self::Overview => "navigation-overview",
            Self::Conversations => "navigation-conversations",
            Self::Providers => "navigation-providers",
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// The Loading/Error variants remain available for real operations in later missions.
// This shell intentionally does not simulate service activity.
#[allow(dead_code)]
enum PageState {
    Empty,
    Loading,
    Error,
}

impl PageState {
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

/// View raiz que mantém apenas o estado de navegação da apresentação.
pub struct CapriRootView {
    runtime: ApplicationRuntime,
    active_route: AppRoute,
    navigation_focus: [FocusHandle; 8],
    navigation_scroll: ScrollHandle,
    content_scroll: ScrollHandle,
    focused_route: Option<AppRoute>,
}

impl CapriRootView {
    /// Cria a view e prepara a ordem de foco dos itens de navegação.
    pub fn new(runtime: ApplicationRuntime, cx: &mut Context<Self>) -> Self {
        Self {
            runtime,
            active_route: AppRoute::Overview,
            navigation_focus: std::array::from_fn(|index| {
                cx.focus_handle()
                    .tab_index(index as isize + 1)
                    .tab_stop(true)
            }),
            navigation_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            focused_route: Some(AppRoute::Overview),
        }
    }

    fn product_name(&self) -> &'static str {
        self.runtime.identity().name()
    }

    fn product_version(&self) -> &'static str {
        self.runtime.identity().version()
    }

    fn select_route(&mut self, route: AppRoute, cx: &mut Context<Self>) {
        self.active_route = route;
        self.navigation_scroll
            .scroll_to_item(route.navigation_item_index());
        cx.notify();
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

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .w(px(252.))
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
                    .id("capri-sidebar-navigation")
                    .role(Role::Navigation)
                    .aria_label("Navegação principal")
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

    fn top_bar(&self) -> Div {
        div()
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
        eyebrow: &'static str,
        title: &'static str,
        description: &'static str,
        accent: u32,
    ) -> Div {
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

    fn render_feedback(state: PageState) -> Div {
        let (label, title, description) = state.copy();
        let (background, accent) = match state {
            PageState::Empty => (design_tokens::SURFACE, design_tokens::EMPTY_ACCENT),
            PageState::Loading => (
                design_tokens::LOADING_SURFACE,
                design_tokens::LOADING_ACCENT,
            ),
            PageState::Error => (design_tokens::ERROR_SURFACE, design_tokens::ERROR),
        };

        div()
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

    fn render_content(&self) -> Div {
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
                .child(Self::render_feedback(PageState::Empty));
        }

        page
    }
}

impl Render for CapriRootView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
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
                            .id("capri-main-content")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.content_scroll)
                            .p_8()
                            .child(self.render_content()),
                    ),
            )
    }
}

/// Inicializa o runtime e executa o ciclo de vida da aplicação GPUI.
pub fn run() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("tab", FocusNext, None),
                KeyBinding::new("shift-tab", FocusPrevious, None),
                KeyBinding::new("enter", ActivateFocusedRoute, None),
                KeyBinding::new("space", ActivateFocusedRoute, None),
            ]);

            let runtime = ApplicationRuntime::start();
            let window_options = WindowOptions {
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
mod tests {
    use super::*;
    use gpui::TestApp;
    use std::collections::HashSet;

    #[test]
    fn route_catalog_has_unique_stable_ids() {
        let mut ids = HashSet::new();
        for route in AppRoute::ALL {
            assert!(ids.insert(route.id()));
            assert!(!route.label().is_empty());
        }
        assert_eq!(AppRoute::ALL.len(), 8);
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
        let expected = [1, 2, 4, 6, 7, 8, 9, 11];
        let mut indices = HashSet::new();

        for (route, expected_index) in AppRoute::ALL.into_iter().zip(expected) {
            assert_eq!(route.navigation_item_index(), expected_index);
            assert!(indices.insert(route.navigation_item_index()));
        }
    }

    #[test]
    fn page_states_have_distinct_user_guidance() {
        let empty = PageState::Empty.copy();
        let loading = PageState::Loading.copy();
        let error = PageState::Error.copy();

        assert_ne!(empty.0, loading.0);
        assert_ne!(loading.0, error.0);
        assert_ne!(empty.1, error.1);
        assert!(!empty.2.is_empty());
        assert!(!loading.2.is_empty());
        assert!(!error.2.is_empty());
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
        app.update(|cx| {
            cx.bind_keys([
                KeyBinding::new("tab", FocusNext, None),
                KeyBinding::new("shift-tab", FocusPrevious, None),
                KeyBinding::new("enter", ActivateFocusedRoute, None),
                KeyBinding::new("space", ActivateFocusedRoute, None),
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
            AppRoute::Providers,
            AppRoute::Conversations,
            AppRoute::Overview,
        ] {
            window.simulate_keystrokes("shift-tab space");
            assert_eq!(window.read(|view, _| view.active_route), expected_route);
        }
    }
}
