use freedesktop_desktop_entry::{Iter, default_paths, get_languages_from_env};

pub struct DesktopEntry {
    pub name: String,
}

pub fn get_desktop_entries() -> Vec<DesktopEntry> {
    let locales = get_languages_from_env();

    Iter::new(default_paths())
        .entries(Some(&locales))
        .filter_map(|entry| {
            Some(DesktopEntry {
                name: entry.name(&locales)?.into_owned(),
            })
        })
        .collect()
}
