//! The numbers in hullmod descriptions aren't in the game's tables. Each hullmod
//! has a small Java class with a method that returns them one at a time, such as
//!   if (index == 0) return "" + (int) HULL_BONUS + "%";
//! This reads those classes and works the numbers out. It understands only the
//! simple Java these methods use, and gives up on anything else.

use std::{
    cell::{Cell, OnceCell},
    collections::HashMap,
    fmt,
    sync::LazyLock,
};

use regex::{Captures, Regex};

const SIZES: [&str; 4] = ["FRIGATE", "DESTROYER", "CRUISER", "CAPITAL_SHIP"];
/// Methods that call each other in circles would otherwise never end.
const MAX_DEPTH: usize = 30;

fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("the pattern is valid")
}
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r#"\s+|(?<text>"(?:\\.|[^"\\])*")|(?<number>\d+\.?\d*[fFdDL]?|\.\d+[fFdD]?)|(?<name>[A-Za-z_]\w*)|(?<mark>==|!=|>=|<=|&&|\|\||[-+*/%<>!=(){}\[\];:,.?])"#,
    )
});
static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| pattern(r#""(?:\\.|[^"\\\n])*"|/\*[\s\S]*?\*/|//.*"#));
static PARENT: LazyLock<Regex> = LazyLock::new(|| pattern(r"\bclass\s+\w+\s+extends\s+(\w+)"));
static EXPRESSION: LazyLock<Regex> = LazyLock::new(|| pattern(r"\{(.+?)\}"));

/// Something this can't work out. The description keeps its blank.
struct GiveUp;
type Attempt<T> = Result<T, GiveUp>;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    /// `this`: the class the method was called on.
    This(String),
}
use Value::*;

impl Value {
    fn number(self) -> Attempt<f64> {
        if let Number(n) = self {
            Ok(n)
        } else {
            Err(GiveUp)
        }
    }
    fn is_true(&self) -> bool {
        *self == Bool(true)
    }
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Null => write!(f, "null"),
            Bool(b) => write!(f, "{b}"),
            Number(n) => write!(f, "{n}"),
            Text(s) | This(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Text(String),
    Number(f64),
    Name(String),
    Mark(String),
}

fn tokenize(code: &str) -> Attempt<Vec<Token>> {
    let mut tokens = vec![];
    let mut at = 0;
    while at < code.len() {
        let found = TOKEN
            .captures_at(code, at)
            .filter(|c| c.get(0).is_some_and(|m| m.start() == at))
            .ok_or(GiveUp)?;
        let part = |name: &str| found.name(name).map(|m| m.as_str().to_string());
        if let Some(text) = part("text") {
            tokens.push(Token::Text(
                serde_json::from_str(&text).map_err(|_| GiveUp)?,
            ));
        } else if let Some(number) = part("number") {
            tokens.push(Token::Number(
                number
                    .trim_end_matches(|c: char| c.is_alphabetic())
                    .parse()
                    .map_err(|_| GiveUp)?,
            ));
        } else if let Some(name) = part("name") {
            tokens.push(Token::Name(name));
        } else if let Some(mark) = part("mark") {
            tokens.push(Token::Mark(mark));
        }
        at = found.get(0).ok_or(GiveUp)?.end();
    }
    Ok(tokens)
}

/// The text between a bracket and the one that closes it. `code` starts at the bracket.
fn body_of(code: &str) -> Attempt<&str> {
    let mut depth = 0;
    for (i, c) in code.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 1 => return Ok(&code[1..i]),
            '}' => depth -= 1,
            _ => {}
        }
    }
    Err(GiveUp)
}

fn round(n: f64) -> f64 {
    (n + 0.5).floor()
}
/// Java works in 32-bit decimals here, which changes how some numbers round.
fn float(n: f64) -> f64 {
    n as f32 as f64
}
fn rounded(n: f64, decimals: usize) -> String {
    if (round(n) - n).abs() < 0.0001 || n.abs() >= 10.0 {
        return round(n).to_string();
    }
    let one_is_enough = round(n * 100.0) == round(n * 10.0) * 10.0;
    format!("{n:.*}", if one_is_enough { 1 } else { decimals })
}

