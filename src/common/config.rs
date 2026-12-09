//! The server config: one file per boss, `config/just_another_bosses/<boss>.toml`
//! (`wither.toml`), so each boss is tuned on its own. A world's
//! `serverconfig/just_another_bosses/<boss>.toml` wins when it has one. The game writes the
//! default text when a file is missing and tells the mod when a saved change lands, so edits
//! apply without a restart.
//!
//! Each boss writes its own file's default text beside its code (`CONFIG`, gathered by
//! `bosses::configs`), and reads its values with defaults of its own (`current("wither")`):
//! a key missing from an older file just takes its default.
//!
//! The parser takes the TOML these files need: `[section]` headers, `key = value` lines with a
//! number, `true`/`false` or a `"quoted string"`, and `#` comments. Anything else is skipped
//! with a warning.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The values in force, by boss name (`wither`): the last file read for it.
static CURRENT: Mutex<Option<HashMap<String, Arc<Values>>>> = Mutex::new(None);

/// One value: numbers and flags (`true` is 1) are numbers.
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Number(f64),
    Text(String),
}

/// The config's values, by `section.key`.
#[derive(Debug, Default)]
pub struct Values(HashMap<String, Value>);

impl Values {
    /// The number at `key`, or `default` when it's missing or not a number.
    pub fn number(&self, key: &str, default: f64) -> f64 {
        match self.0.get(key) {
            Some(Value::Number(n)) => *n,
            _ => default,
        }
    }

    /// The string at `key`, or `default` when it's missing or not a string.
    pub fn text(&self, key: &str, default: &str) -> String {
        match self.0.get(key) {
            Some(Value::Text(t)) => t.clone(),
            _ => default.to_owned(),
        }
    }

    /// The number at `key` as a count, clamped to `min..=max`.
    pub fn count(&self, key: &str, default: usize, min: usize, max: usize) -> usize {
        let value = self.number(key, default as f64);
        if value.is_finite() {
            (value.round().max(0.0) as usize).clamp(min, max)
        } else {
            default
        }
    }

    /// The flag at `key` (`true`/`false`, read as 1 and 0), or `default`.
    pub fn flag(&self, key: &str, default: bool) -> bool {
        match self.0.get(key) {
            Some(Value::Number(n)) => *n != 0.0,
            _ => default,
        }
    }

    /// The number at `key`, clamped to `min..=max`.
    pub fn ranged(&self, key: &str, default: f64, min: f64, max: f64) -> f64 {
        let value = self.number(key, default);
        if value.is_finite() {
            value.clamp(min, max)
        } else {
            default
        }
    }
}

/// Boss `name`'s values in force: its last file read, or nothing (its defaults) before one is.
pub fn current(name: &str) -> Arc<Values> {
    lock()
        .as_ref()
        .and_then(|files| files.get(name).cloned())
        .unwrap_or_default()
}

/// Takes boss `name`'s file text. Returns warnings for the lines it skipped.
pub fn load(name: &str, text: &str) -> Vec<String> {
    let (values, warnings) = parse(text);
    lock()
        .get_or_insert_with(HashMap::new)
        .insert(name.to_owned(), Arc::new(values));
    warnings
}

/// The settings `defaults` has that `text` lacks: a file saved by an older version, which
/// runs on the defaults for them. Sorted.
pub fn missing(text: &str, defaults: &str) -> Vec<String> {
    let (have, _) = parse(text);
    let (want, _) = parse(defaults);
    let mut keys: Vec<String> = want
        .0
        .into_keys()
        .filter(|key| !have.0.contains_key(key))
        .collect();
    keys.sort();
    keys
}

/// Boss `name` back to its defaults (the world closed).
pub fn unload(name: &str) {
    if let Some(files) = lock().as_mut() {
        files.remove(name);
    }
}

/// The config file of boss `name`, relative to `config/`.
pub fn file_of(name: &str) -> String {
    format!("{}/{name}.toml", crate::MOD_ID)
}

/// The boss a config file (as `file_of` names it) belongs to.
pub fn name_of(file: &str) -> Option<&str> {
    file.strip_prefix(crate::MOD_ID)?
        .strip_prefix('/')?
        .strip_suffix(".toml")
}

