//! Every game file an import needs, read and parsed.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

use serde_json::Value;
use walkdir::WalkDir;

use super::{
    csv::{self, Row},
    loose_json,
};
use crate::error::{Error, Result};

#[derive(Default)]
pub struct Source {
    pub hulls: Vec<Value>,
    pub skins: Vec<Value>,
    pub weapon_files: Vec<Value>,
    pub projectiles: Vec<Value>,
    pub variants: Vec<Value>,
    pub ship_data: Vec<Row>,
    pub wings: Vec<Row>,
    pub hullmods: Vec<Row>,
    pub systems: Vec<Row>,
    pub weapons: Vec<Row>,
    pub descriptions: Vec<Row>,
    /// The game's settings.json, or null if it can't be read.
    pub settings: Value,
    /// Java source by class name, such as "HeavyArmor".
    pub classes: HashMap<String, String>,
    pub warnings: Vec<String>,
}

fn read_text(file: &Path) -> std::io::Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(file)?).into_owned())
}

/// Every file with this extension, subfolders included, in a steady order.
fn files(folder: &Path, extension: &str) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = WalkDir::new(folder)
        .into_iter()
        .flatten()
        .filter(|entry| {
            entry.file_type().is_file() && entry.path().extension().is_some_and(|e| e == extension)
        })
        .map(|entry| entry.into_path())
        .collect();
    found.sort();
    found
}

impl Source {
    pub fn read(core: &Path) -> Result<Self> {
        let data = core.join("data");
        let table = |path: &str| {
            read_text(&data.join(path))
                .map(|text| csv::parse(&text))
                .map_err(|error| {
                    Error::Message(format!("Couldn’t read Starsector’s {path}: {error}"))
                })
        };
        let mut warnings = vec![];
        let mut folder = |path: &str, extension: &str| -> Vec<Value> {
            files(&data.join(path), extension)
                .into_iter()
                .filter_map(|file| {
                    let parsed = read_text(&file)
                        .map_err(|e| e.to_string())
                        .and_then(|text| loose_json::parse(&text));
                    parsed
                        .map_err(|error| {
                            warnings.push(format!(
                                "Skipped {}: {error}",
                                file.file_name().unwrap_or_default().to_string_lossy()
                            ))
                        })
                        .ok()
                })
                .collect()
        };
        let mut source = Self {
            hulls: folder("hulls", "ship"),
            skins: folder("hulls/skins", "skin"),
            weapon_files: folder("weapons", "wpn"),
            projectiles: folder("weapons", "proj"),
            variants: folder("variants", "variant"),
            ship_data: table("hulls/ship_data.csv")?,
            wings: table("hulls/wing_data.csv")?,
            hullmods: table("hullmods/hull_mods.csv")?,
            systems: table("shipsystems/ship_systems.csv")?,
            weapons: table("weapons/weapon_data.csv")?,
            descriptions: table("strings/descriptions.csv")?,
            settings: Value::Null,
            classes: HashMap::new(),
            warnings: vec![],
        };
        source.warnings = warnings;
        match read_text(&data.join("config/settings.json"))
            .map_err(|error| error.to_string())
            .and_then(|text| loose_json::parse(&text))
        {
            Ok(settings) => source.settings = settings,
            Err(error) => (source.warnings).push(format!("Skipped settings.json: {error}")),
        }
        source.read_classes(core, &data);
        Ok(source)
    }

    /// Hullmod numbers are in Java files: some loose, most in starfarer.api.zip.
    fn read_classes(&mut self, core: &Path, data: &Path) {
        if let Err(error) = self.read_zipped_classes(&core.join("starfarer.api.zip")) {
            self.warnings.push(format!("Some hullmod numbers are missing, because starfarer.api.zip couldn’t be read: {error}"));
        }
        for file in files(data, "java") {
            if let (Some(name), Ok(code)) = (file.file_stem(), read_text(&file)) {
                self.classes
                    .insert(name.to_string_lossy().into_owned(), code);
            }
        }
    }

    fn read_zipped_classes(
        &mut self,
        file: &Path,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let mut archive = zip::ZipArchive::new(File::open(file)?)?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let Some(name) = entry
                .name()?
                .strip_suffix(".java")
                .and_then(|n| n.rsplit('/').next())
                .map(String::from)
            else {
                continue;
            };
            let mut code = vec![];
            entry.read_to_end(&mut code)?;
            self.classes
                .insert(name, String::from_utf8_lossy(&code).into_owned());
        }
        Ok(())
    }
}
