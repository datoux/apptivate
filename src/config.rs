//! Config file parsing: turns TOML into a list of key codes and app names.

use serde::Deserialize;
use std::collections::BTreeMap;

// Carbon modifier masks (HIToolbox/Events.h).
const CMD: u32 = 0x0100;
const SHIFT: u32 = 0x0200;
const ALT: u32 = 0x0800;
const CTRL: u32 = 0x1000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    modifiers: String,
    #[serde(default = "default_true")]
    hide_if_active: bool,
    apps: BTreeMap<String, String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub modifiers: u32,
    pub hide_if_active: bool,
    pub bindings: Vec<Binding>,
}

#[derive(Debug, PartialEq)]
pub struct Binding {
    pub key: String,
    pub key_code: u32,
    pub app: String,
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        let raw: RawConfig = toml::from_str(text).map_err(|e| e.to_string())?;
        let modifiers = parse_modifiers(&raw.modifiers)?;

        let mut bindings: Vec<Binding> = Vec::new();
        for (key, app) in raw.apps {
            let key_code = key_code(&key).ok_or_else(|| format!("unknown key \"{key}\""))?;
            // TOML rejects exact duplicates, but not "i" alongside "I".
            if let Some(other) = bindings.iter().find(|b| b.key_code == key_code) {
                return Err(format!("\"{}\" and \"{key}\" are the same key", other.key));
            }
            bindings.push(Binding { key, key_code, app });
        }
        if bindings.is_empty() {
            return Err("no shortcuts listed under [apps]".into());
        }

        Ok(Config {
            modifiers,
            hide_if_active: raw.hide_if_active,
            bindings,
        })
    }
}

fn parse_modifiers(text: &str) -> Result<u32, String> {
    text.split('+').try_fold(0, |mask, name| {
        let bit = match name.trim().to_ascii_lowercase().as_str() {
            "cmd" | "command" => CMD,
            "shift" => SHIFT,
            "alt" | "opt" | "option" => ALT,
            "ctrl" | "control" => CTRL,
            other => return Err(format!("unknown modifier \"{other}\"")),
        };
        Ok(mask | bit)
    })
}

/// Virtual key codes from HIToolbox/Events.h. These name physical positions on
/// a US keyboard, whatever layout is active.
fn key_code(name: &str) -> Option<u32> {
    Some(match name.to_ascii_lowercase().as_str() {
        "a" => 0,
        "s" => 1,
        "d" => 2,
        "f" => 3,
        "h" => 4,
        "g" => 5,
        "z" => 6,
        "x" => 7,
        "c" => 8,
        "v" => 9,
        "b" => 11,
        "q" => 12,
        "w" => 13,
        "e" => 14,
        "r" => 15,
        "y" => 16,
        "t" => 17,
        "1" => 18,
        "2" => 19,
        "3" => 20,
        "4" => 21,
        "6" => 22,
        "5" => 23,
        "9" => 25,
        "7" => 26,
        "8" => 28,
        "0" => 29,
        "o" => 31,
        "u" => 32,
        "i" => 34,
        "p" => 35,
        "l" => 37,
        "j" => 38,
        "k" => 40,
        "n" => 45,
        "m" => 46,
        "return" => 36,
        "tab" => 48,
        "space" => 49,
        "escape" => 53,
        "f1" => 122,
        "f2" => 120,
        "f3" => 99,
        "f4" => 118,
        "f5" => 96,
        "f6" => 97,
        "f7" => 98,
        "f8" => 100,
        "f9" => 101,
        "f10" => 109,
        "f11" => 103,
        "f12" => 111,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_config_matches_the_apptivate_shortcuts() {
        let config = Config::parse(include_str!("../config.example.toml")).unwrap();
        // 0x1b00 and these key codes were read from Apptivate's own hotkeys file.
        assert_eq!(config.modifiers, 0x1b00);
        assert!(config.hide_if_active);
        let mut codes: Vec<_> = config.bindings.iter().map(|b| b.key_code).collect();
        codes.sort();
        assert_eq!(codes, [3, 4, 5, 8, 9, 15, 34, 37, 46]);
    }

    #[test]
    fn hide_if_active_can_be_turned_off() {
        let config =
            Config::parse("modifiers = \"cmd\"\nhide_if_active = false\n[apps]\na = \"X\"")
                .unwrap();
        assert!(!config.hide_if_active);
    }

    #[test]
    fn mistakes_are_reported() {
        let error = |text| Config::parse(text).unwrap_err();
        assert!(error("modifiers = \"hyper\"\n[apps]\na = \"X\"").contains("hyper"));
        assert!(error("modifiers = \"\"\n[apps]\na = \"X\"").contains("unknown modifier"));
        assert!(error("modifiers = \"cmd\"\n[apps]\nfoo = \"X\"").contains("foo"));
        assert!(error("modifiers = \"cmd\"\n[apps]\na = \"X\"\nA = \"Y\"").contains("same key"));
        assert!(error("modifiers = \"cmd\"\n[apps]\n").contains("no shortcuts"));
        assert!(error("modifiers = \"cmd\"\nhide = true\n[apps]\na = \"X\"").contains("hide"));
    }
}