fn lock() -> std::sync::MutexGuard<'static, Option<HashMap<String, Arc<Values>>>> {
    CURRENT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn parse(text: &str) -> (Values, Vec<String>) {
    let mut values = HashMap::new();
    let mut warnings = Vec::new();
    let mut section = String::new();
    for (n, raw) in text.lines().enumerate() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(name) = line
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
        {
            section = name.trim().to_owned();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            warnings.push(format!("line {}: expected `key = value`: {raw}", n + 1));
            continue;
        };
        let value = match value.trim() {
            "true" => Value::Number(1.0),
            "false" => Value::Number(0.0),
            quoted if quoted.len() >= 2 && quoted.starts_with('"') && quoted.ends_with('"') => {
                Value::Text(quoted[1..quoted.len() - 1].replace("\\\"", "\""))
            }
            number => match number.replace('_', "").parse::<f64>() {
                Ok(v) if v.is_finite() => Value::Number(v),
                _ => {
                    warnings.push(format!("line {}: not a number or \"string\": {raw}", n + 1));
                    continue;
                }
            },
        };
        let key = key.trim();
        let full = if section.is_empty() {
            key.to_owned()
        } else {
            format!("{section}.{key}")
        };
        values.insert(full, value);
    }
    (Values(values), warnings)
}

/// The line up to its `#` comment, leaving a `#` inside a quoted string alone.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match c {
            '\\' if quoted => escaped = !escaped,
            '"' if !escaped => quoted = !quoted,
            '#' if !quoted => return &line[..i],
            _ => escaped = false,
        }
        if c != '\\' {
            escaped = false;
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_file_reports_the_settings_it_lacks() {
        let defaults = "[a]\nx = 1\ny = 2\n[b]\nz = \"q\"\n";
        assert_eq!(missing("[a]\nx = 5\n", defaults), ["a.y", "b.z"]);
        assert!(missing(defaults, defaults).is_empty());
    }

    #[test]
    fn reads_sections_numbers_and_flags() {
        let (values, warnings) = parse(
            "# top\n[wither.barrage]\nmax_spots = 12 # inline\nrate = 0.5\non = true\n\n[other]\nx = -3\n",
        );
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(values.count("wither.barrage.max_spots", 40, 1, 100), 12);
        assert_eq!(values.number("wither.barrage.rate", 1.0), 0.5);
        assert_eq!(values.number("wither.barrage.on", 0.0), 1.0);
        assert_eq!(values.number("other.x", 0.0), -3.0);
    }

    #[test]
    fn missing_and_bad_values_take_defaults() {
        let (values, warnings) = parse("[a]\nbad = lots\nbroken line\n");
        assert_eq!(warnings.len(), 2);
        assert_eq!(values.number("a.bad", 7.0), 7.0);
        assert_eq!(values.count("a.missing", 5, 1, 10), 5);
    }

    #[test]
    fn reads_strings() {
        let (values, warnings) =
            parse("[p]\nname = \"Wither: Devourer # of Souls\" # comment\nempty = \"\"\n");
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(values.text("p.name", "x"), "Wither: Devourer # of Souls");
        assert_eq!(values.text("p.empty", "x"), "");
        assert_eq!(values.text("p.missing", "x"), "x");
        assert_eq!(values.number("p.name", 5.0), 5.0);
    }

    #[test]
    fn file_names_round_trip() {
        assert_eq!(file_of("wither"), "just_another_bosses/wither.toml");
        assert_eq!(name_of(&file_of("wither")), Some("wither"));
        assert_eq!(name_of("other_mod/wither.toml"), None);
    }

    #[test]
    fn bosses_keep_their_own_values() {
        load("test_a", "x = 1");
        load("test_b", "x = 2");
        assert_eq!(current("test_a").number("x", 0.0), 1.0);
        assert_eq!(current("test_b").number("x", 0.0), 2.0);
        unload("test_a");
        assert_eq!(current("test_a").number("x", 0.0), 0.0);
    }

    #[test]
    fn counts_and_ranges_clamp() {
        let (values, _) = parse("[a]\nlow = -4\nhigh = 999\nrate = 9\n");
        assert_eq!(values.count("a.low", 5, 2, 50), 2);
        assert_eq!(values.count("a.high", 5, 2, 50), 50);
        assert_eq!(values.ranged("a.rate", 1.0, 0.0, 4.0), 4.0);
    }
}
