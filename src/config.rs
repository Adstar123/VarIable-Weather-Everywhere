//! `VarIableWeather.ini`, beside the DLL: read at start, written with the defaults when missing.

use crate::brain::{Kind, Variance};

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The whole mod.
    pub enabled: bool,
    /// Weather changes of its own on top of the game's.
    pub dynamic: bool,
    pub variance: Variance,
    pub hurricanes: bool,
    /// Hands the game a new season (not tied to the story chapter).
    pub seasons: bool,
    /// In-game days between new seasons.
    pub season_days: u32,
    /// Development: fast changes, hotkeys, a detailed log.
    pub dev: bool,
    /// With `dev`: seasons every this many real seconds (0: by days as usual).
    pub dev_season_seconds: u64,
    /// With `dev`: changes every minute or so instead of the variance's pace.
    pub dev_fast: bool,
    /// Development keys (virtual-key codes).
    pub key_next: u32,
    pub key_storm: u32,
    pub key_season: u32,
    pub key_toggle: u32,
    pub key_status: u32,
    /// What `key_storm` blends to.
    pub storm_kind: Kind,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: true,
            dynamic: true,
            variance: Variance::High,
            hurricanes: true,
            seasons: true,
            season_days: 1,
            dev: false,
            dev_season_seconds: 180,
            dev_fast: true,
            key_next: 0x21,   // Page Up
            key_storm: 0x22,  // Page Down
            key_season: 0x24, // Home
            key_toggle: 0x23, // End
            key_status: 0x2E, // Delete
            storm_kind: Kind::Thunderstorm,
        }
    }
}

pub const DEFAULT_INI: &str = "\
; VarIable Weather Everywhere
; Lines starting with ; are notes. Change a value, save, and restart the game.

[weather]
; 1 = on, 0 = the whole mod off.
enabled = 1

; Weather changes of the mod's own in free roam (blended smoothly, handed back to the game
; during story missions). 0 = only the seasons below.
dynamic = 1

; How much the weather moves:
;   low     = long fair spells, the odd shower (changes every 20 to 40 minutes)
;   medium  = rain now and then, a storm once in a while (every 10 to 20 minutes)
;   high    = rain and storms often (every 5 to 12 minutes)
;   extreme = can jump to anything, storms a lot (every 2 to 6 minutes)
variance = high

; 1 = a rare hurricane now and then (high and extreme only).
hurricanes = 1

; Hands the game's own weather system a new season (winter, spring, summer or autumn, each
; with Rockstar's own day patterns) instead of leaving it on chapter 1's mostly clear winter.
seasons = 1

; In-game days between new seasons.
season_days = 1

[dev]
; 1 = development mode: weather changes every minute or so, the keys below work, and
; VarIableWeather.log says everything the mod sees and does. Turn it off for normal play.
dev = 0

; In development mode, a new season every this many real seconds (0 = by days as usual).
season_seconds = 180

; In development mode, quick changes (1) or the variance's own pace (0).
fast = 1

; Keys (development mode only). Names: PageUp, PageDown, Home, End, Delete, Insert,
; F1 to F12 (larp uses F5, F6, F8, F9 and F10), NumPad0 to NumPad9, or a hex code like 0x21.
key_next_weather = PageUp
key_storm = PageDown
key_next_season = Home
key_toggle = End
key_status = Delete

; What the storm key blends to: Sunny, Clear, Misty, Fog, Clouds, Overcast, Dark overcast,
; Drizzle, Shower, Rain, Thunder, Thunderstorm, Hurricane.
storm = Thunderstorm
";

