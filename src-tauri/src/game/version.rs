//! Which version of Starsector is installed, such as "0.98.5a-RC10".

use std::{fs::File, io::Read, path::Path};

/// The game has no version file. Its program holds the name it shows in the
/// corner of the title screen, "Starsector 0.98.5a-RC10", in this class.
const CLASS: &str = "com/fs/starfarer/Version.class";
const NAME: &[u8] = b"Starsector ";

/// The version of the game in this core folder, or `None` if it can't be told.
pub fn read(core: &Path) -> Option<String> {
    let jar = File::open(core.join("starfarer_obf.jar")).ok()?;
    let mut class = vec![];
    zip::ZipArchive::new(jar)
        .ok()?
        .by_name(CLASS)
        .ok()?
        .read_to_end(&mut class)
        .ok()?;
    find(&class)
}

/// Text in a compiled class is written as its length in two bytes, then its characters.
fn find(class: &[u8]) -> Option<String> {
    (2..class.len()).find_map(|start| {
        if !class[start..].starts_with(NAME) {
            return None;
        }
        let length = u16::from_be_bytes([class[start - 2], class[start - 1]]) as usize;
        let version = class.get(start + NAME.len()..start + length)?;
        let version = std::str::from_utf8(version).ok()?.trim();
        (version.starts_with(|c: char| c.is_ascii_digit()) && !version.contains(' '))
            .then(|| version.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(words: &str) -> Vec<u8> {
        [
            &[1][..],
            &(words.len() as u16).to_be_bytes(),
            words.as_bytes(),
        ]
        .concat()
    }

    #[test]
    fn finds_the_version_among_other_text() {
        let class = [
            text("Starsector is loading"),
            text("Starsector 0.98.5a-RC10"),
            text("path"),
        ]
        .concat();
        assert_eq!(find(&class).as_deref(), Some("0.98.5a-RC10"));
        assert_eq!(find(&text("Starsector")), None);
        assert_eq!(find(b"Starsector 0.9"), None);
    }
}
