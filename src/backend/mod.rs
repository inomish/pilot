use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use freedesktop_desktop_entry::{Iter, default_paths, get_languages_from_env};
use freedesktop_icons::lookup;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Serialize, Deserialize)]
pub struct DesktopEntry {
    pub name: String,
    pub icon: PathBuf,
    pub exec: Vec<String>,
    pub id: String,
}

#[derive(Default, Serialize, Deserialize)]
pub struct History {
    pub apps: Vec<String>,
}

pub fn get_history() -> History {
    history_path()
        .and_then(|path| read_json(&path))
        .unwrap_or_else(|err| {
            log::warn!("ignoring history: {err:#}");
            History::default()
        })
}

pub fn get_desktop_entries(history: &History) -> Vec<DesktopEntry> {
    let mut entries = load_desktop_entries();

    entries.sort_by_key(|entry| {
        history
            .apps
            .iter()
            .position(|id| *id == entry.id)
            .unwrap_or(usize::MAX)
    });

    entries
}

fn load_desktop_entries() -> Vec<DesktopEntry> {
    if let Ok(cache_path) = cache_path()
        && cache_path.exists()
    {
        match read_json(&cache_path) {
            Ok(entries) => return entries,
            Err(err) => log::warn!("ignoring desktop entry cache: {err:#}"),
        }
    }

    populate_desktop_entries_cache()
}

pub fn populate_desktop_entries_cache() -> Vec<DesktopEntry> {
    let locales = get_languages_from_env();

    let entries: Vec<DesktopEntry> = Iter::new(default_paths())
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
                id: entry.id().to_string(),
            })
        })
        .collect();

    if let Err(err) = cache_path().and_then(|path| write_json(&path, &entries)) {
        log::warn!("failed to cache desktop entries: {err:#}");
    }

    entries
}

fn cache_path() -> Result<PathBuf> {
    data_file(dirs::cache_dir(), "cache.json")
}

fn history_path() -> Result<PathBuf> {
    data_file(dirs::state_dir(), "history.json")
}

fn data_file(base: Option<PathBuf>, name: &str) -> Result<PathBuf> {
    let dir = base
        .with_context(|| format!("could not find base directory for {name}"))?
        .join("pilot");

    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;

    Ok(dir.join(name))
}

pub fn append_history(history: &History, id: &str) -> Result<()> {
    let mut apps = history.apps.clone();

    apps.retain(|app| app != id);
    apps.insert(0, id.to_string());

    write_json(&history_path()?, &History { apps })
}

fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;

    serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
}

fn write_json<T: Serialize + ?Sized>(path: &Path, value: &T) -> Result<()> {
    let text = serde_json::to_string(value)?;

    fs::write(path, text).with_context(|| format!("failed to write {}", path.display()))
}