/// A key by name or hex code.
pub fn key_code(s: &str) -> Option<u32> {
    let t = s.trim().to_ascii_lowercase().replace([' ', '_'], "");
    if let Some(h) = t.strip_prefix("0x") {
        return u32::from_str_radix(h, 16).ok().filter(|&v| (1..255).contains(&v));
    }
    let named = match t.as_str() {
        "pageup" | "pgup" | "prior" => Some(0x21),
        "pagedown" | "pgdn" | "next" => Some(0x22),
        "end" => Some(0x23),
        "home" => Some(0x24),
        "insert" | "ins" => Some(0x2D),
        "delete" | "del" => Some(0x2E),
        "pause" => Some(0x13),
        "scrolllock" => Some(0x91),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    if let Some(n) = t.strip_prefix("numpad").or_else(|| t.strip_prefix("num")) {
        return n.parse::<u32>().ok().filter(|&d| d <= 9).map(|d| 0x60 + d);
    }
    if let Some(n) = t.strip_prefix('f') {
        return n.parse::<u32>().ok().filter(|&d| (1..=24).contains(&d)).map(|d| 0x6F + d);
    }
    None
}

fn flag(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Reads the settings; each line it could not use is reported in `problems`.
pub fn parse(text: &str, problems: &mut Vec<String>) -> Config {
    let mut c = Config::default();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            problems.push(format!("line {}: no '=' in \"{line}\"", n + 1));
            continue;
        };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.split(';').next().unwrap_or("").trim());
        let ok = match k.as_str() {
            "enabled" => flag(v).map(|b| c.enabled = b).is_some(),
            "dynamic" => flag(v).map(|b| c.dynamic = b).is_some(),
            "variance" => Variance::parse(v).map(|x| c.variance = x).is_some(),
            "hurricanes" => flag(v).map(|b| c.hurricanes = b).is_some(),
            "seasons" => flag(v).map(|b| c.seasons = b).is_some(),
            "season_days" => v.parse::<u32>().ok().filter(|&d| (1..=365).contains(&d)).map(|d| c.season_days = d).is_some(),
            "dev" => flag(v).map(|b| c.dev = b).is_some(),
            "season_seconds" => v.parse::<u64>().ok().map(|s| c.dev_season_seconds = s).is_some(),
            "fast" => flag(v).map(|b| c.dev_fast = b).is_some(),
            "key_next_weather" => key_code(v).map(|x| c.key_next = x).is_some(),
            "key_storm" => key_code(v).map(|x| c.key_storm = x).is_some(),
            "key_next_season" => key_code(v).map(|x| c.key_season = x).is_some(),
            "key_toggle" => key_code(v).map(|x| c.key_toggle = x).is_some(),
            "key_status" => key_code(v).map(|x| c.key_status = x).is_some(),
            "storm" => Kind::parse(v).map(|x| c.storm_kind = x).is_some(),
            _ => {
                problems.push(format!("line {}: unknown setting \"{k}\"", n + 1));
                true
            }
        };
        if !ok {
            problems.push(format!("line {}: \"{v}\" is not a value {k} takes; kept the default", n + 1));
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_file_is_the_defaults() {
        let mut p = Vec::new();
        assert_eq!(parse(DEFAULT_INI, &mut p), Config::default());
        assert!(p.is_empty(), "{p:?}");
    }

    #[test]
    fn the_ini_beside_the_dll_matches_the_defaults() {
        let file = include_str!("../VarIableWeather.ini").replace("\r\n", "\n");
        assert_eq!(file, DEFAULT_INI, "VarIableWeather.ini and DEFAULT_INI differ");
    }

    #[test]
    fn values_are_read() {
        let mut p = Vec::new();
        let c = parse(
            "[weather]\nvariance = Extreme ; storms\nseasons=0\nseason_days = 3\n[dev]\ndev = 1\nkey_storm = F7\nstorm = rain\nkey_next_weather=0x6B\n",
            &mut p,
        );
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(c.variance, Variance::Extreme);
        assert!(!c.seasons);
        assert_eq!(c.season_days, 3);
        assert!(c.dev);
        assert_eq!(c.key_storm, 0x76);
        assert_eq!(c.storm_kind, Kind::Rain);
        assert_eq!(c.key_next, 0x6B);
    }

    #[test]
    fn bad_values_keep_defaults_and_say_so() {
        let mut p = Vec::new();
        let c = parse("variance = wild\nseason_days = 0\nfoo = 1\nnonsense\n", &mut p);
        assert_eq!(c.variance, Variance::High);
        assert_eq!(c.season_days, 1);
        assert_eq!(p.len(), 4, "{p:?}");
    }

    #[test]
    fn key_names() {
        assert_eq!(key_code("PageUp"), Some(0x21));
        assert_eq!(key_code("page_down"), Some(0x22));
        assert_eq!(key_code("NumPad5"), Some(0x65));
        assert_eq!(key_code("F12"), Some(0x7B));
        assert_eq!(key_code("f0"), None);
        assert_eq!(key_code("0x2E"), Some(0x2E));
        assert_eq!(key_code("banana"), None);
    }
}
