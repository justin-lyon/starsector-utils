//! Reads a copy of Starsector and builds the app's own data from it.
//!
//! The game's files are never changed, and nothing from them is part of this
//! project: they're licensed, so every player imports from their own copy.

pub mod csv;
pub mod fittings;
pub mod hullmods;
pub mod java_numbers;
pub mod loose_json;
pub mod ships;
pub mod source;
pub mod values;
pub mod version;

use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::error::{Error, Result};
use source::Source;

/// Raise this when the imported files change shape, so older imports get rebuilt.
const DATA_VERSION: &str = "3";
const SHIP_TABLE: &str = "data/hulls/ship_data.csv";

/// The folder holding the game's `data` and `graphics`. It's inside the install
/// folder on Windows, inside the app on macOS, and the install folder itself on Linux.
pub fn find_core(folder: &Path) -> Option<PathBuf> {
    [
        "starsector-core",
        "",
        "Contents/Resources/Java",
        "Starsector.app/Contents/Resources/Java",
    ]
    .iter()
    .map(|inner| {
        if inner.is_empty() {
            folder.to_path_buf()
        } else {
            folder.join(inner)
        }
    })
    .find(|core| core.join(SHIP_TABLE).is_file())
}

/// Where Starsector is usually installed on this system.
pub fn usual_folders(home: Option<PathBuf>) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    if cfg!(target_os = "windows") {
        folders.extend(
            [
                r"C:\Program Files (x86)\Fractal Softworks\Starsector",
                r"C:\Program Files\Fractal Softworks\Starsector",
                r"C:\Games\Starsector",
                r"D:\Games\Starsector",
            ]
            .map(PathBuf::from),
        );
    } else if cfg!(target_os = "macos") {
        folders.push("/Applications/Starsector.app".into());
    }
    if let Some(home) = home {
        folders.extend(
            [
                "starsector",
                "Starsector",
                "Games/starsector",
                "Games/Starsector",
                "Applications/Starsector.app",
            ]
            .map(|name| home.join(name)),
        );
    }
    folders
}

/// What an import produced, for telling the player.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub ships: usize,
    pub weapons: usize,
    pub wings: usize,
    pub loadouts: usize,
    pub hullmods: usize,
    pub pictures: usize,
    /// Things that were skipped, in plain words.
    pub warnings: Vec<String>,
}

/// The app's copy of the game's data: four JSON files and a folder of pictures.
pub struct Library {
    folder: PathBuf,
}

impl Library {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }
    pub fn pictures(&self) -> PathBuf {
        self.folder.join("pictures")
    }
    fn beside(&self, ending: &str) -> PathBuf {
        self.folder.with_extension(ending)
    }

    pub fn is_ready(&self) -> bool {
        // An import that was cut off in the middle of swapping folders leaves the old one aside.
        let old = self.beside("old");
        if !self.folder.exists() && old.exists() {
            let _ = fs::rename(&old, &self.folder);
        }
        fs::read_to_string(self.folder.join("version")).is_ok_and(|v| v == DATA_VERSION)
    }

    /// The version of Starsector this was imported from.
    pub fn game_version(&self) -> Option<String> {
        fs::read_to_string(self.folder.join("game-version")).ok()
    }

    /// All four files as one JSON object, without taking the time to understand them.
    pub fn read(&self) -> Result<String> {
        let part = |name: &str| fs::read_to_string(self.folder.join(name));
        Ok(format!(
            r#"{{"ships":{},"fittings":{},"hullmods":{},"limits":{}}}"#,
            part("ships.json")?,
            part("fittings.json")?,
            part("hullmods.json")?,
            part("limits.json")?
        ))
    }

    /// Delete the current data and build it again from an install folder.
    /// The new data is built to one side first, so a failed import changes nothing.
    pub fn rebuild(&self, install: &Path) -> Result<Summary> {
        let core = find_core(install).ok_or_else(|| {
            Error::Message("Starsector’s files aren’t in that folder. Choose the folder where Starsector is installed.".into())
        })?;
        let (new, old) = (self.beside("new"), self.beside("old"));
        remove(&new)?;
        let summary = match build(&core, &new) {
            Ok(summary) => summary,
            Err(error) => {
                let _ = remove(&new);
                return Err(error);
            }
        };

        remove(&old)?;
        if self.folder.exists() {
            fs::rename(&self.folder, &old)?;
        }
        if let Err(error) = fs::rename(&new, &self.folder) {
            let _ = fs::rename(&old, &self.folder);
            return Err(error.into());
        }
        // Leftovers are cleared by the next import if this can't do it now.
        let _ = remove(&old);
        Ok(summary)
    }
}

fn remove(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn build(core: &Path, to: &Path) -> Result<Summary> {
    let mut source = Source::read(core)?;
    let ships = ships::build(&source);
    let hullmods = hullmods::build(&source);
    let (fittings, notes) = fittings::build(&source, &ships);
    let mut warnings = std::mem::take(&mut source.warnings);
    warnings.extend(notes);

    if ships.is_empty() || fittings.weapons.is_empty() || hullmods.is_empty() {
        return Err(Error::Message("Some of Starsector’s files are missing or couldn’t be read. Check that the game starts, then try again.".into()));
    }

    fs::create_dir_all(to)?;
    match version::read(core) {
        Some(version) => fs::write(to.join("game-version"), version)?,
        None => warnings.push("Couldn’t tell which version of Starsector this is.".into()),
    }
    fs::write(to.join("ships.json"), serde_json::to_vec(&ships)?)?;
    fs::write(to.join("fittings.json"), serde_json::to_vec(&fittings)?)?;
    fs::write(to.join("hullmods.json"), serde_json::to_vec(&hullmods)?)?;
    let limits = hullmods::limits(&source);
    fs::write(to.join("limits.json"), serde_json::to_vec(&limits)?)?;

    let sprites: BTreeSet<&str> = (ships.iter().map(|s| &s.sprite))
        .chain(
            fittings
                .weapons
                .iter()
                .flat_map(|w| [&w.sprite, &w.gun_sprite]),
        )
        .chain(fittings.wings.iter().map(|w| &w.sprite))
        .chain(hullmods.iter().map(|m| &m.sprite))
        .filter_map(|sprite| sprite.as_deref())
        .collect();
    let mut pictures = 0;
    for sprite in sprites {
        // Stay inside the game's graphics folder.
        let inside = Path::new(sprite)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
        let from = core.join("graphics").join(sprite);
        if !inside || !from.is_file() {
            warnings.push(format!("Missing picture: {sprite}"));
            continue;
        }
        let target = to.join("pictures").join(sprite);
        if let Some(folder) = target.parent() {
            fs::create_dir_all(folder)?;
        }
        // Copies the contents only, so a read-only game file doesn't make a read-only copy.
        fs::write(target, fs::read(from)?)?;
        pictures += 1;
    }
    // Written last: it marks the import as complete.
    fs::write(to.join("version"), DATA_VERSION)?;

    Ok(Summary {
        ships: ships.len(),
        weapons: fittings.weapons.len(),
        wings: fittings.wings.len(),
        loadouts: fittings.loadouts.len(),
        hullmods: hullmods.len(),
        pictures,
        warnings,
    })
}

#[cfg(test)]
mod tests;
