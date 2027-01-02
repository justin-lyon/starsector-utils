//! The app's database: settings, saved fittings, the fitting in progress for each ship, favorite ships, and fleets.

use std::{
    collections::BTreeMap,
    path::Path,
    sync::{LazyLock, Mutex, MutexGuard},
};

use rusqlite::{Connection, OptionalExtension, params};
use rusqlite_migration::{M, MigrationDefinitionError, Migrations};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

// Add new steps to the end. Never change one that people already have.
static MIGRATIONS: LazyLock<Migrations> = LazyLock::new(|| {
    Migrations::new(vec![
        M::up(include_str!("../migrations/001_initial.sql")),
        M::up(include_str!("../migrations/002_favorite_ships.sql")),
        M::up(include_str!("../migrations/003_fleets.sql")),
        M::up(include_str!("../migrations/004_fleet_counts.sql")),
        M::up(include_str!("../migrations/005_fleet_order.sql")),
    ])
});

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

/// A named group of saved fittings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    pub id: String,
    pub name: String,
    pub description: String,
    /// In order.
    pub fittings: Vec<FleetFitting>,
    /// Where the player put it among the fleets, if they have.
    #[serde(default)]
    pub position: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FleetFitting {
    /// A saved fitting's id.
    pub id: String,
    /// How many ships use it.
    pub count: u32,
}

