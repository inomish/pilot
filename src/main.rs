mod backend;
mod ui;

use gpui_kit::{
    AppContext, Bounds, Size, TaskExt, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, application,
    layer_shell::{Anchor, KeyboardInteractivity, LayerShellOptions},
    point, px,
};

use crate::ui::Main;

fn main() {
    env_logger::init();
    let refresh = std::thread::spawn(backend::populate_desktop_entries_cache);

    application().run(|cx| {
        gpui_kit::init(cx);
        cx.intercept_keystrokes(|ev, _, cx| {
            if ev.keystroke.key == "escape" {
                cx.quit();
            }
        })
        .detach();
        cx.open_window(
            WindowOptions {
                titlebar: None,
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: point(px(0.), px(0.)),
                    size: Size::new(px(0.), px(0.)),
                })),
                app_id: Some("Pilot".to_string()),
                window_background: WindowBackgroundAppearance::Transparent,
                kind: WindowKind::LayerShell(LayerShellOptions {
                    namespace: "gpui".to_string(),
                    anchor: Anchor::TOP | Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                    keyboard_interactivity: KeyboardInteractivity::Exclusive,
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Main::new(window, cx)),
        )
        .detach_and_log_err(cx);
    });

    // Keep alive to write cache
    let _ = refresh.join();
}
