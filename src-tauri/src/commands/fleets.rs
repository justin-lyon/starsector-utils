// These aren't async, so they run in the order the window sends them.
use tauri::State;

use crate::{
    db::{Database, Fleet},
    error::Result,
};

#[tauri::command]
pub fn list_fleets(db: State<Database>) -> Result<Vec<Fleet>> {
    db.fleets()
}

#[tauri::command]
pub fn save_fleet(db: State<Database>, fleet: Fleet) -> Result<()> {
    db.save_fleet(&fleet)
}

#[tauri::command]
pub fn save_fleet_order(db: State<Database>, ids: Vec<String>) -> Result<()> {
    db.save_fleet_order(&ids)
}

#[tauri::command]
pub fn delete_fleet(db: State<Database>, id: String) -> Result<()> {
    db.delete_fleet(&id)
}
