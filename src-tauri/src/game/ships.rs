//! Turns the game's ship files into the records Ship Search and the Fitting Planner use.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::{Map, Value};

use super::{
    csv::Row,
    source::Source,
    values::{fighter_of, list, num, number, picture, round, some, split, text, texts},
};

const MOUNT_TYPES: [&str; 7] = [
    "BALLISTIC",
    "ENERGY",
    "MISSILE",
    "HYBRID",
    "SYNERGY",
    "COMPOSITE",
    "UNIVERSAL",
];

/// Which column of the ship table each setting in a .skin file replaces.
const OVERRIDES: [(&str, &str); 7] = [
    ("ordnancePoints", "ordnance points"),
    ("fighterBays", "fighter bays"),
    ("suppliesToRecover", "supplies/rec"),
    ("suppliesPerMonth", "supplies/mo"),
    ("systemId", "system id"),
    ("maxSpeed", "max speed"),
    ("shieldEfficiency", "shield efficiency"),
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ship {
    pub id: String,
    pub base_id: String,
    pub name: String,
    pub designation: String,
    pub tech: String,
    pub size: String,
    pub sprite: Option<String>,
    pub description: Option<String>,
    pub hints: Vec<String>,
    /// What the game itself keeps out of the codex until you've met it.
    pub hidden: bool,
    pub damaged: bool,
    pub system: Option<System>,
    pub defense: Option<System>,
    pub shield: String,
    pub mounts: Vec<MountCount>,
    pub slots: Vec<Slot>,
    pub image: Image,
    /// Names of weapons that can't be removed.
    pub weapons: Vec<String>,
    pub wings: Vec<ShipWing>,
    pub hullmods: Vec<ShipHullmod>,
    pub stats: Stats,
}

#[derive(Debug, Serialize)]
pub struct System {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MountCount {
    pub size: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub mount: String,
    pub count: usize,
}

/// A weapon mount the player can fill.
#[derive(Debug, Serialize)]
pub struct Slot {
    pub id: String,
    pub size: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub mount: String,
    pub angle: f64,
    pub arc: f64,
    /// Position on the ship's picture, from its top left corner.
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Serialize)]
pub struct Image {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Serialize)]
pub struct ShipWing {
    pub id: String,
    pub name: String,
    pub role: Option<String>,
    pub count: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct ShipHullmod {
    pub id: String,
    pub name: String,
    pub short: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub deployment_points: Option<f64>,
    pub ordnance_points: Option<f64>,
    pub hull: Option<f64>,
    pub armor: Option<f64>,
    pub flux_capacity: f64,
    pub flux_dissipation: f64,
    pub speed: Option<f64>,
    pub fighter_bays: f64,
    pub shield_arc: Option<f64>,
    pub shield_efficiency: Option<f64>,
    pub shield_upkeep: Option<f64>,
    pub phase_cost: Option<f64>,
    pub phase_upkeep: Option<f64>,
    pub maintenance: Option<f64>,
    pub cr_deploy: Option<f64>,
    pub cr_recovery: Option<f64>,
    pub peak_time: Option<f64>,
    pub min_crew: Option<f64>,
    pub max_crew: Option<f64>,
    pub cargo: f64,
    pub fuel: f64,
    pub fuel_per_light_year: Option<f64>,
    pub burn: Option<f64>,
    pub value: Option<f64>,
}

/// A ship before its stats are worked out. A skin starts as a copy of its base ship's.
#[derive(Clone)]
struct Hull<'a> {
    id: String,
    base_id: String,
    name: String,
    designation: String,
    tech: String,
    size: String,
    sprite: String,
    image: &'a Value,
    description: Option<String>,
    row: &'a Row,
    /// Columns a skin replaces.
    changed: HashMap<&'static str, String>,
    hints: Vec<String>,
    tags: Vec<String>,
    slots: Vec<Value>,
    mods: Vec<String>,
    weapons: Map<String, Value>,
    wings: Vec<String>,
}