/// Bring over the database from when the app was called Starsector Utils, unless
/// there's already a new one. The old one is left where it is.
pub fn copy_from_starsector_utils(old: &Path, new: &Path) -> Result<()> {
    if new.exists() || !old.exists() {
        return Ok(());
    }
    if let Some(folder) = new.parent() {
        std::fs::create_dir_all(folder)?;
    }
    // Copy it under another name first, so an interrupted copy is never opened.
    let unfinished = new.with_extension("copying");
    if unfinished.exists() {
        std::fs::remove_file(&unfinished)?;
    }
    // SQLite makes the copy, to include changes that are still in the `-wal` file.
    Connection::open(old)?.execute("VACUUM INTO ?1", [unfinished.to_string_lossy()])?;
    std::fs::rename(&unfinished, new)?;
    log::info!("Copied the database from Starsector Utils");
    Ok(())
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
        MIGRATIONS
            .to_latest(&mut connection)
            .map_err(|error| match error {
                rusqlite_migration::Error::MigrationDefinition(
                    MigrationDefinitionError::DatabaseTooFarAhead,
                ) => Error::NewerDatabase,
                error => error.into(),
            })?;
        // Deleting a fitting or a fleet relies on this to tidy up `fleet_fittings`.
        connection.pragma_update(None, "foreign_keys", true)?;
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

    /// The ids of the player's favorite ships.
    pub fn favorite_ships(&self) -> Result<Vec<String>> {
        let connection = self.connection();
        let mut query =
            connection.prepare("SELECT ship_id FROM favorite_ships ORDER BY ship_id")?;
        let ids = query.query_map([], |row| row.get(0))?;
        Ok(ids.collect::<rusqlite::Result<_>>()?)
    }

    pub fn set_favorite_ship(&self, ship_id: &str, favorite: bool) -> Result<()> {
        self.connection().execute(
            if favorite {
                "INSERT INTO favorite_ships (ship_id) VALUES (?1) ON CONFLICT DO NOTHING"
            } else {
                "DELETE FROM favorite_ships WHERE ship_id = ?1"
            },
            [ship_id],
        )?;
        Ok(())
    }

    pub fn fleets(&self) -> Result<Vec<Fleet>> {
        let connection = self.connection();
        let mut members = connection.prepare(
            "SELECT fitting_id, count FROM fleet_fittings WHERE fleet_id = ?1 ORDER BY position",
        )?;
        let mut query = connection
            .prepare("SELECT id, name, description, position FROM fleets ORDER BY rowid")?;
        let rows = query.query_map([], |row| {
            let id: String = row.get(0)?;
            Ok(Fleet {
                fittings: members
                    .query_map([&id], |row| {
                        Ok(FleetFitting {
                            id: row.get(0)?,
                            count: row.get(1)?,
                        })
                    })?
                    .collect::<rusqlite::Result<_>>()?,
                id,
                name: row.get(1)?,
                description: row.get(2)?,
                position: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Add a fleet, or replace the one with the same id, along with what's in it.
    pub fn save_fleet(&self, fleet: &Fleet) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO fleets (id, name, description, position) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, description = excluded.description, position = excluded.position",
            params![fleet.id, fleet.name, fleet.description, fleet.position],
        )?;
        transaction.execute(
            "DELETE FROM fleet_fittings WHERE fleet_id = ?1",
            [&fleet.id],
        )?;
        for (position, fitting) in fleet.fittings.iter().enumerate() {
            transaction.execute(
                "INSERT INTO fleet_fittings (fleet_id, fitting_id, position, count) VALUES (?1, ?2, ?3, ?4)",
                params![fleet.id, fitting.id, position as i64, fitting.count],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Put the fleets in this order, given as their ids.
    pub fn save_fleet_order(&self, ids: &[String]) -> Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        for (position, id) in ids.iter().enumerate() {
            transaction.execute(
                "UPDATE fleets SET position = ?2 WHERE id = ?1",
                params![id, position as i64],
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Delete a fleet. Its fittings stay saved.
    pub fn delete_fleet(&self, id: &str) -> Result<()> {
        self.connection()
            .execute("DELETE FROM fleets WHERE id = ?1", [id])?;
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
    fn a_database_from_a_newer_version_is_left_alone() {
        let connection = Connection::open_in_memory().unwrap();
        connection.pragma_update(None, "user_version", 99).unwrap();
        assert!(matches!(
            Database::prepare(connection),
            Err(Error::NewerDatabase)
        ));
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
    fn favorite_ships_are_added_once_and_removed() {
        let db = database();
        for ship in ["wolf", "aurora", "wolf"] {
            db.set_favorite_ship(ship, true).unwrap();
        }
        assert_eq!(db.favorite_ships().unwrap(), ["aurora", "wolf"]);
        db.set_favorite_ship("wolf", false).unwrap();
        db.set_favorite_ship("never added", false).unwrap();
        assert_eq!(db.favorite_ships().unwrap(), ["aurora"]);
    }

    fn fleet(name: &str, fittings: &[&str]) -> Fleet {
        Fleet {
            id: "fleet".into(),
            name: name.into(),
            description: "For pirates".into(),
            fittings: fittings
                .iter()
                .zip(1..)
                .map(|(id, count)| FleetFitting {
                    id: id.to_string(),
                    count,
                })
                .collect(),
            position: None,
        }
    }

    #[test]
    fn fleets_keep_the_places_they_were_put_in() {
        let db = database();
        let named = |id: &str, position| Fleet {
            id: id.into(),
            position,
            ..fleet(id, &[])
        };
        for id in ["a", "b", "new"] {
            db.save_fleet(&named(id, None)).unwrap();
        }
        db.save_fleet_order(&["b".into(), "deleted".into(), "a".into()])
            .unwrap();
        let fleets = [named("a", Some(2)), named("b", Some(0)), named("new", None)];
        assert_eq!(db.fleets().unwrap(), fleets);

        // Bringing back a deleted fleet puts it where it was.
        db.delete_fleet("b").unwrap();
        db.save_fleet(&fleets[1]).unwrap();
        assert!(db.fleets().unwrap().contains(&fleets[1]));
    }

    #[test]
    fn fleets_keep_their_fittings_in_order() {
        let db = database();
        db.save_fittings(&["1", "2", "3"].map(|id| fitting(id, id, 1)))
            .unwrap();
        db.save_fleet(&fleet("First", &["1", "2"])).unwrap();
        db.save_fleet(&fleet("Renamed", &["3", "1", "2"])).unwrap();
        // Saving a fitting again, such as after changing it, leaves it in the fleet.
        db.save_fittings(&[fitting("1", "Changed", 2)]).unwrap();
        assert_eq!(db.fleets().unwrap(), [fleet("Renamed", &["3", "1", "2"])]);

        db.delete_fitting("2").unwrap();
        assert_eq!(db.fleets().unwrap(), [fleet("Renamed", &["3", "1"])]);
        db.delete_fleet("fleet").unwrap();
        assert!(db.fleets().unwrap().is_empty());
        assert_eq!(db.fittings().unwrap().len(), 2);
    }

    #[test]
    fn a_fleet_that_cannot_be_saved_is_left_as_it_was() {
        let db = database();
        db.save_fittings(&[fitting("1", "One", 1)]).unwrap();
        db.save_fleet(&fleet("Good", &["1"])).unwrap();
        assert!(db.save_fleet(&fleet("Bad", &["1", "missing"])).is_err());
        assert_eq!(db.fleets().unwrap(), [fleet("Good", &["1"])]);
    }

    #[test]
    fn a_fleet_from_before_counts_has_one_of_each() {
        let mut connection = Connection::open_in_memory().unwrap();
        MIGRATIONS.to_version(&mut connection, 3).unwrap();
        let old = Database(Mutex::new(connection));
        old.save_fittings(&[fitting("1", "One", 1)]).unwrap();
        old.connection()
            .execute_batch(
                "INSERT INTO fleets VALUES ('fleet', 'Old', 'For pirates');
                 INSERT INTO fleet_fittings VALUES ('fleet', '1', 0);",
            )
            .unwrap();

        let db = Database::prepare(old.0.into_inner().unwrap()).unwrap();
        assert_eq!(db.fleets().unwrap(), [fleet("Old", &["1"])]);
    }

    #[test]
    fn a_database_from_before_favorites_keeps_its_fittings() {
        let mut connection = Connection::open_in_memory().unwrap();
        MIGRATIONS.to_version(&mut connection, 1).unwrap();
        let old = Database(Mutex::new(connection));
        old.save_fittings(&[fitting("1", "Old", 1)]).unwrap();

        let db = Database::prepare(old.0.into_inner().unwrap()).unwrap();
        assert_eq!(db.fittings().unwrap(), [fitting("1", "Old", 1)]);
        assert!(db.favorite_ships().unwrap().is_empty());
    }

    #[test]
    fn a_database_from_starsector_utils_is_copied_once() {
        let folder = tempfile::tempdir().unwrap();
        let old = folder.path().join("old/old.db");
        let new = folder.path().join("new/new.db");

        copy_from_starsector_utils(&old, &new).unwrap();
        assert!(!new.exists());

        // Left open, so that what's saved is still in the `-wal` file.
        let old_db = Database::open(&old).unwrap();
        old_db.save_fittings(&[fitting("1", "One", 1)]).unwrap();
        old_db.save_fleet(&fleet("Fleet", &["1"])).unwrap();
        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::write(new.with_extension("copying"), "interrupted").unwrap();
        copy_from_starsector_utils(&old, &new).unwrap();
        let db = Database::open(&new).unwrap();
        assert_eq!(db.fittings().unwrap(), [fitting("1", "One", 1)]);
        assert_eq!(db.fleets().unwrap(), [fleet("Fleet", &["1"])]);

        db.delete_fitting("1").unwrap();
        drop(db);
        copy_from_starsector_utils(&old, &new).unwrap();
        assert!(Database::open(&new).unwrap().fittings().unwrap().is_empty());
        assert_eq!(old_db.fittings().unwrap().len(), 1);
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
