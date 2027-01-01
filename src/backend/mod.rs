use std::{fs, path::PathBuf};

use anyhow::{Context, Result};
use freedesktop_desktop_entry::{Iter, default_paths, get_languages_from_env};
use freedesktop_icons::lookup;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct DesktopEntry {
    pub name: String,
    pub icon: PathBuf,
    pub exec: Vec<String>,
}

pub fn get_desktop_entries() -> Vec<DesktopEntry> {
    if let Ok(cache_path) = cache_path()
        && cache_path.exists()
    {
        match DesktopEntry::from_file(cache_path) {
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
            })
        })
        .collect();

    if let Err(err) = write_cache(&entries) {
        log::warn!("failed to cache desktop entries: {err:#}");
    }

    entries
}

impl DesktopEntry {
    fn from_file(path: PathBuf) -> Result<Vec<DesktopEntry>> {
        let text = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;

        serde_json::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))
    }
}

fn write_cache(entries: &[DesktopEntry]) -> Result<()> {
    let path = cache_path()?;
    let text = serde_json::to_string(entries)?;

    fs::write(&path, text).with_context(|| format!("failed to write {}", path.display()))
}

fn cache_path() -> Result<PathBuf> {
    let dir = dirs::cache_dir()
        .context("could not find cache directory")?
        .join("pilot");

    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;

    Ok(dir.join("config.json"))
}
