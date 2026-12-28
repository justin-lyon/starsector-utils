use std::io::Write;

use tempfile::TempDir;

use super::*;

/// A made-up save with the awkward parts of the real format: Beta is written
/// inside Alpha's planet, a colony is defined before the planet that uses it,
/// and Beta's position is a reference to coordinates written elsewhere.
const XML: &str = r#"<?xml version="1.0" ?>
<CampaignEngine z="1">
<Market z="50"><surveyLevel>FULL</surveyLevel><factionId>hegemony</factionId><size>5</size>
<conditions z="51"><MCon z="52" i="habitable"></MCon><MCon z="53" i="population_5"></MCon></conditions></Market>
<hyperspace z="2"><LocationToken z="3"><loc z="4">2000.0|-4000.0</loc></LocationToken>
<s cl="Sstm" z="10" dN="Alpha Star System" bN="Alpha &amp; Co" eBP="true"><saved z="11">
<Plnt z="12"><j0>{"f0":"Alpha"}</j0><cL cl="Sstm" ref="10"></cL><tags z="13"><st>star</st></tags><type>star_yellow</type></Plnt>
<Plnt z="14"><j0>{&quot;f0&quot;:"Home &amp; World"}</j0><cL cl="Sstm" ref="10"/><market cl="Market" ref="50"></market><tags z="15"><st>planet</st></tags><type>terran</type>
<x cl="Sstm" z="20" dN="Beta Star System" bN="Beta" eBP="false"><saved z="21">
<Plnt z="22"><j0>{"f0":"Beta I"}</j0><cL cl="Sstm" ref="20"></cL>
<market cl="PCMarket" z="23"><cond z="24"><st>ore_rich</st><st>very_hot</st><st>ore_rich</st></cond><surveyed z="25"><st>very_hot</st></surveyed></market>
<tags z="26"><st>planet</st></tags><type>lava</type></Plnt></saved>
<l ref="4"></l><tags z="27"><st>theme_hidden</st></tags>
<con z="28"><namePick z="29"><nameWithRomanSuffixIfAny>Ophir</nameWithRomanSuffixIfAny></namePick></con></x>
</Plnt></saved><l z="16">0.0|0.0</l><tags z="17"><st>theme_core</st></tags></s></hyperspace>
<playerFleet cl="Flt" z="30"><loc z="31">9.0|9.0</loc><cL cl="Sstm" ref="10"></cL></playerFleet>
<characterData z="40"><name>Tester &unknown;&#65;</name></characterData>
</CampaignEngine>"#;

const DESCRIPTOR: &str = r#"<?xml version="1.0" ?>
<SaveGameData z="1"><characterName>Tess &amp; Co</characterName><characterLevel>7</characterLevel>
<gameDate z="2"><secondsPerDay>10.0</secondsPerDay><timestamp>-55608407792000</timestamp></gameDate>
<saveDate z="3">2026-12-25 15:01:06.375 UTC</saveDate>
<enabledMods z="4"><mod><characterName>Not this</characterName><timestamp>5</timestamp></mod></enabledMods>
<desc></desc><locDesc>Hyperspace</locDesc></SaveGameData>"#;

fn problem<T: std::fmt::Debug>(result: Result<T>) -> String {
    result.unwrap_err().to_string()
}

/// A Starsector folder with these saves in it.
fn install(saves: &[(&str, &[u8])]) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let table = folder
        .path()
        .join("starsector-core/data/hulls/ship_data.csv");
    fs::create_dir_all(table.parent().unwrap()).unwrap();
    fs::write(table, "").unwrap();
    for (name, campaign) in saves {
        let save = folder.path().join("saves").join(name);
        fs::create_dir_all(&save).unwrap();
        fs::write(save.join("campaign.xml"), campaign).unwrap();
    }
    folder
}

#[test]
fn joins_systems_planets_colonies_and_positions_by_reference() {
    let save = parse::parse(XML.as_bytes()).unwrap();
    let [alpha, beta] = save.systems.as_slice() else {
        panic!("two systems")
    };
    assert_eq!(save.character.as_deref(), Some("Tester A"));
    let player = save.player.as_ref().unwrap();
    assert_eq!(
        (player.system.as_deref(), player.position),
        (Some("Alpha & Co"), Some(parse::Point { x: 0.0, y: 0.0 }))
    );
    assert_eq!(
        (
            alpha.stars.len(),
            alpha.stars[0].kind.as_str(),
            alpha.planets.len()
        ),
        (1, "star_yellow", 1)
    );
    assert!(alpha.core && alpha.visited && alpha.colonized && !alpha.hidden);
    let home = &alpha.planets[0];
    assert_eq!(
        (home.name.as_str(), home.survey.as_str()),
        ("Home & World", "FULL")
    );
    assert_eq!(home.conditions, ["habitable", "population_5"]);
    assert_eq!(
        home.colony,
        Some(parse::Colony {
            faction: Some("hegemony".into()),
            size: Some(5.0)
        })
    );

    assert_eq!(
        (beta.constellation.as_deref(), beta.position),
        (
            Some("Ophir"),
            Some(parse::Point {
                x: 2000.0,
                y: -4000.0
            })
        )
    );
    assert!(beta.hidden && !beta.colonized);
    assert_eq!(
        (
            &beta.planets[0].conditions[..],
            beta.planets[0].survey.as_str()
        ),
        (&["ore_rich".to_string(), "very_hot".into()][..], "NONE")
    );
}

