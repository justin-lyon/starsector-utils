//! Small helpers for reading values out of the game's tables.

use serde_json::Value;

use super::csv::Row;

/// "a, b," becomes ["a", "b"].
pub fn split(text: &str) -> Vec<String> {
    text.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

pub fn num(text: &str) -> Option<f64> {
    text.trim().parse().ok().filter(|n: &f64| n.is_finite())
}

/// Nothing instead of empty text.
pub fn some(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}

/// Round halves up, including negative ones.
pub fn round(n: f64) -> f64 {
    (n + 0.5).floor()
}

/// A picture's path inside the game's graphics folder.
pub fn picture(path: &str) -> Option<String> {
    some(path.strip_prefix("graphics/").unwrap_or(path))
}

/// The fighter a wing is made of. A wing only names a loadout, such as
/// "thunder_Fighter" or plain "drone_borer", which starts with the hull's id.
pub fn fighter_of<'a>(wing: &Row, ship_data: &'a [Row]) -> Option<&'a Row> {
    let variant = format!("{}_", wing.get("variant"));
    ship_data
        .iter()
        .filter(|s| variant.starts_with(&format!("{}_", s.get("id"))))
        .max_by_key(|s| s.get("id").len())
}

// ---- Reading parsed game files ----

pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}
pub fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value[key].as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn texts(value: &Value, key: &str) -> Vec<String> {
    list(value, key)
        .iter()
        .filter_map(Value::as_str)
        .map(String::from)
        .collect()
}
pub fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or_default()
}