impl Hull<'_> {
    fn stat(&self, column: &str) -> &str {
        self.changed
            .get(column)
            .map(String::as_str)
            .unwrap_or_else(|| self.row.get(column))
    }
    fn num(&self, column: &str) -> Option<f64> {
        num(self.stat(column))
    }
}

struct Tables<'a> {
    source: &'a Source,
    mods: HashMap<&'a str, &'a Row>,
    systems: HashMap<&'a str, &'a Row>,
    weapons: HashMap<&'a str, &'a Row>,
    wings: HashMap<&'a str, &'a Row>,
    descriptions: HashMap<(&'a str, &'a str), &'a str>,
}

fn by_id(rows: &[Row]) -> HashMap<&str, &Row> {
    rows.iter().map(|row| (row.get("id"), row)).collect()
}

impl Tables<'_> {
    fn describe(&self, kind: &str, id: &str) -> Option<String> {
        self.descriptions
            .get(&(kind, id))
            .and_then(|text| some(text))
    }

    fn system(&self, id: &str) -> Option<System> {
        (!id.is_empty()).then(|| System {
            id: id.into(),
            name: self
                .systems
                .get(id)
                .map_or(id, |row| row.get("name"))
                .into(),
            description: self.describe("SHIP_SYSTEM", id),
        })
    }

    fn ship(&self, hull: &Hull) -> Ship {
        let mut mounts: Vec<MountCount> = vec![];
        let mut slots = vec![];
        let mut fixed = vec![];
        let center = |i: usize| {
            list(hull.image, "center")
                .get(i)
                .and_then(Value::as_f64)
                .unwrap_or_default()
        };
        for slot in &hull.slots {
            let [id, size, kind, mount] =
                ["id", "size", "type", "mount"].map(|key| text(slot, key).to_string());
            // A slot that comes with its own weapon can't be fitted by the player.
            if let Some(weapon) = hull.weapons.get(&id).and_then(Value::as_str) {
                if kind != "DECORATIVE" && kind != "SYSTEM" {
                    fixed.push(
                        self.weapons
                            .get(weapon)
                            .map_or(weapon, |row| row.get("name"))
                            .to_string(),
                    );
                }
            } else if MOUNT_TYPES.contains(&kind.as_str()) {
                match mounts
                    .iter_mut()
                    .find(|m| (&m.size, &m.kind, &m.mount) == (&size, &kind, &mount))
                {
                    Some(same) => same.count += 1,
                    None => mounts.push(MountCount {
                        size: size.clone(),
                        kind: kind.clone(),
                        mount: mount.clone(),
                        count: 1,
                    }),
                }
                // The game measures forward and left from a centre given from the bottom left.
                let offset = |i: usize| {
                    list(slot, "locations")
                        .get(i)
                        .and_then(Value::as_f64)
                        .unwrap_or_default()
                };
                slots.push(Slot {
                    angle: number(slot, "angle"),
                    arc: number(slot, "arc"),
                    x: round(center(0) - offset(1)),
                    y: round(number(hull.image, "height") - center(1) - offset(0)),
                    id,
                    size,
                    kind,
                    mount,
                });
            }
        }

        // The game also files damper fields and the like under PHASE. Only a cloak makes a phase ship.
        let shield = match hull.stat("shield type") {
            "" => "NONE",
            "PHASE" if hull.stat("defense id") != "phasecloak" => "NONE",
            listed => listed,
        };
        let shielded = shield == "OMNI" || shield == "FRONT";
        let phase = shield == "PHASE";
        let flux = hull.num("max flux").unwrap_or_default();
        let dissipation = hull.num("flux dissipation").unwrap_or_default();
        // The files give these as a share of flux capacity or dissipation.
        let share = |applies: bool, column: &str, of: f64| {
            applies.then(|| round(hull.num(column).unwrap_or_default() * of))
        };

        Ship {
            id: hull.id.clone(),
            base_id: hull.base_id.clone(),
            name: hull.name.clone(),
            designation: hull.designation.clone(),
            tech: hull.tech.clone(),
            size: hull.size.clone(),
            sprite: picture(&hull.sprite),
            description: hull.description.clone(),
            hidden: hull.hints.iter().any(|h| h == "HIDE_IN_CODEX")
                || hull.tags.iter().any(|t| t == "codex_unlockable"),
            hints: hull.hints.clone(),
            damaged: hull.name.ends_with("(D)"),
            system: self.system(hull.stat("system id")),
            defense: self.system(hull.stat("defense id")),
            shield: shield.into(),
            mounts,
            slots,
            image: Image {
                width: number(hull.image, "width"),
                height: number(hull.image, "height"),
            },
            weapons: fixed,
            wings: (hull.wings.iter())
                .map(|id| {
                    let row = self.wings.get(id.as_str());
                    let fighter = row.and_then(|row| fighter_of(row, &self.source.ship_data));
                    ShipWing {
                        id: id.clone(),
                        name: fighter
                            .and_then(|f| some(f.get("name")))
                            .unwrap_or_else(|| id.clone()),
                        role: row.and_then(|r| some(r.get("role desc"))),
                        count: row.and_then(|r| num(r.get("num"))),
                    }
                })
                .collect(),
            hullmods: (hull.mods.iter())
                .map(|id| (id, self.mods.get(id.as_str())))
                .filter(|(_, row)| row.is_none_or(|r| r.get("hiddenEverywhere") != "TRUE"))
                .map(|(id, row)| ShipHullmod {
                    id: id.clone(),
                    name: row.map_or(id.as_str(), |r| r.get("name")).into(),
                    short: row.and_then(|r| some(r.get("short"))),
                })
                .collect(),
            stats: Stats {
                deployment_points: hull.num("supplies/rec"),
                ordnance_points: hull.num("ordnance points"),
                hull: hull.num("hitpoints"),
                armor: hull.num("armor rating"),
                flux_capacity: flux,
                flux_dissipation: dissipation,
                speed: hull.num("max speed"),
                fighter_bays: hull.num("fighter bays").unwrap_or_default(),
                shield_arc: hull.num("shield arc").filter(|_| shielded),
                shield_efficiency: hull.num("shield efficiency").filter(|_| shielded),
                shield_upkeep: share(shielded, "shield upkeep", dissipation),
                phase_cost: share(phase, "phase cost", flux),
                phase_upkeep: share(phase, "phase upkeep", flux),
                maintenance: hull.num("supplies/mo"),
                cr_deploy: hull.num("CR to deploy"),
                cr_recovery: hull.num("cr %/day"),
                peak_time: hull.num("peak CR sec"),
                min_crew: hull.num("min crew"),
                max_crew: hull.num("max crew"),
                cargo: hull.num("cargo").unwrap_or_default(),
                fuel: hull.num("fuel").unwrap_or_default(),
                fuel_per_light_year: hull.num("fuel/ly"),
                burn: hull.num("max burn"),
                value: hull.num("base value"),
            },
        }
    }

    /// A ship from its .ship file, or `None` for anything the player can't fly.
    fn hull<'a>(&self, file: &'a Value, row: &'a Row) -> Option<Hull<'a>> {
        let id = text(file, "hullId");
        let hints = split(row.get("hints"));
        // Fighters, stations, station parts, drones and pods with no maker, and test hulls with no ordnance points.
        let playable = text(file, "hullSize") != "FIGHTER"
            && !hints.iter().any(|h| h == "STATION" || h == "MODULE")
            && !row.get("tech/manufacturer").is_empty()
            && num(row.get("ordnance points")).is_some_and(|n| n != 0.0);
        playable.then(|| Hull {
            id: id.into(),
            base_id: id.into(),
            name: some(row.get("name")).unwrap_or_else(|| row.get("designation").into()),
            designation: row.get("designation").into(),
            tech: row.get("tech/manufacturer").into(),
            size: text(file, "hullSize").into(),
            sprite: text(file, "spriteName").into(),
            image: file,
            description: self.describe("SHIP", id),
            row,
            changed: HashMap::new(),
            hints,
            tags: split(row.get("tags")),
            slots: list(file, "weaponSlots").to_vec(),
            mods: texts(file, "builtInMods"),
            weapons: file["builtInWeapons"]
                .as_object()
                .cloned()
                .unwrap_or_default(),
            wings: texts(file, "builtInWings"),
        })
    }

    /// A ship from a .skin file, which lists how it differs from its base ship.
    fn skin<'a>(&self, base: &Hull<'a>, skin: &Value) -> Hull<'a> {
        let mut hull = base.clone();
        hull.id = text(skin, "skinHullId").into();
        for (key, field) in [
            ("hullName", &mut hull.name),
            ("hullDesignation", &mut hull.designation),
            ("tech", &mut hull.tech),
            ("spriteName", &mut hull.sprite),
        ] {
            if let Some(changed) = skin[key].as_str() {
                *field = changed.into();
            }
        }

        for (key, column) in OVERRIDES {
            match &skin[key] {
                Value::String(s) => _ = hull.changed.insert(column, s.clone()),
                Value::Number(n) => {
                    _ = hull
                        .changed
                        .insert(column, n.as_f64().unwrap_or_default().to_string())
                }
                _ => {}
            }
        }
        if let (Some(mult), Some(value)) = (skin["baseValueMult"].as_f64(), base.num("base value"))
        {
            hull.changed
                .insert("base value", round(value * mult).to_string());
        }

        let own = self
            .describe("SHIP", skin["descriptionId"].as_str().unwrap_or(&base.id))
            .or(base.description.clone());
        let parts: Vec<String> = [some(text(skin, "descriptionPrefix")), own]
            .into_iter()
            .flatten()
            .collect();
        hull.description = some(&parts.join("\n\n"));

        let replace = |list: &mut Vec<String>, remove: &str, add: &str| {
            let removed = texts(skin, remove);
            list.retain(|x| !removed.contains(x));
            list.extend(texts(skin, add));
            let mut seen = HashSet::new();
            list.retain(|x| seen.insert(x.clone()));
        };
        replace(&mut hull.hints, "removeHints", "addHints");
        replace(&mut hull.mods, "removeBuiltInMods", "builtInMods");

        let removed = texts(skin, "removeWeaponSlots");
        hull.slots
            .retain(|slot| !removed.iter().any(|id| id == text(slot, "id")));
        for slot in &mut hull.slots {
            let changes = skin["weaponSlotChanges"][text(slot, "id")].as_object();
            if let (Some(changes), Some(slot)) = (changes, slot.as_object_mut()) {
                slot.extend(changes.clone());
            }
        }

        for id in texts(skin, "removeBuiltInWeapons") {
            hull.weapons.remove(&id);
        }
        hull.weapons.extend(
            skin["builtInWeapons"]
                .as_object()
                .cloned()
                .unwrap_or_default(),
        );
        if skin["builtInWings"].is_array() {
            hull.wings = texts(skin, "builtInWings");
        }
        hull
    }
}

pub fn build(source: &Source) -> Vec<Ship> {
    let tables = Tables {
        source,
        mods: by_id(&source.hullmods),
        systems: by_id(&source.systems),
        weapons: by_id(&source.weapons),
        wings: by_id(&source.wings),
        descriptions: source
            .descriptions
            .iter()
            .map(|d| ((d.get("type"), d.get("id")), d.get("text1")))
            .collect(),
    };
    let rows = by_id(&source.ship_data);
    let bases: Vec<Hull> = (source.hulls.iter())
        .filter_map(|file| tables.hull(file, rows.get(text(file, "hullId"))?))
        .collect();
    let skins = source.skins.iter().filter_map(|skin| {
        let base = bases.iter().find(|b| b.id == text(skin, "baseHullId"))?;
        Some(tables.ship(&tables.skin(base, skin)))
    });
    bases
        .iter()
        .map(|hull| tables.ship(hull))
        .chain(skins)
        .collect()
}
