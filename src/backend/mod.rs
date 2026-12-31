use std::path::PathBuf;

use freedesktop_desktop_entry::{Iter, default_paths, get_languages_from_env};
use freedesktop_icons::lookup;

pub struct DesktopEntry {
    pub name: String,
    pub icon: PathBuf,
    pub exec: Vec<String>,
}

pub fn get_desktop_entries() -> Vec<DesktopEntry> {
    let locales = get_languages_from_env();

    Iter::new(default_paths())
        .entries(Some(&locales))
        .filter(|entry| !entry.no_display())
        .filter_map(|entry| {
            let icon = lookup(entry.icon().unwrap_or_default())
                .with_size(64)
                .find()
                .or_else(|| {
                    lookup("application-x-executable")
                        .with_theme("Adwaita")
                        .with_size(64)
                        .find()
                })
                .or_else(|| lookup("pilot-fallback").with_size(32).find())
                .expect("no icon or fallback found");

            Some(DesktopEntry {
                name: entry.name(&locales)?.into_owned(),
                icon,
                exec: entry.parse_exec().ok()?,
            })
        })
        .collect()
}
