//! The game's tables. Rows that are blank or commented out with # are left out.

use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct Row(HashMap<String, String>);

impl Row {
    /// The text in a column, or "" if it's empty or missing.
    pub fn get(&self, column: &str) -> &str {
        self.0.get(column).map(String::as_str).unwrap_or_default()
    }
}

pub fn parse(source: &str) -> Vec<Row> {
    let source = source.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut rows: Vec<Vec<String>> = vec![vec![]];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = source.chars().peekable();
    let end_field = |rows: &mut Vec<Vec<String>>, field: &mut String| {
        rows.last_mut()
            .expect("there's always a row")
            .push(std::mem::take(field).trim().to_string());
    };
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => field.extend(chars.next()),
            '"' => quoted = !quoted,
            ',' if !quoted => end_field(&mut rows, &mut field),
            '\n' if !quoted => {
                end_field(&mut rows, &mut field);
                rows.push(vec![]);
            }
            _ => field.push(c),
        }
    }
    end_field(&mut rows, &mut field);

    let mut rows = rows.into_iter();
    let header = rows.next().unwrap_or_default();
    rows.filter(|cells| !cells[0].starts_with('#'))
        .map(|cells| Row(header.iter().cloned().zip(cells).collect()))
        .filter(|row| !row.get("id").is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_quoted_fields_and_skips_blank_and_commented_rows() {
        let rows = parse("name,id\r\n\"A, \"\"B\"\"\nC\",a\r\n,\r\n#old,b\r\n");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            (rows[0].get("name"), rows[0].get("id"), rows[0].get("other")),
            ("A, \"B\"\nC", "a", "")
        );
    }
}
