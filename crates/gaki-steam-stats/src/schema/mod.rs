//! What a game defines: `<appid> { stats { <stat id> { type name display permission … } } }`
//! in binary KeyValues. A stat with a `bits` table is a bitfield of achievements, one per bit.

use crate::Error;
use std::collections::BTreeMap;
use steam_vdf_parser::{Obj, Value};

/// A game's achievements and stats, in the schema's order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Schema {
    /// The achievements.
    pub achievements: Vec<Achievement>,
    /// The stats that aren't achievements.
    pub stats: Vec<Stat>,
}

/// One achievement.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Achievement {
    /// The name the game's code uses.
    pub api_name: String,
    /// The name shown.
    pub name: Localized,
    /// What it is for.
    pub description: Localized,
    /// Whether its description is hidden until it is unlocked.
    pub hidden: bool,
    /// The icon's file name once unlocked; see [`crate::icon_url`].
    pub icon: String,
    /// The icon's file name while locked.
    pub icon_locked: String,
    /// Who may set it.
    pub permission: Permission,
    /// The bitfield stat it is kept in.
    pub stat_id: u32,
    /// Its bit there.
    pub bit: u32,
}

/// One stat.
#[derive(Debug, Clone, PartialEq)]
pub struct Stat {
    /// Its number in the schema.
    pub id: u32,
    /// The name the game's code uses.
    pub api_name: String,
    /// The name shown; often empty.
    pub name: Localized,
    /// What it counts in.
    pub kind: StatKind,
    /// Its value before the game set one.
    pub default: f64,
    /// The smallest value Steam accepts.
    pub min: Option<f64>,
    /// The largest value Steam accepts.
    pub max: Option<f64>,
    /// The largest change Steam accepts at once.
    pub max_change: Option<f64>,
    /// Whether it can only grow.
    pub increment_only: bool,
    /// Who may set it.
    pub permission: Permission,
}

/// What a stat counts in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatKind {
    /// Whole numbers.
    Integer,
    /// Fractions.
    Float,
    /// An average over time, as a fraction.
    AverageRate,
}

/// Who may set an achievement or a stat: 0 is the player's own game, anything else only a
/// game server or the publisher.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Permission(pub i32);

impl Permission {
    /// Whether Steam refuses it from the player's side.
    pub fn is_protected(self) -> bool {
        self.0 != 0
    }
}

/// A text in the languages the game has it in, by Steam's language name (`english`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Localized(BTreeMap<String, String>);

impl Localized {
    /// The text in `language`, else in English, else in any language.
    pub fn get(&self, language: &str) -> Option<&str> {
        self.0
            .get(language)
            .or_else(|| self.0.get("english"))
            .or_else(|| self.0.values().next())
            .map(String::as_str)
    }

    fn read(value: Option<&Value<'_>>) -> Self {
        let texts = match value {
            Some(Value::Obj(languages)) => languages
                .iter()
                .filter(|(language, _)| *language != "token")
                .filter_map(|(language, text)| Some((language.to_string(), text.as_str()?)))
                .collect(),
            Some(Value::Str(text)) => vec![("english".to_owned(), text.as_ref())],
            _ => Vec::new(),
        };
        Self(
            texts
                .into_iter()
                .filter(|(_, text)| !text.is_empty())
                .map(|(language, text)| (language, text.to_owned()))
                .collect(),
        )
    }
}

impl Schema {
    /// Read a schema as Steam sends and stores it. Entries that make no sense are left out.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        check_nesting(bytes)?;
        read(bytes)
    }

    /// The achievement called `api_name`. Some games spell it in another case elsewhere, so
    /// an exact match wins over one that ignores case.
    pub fn achievement(&self, api_name: &str) -> Option<&Achievement> {
        let named = |same: fn(&str, &str) -> bool| {
            self.achievements
                .iter()
                .find(|a| same(&a.api_name, api_name))
        };
        named(|a, b| a == b).or_else(|| named(|a, b| a.eq_ignore_ascii_case(b)))
    }
}

/// How deep a schema may nest; a real one is six levels deep.
const MAX_NESTING: usize = 32;

/// Refuse a blob that nests deeper than any schema. The parser recurses once per level, so a
/// run of zero bytes (each two open a level) would overflow the stack, which aborts the whole
/// process. This walks the same entries without recursing.
fn check_nesting(bytes: &[u8]) -> Result<(), Error> {
    let mut rest = bytes;
    let mut depth = 0_usize;
    while let Some((kind, after)) = rest.split_first() {
        rest = after;
        if *kind == 8 {
            // The end of the outermost level: the parser stops here too.
            let Some(outer) = depth.checked_sub(1) else {
                break;
            };
            depth = outer;
            continue;
        }
        // Every other entry starts with its key.
        rest = after_nul(rest);
        rest = match kind {
            0 => {
                depth += 1;
                if depth > MAX_NESTING {
                    return Err(Error::Schema("it nests too deeply".to_owned()));
                }
                rest
            }
            1 => after_nul(rest),
            2 | 3 | 4 | 6 => rest.get(4..).unwrap_or_default(),
            7 => rest.get(8..).unwrap_or_default(),
            kind => return Err(Error::Schema(format!("it has an entry of type {kind}"))),
        };
    }
    Ok(())
}

