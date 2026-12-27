// These aren't async, so they run in the order the window sends them.
use tauri::State;

use crate::{db::Database, error::Result};

#[tauri::command]
pub fn list_favorite_ships(db: State<Database>) -> Result<Vec<String>> {
    db.favorite_ships()
}

#[tauri::command]
pub fn set_favorite_ship(db: State<Database>, ship_id: String, favorite: bool) -> Result<()> {
    db.set_favorite_ship(&ship_id, favorite)
}
