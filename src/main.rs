use gpui::{
    AppContext, Bounds, Context, IntoElement, ParentElement, Render, Size, Styled, Window,
    WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, div,
    layer_shell::{Anchor, KeyboardInteractivity, LayerShellOptions},
    point, px, white,
};
use gpui_platform::application;

struct Main;

impl Render for Main {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .text_color(white())
            .child("Hello, World!")
    }
}

fn main() {
    env_logger::init();
    application().run(|cx| {
        cx.open_window(
            WindowOptions {
                titlebar: None,
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: Size::new(px(500.), px(200.)),
                })),
                app_id: Some("Pilot".to_string()),
                window_background: WindowBackgroundAppearance::Transparent,
                kind: WindowKind::LayerShell(LayerShellOptions {
                    namespace: "gpui".to_string(),
                    anchor: Anchor::empty(),
                    keyboard_interactivity: KeyboardInteractivity::None,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Main),
        )
        .detach();
    });
}
