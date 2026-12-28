use serde::{Serialize, Serializer};

/// Anything a command can fail with. The window receives the message as text.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Message(String),
    #[error("The app couldn’t read or write a file: {0}")]
    Io(#[from] std::io::Error),
    #[error("The app’s database had a problem: {0}")]
    Database(#[from] rusqlite::Error),
    #[error(
        "Your fittings and settings were saved by a newer version of Starsector Utils. Install the latest version to open them: github.com/justin-lyon/starsector-utils/releases"
    )]
    NewerDatabase,
    #[error("The app’s database couldn’t be updated: {0}")]
    Migration(#[from] rusqlite_migration::Error),
    #[error("The app’s data couldn’t be read: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
