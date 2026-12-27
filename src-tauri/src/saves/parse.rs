//! Pulls star systems and their planets out of campaign.xml.
//!
//! The save is a dump of the game's object graph. Every object is written in
//! full once, with an id in `z`, wherever it is first reached; after that it
//! appears as `<tag ref="id"/>`. So a system can be nested inside another
//! system's planet, and nesting says nothing about ownership. Objects are
//! collected by id here and joined up at the end.
//!
//! The class of an element is its `cl` attribute, or the tag name without one:
//!   Sstm star system · Plnt planet or star · PCMarket uncolonized planet's
//!   conditions · Market colony · CCEnt station or other object · MCon colony
//!   condition · con constellation · Flt fleet

use std::collections::{HashMap, HashSet};

use quick_xml::{
    Reader,
    events::{BytesRef, BytesStart, Event},
};
use serde::Serialize;

use crate::error::{Error, Result};

#[derive(Debug, PartialEq, Serialize)]
pub struct Save {
    pub character: Option<String>,
    pub player: Option<Player>,
    pub systems: Vec<System>,
}

/// Where the player's fleet is.
#[derive(Debug, PartialEq, Serialize)]
pub struct Player {
    pub system: Option<String>,
    pub position: Option<Point>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct System {
    pub id: String,
    pub name: Option<String>,
    pub constellation: Option<String>,
    pub position: Option<Point>,
    pub visited: bool,
    pub core: bool,
    /// Story locations the game keeps off the map until you find them.
    pub hidden: bool,
    /// Someone lives here, on a planet or a station.
    pub colonized: bool,
    pub stars: Vec<Star>,
    pub planets: Vec<Planet>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Star {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Planet {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    /// Every condition's id. The window leaves out those that aren't about the planet itself.
    pub conditions: Vec<String>,
    pub survey: String,
    pub colony: Option<Colony>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Colony {
    pub faction: Option<String>,
    pub size: Option<f64>,
}

type Id = Box<[u8]>;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    System,
    Planet,
    Station,
    /// An uncolonized planet's market, which only holds its conditions.
    PlanetMarket,
    Colony,
    Fleet,
    Constellation,
}

/// Something worth keeping from the save. Which fields are filled in depends on its kind.
#[derive(Debug)]
struct Object {
    kind: Kind,
    id: Id,
    /// Values written inside it, by tag, such as "type" or "surveyLevel".
    values: HashMap<&'static str, String>,
    name: Option<String>,
    entered: bool,
    location: Option<Id>,
    market: Option<Id>,
    constellation: Option<Id>,
    point: Option<Id>,
    /// Lists of words, such as a system's tags.
    tags: Option<Id>,
    cond: Option<Id>,
    /// Ids of a colony's conditions.
    conditions: Vec<Id>,
}

impl Object {
    fn new(kind: Kind, id: Id) -> Self {
        Self {
            kind,
            id,
            values: HashMap::new(),
            name: None,
            entered: false,
            location: None,
            market: None,
            constellation: None,
            point: None,
            tags: None,
            cond: None,
            conditions: vec![],
        }
    }
    fn value(&self, tag: &str) -> Option<&str> {
        self.values.get(tag).map(String::as_str)
    }
    fn size(&self) -> Option<f64> {
        self.value("size")?
            .trim()
            .parse()
            .ok()
            .filter(|size| *size != 0.0)
    }
}

const PLANET_VALUES: [&str; 2] = ["type", "j0"];
const MARKET_VALUES: [&str; 4] = ["surveyLevel", "factionId", "size", "hidden"];

/// A tag that hasn't closed yet.
struct Open {
    tag: Box<[u8]>,
    text: String,
    id: Option<Id>,
    /// Index of the object it describes.
    object: Option<usize>,
    is_list: bool,
}

/// The character an entity stands for, such as "&" for "amp". Unknown ones are dropped:
/// names the player typed can hold characters that strict XML rejects.
pub fn resolve(entity: &BytesRef) -> String {
    if let Ok(Some(character)) = entity.resolve_char_ref() {
        return character.into();
    }
    let name: &[u8] = entity;
    match name {
        b"amp" => "&",
        b"lt" => "<",
        b"gt" => ">",
        b"quot" => "\"",
        b"apos" => "'",
        _ => "",
    }
    .into()
}

fn cut_off() -> Error {
    Error::Message("This save is cut off partway through. If the game is saving right now, wait a moment and try again.".into())
}
fn damaged() -> Error {
    Error::Message("This save is damaged, so it can’t be read.".into())
}

#[derive(Default)]
struct Collector {
    stack: Vec<Open>,
    objects: Vec<Object>,
    /// Condition names by id.
    conditions: HashMap<Id, String>,
    lists: HashMap<Id, Vec<String>>,
    points: HashMap<Id, String>,
    constellations: HashMap<Id, String>,
    player_fleet: Option<Id>,
    character: Option<String>,
    finished: bool,
}

impl Collector {
    fn open(&mut self, element: &BytesStart) -> Result<()> {
        let tag = element.name().as_ref().to_vec().into_boxed_slice();
        if self.stack.is_empty() && *tag != *b"CampaignEngine" {
            return Err(Error::Message("This isn’t a Starsector campaign.".into()));
        }
        let mut class = tag.clone();
        let (mut z, mut reference, mut full_name, mut short_name, mut entered, mut condition) =
            (None, None, None, None, false, None);
        for attribute in element.attributes().with_checks(false) {
            let attribute = attribute.map_err(|_| damaged())?;
            let text = || {
                attribute
                    .unescape_value()
                    .map(|v| v.into_owned())
                    .unwrap_or_else(|_| String::from_utf8_lossy(&attribute.value).into_owned())
            };
            match attribute.key.as_ref() {
                b"cl" => class = attribute.value.as_ref().into(),
                b"z" => z = Some(Id::from(attribute.value.as_ref())),
                b"ref" => reference = Some(Id::from(attribute.value.as_ref())),
                b"bN" => short_name = Some(text()),
                b"dN" => full_name = Some(text()),
                b"eBP" => entered = attribute.value.as_ref() == b"true",
                b"i" => condition = Some(text()),
                _ => {}
            }
        }
        let id = z.clone().or(reference);

        let mut object = None;
        if let Some(z) = &z {
            let kind = match class.as_ref() {
                b"Plnt" => Some(Kind::Planet),
                b"CCEnt" => Some(Kind::Station),
                b"Sstm" => Some(Kind::System),
                b"PCMarket" => Some(Kind::PlanetMarket),
                b"Market" => Some(Kind::Colony),
                b"Flt" => Some(Kind::Fleet),
                b"MCon" => {
                    self.conditions
                        .insert(z.clone(), condition.unwrap_or_default());
                    None
                }
                _ if *tag == *b"con" => Some(Kind::Constellation),
                _ => None,
            };
            if let Some(kind) = kind {
                object = Some(self.objects.len());
                self.objects.push(Object {
                    name: short_name.or(full_name),
                    entered,
                    ..Object::new(kind, z.clone())
                });
            }
        }

        let mut is_list = false;
        if let Some(owner) = self
            .stack
            .last()
            .and_then(|parent| parent.object)
            .map(|i| &mut self.objects[i])
        {
            // Links from the enclosing object to another one.
            match tag.as_ref() {
                b"cL" => owner.location = id.clone(),
                b"market" => owner.market = id.clone(),
                b"con" => owner.constellation = id.clone(),
                b"l" | b"loc" => owner.point = id.clone(),
                b"tags" | b"cond" if owner.kind != Kind::Fleet => {
                    *(if *tag == *b"tags" {
                        &mut owner.tags
                    } else {
                        &mut owner.cond
                    }) = id.clone();
                    if let Some(z) = &z {
                        is_list = true;
                        self.lists.insert(z.clone(), vec![]);
                    }
                }
                _ => {}
            }
        }
        if *class == *b"MCon"
            && let [.., market, conditions] = self.stack.as_slice()
            && *conditions.tag == *b"conditions"
            && let Some(market) = market.object.map(|i| &mut self.objects[i])
            && matches!(market.kind, Kind::Colony | Kind::PlanetMarket)
        {
            market.conditions.extend(id.clone());
        }
        if self.stack.len() == 1 && *tag == *b"playerFleet" {
            self.player_fleet = id;
        }
        self.stack.push(Open {
            tag,
            text: String::new(),
            id: z,
            object,
            is_list,
        });
        Ok(())
    }

    fn close(&mut self) {
        let Some(Open { tag, text, id, .. }) = self.stack.pop() else {
            return;
        };
        let Some(parent) = self.stack.last() else {
            self.finished = true;
            return;
        };
        if *tag == *b"st" {
            if let (true, Some(list)) = (parent.is_list, &parent.id) {
                self.lists.entry(list.clone()).or_default().push(text);
            }
            return;
        }
        if *tag == *b"name" && *parent.tag == *b"characterData" && self.stack.len() == 2 {
            self.character = Some(text.clone());
        }
        let grandparent = self
            .stack
            .iter()
            .rev()
            .nth(1)
            .and_then(|open| open.object)
            .map(|i| &self.objects[i]);
        if *tag == *b"nameWithRomanSuffixIfAny"
            && let Some(constellation) = grandparent.filter(|o| o.kind == Kind::Constellation)
        {
            self.constellations
                .insert(constellation.id.clone(), text.clone());
        }
        if let Some(owner) = parent.object.map(|i| &mut self.objects[i]) {
            let wanted: &[&'static str] = match owner.kind {
                Kind::Planet => &PLANET_VALUES,
                Kind::Colony | Kind::PlanetMarket => &MARKET_VALUES,
                _ => &[],
            };
            if let Some(key) = wanted.iter().find(|key| key.as_bytes() == &*tag) {
                owner.values.insert(key, text.clone());
            }
        }
        // Coordinates can be first written under any tag, so keep every "x|y".
        if let Some(id) = id
            && text.contains('|')
        {
            self.points.insert(id, text);
        }
    }

    fn point(&self, id: &Option<Id>) -> Option<Point> {
        let (x, y) = self.points.get(id.as_ref()?)?.trim().split_once('|')?;
        Some(Point {
            x: x.parse().ok()?,
            y: y.parse().ok()?,
        })
    }
    fn list(&self, id: &Option<Id>) -> &[String] {
        id.as_ref()
            .and_then(|id| self.lists.get(id))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }
    fn of_kind(&self, kind: Kind) -> impl Iterator<Item = &Object> {
        self.objects
            .iter()
            .filter(move |object| object.kind == kind)
    }

    /// Join everything up.
    fn finish(self) -> Result<Save> {
        let by_id: HashMap<&Id, &Object> = self
            .objects
            .iter()
            .map(|object| (&object.id, object))
            .collect();
        let colony_of = |object: &Object| {
            by_id
                .get(object.market.as_ref()?)
                .copied()
                .filter(|market| market.kind == Kind::Colony)
        };

        let mut index: HashMap<&Id, usize> = HashMap::new();
        let mut systems: Vec<System> = vec![];
        for system in self.of_kind(Kind::System) {
            let has = |tag: &str| self.list(&system.tags).iter().any(|t| t == tag);
            index.insert(&system.id, systems.len());
            systems.push(System {
                id: String::from_utf8_lossy(&system.id).into_owned(),
                name: system.name.clone(),
                constellation: system
                    .constellation
                    .as_ref()
                    .and_then(|id| self.constellations.get(id))
                    .cloned(),
                position: self.point(&system.point),
                visited: system.entered,
                core: has("theme_core"),
                hidden: !system.entered && (has("theme_hidden") || has("system_abyssal")),
                colonized: false,
                stars: vec![],
                planets: vec![],
            });
        }
        let system_of = |object: &Object| index.get(object.location.as_ref()?).copied();

        for planet in self.of_kind(Kind::Planet) {
            let (Some(system), Some(kind)) = (
                system_of(planet),
                planet.value("type").filter(|kind| !kind.is_empty()),
            ) else {
                continue;
            };
            let system = &mut systems[system];
            let kind = kind.trim().to_string();
            let details = planet
                .value("j0")
                .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok());
            let name = details
                .as_ref()
                .and_then(|d| d["f0"].as_str())
                .filter(|name| !name.is_empty())
                .unwrap_or("Unnamed")
                .to_string();
            if self.list(&planet.tags).iter().any(|tag| tag == "star") {
                system.stars.push(Star { name, kind });
                continue;
            }
            let market = planet.market.as_ref().and_then(|id| by_id.get(id)).copied();
            let colony = colony_of(planet);
            let mut conditions: Vec<String> = match (colony, market) {
                (Some(colony), _) => colony
                    .conditions
                    .iter()
                    .filter_map(|id| self.conditions.get(id))
                    .cloned()
                    .collect(),
                (None, Some(market)) => self.list(&market.cond).to_vec(),
                (None, None) => vec![],
            };
            let mut seen = HashSet::new();
            conditions.retain(|id| !id.is_empty() && seen.insert(id.clone()));
            let survey = market
                .and_then(|m| m.value("surveyLevel"))
                .map(str::trim)
                .filter(|level| !level.is_empty());
            system.colonized |= colony.is_some();
            system.planets.push(Planet {
                id: String::from_utf8_lossy(&planet.id).into_owned(),
                name,
                kind,
                conditions,
                survey: survey.unwrap_or("NONE").into(),
                colony: colony.map(|c| Colony {
                    faction: c.value("factionId").map(String::from),
                    size: c.size(),
                }),
            });
        }

        // A station can make a system colonized too. Abandoned stations have size 0.
        // Hidden bases are pirate and Pather hideouts the player has to find, so
        // they don't count and aren't given away.
        for station in self.of_kind(Kind::Station) {
            let lived_in = colony_of(station).is_some_and(|c| {
                c.size().is_some_and(|size| size > 0.0)
                    && c.value("hidden").map(str::trim) != Some("true")
            });
            if let (true, Some(system)) = (lived_in, system_of(station)) {
                systems[system].colonized = true;
            }
        }

        if systems.iter().all(|system| system.planets.is_empty()) {
            return Err(Error::Message(
                "No planets were found in this campaign, so there’s nothing to search.".into(),
            ));
        }
        let fleet = self
            .player_fleet
            .as_ref()
            .and_then(|id| by_id.get(id))
            .filter(|object| object.kind == Kind::Fleet);
        let player = fleet.map(|fleet| match system_of(fleet).map(|i| &systems[i]) {
            Some(here) => Player {
                system: here.name.clone(),
                position: here.position,
            },
            None => Player {
                system: None,
                position: self.point(&fleet.point),
            },
        });
        Ok(Save {
            character: self.character,
            player,
            systems,
        })
    }
}

pub fn parse(xml: &[u8]) -> Result<Save> {
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().expand_empty_elements = true;
    let mut collector = Collector::default();
    loop {
        // A syntax error here means a tag was still open when the file ended.
        let event = reader.read_event().map_err(|error| {
            if matches!(error, quick_xml::Error::Syntax(_)) {
                cut_off()
            } else {
                damaged()
            }
        })?;
        match event {
            Event::Start(element) => collector.open(&element)?,
            Event::End(_) => collector.close(),
            Event::Text(part) => {
                if let Some(open) = collector.stack.last_mut() {
                    open.text.push_str(&String::from_utf8_lossy(&part));
                }
            }
            Event::CData(part) => {
                if let Some(open) = collector.stack.last_mut() {
                    open.text.push_str(&String::from_utf8_lossy(&part));
                }
            }
            Event::GeneralRef(entity) => {
                if let Some(open) = collector.stack.last_mut() {
                    open.text.push_str(&resolve(&entity));
                }
            }
            Event::Eof if collector.finished => return collector.finish(),
            Event::Eof => return Err(cut_off()),
            _ => {}
        }
    }
}