/// Shared helpers the game's methods call.
fn helper(name: &str, args: &[Value]) -> Option<Attempt<Value>> {
    let n = |i: usize| args.get(i).cloned().ok_or(GiveUp).and_then(Value::number);
    Some(match name {
        "Misc.getRoundedValue" | "Misc.getRoundedValueFloat" => n(0).map(|n| Text(rounded(n, 2))),
        "Misc.getRoundedValueMaxOneAfterDecimal"
        | "Misc.getRoundedValueOneAfterDecimalIfNotWhole" => n(0).map(|n| Text(rounded(n, 1))),
        "Math.round" => n(0).map(|n| Number(round(n))),
        "Math.abs" => n(0).map(|n| Number(n.abs())),
        "Math.min" => n(0).and_then(|a| Ok(Number(a.min(n(1)?)))),
        "Math.max" => n(0).and_then(|a| Ok(Number(a.max(n(1)?)))),
        // A bonus that depends on the player's fleet. This is its full strength.
        "MilitarizedSubsystems.getEffectMult" => Ok(Number(1.0)),
        _ => return None,
    })
}

/// A class's source, tidied the first time it's needed. Most never are.
struct Class {
    source: String,
    tidy: OnceCell<String>,
}

impl Class {
    fn code(&self) -> &str {
        self.tidy.get_or_init(|| {
            COMMENT
                .replace_all(&self.source, |m: &Captures| {
                    if m[0].starts_with('"') {
                        m[0].to_string()
                    } else {
                        " ".into()
                    }
                })
                .into_owned()
        })
    }
}

pub struct JavaNumbers {
    classes: HashMap<String, Class>,
    depth: Cell<usize>,
}

impl JavaNumbers {
    pub fn new(classes: &HashMap<String, String>) -> Self {
        let class = |source: &String| Class {
            source: source.clone(),
            tidy: OnceCell::new(),
        };
        Self {
            classes: classes
                .iter()
                .map(|(name, source)| (name.clone(), class(source)))
                .collect(),
            depth: Cell::new(0),
        }
    }

    /// Replace each %s in a description with its number. One that can't be worked out stays as %s.
    pub fn fill(&self, text: &str, class: &str, method: &str) -> String {
        let mut pieces = text.split("%s");
        let mut out = pieces.next().unwrap_or_default().to_string();
        for (i, piece) in pieces.enumerate() {
            out += &self
                .parameter(class, method, i)
                .unwrap_or_else(|| "%s".into());
            out += piece;
        }
        out.replace("%%", "%")
    }

    /// One number, or several split by "/" if it depends on hull size.
    fn parameter(&self, class: &str, method: &str, index: usize) -> Option<String> {
        let mut values: Vec<String> = vec![];
        for size in SIZES {
            let value = self
                .call(
                    class,
                    method,
                    vec![Number(index as f64), Text(size.into()), Null],
                )
                .ok()?;
            if value == Null {
                return None;
            }
            if !values.contains(&value.to_string()) {
                values.push(value.to_string());
            }
        }
        Some(values.join("/"))
    }

    /// Replace each {expression} with its value, read as code inside the given class.
    pub fn evaluate_in(&self, class: &str, text: &str) -> Option<String> {
        let mut out = String::new();
        let mut at = 0;
        for found in EXPRESSION.captures_iter(text) {
            let whole = found.get(0)?;
            out += &text[at..whole.start()];
            out += &self.evaluate(class, &found[1]).ok()?.to_string();
            at = whole.end();
        }
        Some(out + &text[at..])
    }

    /// Find something in a class or the classes it builds on.
    fn look_up(
        &self,
        class: &str,
        find: impl Fn(&str, &str) -> Option<Attempt<Value>>,
    ) -> Attempt<Value> {
        let mut name = class.to_string();
        for _ in 0..MAX_DEPTH {
            let code = self.classes.get(&name).ok_or(GiveUp)?.code();
            if let Some(found) = find(code, &name) {
                return found;
            }
            name = PARENT.captures(code).ok_or(GiveUp)?[1].to_string();
        }
        Err(GiveUp)
    }

    fn field(&self, class: &str, field: &str) -> Attempt<Value> {
        let assigned = pattern(&format!(r"\bstatic\s[^;{{}}()]*\b{field}\s*=\s*([^;]+);"));
        self.look_up(class, |code, owner| {
            assigned.captures(code).map(|m| self.evaluate(owner, &m[1]))
        })
    }

    /// An entry in a table by hull size, such as mag.get(HullSize.CRUISER).
    fn map_entry(&self, class: &str, map: &str, key: &Value) -> Attempt<Value> {
        let put = pattern(&format!(
            r"\b{map}\.put\(\s*HullSize\.{key}\s*,\s*([^;]+)\)\s*;"
        ));
        self.look_up(class, |code, owner| {
            put.captures(code).map(|m| self.evaluate(owner, &m[1]))
        })
    }

