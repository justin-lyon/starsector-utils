//! The things that go on ships: weapons, fighter wings, and the game's preset
//! loadouts, which refer to weapons, wings and hullmods by id.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use super::{
    csv::Row,
    ships::Ship,
    source::Source,
    values::{fighter_of, list, num, number, picture, some, split, text, texts},
};

#[derive(Debug, Serialize)]
pub struct Fittings {
    pub weapons: Vec<Weapon>,
    pub wings: Vec<Wing>,
    pub loadouts: Vec<Loadout>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Weapon {
    pub id: String,
    pub name: String,
    pub size: String,
    #[serde(rename = "type")]
    pub kind: String,
    /// What the weapon counts as when choosing a mount. A few differ from their type.
    pub mount_type: String,
    pub damage_type: Option<String>,
    pub role: Option<String>,
    pub tech: Option<String>,
    pub tier: Option<f64>,
    pub beam: bool,
    /// Lights, launchers and built-in guns belong to a ship and can't be moved.
    pub built_in_only: bool,
    pub hidden: bool,
    /// Linked barrels all fire at once.
    pub barrels: f64,
    /// Some missiles split up.
    pub warheads: Option<Warheads>,
    /// What the game's own tooltip says about special effects.
    pub notes: Option<String>,
    /// Where damage per second would mislead, such as for a torpedo with two shots.
    pub hide_dps: bool,
    pub speed: Option<String>,
    pub tracking: Option<String>,
    pub point_defense: bool,
    pub hints: Vec<String>,
    pub tags: Vec<String>,
    pub stats: WeaponStats,
    pub description: Option<String>,
    /// Turrets can be drawn in two layers: the mount, then the gun on top.
    pub sprite: Option<String>,
    pub gun_sprite: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Warheads {
    pub count: f64,
    pub damage: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    pub ordnance_points: Option<f64>,
    pub range: Option<f64>,
    pub damage_per_shot: Option<f64>,
    pub damage_per_second: Option<f64>,
    pub emp: Option<f64>,
    pub flux_per_shot: Option<f64>,
    pub flux_per_second: Option<f64>,
    pub ammo: Option<f64>,
    pub ammo_per_second: Option<f64>,
    pub charge_up: Option<f64>,
    pub charge_down: Option<f64>,
    pub burst_size: Option<f64>,
    pub burst_delay: Option<f64>,
    pub turn_rate: Option<f64>,
    pub projectile_speed: Option<f64>,
    pub value: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Wing {
    pub id: String,
    pub name: String,
    pub role: Option<String>,
    pub craft: Option<f64>,
    pub tech: Option<String>,
    pub tier: Option<f64>,
    pub built_in_only: bool,
    pub hidden: bool,
    pub tags: Vec<String>,
    pub stats: WingStats,
    pub description: Option<String>,
    pub sprite: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WingStats {
    pub ordnance_points: Option<f64>,
    pub range: Option<f64>,
    pub refit_time: Option<f64>,
    pub hull: Option<f64>,
    pub armor: Option<f64>,
    pub speed: Option<f64>,
    pub crew: Option<f64>,
    pub value: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Loadout {
    pub id: String,
    pub name: String,
    pub ship_id: String,
    /// One of the setups the game's autofit offers.
    pub autofit: bool,
    pub vents: f64,
    pub capacitors: f64,
    pub hullmods: Vec<String>,
    pub permanent_mods: Vec<String>,
    pub s_mods: Vec<String>,
    pub weapon_groups: Vec<WeaponGroup>,
    pub wings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct WeaponGroup {
    pub mode: Option<String>,
    pub autofire: bool,
    pub weapons: BTreeMap<String, String>,
}

/// Whether the game keeps something out of its codex until the player has met it.
fn is_hidden(tags: &[String]) -> bool {
    let has = |tag: &str| tags.iter().any(|t| t == tag);
    !has("show_in_codex") && (has("codex_unlockable") || has("restricted") || has("hide_in_codex"))
}

fn notes(row: &Row) -> Option<String> {
    let fill = |words: &str, values: &str| {
        let mut numbers = row
            .get(values)
            .split('|')
            .map(str::trim)
            .filter(|v| !v.is_empty());
        let mut pieces = row.get(words).split("%s");
        let mut out = pieces.next().unwrap_or_default().to_string();
        for piece in pieces {
            out += numbers.next().unwrap_or("%s");
            out += piece;
        }
        out.replace("%%", "%")
    };
    let parts = [
        fill("customPrimary", "customPrimaryHL"),
        fill("customAncillary", "customAncillaryHL"),
    ];
    some(
        &parts
            .into_iter()
            .filter(|t| !t.is_empty() && !t.contains("%s"))
            .collect::<Vec<_>>()
            .join("\n\n"),
    )
}

fn weapon(
    row: &Row,
    file: &Value,
    projectiles: &HashMap<&str, &Value>,
    description: Option<String>,
) -> Weapon {
    let hints = split(row.get("hints"));
    let tags = split(row.get("tags"));
    let hint = |name: &str| hints.iter().any(|h| h == name);
    let kind = text(file, "type").to_string();
    let offsets = [list(file, "turretOffsets"), list(file, "hardpointOffsets")]
        .into_iter()
        .find(|o| !o.is_empty())
        .unwrap_or_default();
    let barrels = match text(file, "barrelMode") {
        "LINKED" if !offsets.is_empty() => offsets.len() as f64 / 2.0,
        "DUAL_LINKED" => 2.0,
        _ => 1.0,
    };
    let missile = projectiles
        .get(text(file, "projectileSpecId"))
        .filter(|p| text(p, "missileType") == "MIRV");
    let split_into = missile
        .map(|m| &m["behaviorSpec"])
        .filter(|b| number(b, "numShots") > 0.0);
    let stat = |column: &str| num(row.get(column));
    Weapon {
        id: row.get("id").into(),
        name: row.get("name").into(),
        size: text(file, "size").into(),
        mount_type: some(text(file, "mountTypeOverride")).unwrap_or_else(|| kind.clone()),
        kind,
        damage_type: some(row.get("type")),
        role: some(row.get("primaryRoleStr")),
        tech: some(row.get("tech/manufacturer")),
        tier: stat("tier"),
        beam: text(file, "specClass") == "beam",
        built_in_only: hint("SYSTEM"),
        hidden: is_hidden(&tags),
        barrels,
        warheads: split_into.map(|b| Warheads {
            count: number(b, "numShots"),
            damage: number(b, "damage"),
        }),
        notes: notes(row),
        hide_dps: row.get("noDPSInTooltip") == "TRUE",
        speed: some(row.get("speedStr")),
        tracking: some(row.get("trackingStr")),
        point_defense: hint("PD") || hint("PD_ONLY"),
        hints,
        tags,
        stats: WeaponStats {
            ordnance_points: stat("OPs"),
            range: stat("range"),
            damage_per_shot: stat("damage/shot"),
            damage_per_second: stat("damage/second"),
            emp: stat("emp"),
            flux_per_shot: stat("energy/shot"),
            flux_per_second: stat("energy/second"),
            ammo: stat("ammo"),
            ammo_per_second: stat("ammo/sec"),
            charge_up: stat("chargeup"),
            charge_down: stat("chargedown"),
            burst_size: stat("burst size"),
            burst_delay: stat("burst delay"),
            turn_rate: stat("turn rate"),
            projectile_speed: stat("proj speed"),
            value: stat("base value"),
        },
        description,
        sprite: picture(
            [text(file, "turretSprite"), text(file, "hardpointSprite")]
                .into_iter()
                .find(|s| !s.is_empty())
                .unwrap_or_default(),
        ),
        gun_sprite: picture(text(file, "turretGunSprite")),
    }
}

fn loadout(variant: &Value) -> Loadout {
    let hullmods = if variant["hullMods"].is_array() {
        "hullMods"
    } else {
        "mods"
    };
    Loadout {
        id: text(variant, "variantId").into(),
        name: text(variant, "displayName").into(),
        ship_id: text(variant, "hullId").into(),
        autofit: variant["goalVariant"] == true,
        vents: number(variant, "fluxVents"),
        capacitors: number(variant, "fluxCapacitors"),
        hullmods: texts(variant, hullmods),
        permanent_mods: texts(variant, "permaMods"),
        s_mods: texts(variant, "sMods"),
        weapon_groups: (list(variant, "weaponGroups").iter())
            .map(|group| WeaponGroup {
                mode: group["mode"].as_str().map(String::from),
                autofire: group["autofire"] == true,
                weapons: (group["weapons"].as_object().into_iter().flatten())
                    .filter_map(|(slot, id)| Some((slot.clone(), id.as_str()?.to_string())))
                    .collect(),
            })
            .collect(),
        wings: texts(variant, "wings"),
    }
}

/// Returns the fittings, and warnings about anything left out.
pub fn build(source: &Source, ships: &[Ship]) -> (Fittings, Vec<String>) {
    let by = |key: &'static str, files: &'_ [Value]| -> HashMap<String, usize> {
        files
            .iter()
            .enumerate()
            .map(|(i, f)| (text(f, key).to_string(), i))
            .collect()
    };
    let weapon_files = by("id", &source.weapon_files);
    let hulls = by("hullId", &source.hulls);
    let projectiles: HashMap<&str, &Value> = source
        .projectiles
        .iter()
        .map(|p| (text(p, "id"), p))
        .collect();
    let descriptions: HashMap<(&str, &str), &str> = source
        .descriptions
        .iter()
        .map(|d| ((d.get("type"), d.get("id")), d.get("text1")))
        .collect();
    let describe = |kind: &str, id: &str| descriptions.get(&(kind, id)).and_then(|t| some(t));

    let mut no_file = vec![];
    let weapons: Vec<Weapon> = (source.weapons.iter())
        .filter_map(|row| match weapon_files.get(row.get("id")) {
            Some(&i) => Some(weapon(
                row,
                &source.weapon_files[i],
                &projectiles,
                describe("WEAPON", row.get("id")),
            )),
            None => {
                no_file.push(row.get("id"));
                None
            }
        })
        .collect();

    let wings: Vec<Wing> = (source.wings.iter())
        .map(|row| {
            let fighter = fighter_of(row, &source.ship_data);
            let tags = split(row.get("tags"));
            let stat = |column: &str| num(row.get(column));
            let craft_stat = |column: &str| fighter.and_then(|f| num(f.get(column)));
            let id = row.get("id");
            Wing {
                id: id.into(),
                name: fighter
                    .and_then(|f| some(f.get("name")).or_else(|| some(f.get("designation"))))
                    .unwrap_or_else(|| id.into()),
                role: some(row.get("role desc")),
                craft: stat("num"),
                tech: fighter.and_then(|f| some(f.get("tech/manufacturer"))),
                tier: stat("tier"),
                built_in_only: tags.iter().any(|t| t == "no_sell") && stat("op cost") == Some(0.0),
                hidden: is_hidden(&tags),
                tags,
                stats: WingStats {
                    ordnance_points: stat("op cost"),
                    range: stat("range"),
                    refit_time: stat("refit"),
                    hull: craft_stat("hitpoints"),
                    armor: craft_stat("armor rating"),
                    speed: craft_stat("max speed"),
                    crew: craft_stat("min crew"),
                    value: stat("base value"),
                },
                description: fighter.and_then(|f| describe("SHIP", f.get("id"))),
                sprite: fighter
                    .and_then(|f| hulls.get(f.get("id")))
                    .and_then(|&i| picture(text(&source.hulls[i], "spriteName"))),
            }
        })
        .collect();

    let ship_ids: HashSet<&str> = ships.iter().map(|s| s.id.as_str()).collect();
    let loadouts: Vec<Loadout> = source
        .variants
        .iter()
        .filter(|v| ship_ids.contains(text(v, "hullId")))
        .map(loadout)
        .collect();

    // Anything a loadout mentions that the tables don't have would show up blank.
    let ids = |rows: &'_ [Row]| -> HashSet<String> {
        rows.iter().map(|r| r.get("id").to_string()).collect()
    };
    let (known_weapons, known_wings, known_mods) = (
        ids(&source.weapons),
        ids(&source.wings),
        ids(&source.hullmods),
    );
    let mut unknown = BTreeSet::new();
    for l in &loadouts {
        let mods = l
            .hullmods
            .iter()
            .chain(&l.permanent_mods)
            .chain(&l.s_mods)
            .filter(|id| !known_mods.contains(*id));
        let fighters = l.wings.iter().filter(|id| !known_wings.contains(*id));
        let guns = l
            .weapon_groups
            .iter()
            .flat_map(|g| g.weapons.values())
            .filter(|id| !known_weapons.contains(*id));
        unknown.extend(mods.chain(fighters).chain(guns).cloned());
    }

    let mut warnings = vec![];
    if !no_file.is_empty() {
        warnings.push(format!(
            "Left out weapons that have no weapon file: {}",
            no_file.join(", ")
        ));
    }
    if !unknown.is_empty() {
        warnings.push(format!(
            "Loadouts mention items that aren’t in the game’s tables: {}",
            unknown.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    (
        Fittings {
            weapons,
            wings,
            loadouts,
        },
        warnings,
    )
}
