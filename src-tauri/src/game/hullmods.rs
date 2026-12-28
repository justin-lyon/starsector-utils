//! The game's hullmods, with the numbers filled in on their descriptions.

use serde::Serialize;

use super::{
    csv::Row,
    java_numbers::JavaNumbers,
    source::Source,
    values::{num, picture, some, split},
};

// The game builds these descriptions in code, so they're written out here. The
// numbers in {} are still read from the game.
#[rustfmt::skip]
const WRITTEN: [(&str, &str); 8] = [
    (
        "BallisticRangefinder",
        "Adds base range to smaller ballistic weapons, based on the ship's largest ballistic slot. Point-defense weapons aren't affected.\n\nWith a small or medium slot: small ballistic weapons gain {BONUS_SMALL_1}, up to a base range of {BONUS_MAX_1}.\nWith a large slot: small ones gain {BONUS_SMALL_3} and medium ones {BONUS_MEDIUM_3}, up to {BONUS_MAX_3}.\n\nHybrid weapons of every size gain at least {HYBRID_BONUS_MIN}, and {HYBRID_MULT}× the bonus a ballistic weapon of that size would get. Percentage bonuses from other sources apply to the longer base range.",
    ),
    (
        "ConvertedHangar",
        "Adds a fighter bay that works more slowly than a dedicated carrier's.\n\nFighter refit time is {REPLACEMENT_TIME_MULT}× as long, and the fighter replacement rate falls and recovers {REPLACEMENT_TIME_MULT}× more slowly. Craft that return to rearm or repair need {(int) Math.round(REARM_TIME_FRACTION * 100f)}% of their refit time to relaunch.\n\nMinimum crew rises by {CREW_REQ}. Deployment points and supplies to recover rise by 1 for every {FIGHTER_OP_PER_DP} ordnance points of fighters, and by at least {MIN_DP}.",
    ),
    (
        "HighResSensors",
        "Increases the fleet's sensor range by {mag.get(HullSize.FRIGATE)}/{mag.get(HullSize.DESTROYER)}/{mag.get(HullSize.CRUISER)}/{mag.get(HullSize.CAPITAL_SHIP)}, depending on hull size. Each extra ship with this hullmod adds less than the one before.",
    ),
    (
        "HighScatterAmp",
        "Beam weapons deal {DAMAGE_BONUS_PERCENT}% more damage, and deal hard flux damage to shields.\n\nThe part of a beam weapon's base range above {RANGE_THRESHOLD} is cut by {(int) Math.round((1f - RANGE_MULT) * 100f)}%. Range bonuses from other sources apply to the shorter base range.",
    ),
    (
        "MissileAutoloader",
        "Reloads missile weapons in small missile mounts from a shared, limited supply. Weapons that don't use ammo, or that regenerate it, aren't affected.\n\nThe supply depends on hull size and the number of small missile mounts, filled or empty. Having fewer mounts gives more reloads. After a reload, a weapon waits an extra {BASIC_COOLDOWN} seconds before firing.",
    ),
    (
        "EnergyBoltCoherer",
        "Increases the base range of non-beam energy and hybrid weapons by {CREWED_RANGE_BONUS}, or by {RANGE_BONUS} on automated ships. On crewed ships, crew casualties in combat rise by {CREW_CASUALTIES}%.",
    ),
    (
        "ShroudedLensHullmod",
        "Strikes nearby objects, seemingly at random, for {DAMAGE} energy damage. Larger ships strike more often. It can't be turned off in combat, and keeps working while the ship vents or is overloaded.",
    ),
    (
        "ShroudedThunderheadHullmod",
        "Fires rift lightning at places this ship's weapons recently hit. More hits in the last {RECENT_HIT_DUR} seconds make a bolt more likely, and larger ships fire stronger bolts. Beams and other soft flux weapons don't trigger it.",
    ),
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hullmod {
    pub id: String,
    pub name: String,
    pub tech: Option<String>,
    pub tier: Option<f64>,
    pub categories: Vec<String>,
    /// Ordnance points to install, by hull size.
    pub cost: Cost,
    pub value: Option<f64>,
    /// Comes with certain ships; the player can't install it.
    pub built_in_only: bool,
    pub damage: bool,
    pub known_from_start: bool,
    /// Kept out of the game's codex until the player has met it.
    pub hidden: bool,
    pub tags: Vec<String>,
    pub summary: Option<String>,
    pub description: Option<String>,
    /// What changes when it's built in.
    pub s_mod_description: Option<String>,
    pub sprite: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Cost {
    pub frigate: Option<f64>,
    pub destroyer: Option<f64>,
    pub cruiser: Option<f64>,
    pub capital_ship: Option<f64>,
}

/// Text the game leaves for its programmers, such as "<tooltip created in the script>".
fn is_placeholder(text: &str) -> bool {
    (text.starts_with('<') && text.ends_with('>')) || text.contains("Description created in script")
}

fn describe(row: &Row, class: &str, java: &JavaNumbers) -> Option<String> {
    if !is_placeholder(row.get("desc")) {
        return some(&java.fill(row.get("desc"), class, "getDescriptionParam"));
    }
    let (_, written) = WRITTEN.iter().find(|(name, _)| *name == class)?;
    java.evaluate_in(class, written)
}

/// How many hullmods of each kind a ship can have, and how many ships a fleet can.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    built_in: u64,
    logistics: u64,
    fleet_ships: u64,
}

pub fn limits(source: &Source) -> Limits {
    // Each falls back to what the game normally uses, in case its settings can't be read.
    let limit = |name: &str, usual: u64| source.settings[name].as_f64().map_or(usual, |n| n as u64);
    Limits {
        built_in: limit("maxPermanentHullmods", 2),
        logistics: limit("maxLogisticsHullmods", 2),
        fleet_ships: limit("maxShipsInFleet", 30),
    }
}

pub fn build(source: &Source) -> Vec<Hullmod> {
    let java = JavaNumbers::new(&source.classes);
    (source.hullmods.iter())
        .filter(|row| row.get("hiddenEverywhere") != "TRUE")
        .map(|row| {
            let tags = split(row.get("tags"));
            let tag = |name: &str| tags.iter().any(|t| t == name);
            let class = row.get("script").rsplit('.').next().unwrap_or_default();
            let cost = |column: &str| num(row.get(column));
            Hullmod {
                id: row.get("id").into(),
                name: row.get("name").into(),
                tech: some(row.get("tech/manufacturer")),
                tier: num(row.get("tier")),
                categories: split(row.get("uiTags")),
                cost: Cost {
                    frigate: cost("cost_frigate"),
                    destroyer: cost("cost_dest"),
                    cruiser: cost("cost_cruiser"),
                    capital_ship: cost("cost_capital"),
                },
                value: num(row.get("base value")),
                built_in_only: row.get("hidden") == "TRUE",
                damage: tag("dmod"),
                known_from_start: row.get("unlocked") == "TRUE",
                hidden: tag("codex_unlockable") || tag("hide_in_codex"),
                summary: some(row.get("short")),
                description: describe(row, class, &java),
                s_mod_description: some(&java.fill(
                    row.get("sModDesc"),
                    class,
                    "getSModDescriptionParam",
                )),
                sprite: picture(row.get("sprite")),
                tags,
            }
        })
        .collect()
}
