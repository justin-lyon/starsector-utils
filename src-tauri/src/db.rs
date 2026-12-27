//! The app's database: settings, saved fittings, and the fitting in progress for each ship.

use std::{
    collections::BTreeMap,
    path::Path,
    sync::{LazyLock, Mutex, MutexGuard},
};

use rusqlite::{Connection, OptionalExtension, params};
use rusqlite_migration::{M, Migrations};
use serde::{Deserialize, Serialize};

use crate::error::Result;

// Add new steps to the end. Never change one that people already have.
static MIGRATIONS: LazyLock<Migrations> =
    LazyLock::new(|| Migrations::new(vec![M::up(include_str!("../migrations/001_initial.sql"))]));

/// What's fitted to a ship. The rules for what fits live in the window's `fitting.js`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fit {
    /// Weapon ids by mount id.
    pub weapons: BTreeMap<String, String>,
    /// Fighter wing ids, one for each bay. An empty bay is `None`.
    pub wings: Vec<Option<String>>,
    pub hullmods: Vec<String>,
    /// Hullmods the player has built in.
    pub s_mods: Vec<String>,
    pub vents: u32,
    pub capacitors: u32,
    #[serde(default)]
    pub name: String,
    /// The version of Starsector it was made for. Fittings saved before this was recorded have none.
    #[serde(default)]
    pub game_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedFitting {
    pub id: String,
    pub name: String,
    pub ship_id: String,
    pub fit: Fit,
    /// Milliseconds since 1970.
    pub saved_at: i64,
}

pub struct Database(Mutex<Connection>);

impl Database {
    pub fn open(file: &Path) -> Result<Self> {
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let connection = Connection::open(file)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        Self::prepare(connection)
    }

    fn prepare(mut connection: Connection) -> Result<Self> {
        MIGRATIONS.to_latest(&mut connection)?;
        Ok(Self(Mutex::new(connection)))
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // A panic elsewhere can't leave SQLite half-written, so carry on.
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .connection()
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.connection().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }

    /// Every saved fitting, newest first.
    pub fn fittings(&self) -> Result<Vec<SavedFitting>> {
        let connection = self.connection();
        let mut query = connection.prepare(
            "SELECT id, name, ship_id, fit, saved_at FROM fittings ORDER BY saved_at DESC, rowid",
        )?;
        let rows = query.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get::<_, String>(3)?,
                row.get(4)?,
            ))
        })?;
        rows.map(|row| {
            let (id, name, ship_id, fit, saved_at) = row?;
            Ok(SavedFitting {
                id,
                name,
                ship_id,
                fit: serde_json::from_str(&fit)?,
                saved_at,
            })
        })
        .collect()
    }

    /// Add fittings, replacing any with the same id. Either all of them are saved or none.
    pub fn save_fittings(&self, fittings: &[SavedFitting]) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for f in fittings {
            transaction.execute(
                "INSERT INTO fittings (id, name, ship_id, fit, saved_at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (id) DO UPDATE SET name = excluded.name, ship_id = excluded.ship_id, fit = excluded.fit, saved_at = excluded.saved_at",
                params![f.id, f.name, f.ship_id, serde_json::to_string(&f.fit)?, f.saved_at],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn delete_fitting(&self, id: &str) -> Result<()> {
        self.connection()
            .execute("DELETE FROM fittings WHERE id = ?1", [id])?;
        Ok(())
    }

    /// The fitting in progress for each ship, by ship id.
    pub fn drafts(&self) -> Result<BTreeMap<String, Fit>> {
        let connection = self.connection();
        let mut query = connection.prepare("SELECT ship_id, fit FROM drafts")?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, row.get::<_, String>(1)?)))?;
        rows.map(|row| {
            let (ship_id, fit) = row?;
            Ok((ship_id, serde_json::from_str(&fit)?))
        })
        .collect()
    }

    pub fn save_draft(&self, ship_id: &str, fit: &Fit) -> Result<()> {
        self.connection().execute(
            "INSERT INTO drafts (ship_id, fit) VALUES (?1, ?2) ON CONFLICT (ship_id) DO UPDATE SET fit = excluded.fit",
            [ship_id, &serde_json::to_string(fit)?],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn database() -> Database {
        Database::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }
    fn fitting(id: &str, name: &str, saved_at: i64) -> SavedFitting {
        let fit = serde_json::from_str(
            r#"{"weapons":{"WS 001":"gun"},"wings":[null,"wing"],"hullmods":["a"],"sMods":["b"],"vents":3,"capacitors":4,"name":""}"#,
        )
        .unwrap();
        SavedFitting {
            id: id.into(),
            name: name.into(),
            ship_id: "ship".into(),
            fit,
            saved_at,
        }
    }

    #[test]
    fn migrations_are_valid() {
        MIGRATIONS.validate().unwrap();
    }

    #[test]
    fn settings_are_replaced() {
        let db = database();
        assert_eq!(db.setting("folder").unwrap(), None);
        db.set_setting("folder", "one").unwrap();
        db.set_setting("folder", "two").unwrap();
        assert_eq!(db.setting("folder").unwrap().as_deref(), Some("two"));
    }

    #[test]
    fn fittings_are_saved_replaced_and_deleted() {
        let db = database();
        db.save_fittings(&[fitting("1", "Old", 1), fitting("2", "New", 2)])
            .unwrap();
        db.save_fittings(&[fitting("1", "Renamed", 1)]).unwrap();
        assert_eq!(
            db.fittings().unwrap(),
            [fitting("2", "New", 2), fitting("1", "Renamed", 1)]
        );
        db.delete_fitting("2").unwrap();
        assert_eq!(db.fittings().unwrap().len(), 1);
    }

    #[test]
    fn the_game_version_is_kept_and_older_fittings_have_none() {
        let db = database();
        let mut new = fitting("1", "New", 1);
        assert_eq!(new.fit.game_version, None);
        new.fit.game_version = Some("0.98.5a-RC10".into());
        db.save_fittings(std::slice::from_ref(&new)).unwrap();
        assert_eq!(db.fittings().unwrap(), [new]);
    }

    #[test]
    fn drafts_survive_reopening() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("new/app.db");
        let fit = fitting("1", "", 1).fit;
        Database::open(&file)
            .unwrap()
            .save_draft("ship", &fit)
            .unwrap();
        assert_eq!(
            Database::open(&file).unwrap().drafts().unwrap()["ship"],
            fit
        );
    }
}