    fn call(&self, class: &str, method: &str, args: Vec<Value>) -> Attempt<Value> {
        let declared = pattern(&format!(r"\b{method}\s*\(([^)]*)\)\s*\{{"));
        self.look_up(class, |code, owner| {
            let found = declared.captures(code)?;
            let names = found[1]
                .split(',')
                .filter_map(|p| p.split_whitespace().last().map(String::from));
            let scope = names
                .zip(args.iter().cloned().chain(std::iter::repeat(Null)))
                .collect();
            let start = found.get(0)?.end() - 1;
            Some(body_of(&code[start..]).and_then(|body| {
                self.run(owner, class, body, scope, |r| {
                    Ok(r.block()?.unwrap_or(Null))
                })
            }))
        })
    }

    fn evaluate(&self, class: &str, code: &str) -> Attempt<Value> {
        self.run(class, class, code, HashMap::new(), |r| r.expression())
    }

    fn run(
        &self,
        owner: &str,
        this: &str,
        code: &str,
        scope: HashMap<String, Value>,
        go: impl FnOnce(&mut Runner) -> Attempt<Value>,
    ) -> Attempt<Value> {
        if self.depth.get() >= MAX_DEPTH {
            return Err(GiveUp);
        }
        self.depth.set(self.depth.get() + 1);
        let result = tokenize(code).and_then(|tokens| {
            go(&mut Runner {
                java: self,
                owner,
                this,
                tokens,
                scope,
                at: 0,
            })
        });
        self.depth.set(self.depth.get() - 1);
        result
    }
}

/// Works through one method or expression.
struct Runner<'a> {
    java: &'a JavaNumbers,
    owner: &'a str,
    this: &'a str,
    tokens: Vec<Token>,
    scope: HashMap<String, Value>,
    at: usize,
}

