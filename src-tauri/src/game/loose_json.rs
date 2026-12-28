//! Starsector's relaxed JSON: # comments, trailing commas, bare words such as
//! [CIVILIAN], numbers such as .8 and semicolons for commas are all allowed.

use serde_json::{Map, Value};

pub fn parse(text: &str) -> Result<Value, String> {
    Parser { text, at: 0 }.value()
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.text[self.at..].chars().next()
    }
    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }
    fn fail<T>(&self, wanted: &str) -> Result<T, String> {
        Err(format!(
            "expected {wanted} at line {}",
            self.text[..self.at].matches('\n').count() + 1
        ))
    }
    fn skip_space(&mut self) {
        while let Some(c) = self.peek() {
            if c == '#' {
                while self.peek().is_some_and(|c| c != '\n') {
                    self.next();
                }
            } else if c.is_whitespace() || c == '\u{feff}' {
                self.next();
            } else {
                return;
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        let start = self.at;
        self.next();
        loop {
            match self.next() {
                Some('"') => break,
                Some('\\') => _ = self.next(),
                Some(_) => {}
                None => return self.fail("a closing quote"),
            }
        }
        let quoted = self.text[start..self.at].replace(['\n', '\r', '\t'], " ");
        serde_json::from_str(&quoted).or_else(|_| self.fail("readable text"))
    }

    fn word(&mut self) -> Result<&'a str, String> {
        let start = self.at;
        while self
            .peek()
            .is_some_and(|c| !c.is_whitespace() && !",;:#[]{}\"".contains(c))
        {
            self.next();
        }
        if self.at == start {
            self.fail("a value")
        } else {
            Ok(&self.text[start..self.at])
        }
    }

    fn list(
        &mut self,
        close: char,
        mut item: impl FnMut(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        self.next();
        loop {
            self.skip_space();
            match self.peek() {
                Some(',' | ';') => _ = self.next(),
                Some(c) if c == close => {
                    self.next();
                    return Ok(());
                }
                Some(_) => item(self)?,
                None => return self.fail(&close.to_string()),
            }
        }
    }

    fn value(&mut self) -> Result<Value, String> {
        self.skip_space();
        match self.peek() {
            Some('"') => self.string().map(Value::String),
            Some('[') => {
                let mut items = vec![];
                self.list(']', |p| p.value().map(|v| items.push(v)))?;
                Ok(Value::Array(items))
            }
            Some('{') => {
                let mut map = Map::new();
                self.list('}', |p| {
                    let key = if p.peek() == Some('"') {
                        p.string()?
                    } else {
                        p.word()?.to_string()
                    };
                    p.skip_space();
                    if p.next() != Some(':') {
                        return p.fail("a colon");
                    }
                    let value = p.value()?;
                    map.insert(key, value);
                    Ok(())
                })?;
                Ok(Value::Object(map))
            }
            _ => Ok(match self.word()? {
                "true" => true.into(),
                "false" => false.into(),
                "null" => Value::Null,
                word => number(word).map_or_else(|| word.into(), Value::from),
            }),
        }
    }
}

fn number(word: &str) -> Option<f64> {
    // Rust would also read words such as "inf" and "nan" as numbers.
    let numeric = word.starts_with(|c: char| c.is_ascii_digit() || "+-.".contains(c));
    let word = word.strip_suffix('f').unwrap_or(word);
    if numeric {
        word.parse().ok().filter(|n: &f64| n.is_finite())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_games_relaxed_json() {
        let text = "{ # comment, with \"quotes\"\n \"a\":.8, \"b\":[CIVILIAN,], #\"c\":1,\n \"d\":{\"type\":SYNERGY}, \"e\":\"x # y\", \"f\":true, \"g\":-1.5f,\n h:infinity, \"é\":\"a\tb\"}";
        assert_eq!(
            parse(text).unwrap(),
            json!({ "a": 0.8, "b": ["CIVILIAN"], "d": { "type": "SYNERGY" }, "e": "x # y", "f": true, "g": -1.5, "h": "infinity", "é": "a b" })
        );
    }

    #[test]
    fn explains_where_a_file_is_broken() {
        assert_eq!(
            parse("{\n\"a\" 1}").unwrap_err(),
            "expected a colon at line 2"
        );
        assert!(parse("{\"a\":").is_err() && parse("[\"a").is_err() && parse("").is_err());
    }
}