#[test]
fn station_colonies_count_but_abandoned_and_hidden_ones_dont() {
    let beta_with = |size: u32, extra: &str| {
        let station = format!(
            r#"<CCEnt z="60"><cL cl="Sstm" ref="20"></cL><market cl="Market" z="61"><size>{size}</size>{extra}</market></CCEnt><playerFleet"#
        );
        parse::parse(XML.replace("<playerFleet", &station).as_bytes())
            .unwrap()
            .systems[1]
            .colonized
    };
    assert!(beta_with(4, ""));
    assert!(!beta_with(0, ""));
    assert!(!beta_with(3, "<hidden>true</hidden>"));
}

#[test]
fn a_stray_byte_does_not_stop_a_save_from_opening() {
    let name = XML.find("Tester").unwrap();
    let mut xml = XML.as_bytes().to_vec();
    xml[name] = 0xff;
    let save = parse::parse(&xml).unwrap();
    assert_eq!(save.systems.len(), 2);
    assert_eq!(save.character.as_deref(), Some("\u{fffd}ester A"));
}

#[test]
fn explains_saves_it_cannot_read() {
    let parse = |xml: &str| problem(parse::parse(xml.as_bytes()));
    assert!(parse("<html></html>").contains("isn’t a Starsector campaign"));
    assert!(parse(&XML[..900]).contains("cut off"));
    assert!(parse("").contains("cut off"));
    assert!(parse(&XML.replace("</saved>", "</wrong>")).contains("damaged"));
    assert!(parse(r#"<CampaignEngine z="1"></CampaignEngine>"#).contains("No planets"));
}

#[test]
fn lists_campaigns_with_their_summaries() {
    let folder = install(&[("save_Tess_1", b"x"), ("save_NoSummary_2", b"x")]);
    let saves = folder.path().join("saves");
    fs::write(saves.join("save_Tess_1/descriptor.xml"), DESCRIPTOR).unwrap();
    fs::create_dir(saves.join("common")).unwrap();
    let mut campaigns = list(folder.path()).unwrap();
    campaigns.sort_by(|a, b| b.id.cmp(&a.id));
    let [tess, other] = campaigns.as_slice() else {
        panic!("two campaigns")
    };
    assert_eq!(
        (tess.id.as_str(), tess.character.as_deref(), tess.level),
        ("save_Tess_1", Some("Tess & Co"), Some(7))
    );
    assert_eq!(
        (tess.location.as_deref(), tess.game_date),
        (Some("Hyperspace"), Some(-55608407792000))
    );
    assert_eq!(tess.saved.as_deref(), Some("2026-12-25 15:01:06.375 UTC"));
    assert!(tess.modified > 0);
    assert_eq!(
        (other.id.as_str(), &other.character),
        ("save_NoSummary_2", &None)
    );

    // Choosing starsector-core itself works too.
    assert_eq!(
        list(&folder.path().join("starsector-core")).unwrap().len(),
        2
    );
}

#[test]
fn reads_plain_and_compressed_campaigns() {
    let mut gzip = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
    gzip.write_all(XML.as_bytes()).unwrap();
    let gzip = gzip.finish().unwrap();
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    zip.start_file("campaign.xml", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(XML.as_bytes()).unwrap();
    let zip = zip.finish().unwrap().into_inner();

    let folder = install(&[
        ("plain", XML.as_bytes()),
        ("gzip", &gzip),
        ("zip", &zip),
        ("broken", &gzip[..200]),
    ]);
    let plain = read(folder.path(), "plain").unwrap();
    assert_eq!(read(folder.path(), "gzip").unwrap(), plain);
    assert_eq!(read(folder.path(), "zip").unwrap(), plain);
    assert!(problem(read(folder.path(), "broken")).contains("damaged"));
}

#[test]
fn only_opens_campaigns_in_the_saves_folder() {
    let folder = install(&[("save", XML.as_bytes())]);
    for id in ["..", "../saves/save", "save/..", "/etc", ""] {
        assert!(
            problem(read(folder.path(), id)).contains("isn’t one of your campaigns"),
            "{id}"
        );
    }
    assert!(problem(read(folder.path(), "deleted")).contains("gone"));
    assert!(problem(list(&install(&[]).path().join("nowhere"))).contains("Settings"));
    assert!(problem(list(install(&[]).path())).contains("no saves folder"));
}
