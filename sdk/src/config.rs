//! The mod's config with defaults for what the file does not say.

use crate::api::types::{ConfigEntry, ConfigValue};

/// Values of `config/<mod id>.toml` by their dotted keys (`region.min`, `spawn.0`), with the
/// defaults of the settings `mod.toml` declares.
#[derive(Debug, Clone, Default)]
pub struct Config(Vec<ConfigEntry>);

impl From<Vec<ConfigEntry>> for Config {
    fn from(entries: Vec<ConfigEntry>) -> Self {
        Self(entries)
    }
}

impl Config {
    /// The config as it is now, not as it was at the start.
    pub fn current() -> Self {
        Self(crate::api::settings::all())
    }

    /// All values with their keys (API 0.4.244).
    pub fn entries(&self) -> impl Iterator<Item = (&str, &ConfigValue)> {
        self.0.iter().map(|e| (e.key.as_str(), &e.value))
    }

    pub fn get(&self, key: &str) -> Option<&ConfigValue> {
        self.0.iter().find(|e| e.key == key).map(|e| &e.value)
    }

    /// Whether there is a value for the key or below it: `has("region")` for `region.min`.
    pub fn has(&self, key: &str) -> bool {
        let below = |k: &str| k.strip_prefix(key).is_some_and(|r| r.starts_with('.'));
        self.0.iter().any(|e| e.key == key || below(&e.key))
    }

    pub fn text(&self, key: &str, default: &str) -> String {
        match self.get(key) {
            Some(ConfigValue::Text(text)) => text.clone(),
            _ => default.to_owned(),
        }
    }

    pub fn integer(&self, key: &str, default: i64) -> i64 {
        match self.get(key) {
            Some(ConfigValue::Integer(value)) => *value,
            _ => default,
        }
    }

    /// A number with or without a fraction.
    pub fn number(&self, key: &str, default: f64) -> f64 {
        match self.get(key) {
            Some(ConfigValue::Number(value)) => *value,
            Some(ConfigValue::Integer(value)) => *value as f64,
            _ => default,
        }
    }

    pub fn flag(&self, key: &str, default: bool) -> bool {
        match self.get(key) {
            Some(ConfigValue::Boolean(value)) => *value,
            _ => default,
        }
    }

    /// `#rrggbb` (opaque) or `#aarrggbb` as `0xAARRGGBB`.
    pub fn color(&self, key: &str, default: u32) -> u32 {
        let Some(ConfigValue::Text(text)) = self.get(key) else {
            return default;
        };
        let digits = text.trim_start_matches('#');
        match (digits.len(), u32::from_str_radix(digits, 16)) {
            (6, Ok(value)) => 0xFF00_0000 | value,
            (8, Ok(value)) => value,
            _ => default,
        }
    }

    /// The texts of an array: `names = ["a", "b"]`.
    pub fn texts(&self, key: &str) -> Vec<String> {
        (0..)
            .map_while(|i| match self.get(&format!("{key}.{i}")) {
                Some(ConfigValue::Text(text)) => Some(text.clone()),
                _ => None,
            })
            .collect()
    }
}

impl From<&str> for ConfigValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for ConfigValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<i64> for ConfigValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<f64> for ConfigValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for ConfigValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_have_defaults() {
        let entry = |key: &str, value: ConfigValue| ConfigEntry {
            key: key.to_owned(),
            value,
        };
        let config = Config::from(vec![
            entry("radius", 8i64.into()),
            entry("region.min", 1.5.into()),
            entry("color", "#10ff20".into()),
            entry("names.0", "a".into()),
            entry("names.1", "b".into()),
            entry("on", true.into()),
        ]);
        assert_eq!(config.integer("radius", 1), 8);
        assert_eq!(config.number("radius", 1.0), 8.0);
        assert_eq!(config.number("region.min", 0.0), 1.5);
        assert_eq!(config.integer("none", 3), 3);
        assert_eq!(config.text("radius", "x"), "x");
        assert_eq!(config.color("color", 0), 0xFF10_FF20);
        assert_eq!(config.texts("names"), ["a", "b"]);
        assert!(config.flag("on", false) && config.has("region") && !config.has("reg"));
    }
}
