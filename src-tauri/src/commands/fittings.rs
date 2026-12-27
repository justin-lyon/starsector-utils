// These aren't async, so they run in the order the window sends them.
use std::collections::BTreeMap;

use tauri::State;

use crate::{
    db::{Database, Fit, SavedFitting},
    error::Result,
};

#[tauri::command]
pub fn list_fittings(db: State<Database>) -> Result<Vec<SavedFitting>> {
    db.fittings()
}

#[tauri::command]
pub fn save_fittings(db: State<Database>, fittings: Vec<SavedFitting>) -> Result<()> {
    db.save_fittings(&fittings)
}

#[tauri::command]
pub fn delete_fitting(db: State<Database>, id: String) -> Result<()> {
    db.delete_fitting(&id)
}

#[tauri::command]
pub fn list_drafts(db: State<Database>) -> Result<BTreeMap<String, Fit>> {
    db.drafts()
}

#[tauri::command]
pub fn save_draft(db: State<Database>, ship_id: String, fit: Fit) -> Result<()> {
    db.save_draft(&ship_id, &fit)
}