/// What follows the first NUL; nothing without one.
fn after_nul(bytes: &[u8]) -> &[u8] {
    bytes
        .iter()
        .position(|byte| *byte == 0)
        .and_then(|nul| bytes.get(nul + 1..))
        .unwrap_or_default()
}

fn read(bytes: &[u8]) -> Result<Schema, Error> {
    let vdf = steam_vdf_parser::parse_shortcuts(bytes).map_err(|e| Error::Schema(e.to_string()))?;
    let root = vdf.as_obj();
    // Under the app ID.
    let stats = root
        .and_then(|root| {
            root.get("stats")
                .or_else(|| root.values().next()?.as_obj()?.get("stats"))
        })
        .and_then(Value::as_obj)
        .ok_or_else(|| Error::Schema("it has no stats table".to_owned()))?;

    let mut schema = Schema::default();
    for (id, stat) in stats.iter() {
        let (Ok(id), Some(stat)) = (id.parse(), stat.as_obj()) else {
            continue;
        };
        // What tells the two apart is the table, not `type`, which has had two spellings.
        match stat.get("bits").and_then(Value::as_obj) {
            Some(bits) => schema
                .achievements
                .extend(bits.iter().filter_map(|(bit, value)| {
                    achievement(id, bit.parse().ok()?, value.as_obj()?)
                })),
            None => schema.stats.extend(plain_stat(id, stat)),
        }
    }
    Ok(schema)
}

fn achievement(stat_id: u32, bit: u32, entry: &Obj<'_>) -> Option<Achievement> {
    let display = entry.get("display").and_then(Value::as_obj);
    let shown = |key: &str| display.and_then(|display| display.get(key));
    Some(Achievement {
        // A stat is 32 bits wide.
        bit: (bit < u32::BITS).then_some(bit)?,
        api_name: text(entry.get("name")).filter(|name| !name.is_empty())?,
        name: Localized::read(shown("name")),
        description: Localized::read(shown("desc")),
        hidden: number(shown("hidden")).is_some_and(|hidden| hidden != 0.0),
        icon: text(shown("icon")).unwrap_or_default(),
        icon_locked: text(shown("icon_gray")).unwrap_or_default(),
        permission: permission(entry),
        stat_id,
    })
}

fn plain_stat(id: u32, entry: &Obj<'_>) -> Option<Stat> {
    Some(Stat {
        id,
        api_name: text(entry.get("name")).filter(|name| !name.is_empty())?,
        name: Localized::read(
            entry
                .get("display")
                .and_then(Value::as_obj)
                .and_then(|display| display.get("name")),
        ),
        kind: kind(entry)?,
        default: number(entry.get("default")).unwrap_or(0.0),
        min: number(entry.get("min")),
        max: number(entry.get("max")),
        max_change: number(entry.get("maxchange")),
        increment_only: number(entry.get("incrementonly")).is_some_and(|only| only != 0.0),
        permission: permission(entry),
    })
}

/// `type` is a word in new schemas and a number in old ones, which `type_int` may repeat.
fn kind(entry: &Obj<'_>) -> Option<StatKind> {
    let word = text(entry.get("type")).unwrap_or_default();
    match word.to_ascii_uppercase().as_str() {
        "INT" => return Some(StatKind::Integer),
        "FLOAT" => return Some(StatKind::Float),
        "AVGRATE" => return Some(StatKind::AverageRate),
        _ => {}
    }
    match number(entry.get("type_int")).or_else(|| number(entry.get("type")))? as i64 {
        1 => Some(StatKind::Integer),
        2 => Some(StatKind::Float),
        3 => Some(StatKind::AverageRate),
        _ => None,
    }
}

fn permission(entry: &Obj<'_>) -> Permission {
    Permission(number(entry.get("permission")).map_or(0, |permission| permission as i32))
}

fn text(value: Option<&Value<'_>>) -> Option<String> {
    value?.as_str().map(str::to_owned)
}

/// Numbers are stored as numbers or as text, depending on the schema's age.
fn number(value: Option<&Value<'_>>) -> Option<f64> {
    match value? {
        Value::I32(number) => Some(f64::from(*number)),
        Value::U64(number) => Some(*number as f64),
        Value::Float(number) => Some(f64::from(*number)),
        Value::Str(text) => text.trim().parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests;
