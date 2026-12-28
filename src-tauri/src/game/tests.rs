use std::{fs, io::Write, path::Path};

use serde_json::Value;
use tempfile::TempDir;

use super::*;

/// A tiny made-up game, so the tests need nothing from Starsector.
fn made_up_game() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let core = folder.path().join("starsector-core");
    let write = |path: &str, text: &str| {
        let file = core.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    write(
        "data/hulls/ship_data.csv",
        "name,id,designation,tech/manufacturer,hints,tags,ordnance points,hitpoints,base value,shield type,defense id,max flux,flux dissipation,shield upkeep,shield arc\n\
         Skiff,skiff,Frigate,Low Tech,CIVILIAN,,50,900,1000,FRONT,,1000,200,0.4,90\n\
         Pod,pod,Station Part,Low Tech,MODULE,,50,1,1,,,,,,\n\
         Gnat,gnat,Fighter,Low Tech,,,,100,,,,,,,\n",
    );
    write(
        "data/hulls/wing_data.csv",
        "id,variant,tags,num,op cost,role desc\ngnat_wing,gnat_Fighter,no_sell,3,0,Interceptor\n",
    );
    write(
        "data/hullmods/hull_mods.csv",
        "name,id,script,uiTags,tags,hidden,hiddenEverywhere,cost_frigate,cost_dest,cost_cruiser,cost_capital,desc,sprite\n\
         Plating,plating,data.hullmods.Plating,\"Defenses, Special\",,,,3,6,9,15,Adds %s armor.,graphics/hullmods/plating.png\n\
         Dent,dent,x.Dent,,\"dmod, hide_in_codex\",TRUE,,0,0,0,0,Bad.,\n\
         Engine,engine,x.Engine,,,,TRUE,0,0,0,0,,\n",
    );
    write(
        "data/hullmods/Plating.java",
        "class Plating { static float A = 12f; String getDescriptionParam(int index) { return \"\" + (int) A; } }",
    );
    write("data/shipsystems/ship_systems.csv", "name,id\n");
    write(
        "data/config/settings.json",
        "{ \"maxLogisticsHullmods\":4; # a comment\n \"maxPermanentHullmods\":3, \"maxShipsInFleet\":40 }",
    );
    write(
        "data/weapons/weapon_data.csv",
        "name,id,OPs,type,damage/shot,hints,customPrimary,customPrimaryHL\n\
         Popgun,popgun,4,KINETIC,50,PD,Hits %s times.,3 | 4\n\
         Lost,lost,1,KINETIC,1,,,\n",
    );
    write(
        "data/strings/descriptions.csv",
        "id,type,text1\nskiff,SHIP,A small boat.\npopgun,WEAPON,Pop.\n",
    );
    write(
        "data/hulls/skiff.ship",
        r#"{ "hullId":"skiff", "hullSize":FRIGATE, "spriteName":"graphics/ships/skiff.png", "width":50, "height":100, "center":[25,40], "builtInMods":["dent"],
            "weaponSlots":[ {"id":"W1","type":BALLISTIC,"size":SMALL,"mount":TURRET,"angle":0,"arc":90,"locations":[10,5]}, {"id":"W2","type":MISSILE,"size":SMALL,"mount":HARDPOINT} ] }"#,
    );
    write(
        "data/hulls/pod.ship",
        r#"{ "hullId":"pod", "hullSize":FRIGATE }"#,
    );
    write(
        "data/hulls/gnat.ship",
        r#"{ "hullId":"gnat", "hullSize":FIGHTER, "spriteName":"graphics/ships/gnat.png" }"#,
    );
    write(
        "data/hulls/skins/skiff_x.skin",
        r#"{ "baseHullId":"skiff", "skinHullId":"skiff_x", "hullName":"Skiff (X)", "baseValueMult":0.5, "ordnancePoints":60, "removeBuiltInMods":["dent"], "builtInMods":["plating"],
            "removeWeaponSlots":["W2"], "weaponSlotChanges":{"W1":{"type":ENERGY}}, "removeHints":[CIVILIAN], "descriptionPrefix":"Better." }"#,
    );
    write(
        "data/weapons/popgun.wpn",
        r#"{ "id":"popgun", "type":"BALLISTIC", "size":"SMALL", "mountTypeOverride":"HYBRID", "specClass":"projectile", "barrelMode":"LINKED", "turretOffsets":[1,2,3,4], "projectileSpecId":"pop",
            "turretSprite":"graphics/weapons/base.png", "turretGunSprite":"graphics/../../secret.png" }"#,
    );
    write(
        "data/weapons/proj/pop.proj",
        r#"{ "id":"pop", "missileType":"MIRV", "behaviorSpec":{"numShots":5,"damage":20} }"#,
    );
    write(
        "data/variants/skiff_Test.variant",
        r#"{ "variantId":"skiff_Test", "displayName":"Test", "hullId":"skiff", "fluxVents":5, "goalVariant":true, "hullMods":["plating","gone"], "weaponGroups":[{"mode":"LINKED","weapons":{"W1":"popgun"}}] }"#,
    );
    write(
        "data/variants/pod.variant",
        r#"{ "variantId":"pod", "hullId":"pod" }"#,
    );
    write("data/variants/broken.variant", "{ nope");
    let mut jar = zip::ZipWriter::new(fs::File::create(core.join("starfarer_obf.jar")).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    jar.start_file("com/fs/starfarer/Version.class", options)
        .unwrap();
    jar.write_all(b"\x01\x00\x0fStarsector 1.2a\x01").unwrap();
    jar.finish().unwrap();
    write("graphics/ships/skiff.png", "skiff");
    write("graphics/weapons/base.png", "base");
    write("graphics/hullmods/plating.png", "plating");
    folder
}

