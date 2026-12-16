//! Shell mínimo da aplicação desktop Capri.
//!
//! GPUI permanece restrita a esta crate. A view apenas projeta estado imutável
//! da camada Application e não executa operações de rede, disco ou sistema.

use capri_application::ApplicationRuntime;
use gpui::prelude::*;
use gpui::{App, Context, QuitMode, Render, TitlebarOptions, Window, WindowOptions, div};

/// View raiz mínima da janela Capri.
pub struct CapriRootView {
    runtime: ApplicationRuntime,
}

impl CapriRootView {
    /// Cria a view com o runtime já inicializado pela camada Application.
    pub fn new(runtime: ApplicationRuntime) -> Self {
        Self { runtime }
    }

    fn product_name(&self) -> &'static str {
        self.runtime.identity().name()
    }
}

impl Render for CapriRootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(self.product_name())
    }
}

/// Inicializa o runtime e executa o ciclo de vida da aplicação GPUI.
pub fn run() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let runtime = ApplicationRuntime::start();
            let window_options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Capri".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };

            // open_window é assíncrono nesta versão de GPUI. O Task é destacado
            // com registro de erro para que falhas de criação não virem panic.
            cx.open_window(window_options, move |_window, cx| {
                cx.new(|_| CapriRootView::new(runtime))
            })
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestApp;

    #[test]
    fn gpui_can_create_the_capri_root_view() {
        let mut app = TestApp::new();
        let window = app.open_window(|_, _| CapriRootView::new(ApplicationRuntime::start()));

        assert_eq!(window.read(|view, _| view.product_name()), "Capri");
    }
}
