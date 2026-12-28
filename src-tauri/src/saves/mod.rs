//! Finds the campaigns in a Starsector folder and reads the star systems out of them.
//! Saves are only ever read, never changed.

mod parse;

use std::{
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};

use quick_xml::{Reader, events::Event};
use serde::Serialize;

use crate::{
    error::{Error, Result},
    game::find_core,
};
pub use parse::Save;

/// A campaign as the list shows it, from the save's small summary file.
#[derive(Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Campaign {
    /// The save's folder name.
    pub id: String,
    pub character: Option<String>,
    pub level: Option<u32>,
    pub location: Option<String>,
    /// The date in the game, in milliseconds since 1970. It's a very negative number.
    pub game_date: Option<i64>,
    /// When it was saved, as the game writes it: "2026-12-25 15:01:06.375 UTC".
    pub saved: Option<String>,
    /// When the file last changed, in milliseconds since 1970.
    pub modified: u64,
}

fn message(text: &str) -> Error {
    Error::Message(text.into())
}

/// The saves folder. It's beside the game's files, but how near depends on the system.
fn saves_folder(install: &Path) -> Result<PathBuf> {
    let core = find_core(install).ok_or_else(|| {
        message("Your Starsector folder isn’t there anymore. Choose it again in Settings.")
    })?;
    let inside = core
        .ancestors()
        .take_while(|folder| folder.starts_with(install));
    // The parent is for when the player chose starsector-core itself.
    (inside.chain(install.parent()).map(|folder| folder.join("saves")))
        .find(|saves| saves.is_dir())
        .ok_or_else(|| message("There’s no saves folder in your Starsector folder yet. Save a campaign in the game first."))
}

/// Every campaign in the Starsector folder, in no particular order.
pub fn list(install: &Path) -> Result<Vec<Campaign>> {
    let mut campaigns = vec![];
    for entry in fs::read_dir(saves_folder(install)?)?.flatten() {
        let Ok(info) = fs::metadata(entry.path().join("campaign.xml")) else {
            continue;
        };
        let modified = info
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok());
        campaigns.push(Campaign {
            id: entry.file_name().to_string_lossy().into_owned(),
            modified: modified.map_or(0, |time| time.as_millis() as u64),
            // A campaign without a readable summary can still be opened.
            ..fs::read(entry.path().join("descriptor.xml"))
                .map(|xml| summary(&xml))
                .unwrap_or_default()
        });
    }
    Ok(campaigns)
}

/// Read descriptor.xml. Only the values directly inside the outer tag matter:
/// a list of mods further in repeats some of the names.
fn summary(xml: &[u8]) -> Campaign {
    let mut campaign = Campaign::default();
    let xml = String::from_utf8_lossy(xml);
    let mut reader = Reader::from_str(&xml);
    let mut depth = 0;
    let mut path: [String; 2] = Default::default();
    let mut text = String::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => {
                depth += 1;
                if let 2 | 3 = depth {
                    path[depth - 2] = tag.name().as_ref().into();
                }
                text.clear();
            }
            Ok(Event::Text(part)) => text.push_str(&part),
            Ok(Event::GeneralRef(entity)) => text.push_str(&parse::resolve(&entity)),
            Ok(Event::End(_)) => {
                let value = text.trim();
                let words = (!value.is_empty()).then(|| value.to_string());
                match (depth, path[0].as_str(), path[1].as_str()) {
                    (2, "characterName", _) => campaign.character = words,
                    (2, "characterLevel", _) => campaign.level = value.parse().ok(),
                    (2, "locDesc", _) => campaign.location = words,
                    (2, "saveDate", _) => campaign.saved = words,
                    (3, "gameDate", "timestamp") => campaign.game_date = value.parse().ok(),
                    _ => {}
                }
                text.clear();
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) | Err(_) => return campaign,
            Ok(_) => {}
        }
    }
}

/// Read one campaign. `id` comes from `list`.
pub fn read(install: &Path, id: &str) -> Result<Save> {
    let mut parts = Path::new(id).components();
    if !matches!(
        (parts.next(), parts.next()),
        (Some(Component::Normal(_)), None)
    ) {
        return Err(message("That isn’t one of your campaigns."));
    }
    let file = saves_folder(install)?.join(id).join("campaign.xml");
    if !file.is_file() {
        return Err(message(
            "That campaign is gone. It may have been deleted in the game.",
        ));
    }
    parse::parse(&unpack(fs::read(file)?)?)
}

/// The game can compress its saves.
fn unpack(bytes: Vec<u8>) -> Result<Vec<u8>> {
    let mut xml = vec![];
    let unpacked = if bytes.starts_with(&[0x1f, 0x8b]) {
        flate2::read::MultiGzDecoder::new(bytes.as_slice())
            .read_to_end(&mut xml)
            .map_err(|_| ())
    } else if bytes.starts_with(b"PK") {
        (zip::ZipArchive::new(std::io::Cursor::new(&bytes)).map_err(|_| ())).and_then(
            |mut archive| {
                archive
                    .by_index(0)
                    .map_err(|_| ())?
                    .read_to_end(&mut xml)
                    .map_err(|_| ())
            },
        )
    } else {
        return Ok(bytes);
    };
    unpacked
        .map_err(|()| message("This save is compressed, and the compressed file is damaged."))?;
    Ok(xml)
}

#[cfg(test)]
mod tests;