impl Runner<'_> {
    fn is_ahead(&self, ahead: usize, wanted: &str) -> bool {
        matches!(self.tokens.get(self.at + ahead), Some(Token::Name(t) | Token::Mark(t)) if t == wanted)
    }
    fn is(&self, wanted: &str) -> bool {
        self.is_ahead(0, wanted)
    }
    fn take(&mut self, wanted: &str) -> bool {
        let found = self.is(wanted);
        self.at += found as usize;
        found
    }
    fn need(&mut self, wanted: &str) -> Attempt<()> {
        if self.take(wanted) {
            Ok(())
        } else {
            Err(GiveUp)
        }
    }
    fn next(&mut self) -> Attempt<Token> {
        self.at += 1;
        self.tokens.get(self.at - 1).cloned().ok_or(GiveUp)
    }
    fn name(&mut self) -> Attempt<String> {
        if let Token::Name(name) = self.next()? {
            Ok(name)
        } else {
            Err(GiveUp)
        }
    }

    // ---- Statements. Each gives a value once a `return` is reached. ----

    fn block(&mut self) -> Attempt<Option<Value>> {
        while self.at < self.tokens.len() && !self.is("}") {
            let result = self.statement()?;
            if result.is_some() {
                return Ok(result);
            }
        }
        Ok(None)
    }

    /// Move past one statement without running it.
    fn skip(&mut self) -> Attempt<()> {
        if self.take("if") {
            self.skip_brackets("(", ")")?;
            self.skip()?;
            if self.take("else") {
                self.skip()?;
            }
        } else if self.is("{") {
            self.skip_brackets("{", "}")?;
        } else {
            while !self.take(";") {
                self.next()?;
            }
        }
        Ok(())
    }
    fn skip_brackets(&mut self, open: &str, close: &str) -> Attempt<()> {
        let mut depth = 0;
        loop {
            depth += self.is(open) as i32 - self.is(close) as i32;
            self.next()?;
            if depth == 0 {
                return Ok(());
            }
        }
    }

    fn statement(&mut self) -> Attempt<Option<Value>> {
        if self.take("{") {
            let result = self.block()?;
            if result.is_none() {
                self.need("}")?;
            }
            return Ok(result);
        }
        if self.take("return") {
            return self.expression().map(Some);
        }
        if self.take("if") {
            self.need("(")?;
            let yes = self.expression()?.is_true();
            self.need(")")?;
            if yes {
                let result = self.statement()?;
                if result.is_none() && self.take("else") {
                    self.skip()?;
                }
                return Ok(result);
            }
            self.skip()?;
            return if self.take("else") {
                self.statement()
            } else {
                Ok(None)
            };
        }
        if self.take("switch") {
            return self.switch();
        }
        // "float x = ..." or "x = ..."
        if matches!(self.tokens.get(self.at + 1), Some(Token::Name(_))) {
            self.at += 1;
        }
        let name = self.name()?;
        self.need("=")?;
        let value = self.expression()?;
        self.scope.insert(name, value);
        self.need(";")?;
        Ok(None)
    }

    /// Understands only cases that return straight away.
    fn switch(&mut self) -> Attempt<Option<Value>> {
        self.need("(")?;
        let value = self.expression()?.to_string();
        self.need(")")?;
        self.need("{")?;
        while !self.take("}") {
            let matches = self.take("default") || {
                self.need("case")?;
                self.name()? == value
            };
            self.need(":")?;
            if matches {
                return self.statement();
            }
            self.skip()?;
        }
        Ok(None)
    }

    // ---- Expressions ----

    fn expression(&mut self) -> Attempt<Value> {
        let mut left = self.comparison()?;
        loop {
            let and = self.is("&&");
            if !and && !self.is("||") {
                return Ok(left);
            }
            self.at += 1;
            let right = self.comparison()?.is_true();
            left = Bool(if and {
                left.is_true() && right
            } else {
                left.is_true() || right
            });
        }
    }

    fn comparison(&mut self) -> Attempt<Value> {
        let left = self.sum()?;
        if self.take("instanceof") {
            return Ok(Bool(self.name()? == self.this));
        }
        let Some(op) = ["==", "!=", ">=", "<=", ">", "<"]
            .into_iter()
            .find(|op| self.is(op))
        else {
            return Ok(left);
        };
        self.at += 1;
        let right = self.sum()?;
        Ok(Bool(match op {
            "==" => left == right,
            "!=" => left != right,
            _ => {
                let (a, b) = (left.number()?, right.number()?);
                match op {
                    ">=" => a >= b,
                    "<=" => a <= b,
                    ">" => a > b,
                    _ => a < b,
                }
            }
        }))
    }

    fn sum(&mut self) -> Attempt<Value> {
        let mut left = self.product()?;
        loop {
            if self.take("+") {
                left = match (left, self.product()?) {
                    (Number(a), Number(b)) => Number(float(a + b)),
                    (a, b) => Text(format!("{a}{b}")),
                };
            } else if self.take("-") {
                left = Number(float(left.number()? - self.product()?.number()?));
            } else {
                return Ok(left);
            }
        }
    }

    fn product(&mut self) -> Attempt<Value> {
        let mut left = self.unary()?;
        loop {
            if self.take("*") {
                left = Number(float(left.number()? * self.unary()?.number()?));
            } else if self.take("/") {
                left = Number(float(left.number()? / self.unary()?.number()?));
            } else {
                return Ok(left);
            }
        }
    }

    fn unary(&mut self) -> Attempt<Value> {
        if self.take("-") {
            return Ok(Number(-self.unary()?.number()?));
        }
        if self.take("!") {
            return Ok(Bool(!self.unary()?.is_true()));
        }
        let cast = ["int", "float", "Float", "Integer"]
            .into_iter()
            .find(|kind| self.is_ahead(1, kind));
        if let (true, true, Some(kind)) = (self.is("("), self.is_ahead(2, ")"), cast) {
            self.at += 3;
            let value = self.unary()?;
            return if kind == "int" {
                Ok(Number(value.number()?.trunc()))
            } else {
                Ok(value)
            };
        }
        self.value()
    }

    fn args(&mut self) -> Attempt<Vec<Value>> {
        self.need("(")?;
        let mut args = vec![];
        while !self.take(")") {
            args.push(self.expression()?);
            self.take(",");
        }
        Ok(args)
    }

    fn value(&mut self) -> Attempt<Value> {
        let mut value = match self.next()? {
            Token::Text(text) => Text(text),
            Token::Number(n) => Number(float(n)),
            Token::Mark(mark) if mark == "(" => {
                let value = self.expression()?;
                self.need(")")?;
                value
            }
            Token::Mark(_) => return Err(GiveUp),
            Token::Name(name) => self.named(&name)?,
        };
        while self.is(".") && self.is_ahead(1, "intValue") {
            self.at += 2;
            self.args()?;
            value = Number(value.number()?.trunc());
        }
        Ok(value)
    }

    fn named(&mut self, name: &str) -> Attempt<Value> {
        match name {
            "null" => return Ok(Null),
            "true" | "false" => return Ok(Bool(name == "true")),
            "this" => return Ok(This(self.this.into())),
            "new" => {
                let class = self.name()?;
                self.args()?;
                self.need(".")?;
                let method = self.name()?;
                let args = self.args()?;
                return self.java.call(&class, &method, args);
            }
            _ => {}
        }
        if self.is("(") {
            let args = self.args()?;
            return self.java.call(self.owner, name, args);
        }
        if let Some(value) = self.scope.get(name) {
            return Ok(value.clone());
        }
        if !self.is(".") || self.is_ahead(1, "intValue") {
            return self.java.field(self.owner, name);
        }
        self.at += 1;
        let key = self.name()?;
        if name == "HullSize" {
            return Ok(Text(key));
        }
        if name == "Strings" && key == "X" {
            return Ok(Text("×".into()));
        }
        if self.is("(") {
            let args = self.args()?;
            return match helper(&format!("{name}.{key}"), &args) {
                Some(value) => value,
                None if key == "get" => {
                    self.java
                        .map_entry(self.owner, name, args.first().ok_or(GiveUp)?)
                }
                None => self.java.call(name, &key, args),
            };
        }
        // "OtherClass.map.get(HullSize.CRUISER)"
        if self.is(".") && self.is_ahead(1, "get") {
            self.at += 2;
            let args = self.args()?;
            return self.java.map_entry(name, &key, args.first().ok_or(GiveUp)?);
        }
        self.java.field(name, &key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn java(classes: &[(&str, &str)]) -> JavaNumbers {
        JavaNumbers::new(
            &classes
                .iter()
                .map(|(name, code)| (name.to_string(), code.to_string()))
                .collect(),
        )
    }

    #[test]
    fn works_out_the_numbers_in_a_description() {
        let java = java(&[
            (
                "Mod",
                r#"public class Mod extends Base { public static final float MULT = 0.8f; static {
                     // mag.put(HullSize.FRIGATE, 99f);
                     mag.put(HullSize.FRIGATE, 10f); mag.put(HullSize.DESTROYER, 20f); mag.put(HullSize.CRUISER, 30f); mag.put(HullSize.CAPITAL_SHIP, 40f); }
                   public String getDescriptionParam(int index, HullSize hullSize, ShipAPI ship) {
                     float effect = 1f; if (ship != null) effect = ship.getStats();
                     if (index == 0) return "" + (int) Math.round((1f - MULT) * 100f * effect) + "%"; // "note"
                     if (index == 1) { return "" + ((Float) mag.get(hullSize)).intValue(); } else if (index == 2) return Other.helper(HullSize.CRUISER) + Strings.X;
                     if (index == 3) return ship.nothing(); if (index == 4) return forever(); return null; }
                   String forever() { return forever(); } }"#,
            ),
            (
                "Child",
                "class Child extends Mod { static float MULT = 0.5f; }",
            ),
            (
                "Other",
                "class Other { static float helper(HullSize s) { switch (s) { case FRIGATE: return 1f; default: return 1.5f; } } }",
            ),
        ]);
        let fill = |text, class| java.fill(text, class, "getDescriptionParam");
        assert_eq!(
            fill("%s, %s, %s, %s, %s, 5%%", "Mod"),
            "20%, 10/20/30/40, 1.5×, %s, %s, 5%"
        );
        assert_eq!(
            fill("%s", "Child"),
            "20%",
            "a parent's method uses the parent's numbers"
        );
        assert_eq!(fill("%s", "Missing"), "%s");
        assert_eq!(
            java.evaluate_in("Mod", "{MULT}× and {mag.get(HullSize.CRUISER)}")
                .as_deref(),
            Some("0.800000011920929× and 30")
        );
        assert_eq!(java.evaluate_in("Mod", "{NOPE}"), None);
    }

    #[test]
    fn decimals_round_the_way_java_does() {
        // 1f - 0.8f is a little under 0.2 in 32-bit decimals, so a plain (int) gives 19.
        let java = java(&[("Mod", "class Mod { static float M = 0.8f; }")]);
        assert_eq!(
            java.evaluate_in("Mod", "{(int) ((1f - M) * 100f)}")
                .as_deref(),
            Some("19")
        );
    }
}