fn library(folder: &Path) -> Library {
    Library::new(folder.join("app/game-data"))
}
fn data(library: &Library) -> Value {
    serde_json::from_str(&library.read().unwrap()).unwrap()
}

#[test]
fn imports_a_game() {
    let game = made_up_game();
    let library = library(game.path());
    assert!(!library.is_ready());
    let summary = library.rebuild(game.path()).unwrap();
    assert!(library.is_ready());
    assert_eq!(library.game_version().as_deref(), Some("1.2a"));
    assert_eq!(
        (
            summary.ships,
            summary.weapons,
            summary.wings,
            summary.loadouts,
            summary.hullmods,
            summary.pictures
        ),
        (2, 1, 1, 1, 2, 3)
    );
    assert_eq!(
        data(&library)["limits"],
        serde_json::json!({ "builtIn": 3, "logistics": 4, "fleetShips": 40 })
    );
    let warnings = summary.warnings.join("\n");
    for expected in [
        "broken.variant",
        "no weapon file: lost",
        "tables: gone",
        "ships/gnat.png",
        "../../secret.png",
    ] {
        assert!(
            warnings.contains(expected),
            "{expected} should be in {warnings}"
        );
    }
    assert_eq!(
        fs::read_to_string(library.pictures().join("ships/skiff.png")).unwrap(),
        "skiff"
    );

    let data = data(&library);
    let base = &data["ships"][0];
    assert_eq!(
        (
            &base["id"],
            &base["stats"]["shieldUpkeep"],
            &base["description"]
        ),
        (&"skiff".into(), &80.0.into(), &"A small boat.".into())
    );
    assert_eq!(base["hullmods"][0]["name"], "Dent");

    let popgun = &data["fittings"]["weapons"][0];
    assert_eq!(
        (&popgun["type"], &popgun["mountType"]),
        (&"BALLISTIC".into(), &"HYBRID".into())
    );
    assert_eq!(
        (
            popgun["barrels"].as_f64(),
            popgun["warheads"]["count"].as_f64()
        ),
        (Some(2.0), Some(5.0))
    );
    assert_eq!(
        (&popgun["notes"], &popgun["pointDefense"]),
        (&"Hits 3 times.".into(), &true.into())
    );

    let wing = &data["fittings"]["wings"][0];
    assert_eq!(
        (
            &wing["name"],
            &wing["builtInOnly"],
            wing["stats"]["hull"].as_f64()
        ),
        (&"Gnat".into(), &true.into(), Some(100.0))
    );

    let loadout = &data["fittings"]["loadouts"][0];
    assert_eq!(
        (
            &loadout["autofit"],
            &loadout["weaponGroups"][0]["weapons"]["W1"]
        ),
        (&true.into(), &"popgun".into())
    );

    let plating = &data["hullmods"][0];
    assert_eq!(
        (
            &plating["description"],
            plating["cost"]["CAPITAL_SHIP"].as_f64()
        ),
        (&"Adds 12 armor.".into(), Some(15.0))
    );
    assert_eq!(
        (
            &data["hullmods"][1]["damage"],
            &data["hullmods"][1]["builtInOnly"]
        ),
        (&true.into(), &true.into())
    );
}

