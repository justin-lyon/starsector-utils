use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Response};

use crate::{
    db::Database,
    error::{Error, Result},
    game::{self, Library, Summary},
};

pub const INSTALL_FOLDER: &str = "install_folder";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    /// The Starsector folder the player chose, if they have.
    install_folder: Option<String>,
    /// Whether the game data has been imported, in the form this version of the app uses.
    ready: bool,
    pictures_folder: PathBuf,
    /// The version of Starsector the game data came from.
    game_version: Option<String>,
    /// Whether the game has been updated since then.
    outdated: bool,
}

fn library(app: &AppHandle) -> Result<Library> {
    Ok(Library::new(
        app.path().app_local_data_dir()?.join("game-data"),
    ))
}

/// It reads from the game's folder, so it's kept off the main thread.
#[tauri::command(async)]
pub fn get_setup(app: AppHandle, db: State<Database>) -> Result<Setup> {
    let library = library(&app)?;
    let install_folder = db.setting(INSTALL_FOLDER)?;
    let game_version = library.game_version();
    let installed = (install_folder.as_deref())
        .and_then(|folder| game::find_core(Path::new(folder)))
        .and_then(|core| game::version::read(&core));
    Ok(Setup {
        install_folder,
        outdated: installed.is_some() && installed != game_version,
        game_version,
        ready: library.is_ready(),
        pictures_folder: library.pictures(),
    })
}

/// Look for Starsector in the places it's usually installed.
#[tauri::command(async)]
pub fn find_install_folder(app: AppHandle) -> Option<PathBuf> {
    game::usual_folders(app.path().home_dir().ok())
        .into_iter()
        .find(|folder| game::find_core(folder).is_some())
}

/// Import everything from a Starsector folder, replacing what was imported
/// before. If it fails, the old data and the old folder setting stay.
#[tauri::command]
pub async fn set_install_folder(app: AppHandle, folder: PathBuf) -> Result<Summary> {
    let library = library(&app)?;
    let from = folder.clone();
    let summary = tauri::async_runtime::spawn_blocking(move || library.rebuild(&from)).await??;
    let folder = folder.to_str().ok_or_else(|| {
        Error::Message("That folder’s name has characters the app can’t store.".into())
    })?;
    app.state::<Database>()
        .set_setting(INSTALL_FOLDER, folder)?;
    Ok(summary)
}

/// The imported ships, fittings, hullmods and limits, as one JSON object.
#[tauri::command]
pub async fn load_game_data(app: AppHandle) -> Result<Response> {
    Ok(Response::new(library(&app)?.read()?))
}
