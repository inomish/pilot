mod backend;
mod ui;

use std::{
    env::temp_dir,
    fs::{File, read_to_string, remove_file},
    io::Write,
    path::PathBuf,
    process::id,
};

use anyhow::{Result, bail};
use gpui_kit::{
    AppContext, Bounds, Size, TaskExt, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, application,
    layer_shell::{Anchor, KeyboardInteractivity, LayerShellOptions},
    point, px,
};
use nix::{
    sys::signal::{Signal, kill},
    unistd::Pid,
};

use crate::ui::Main;

fn main() {
    env_logger::init();

    let path = temp_dir().join("pilot.lock");
    if let Ok(pid) = get_running_instance_pid(&path) {
        match kill(Pid::from_raw(pid), Signal::SIGTERM) {
            Ok(()) => {
                if let Err(e) = remove_file(&path) {
                    eprintln!("could not delete lock file: {e}");
                }

                return;
            }
            Err(e) => eprintln!("could not kill {pid}: {e}"),
        }
    }

    let refresh = std::thread::spawn(backend::populate_desktop_entries_cache);

    if let Err(e) = create_running_file(&path) {
        eprintln!("could not create lock file: {e}");
    }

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

    if let Err(e) = remove_file(&path) {
        eprintln!("could not delete lock file: {e}");
    }

    // Keep alive to write cache
    let _ = refresh.join();
}

fn create_running_file(path: &PathBuf) -> Result<()> {
    let pid = id();

    let mut file = File::create(path)?;
    write!(file, "{pid}")?;

    Ok(())
}

fn get_running_instance_pid(path: &PathBuf) -> Result<i32> {
    let contents = read_to_string(path)?;
    let pid = contents.trim();

    if pid.is_empty() {
        bail!("could not get pid: {} is empty", path.display());
    }

    Ok(pid.parse()?)
}
