use std::path::PathBuf;

use tauri::{AppHandle, Manager, async_runtime::spawn_blocking};

use super::game_data::INSTALL_FOLDER;
use crate::{
    db::Database,
    error::{Error, Result},
    saves::{self, Campaign, Save},
};

fn install_folder(app: &AppHandle) -> Result<PathBuf> {
    let folder = app.state::<Database>().setting(INSTALL_FOLDER)?;
    folder
        .map(PathBuf::from)
        .ok_or_else(|| Error::Message("Choose your Starsector folder in Settings first.".into()))
}

/// The campaigns in the player's Starsector folder.
#[tauri::command]
pub async fn list_campaigns(app: AppHandle) -> Result<Vec<Campaign>> {
    let folder = install_folder(&app)?;
    spawn_blocking(move || saves::list(&folder)).await?
}

/// The star systems in one campaign.
#[tauri::command]
pub async fn read_campaign(app: AppHandle, id: String) -> Result<Save> {
    let folder = install_folder(&app)?;
    spawn_blocking(move || saves::read(&folder, &id)).await?
}