#[test]
fn a_skin_inherits_from_its_base_ship_and_applies_its_changes() {
    let game = made_up_game();
    let library = library(game.path());
    library.rebuild(game.path()).unwrap();
    let skin = &data(&library)["ships"][1];
    let stat = |key: &str| skin["stats"][key].as_f64();
    assert_eq!(
        (&skin["id"], &skin["baseId"], &skin["name"]),
        (&"skiff_x".into(), &"skiff".into(), &"Skiff (X)".into())
    );
    assert_eq!(
        (stat("ordnancePoints"), stat("hull"), stat("value")),
        (Some(60.0), Some(900.0), Some(500.0))
    );
    assert_eq!(skin["slots"].as_array().unwrap().len(), 1);
    let slot = &skin["slots"][0];
    assert_eq!(
        (&slot["type"], slot["x"].as_f64(), slot["y"].as_f64()),
        (&"ENERGY".into(), Some(20.0), Some(50.0))
    );
    assert_eq!(
        (
            &skin["hullmods"][0]["id"],
            skin["hullmods"].as_array().unwrap().len()
        ),
        (&"plating".into(), 1)
    );
    assert_eq!(
        (&skin["hints"], &skin["description"]),
        (&Value::Array(vec![]), &"Better.\n\nA small boat.".into())
    );
}

#[test]
fn a_rebuild_clears_old_files_and_a_failed_one_changes_nothing() {
    let game = made_up_game();
    let library = library(game.path());
    library.rebuild(game.path()).unwrap();
    let stale = library.pictures().join("stale.png");
    fs::write(&stale, "old").unwrap();

    let empty = tempfile::tempdir().unwrap();
    assert!(
        library
            .rebuild(empty.path())
            .unwrap_err()
            .to_string()
            .contains("aren’t in that folder")
    );
    fs::remove_file(
        game.path()
            .join("starsector-core/data/weapons/weapon_data.csv"),
    )
    .unwrap();
    assert!(
        library
            .rebuild(game.path())
            .unwrap_err()
            .to_string()
            .contains("weapon_data.csv")
    );
    assert!(library.is_ready() && stale.exists());

    library.rebuild(made_up_game().path()).unwrap();
    assert!(library.is_ready() && !stale.exists());
    let left: Vec<_> = fs::read_dir(game.path().join("app"))
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left, ["game-data"]);
}

#[test]
fn an_interrupted_swap_is_repaired_and_old_formats_are_rebuilt() {
    let game = made_up_game();
    let library = library(game.path());
    library.rebuild(game.path()).unwrap();
    fs::rename(&library.folder, library.beside("old")).unwrap();
    assert!(library.is_ready());
    fs::write(library.folder.join("version"), "0").unwrap();
    assert!(!library.is_ready());
}

#[test]
fn finds_the_game_on_each_system() {
    let folder = tempfile::tempdir().unwrap();
    for inner in [
        "windows/starsector-core",
        "linux",
        "Mac.app/Contents/Resources/Java",
    ] {
        let table = folder.path().join(inner).join(SHIP_TABLE);
        fs::create_dir_all(table.parent().unwrap()).unwrap();
        fs::write(table, "").unwrap();
        assert_eq!(
            find_core(&folder.path().join(inner.split('/').next().unwrap())),
            Some(folder.path().join(inner))
        );
    }
    assert_eq!(find_core(folder.path()), None);
}
