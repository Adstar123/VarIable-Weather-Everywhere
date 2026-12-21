//! What the weather should do next: pure logic, no game calls, so every rule is tested on the host.
//!
//! The weather comes in **spells**, timed on the game's clock:
//!
//! * **Fair spells** (`fair_share` of the time, 40% by default): the mod lets go and the game plays
//!   its own weather for the chapter reached (its season: in chapter 1 a mostly clear winter).
//! * **Unsettled spells** (the rest): the mod's own weather, never plain sun. Within a spell the
//!   weather moves around freely: clouds, overcast, showers, rain, thunder, storms, back to rain,
//!   back to storms... Nearby changes are likelier, but any change can happen. A *mixed* spell
//!   wanders over everything; a *storm system* stays on the stormy end and can last for days.
//!
//! Everything is timed on the **weather clock**: the mod's own count of play time, at
//! [`WEATHER_MINUTES_PER_REAL_MINUTE`] weather minutes per real minute of play (a weather "hour"
//! is two real minutes). It never goes back: loading a save, a mission setting the time or a
//! restart of the game (the clock is saved) don't start the weather over.
//!
//! Spells last 10 to 90 real minutes by default (both kinds drawn alike, so the time share follows
//! the odds). Within an unsettled spell each weather lasts a few minutes, sometimes half an hour.
//!
//! With `climate = florida` (the default) the weather follows the season the save is on (the
//! chapter reached), the way Florida's year does: winter is the dry season (mostly fair; its
//! unsettled spells are cold-front weather and the rare off-season storm); spring stays on the
//! dry side and bright (the game's spring types have no thunder at all); summer is the wet
//! season (heat haze, sun showers, heavy rain, and thunderstorms that build through the
//! afternoon and peak from 13:00 to 19:00); autumn is the hurricane season (hurricanes in storm
//! systems, thunderstorms, fog back in the small hours). Each season uses the game's own type
//! for it (`am_*_sp`, `am_*_su`, `am_*_au`; the plain types in winter), so clouds, light and rain
//! are the season's own. With `climate = off` one set of weathers runs all year, as before.
//!
//! During story missions (and loading / faded screens) nothing is changed; in a mission the mod
//! lets go, so the mission plays with its own weather, and takes over again a little after.
//! Coming in (the game started, a save loaded) the mod's weather is there at once, not blended.
//!
//! The weather kinds, their hashes and the mission handling follow the VIper community Weather
//! Fix (GPL-3.0-or-later); its chapter 1 season pair is the one the game's own season script uses
//! (found by the authors of a PS5 "Weather fix" patch: ZiZc3, TaPiOn-, idarius).

/// Weather type name hashes (joaat), as the game's data names them.
pub mod hash {
    pub const SUNNY: u32 = 0x614A_1F91;
    pub const CLEAR: u32 = 0x36A8_3D84;
    pub const MISTY: u32 = 0x5974_E8E5;
    pub const FOG: u32 = 0xD61B_DE01;
    pub const CLOUDS: u32 = 0x30FD_AF5C;
    pub const OVERCAST: u32 = 0xBB89_8D2D;
    pub const DARK_OVERCAST: u32 = 0x19D4_F1D9;
    pub const DRIZZLE: u32 = 0x995C_7F44;
    pub const SHOWER: u32 = 0xE726_79D5;
    pub const RAIN: u32 = 0x54A6_9840;
    pub const THUNDER: u32 = 0xB677_829F;
    pub const THUNDERSTORM: u32 = 0x7C1C_4A13;
    pub const HURRICANE: u32 = 0x320D_0951;
    /// `am_tropical_storm`: the game's own type, no generic name maps to it. In the tour it put
    /// the most rain on the player (1.0, like the hurricane).
    pub const TROPICAL_STORM: u32 = 0x0669_5AA4;
    /// `am_heavyrain`: the game's heavier rain (the rain fix gives it its rainy preset too).
    pub const HEAVY_RAIN: u32 = 0xC989_B7CA;
    /// `am_haze`: heat haze (the base type; summer and autumn have their own).
    pub const HAZE: u32 = 0x1FE6_D881;
    /// `am_thunder_lightning`: thunder and lightning, between thunder and a thunderstorm.
    pub const THUNDER_LIGHTNING: u32 = 0xD321_9601;
    /// `am_shower_clear_su`: a sun shower. It has no winter type: this is the kind's own hash
    /// (summer's), as the kind only exists in the seasons that have it.
    pub const SUN_SHOWER: u32 = 0x4049_FA3A;
    /// `am_shower_mixed_su`: a shower with a mixed sky. Like sun showers, no winter type.
    pub const SHOWER_MIXED: u32 = 0xABF2_18CE;
    pub const HAIL: u32 = 0x75A9_E268;
    pub const SANDSTORM: u32 = 0xB17F_6111;
}

/// The weathers the mod uses. Beyond the plain kinds it knows the game's own finer ones: heat
/// haze, heavy rain, thunder and lightning, sun showers and mixed showers (all from the `am_`
/// types, most of them seasonal).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Sunny,
    Clear,
    Misty,
    Fog,
    Haze,
    Clouds,
    Overcast,
    DarkOvercast,
    Drizzle,
    Shower,
    ShowerMixed,
    SunShower,
    Rain,
    HeavyRain,
    Thunder,
    ThunderLightning,
    Thunderstorm,
    TropicalStorm,
    Hurricane,
}

impl Kind {
    pub const ALL: [Kind; 19] = [
        Kind::Sunny,
        Kind::Clear,
        Kind::Misty,
        Kind::Fog,
        Kind::Haze,
        Kind::Clouds,
        Kind::Overcast,
        Kind::DarkOvercast,
        Kind::Drizzle,
        Kind::Shower,
        Kind::ShowerMixed,
        Kind::SunShower,
        Kind::Rain,
        Kind::HeavyRain,
        Kind::Thunder,
        Kind::ThunderLightning,
        Kind::Thunderstorm,
        Kind::TropicalStorm,
        Kind::Hurricane,
    ];

    /// The kind's base hash: its plain (winter) type. Sun showers and mixed showers have no
    /// plain type; theirs is summer's (see [`kind_hash`] for the type of each season).
    pub const fn hash(self) -> u32 {
        match self {
            Kind::Sunny => hash::SUNNY,
            Kind::Clear => hash::CLEAR,
            Kind::Misty => hash::MISTY,
            Kind::Fog => hash::FOG,
            Kind::Haze => hash::HAZE,
            Kind::Clouds => hash::CLOUDS,
            Kind::Overcast => hash::OVERCAST,
            Kind::DarkOvercast => hash::DARK_OVERCAST,
            Kind::Drizzle => hash::DRIZZLE,
            Kind::Shower => hash::SHOWER,
            Kind::ShowerMixed => hash::SHOWER_MIXED,
            Kind::SunShower => hash::SUN_SHOWER,
            Kind::Rain => hash::RAIN,
            Kind::HeavyRain => hash::HEAVY_RAIN,
            Kind::Thunder => hash::THUNDER,
            Kind::ThunderLightning => hash::THUNDER_LIGHTNING,
            Kind::Thunderstorm => hash::THUNDERSTORM,
            Kind::TropicalStorm => hash::TROPICAL_STORM,
            Kind::Hurricane => hash::HURRICANE,
        }
    }

    /// The kind of any weather hash the game reports: the base types and every seasonal type
    /// (`am_rain_su` is a rain, `am_hurricane_au` a hurricane).
    pub fn from_hash(h: u32) -> Option<Kind> {
        if let Some(k) = Kind::ALL.iter().copied().find(|k| k.hash() == h) {
            return Some(k);
        }
        let seasonal = [SeasonProfile::Winter, SeasonProfile::SpringEarly, SeasonProfile::Summer, SeasonProfile::Autumn];
        Kind::ALL.iter().copied().find(|&k| seasonal.iter().any(|&p| kind_hash(k, p) == Some(h)))
    }

    pub const fn name(self) -> &'static str {
        match self {
            Kind::Sunny => "Sunny",
            Kind::Clear => "Clear",
            Kind::Misty => "Misty",
            Kind::Fog => "Fog",
            Kind::Haze => "Heat haze",
            Kind::Clouds => "Clouds",
            Kind::Overcast => "Overcast",
            Kind::DarkOvercast => "Dark overcast",
            Kind::Drizzle => "Drizzle",
            Kind::Shower => "Shower",
            Kind::ShowerMixed => "Mixed shower",
            Kind::SunShower => "Sun shower",
            Kind::Rain => "Rain",
            Kind::HeavyRain => "Heavy rain",
            Kind::Thunder => "Thunder",
            Kind::ThunderLightning => "Thunder and lightning",
            Kind::Thunderstorm => "Thunderstorm",
            Kind::TropicalStorm => "Tropical storm",
            Kind::Hurricane => "Hurricane",
        }
    }

    pub fn parse(s: &str) -> Option<Kind> {
        let norm = |x: &str| x.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        let t = norm(s);
        Kind::ALL.iter().copied().find(|k| norm(k.name()) == t)
    }

    pub const fn is_fair(self) -> bool {
        matches!(self, Kind::Sunny | Kind::Clear)
    }

    pub const fn is_wet(self) -> bool {
        matches!(
            self,
            Kind::Drizzle
                | Kind::Shower
                | Kind::ShowerMixed
                | Kind::SunShower
                | Kind::Rain
                | Kind::HeavyRain
                | Kind::Thunder
                | Kind::ThunderLightning
                | Kind::Thunderstorm
                | Kind::TropicalStorm
                | Kind::Hurricane
        )
    }

    pub const fn is_stormy(self) -> bool {
        matches!(self, Kind::Thunder | Kind::ThunderLightning | Kind::Thunderstorm | Kind::TropicalStorm | Kind::Hurricane)
    }

    /// How rough it is, 0 (fair) to 9 (hurricane): nearby levels are likelier next. The kinds
    /// added since the first table share a level with their nearest cousin (rain and heavy rain,
    /// thunder and thunder-and-lightning), so every step between the old kinds weighs as before.
    pub const fn level(self) -> i32 {
        match self {
            Kind::Sunny | Kind::Clear => 0,
            Kind::Misty | Kind::Fog | Kind::Haze | Kind::Clouds => 1,
            Kind::Overcast => 2,
            Kind::DarkOvercast | Kind::Drizzle => 3,
            Kind::Shower | Kind::ShowerMixed | Kind::SunShower => 4,
            Kind::Rain | Kind::HeavyRain => 5,
            Kind::Thunder | Kind::ThunderLightning => 6,
            Kind::Thunderstorm => 7,
            Kind::TropicalStorm => 8,
            Kind::Hurricane => 9,
        }
    }
}

/// joaat, the game's name hash.
pub fn joaat(s: &str) -> u32 {
    let mut h: u32 = 0;
    for b in s.to_ascii_lowercase().bytes() {
        h = h.wrapping_add(b as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// The game's own weather type names on 1.0.2.1 (found by hashing candidate names against its
/// type table): the `am_` types (the generic names map onto these), each also per season.
pub const GAME_TYPE_NAMES: &[&str] = &[
    "highpressure", "sunny", "misty", "fog", "clouds", "overcast", "dark_overcast", "drizzle", "rain", "thunder",
    "thunderstorm", "hurricane", "shower", "hail", "sandstorm", "clear",
    "am_overcast_light", "am_highpressure", "am_clear", "am_sunny", "am_misty", "am_fog", "am_scattered_clouds",
    "am_clouds", "am_mixed", "am_mixed_heavy", "am_overcast", "am_haze", "am_heavyrain", "am_rain", "am_shower",
    "am_drizzle", "am_thunder", "am_thunder_lightning", "am_thunder_storm", "am_tropical_storm", "am_hurricane",
    "am_highpressure_sp", "am_clear_sp", "am_sunny_sp", "am_scattered_clouds_sp", "am_mixed_sp", "am_clouds_sp",
    "am_drizzle_sp", "am_rain_sp", "am_heavyrain_sp", "am_shower_sp", "am_shower_clear_sp", "am_shower_mixed_sp",
    "am_misty_sp", "am_fog_sp", "am_highpressure_su", "am_clear_su", "am_sunny_su", "am_scattered_clouds_su",
    "am_clouds_su", "am_haze_su", "am_mixed_su", "am_overcast_su", "am_rain_su", "am_heavyrain_su", "am_shower_su",
    "am_shower_clear_su", "am_shower_mixed_su", "am_drizzle_su", "am_thunder_su", "am_thunder_lightning_su",
    "am_thunder_storm_su", "am_tropical_storm_su", "am_highpressure_au", "am_clear_au", "am_sunny_au",
    "am_scattered_clouds_au", "am_clouds_au", "am_mixed_au", "am_haze_au", "am_overcast_au", "am_rain_au",
    "am_heavyrain_au", "am_shower_au", "am_shower_clear_au", "am_shower_mixed_au", "am_drizzle_au", "am_thunder_au",
    "am_thunder_lightning_au", "am_thunder_storm_au", "am_tropical_storm_au", "am_hurricane_au", "am_misty_au",
    "am_fog_au",
];

/// A name for any weather hash the game reports (its own type name when known).
pub fn hash_name(h: u32) -> String {
    if h == 0 {
        return "none".into();
    }
    if let Some(n) = GAME_TYPE_NAMES.iter().find(|n| joaat(n) == h) {
        return (*n).into();
    }
    format!("{h:#010x}")
}

/// How restless the unsettled spells are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variance {
    /// Weathers last 6 to 16 real minutes; storm systems are rare.
    Low,
    /// 5 to 14 minutes; a storm system now and then.
    Medium,
    /// 4 to 12 minutes; storm systems often.
    High,
    /// 3 to 8 minutes; storm systems half the time.
    Extreme,
}

impl Variance {
    pub fn parse(s: &str) -> Option<Variance> {
        match s.trim().to_ascii_lowercase().as_str() {
            "low" | "1" => Some(Variance::Low),
            "medium" | "normal" | "2" => Some(Variance::Medium),
            "high" | "3" => Some(Variance::High),
            "extreme" | "chaos" | "4" => Some(Variance::Extreme),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Variance::Low => "low",
            Variance::Medium => "medium",
            Variance::High => "high",
            Variance::Extreme => "extreme",
        }
    }

    /// Weather minutes a weather usually lasts in an unsettled spell (min, max): 30 a real minute.
    pub const fn usual_minutes(self) -> (u64, u64) {
        match self {
            // The game's weather drifts in over the map: a storm takes a couple of real minutes
            // to roll over the player, so a weather lasts a few real minutes at least.
            Variance::Low => (180, 480),
            Variance::Medium => (150, 420),
            Variance::High => (120, 360),
            Variance::Extreme => (90, 240),
        }
    }

    /// Percent of unsettled spells that are storm systems.
    pub const fn storm_system_percent(self) -> u64 {
        match self {
            Variance::Low => 15,
            Variance::Medium => 25,
            Variance::High => 35,
            Variance::Extreme => 50,
        }
    }
}

/// Whether the weather follows the season the save is on, the Florida way (`climate = florida`),
/// or one set of weathers all year (`climate = off`, as before).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Climate {
    Florida,
    Off,
}

impl Climate {
    pub fn parse(s: &str) -> Option<Climate> {
        match s.trim().to_ascii_lowercase().as_str() {
            "florida" | "seasons" | "on" | "1" => Some(Climate::Florida),
            "off" | "none" | "classic" | "0" => Some(Climate::Off),
            _ => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Climate::Florida => "florida",
            Climate::Off => "off",
        }
    }
}

/// `SplitMix64`: small, seedable, good enough for weather.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    /// Its state, to carry on later with [`Rng::resume`].
    pub const fn state(&self) -> u64 {
        self.0
    }

    pub const fn resume(state: u64) -> Self {
        Rng(state)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// 0 to `bound - 1` (0 for a bound of 0 or 1).
    pub fn below(&mut self, bound: u64) -> u64 {
        if bound <= 1 { 0 } else { self.next_u64() % bound }
    }

    /// `lo` to `hi`, both included.
    pub fn between(&mut self, lo: u64, hi: u64) -> u64 {
        if hi <= lo { lo } else { lo + self.below(hi - lo + 1) }
    }

    /// True `pct` percent of the time.
    pub fn chance(&mut self, pct: u64) -> bool {
        self.below(100) < pct
    }

    /// A weighted pick (`None` if every weight is 0).
    pub fn pick<T: Copy>(&mut self, items: &[(T, u64)]) -> Option<T> {
        let total: u64 = items.iter().map(|&(_, w)| w).sum();
        if total == 0 {
            return None;
        }
        let mut roll = self.below(total);
        for &(t, w) in items {
            if roll < w {
                return Some(t);
            }
            roll -= w;
        }
        None
    }
}

/// Night and dawn (22:00 to 07:59): mist and fog can form.
pub const fn foggy_hour(hour: u32) -> bool {
    hour >= 22 || hour <= 7
}

/// The kind of spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpellKind {
    /// The game's own weather for the chapter reached.
    Fair,
    /// The mod's weather over its whole range.
    Mixed,
    /// The mod's weather at the stormy end: rain, thunder, storms.
    StormSystem,
}

impl SpellKind {
    pub const fn name(self) -> &'static str {
        match self {
            SpellKind::Fair => "fair (the game's own weather for your chapter)",
            SpellKind::Mixed => "unsettled",
            SpellKind::StormSystem => "storm system",
        }
    }
}

/// How likely each weather is in a spell, before the step from the current one. `profile` is the
/// season the weather follows (`Classic` with `climate = off`: one set all year).
fn spell_weight(spell: SpellKind, k: Kind, hour: u32, hurricanes: bool, profile: SeasonProfile) -> u64 {
    use Kind::*;
    if spell == SpellKind::Fair {
        return 0;
    }
    if profile == SeasonProfile::Classic {
        let night = foggy_hour(hour);
        return match spell {
            SpellKind::Fair => 0,
            SpellKind::Mixed => match k {
                Sunny | Clear | Haze | HeavyRain | ThunderLightning | SunShower | ShowerMixed => 0,
                Clouds => 14,
                Overcast => 16,
                DarkOvercast => 12,
                Misty => if night { 8 } else { 2 },
                Fog => if night { 6 } else { 0 },
                Drizzle => 10,
                Shower => 12,
                Rain => 14,
                Thunder => 10,
                Thunderstorm => 11,
                TropicalStorm => 3,
                Hurricane => 0,
            },
            SpellKind::StormSystem => match k {
                Sunny | Clear | Misty | Fog | Clouds | Haze | HeavyRain | ThunderLightning | SunShower | ShowerMixed => 0,
                Overcast => 5,
                DarkOvercast => 12,
                Drizzle => 4,
                Shower => 10,
                Rain => 22,
                Thunder => 14,
                Thunderstorm => 22,
                TropicalStorm => 14,
                Hurricane => if hurricanes { 3 } else { 0 },
            },
        };
    }
    if k.is_fair() {
        return 0;
    }
    let (mixed, storm) = profile.weight(k);
    let base = match spell {
        SpellKind::Fair => 0,
        SpellKind::Mixed => mixed,
        SpellKind::StormSystem => storm,
    };
    if base == 0 || (k == Hurricane && !hurricanes) {
        return 0;
    }
    let pct = profile.hour_percent(k, hour);
    if pct == 0 {
        0
    } else {
        ((base * pct + 50) / 100).max(1)
    }
}

/// How the step from one weather to another weighs: close levels likelier, but any can happen.
fn step_weight(from: Kind, to: Kind) -> u64 {
    match (from.level() - to.level()).abs() {
        0 => 3,
        1 => 6,
        2 => 4,
        3 => 2,
        _ => 1,
    }
}

/// Rain or worse: what counts towards a stormy stretch.
pub const fn is_stormy_stretch(k: Kind) -> bool {
    matches!(k, Kind::Rain | Kind::HeavyRain | Kind::Thunder | Kind::ThunderLightning | Kind::Thunderstorm | Kind::TropicalStorm | Kind::Hurricane)
}

/// The next weather in a spell, never the same as `from`, only from `available`.
pub fn pick_next(
    spell: SpellKind,
    from: Kind,
    hour: u32,
    hurricanes: bool,
    available: &[Kind],
    profile: SeasonProfile,
    rng: &mut Rng,
) -> Option<Kind> {
    pick_next_calm(spell, from, hour, hurricanes, available, profile, false, rng)
}

/// As [`pick_next`]; with `calm`, no rain or storms (a stormy stretch has lasted long enough).
#[allow(clippy::too_many_arguments)]
pub fn pick_next_calm(
    spell: SpellKind,
    from: Kind,
    hour: u32,
    hurricanes: bool,
    available: &[Kind],
    profile: SeasonProfile,
    calm: bool,
    rng: &mut Rng,
) -> Option<Kind> {
    let table: Vec<(Kind, u64)> = available
        .iter()
        .copied()
        .filter(|&k| k != from && !(calm && is_stormy_stretch(k)))
        .map(|k| (k, spell_weight(spell, k, hour, hurricanes, profile) * step_weight(from, k)))
        .collect();
    rng.pick(&table).or_else(|| {
        // A storm system has nothing calm enough: overcast is.
        calm.then(|| [Kind::DarkOvercast, Kind::Overcast, Kind::Clouds].into_iter().find(|k| available.contains(k) && *k != from))
            .flatten()
    })
}

/// A weather from anywhere in a spell's range (no step from a current one): coming in partway.
pub fn pick_any(spell: SpellKind, hour: u32, hurricanes: bool, available: &[Kind], profile: SeasonProfile, rng: &mut Rng) -> Option<Kind> {
    let table: Vec<(Kind, u64)> = available.iter().map(|&k| (k, spell_weight(spell, k, hour, hurricanes, profile))).collect();
    rng.pick(&table)
}

/// Settings the engine needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub variance: Variance,
    pub hurricanes: bool,
    /// Percent of the time in fair spells.
    pub fair_share: u64,
    /// Weather minutes a spell lasts (min, max).
    pub spell_min: (u64, u64),
    /// Real ms a change blends over (min, max).
    pub blend_ms: (u64, u64),
    /// Whether the weather follows the season the save is on (`Climate::Florida`) or not.
    pub climate: Climate,
}

impl Tuning {
    pub fn new(variance: Variance, hurricanes: bool, fair_share: u64, spell_min: (u64, u64), fast: bool) -> Self {
        Tuning {
            variance,
            hurricanes,
            fair_share: fair_share.min(100),
            spell_min,
            blend_ms: if fast { (20_000, 30_000) } else { (45_000, 90_000) },
            climate: Climate::Florida,
        }
    }

    /// Weather minutes a spell lasts: anything from the minimum to the maximum, the shorter end
    /// likelier (about 37 real minutes on average with 10 to 90).
    pub fn spell_minutes(&self, rng: &mut Rng) -> u64 {
        let lo = self.spell_min.0.max(60);
        let hi = self.spell_min.1.max(lo);
        // The smaller of two draws: skewed short, the long end still reachable.
        let a = rng.between(lo, hi);
        let b = rng.between(lo, hi);
        a.min(b)
    }

    /// Weather minutes one weather lasts inside an unsettled spell.
    pub fn weather_minutes(&self, k: Kind, spell: SpellKind, profile: SeasonProfile, rng: &mut Rng) -> u64 {
        let (lo, hi) = self.variance.usual_minutes();
        let pct = profile.weather_scale();
        let (lo, hi) = (lo * pct / 100, hi * pct / 100);
        let long_pct = match (spell, is_stormy_stretch(k)) {
            (SpellKind::StormSystem, true) => 15,
            (_, true) => 8,
            _ => 5,
        };
        if rng.chance(long_pct) {
            rng.between(12 * 60, 24 * 60) // a long one: 24 to 48 real minutes
        } else if rng.chance(25) {
            rng.between(hi, 12 * 60) // a longer one
        } else {
            rng.between(lo, hi)
        }
    }
}

/// Who holds the game's weather now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    /// Nothing: the game's own cycle runs.
    Nobody,
    /// The weather this engine held.
    Us,
    /// Another weather (a mission's, or one the save brought back).
    Other,
    /// Can't be told.
    Unknown,
}

/// The game's mission flag (`SET_MISSION_FLAG`), which missions set while they run, also the
/// ones without the story mission controller. Only scripts clear it, so it counts once it has
/// been seen off this session, and not for longer than [`MissionFlag::STUCK_MS`] on end.
#[derive(Clone, Copy, Debug, Default)]
pub struct MissionFlag {
    seen_off: bool,
    on_since: Option<u64>,
    /// On for too long: taken as left on by a script.
    pub stuck: bool,
}

impl MissionFlag {
    /// An hour of game time.
    pub const STUCK_MS: u64 = 60 * 60_000;

    /// `on`: the flag now (`None`: it can't be read). `true`: a mission is running.
    pub fn update(&mut self, on: Option<bool>, now_ms: u64) -> bool {
        match on {
            None => false,
            Some(false) => {
                self.seen_off = true;
                self.on_since = None;
                self.stuck = false;
                false
            }
            Some(true) if !self.seen_off => false,
            Some(true) => {
                let since = *self.on_since.get_or_insert(now_ms);
                self.stuck = now_ms.saturating_sub(since) >= Self::STUCK_MS;
                !self.stuck
            }
        }
    }
}

/// One look at the game, each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Real ms (the game timer: stops while the game is paused). Times blends.
    pub now_ms: u64,
    /// The weather clock (weather minutes of play; never goes back). Times spells and weathers.
    pub clock_min: i64,
    /// A story mission runs: the mission owns the weather.
    pub busy: bool,
    /// The screen is loading, faded out or switching characters: wait without changing anything.
    pub quiet: bool,
    /// The weather the game shows: from, to, how far (0 to 1).
    pub from: u32,
    pub to: u32,
    pub blend: f32,
    pub holder: Holder,
    pub hour: u32,
    /// The season the weather follows: the chapter reached's season (or the game's own season
    /// before chapter 1). Its profile and seasonal types are used when `climate` is Florida.
    pub season: Season,
}

impl Look {
    /// The weather mostly shown.
    pub fn shown(&self) -> u32 {
        if self.blend < 0.5 { self.from } else { self.to }
    }
}

/// What to do now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Nothing,
    /// A blend from `from` to `to` over `len_ms`, `t` of the way (0 when it starts).
    Step { from: u32, to: Kind, t: f32, len_ms: u64 },
    /// The blend reached `to`: hold it.
    Hold(Kind),
    /// Let go: the game's own weather (or the mission's) again.
    Release,
    /// A fair spell starts: the game's own weather. Let go if we held, and put the game on the
    /// season of the chapter reached.
    Fair { release: bool },
}

/// A blend the engine drives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    pub from: u32,
    pub to: Kind,
    pub start_ms: u64,
    pub len_ms: u64,
    /// The game has been seen on its way to `to` (see [`Engine::watch_blend`]).
    pub seen: bool,
}

/// A spell and when it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spell {
    pub kind: SpellKind,
    pub start_min: i64,
    pub end_min: i64,
}

/// Why the engine is not changing the weather.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idle {
    Running,
    /// A mission owns the weather.
    Busy,
    /// Waiting a moment after one ended.
    Settling,
    /// Switched off (the development key).
    Off,
}

/// Weather minutes per real minute of play: a weather "hour" is two real minutes.
pub const WEATHER_MINUTES_PER_REAL_MINUTE: u64 = 30;
/// The longest one stretch of rain and storms may last, in weather minutes (96 real minutes).
pub const MAX_STORMY_MIN: i64 = 48 * 60;
/// A weather that would end this close to its spell's end runs to the end instead (weather minutes).
pub const MIN_TAIL_MIN: i64 = 60;

/// A forced weather blends in over this long (real ms).
pub const FORCED_BLEND_MS: u64 = 15_000;

/// After a mission, this long (real ms) before the engine takes the weather again.
pub const SETTLE_MS: u64 = 20_000;
/// A clock this far behind the last look: a save was loaded (or the clock was set back).
pub const CLOCK_BACK_MIN: i64 = 30;

/// The weather engine.
#[derive(Clone, Debug)]
pub struct Engine {
    pub tuning: Tuning,
    pub rng: Rng,
    pub available: Vec<Kind>,
    pub on: bool,
    pub idle: Idle,
    pub spell: Option<Spell>,
    /// The weather it shows in an unsettled spell, and when (in-game minute) it changes.
    pub current: Option<Kind>,
    pub current_end_min: i64,
    /// The weather it holds now (after a blend finished).
    pub held: Option<Kind>,
    pub blend: Option<Blend>,
    settle_until: Option<u64>,
    last_clock: Option<i64>,
    /// When the current stretch of rain and storms began (in-game minute).
    stormy_since: Option<i64>,
    pub changes: u32,
    pub spells: u32,
    /// Blends of ours that something else broke off (a menu or a script changed the weather).
    pub blends_broken: u32,
    /// One weather held all the time instead of spells (the `force` setting).
    pub forced: Option<Kind>,
    /// The next take-over is at once, not blended (the game just started, or a load ended).
    snap: bool,
}

/// What carries the weather over a restart of the game (with the weather clock it was on).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Saved {
    pub spell: Option<Spell>,
    pub current: Option<Kind>,
    pub current_end_min: i64,
    pub stormy_since: Option<i64>,
    pub rng: u64,
}

impl Engine {
    pub fn new(tuning: Tuning, seed: u64, available: Vec<Kind>) -> Self {
        Engine {
            tuning,
            rng: Rng::new(seed),
            available,
            on: true,
            idle: Idle::Running,
            spell: None,
            current: None,
            current_end_min: 0,
            held: None,
            blend: None,
            settle_until: None,
            last_clock: None,
            stormy_since: None,
            changes: 0,
            spells: 0,
            blends_broken: 0,
            forced: None,
            snap: false,
        }
    }

    /// The next take-over of the weather is at once (the game just started).
    pub fn snap_next(&mut self) {
        self.snap = true;
    }

    /// The game's season changed (a chapter or a mission put it on another): the weathers on
    /// offer are the new season's. A weather the new season has no type for (a thunderstorm
    /// turning to spring) is dropped and its spell with it: the next tick starts fresh in the
    /// new season. A forced weather stays as set.
    pub fn season_changed(&mut self, available: Vec<Kind>) {
        self.available = available;
        if self.forced.is_some() {
            return;
        }
        let off = |k: &Kind| !self.available.contains(k);
        let stale = self.current.as_ref().is_some_and(off)
            || self.held.as_ref().is_some_and(off)
            || self.blend.as_ref().is_some_and(|b| off(&b.to));
        if stale {
            self.spell = None;
            self.current = None;
            self.current_end_min = 0;
            self.held = None;
            self.blend = None;
            self.stormy_since = None;
        }
    }

    /// Where the weather is, to carry on after a restart.
    pub fn saved(&self) -> Saved {
        Saved {
            spell: self.spell,
            current: self.current,
            current_end_min: self.current_end_min,
            stormy_since: self.stormy_since,
            rng: self.rng.state(),
        }
    }

    /// Carries on from `s` (saved on the same weather clock, now at `clock_min`). A spell that
    /// doesn't fit the settings now (a fair one with no fair share, one longer than allowed, a
    /// weather this game lacks) is dropped: a new one starts. `true` if the spell carries on.
    pub fn restore(&mut self, s: Saved, clock_min: i64) -> bool {
        self.rng = Rng::resume(s.rng);
        let Some(mut spell) = s.spell else { return false };
        let fair_ok = match spell.kind {
            SpellKind::Fair => self.tuning.fair_share > 0,
            _ => self.tuning.fair_share < 100,
        };
        let weather_ok = match (spell.kind, s.current) {
            (SpellKind::Fair, _) => true,
            (_, Some(k)) => self.available.contains(&k) && !k.is_fair(),
            (_, None) => false,
        };
        if !fair_ok || !weather_ok || spell.end_min <= clock_min || spell.start_min > clock_min {
            return false;
        }
        let longest = self.tuning.spell_min.1.max(60) as i64 + MIN_TAIL_MIN;
        spell.end_min = spell.end_min.min(clock_min + longest);
        self.spell = Some(spell);
        if spell.kind != SpellKind::Fair {
            self.current = s.current;
            self.current_end_min = s.current_end_min.clamp(clock_min + 1, spell.end_min);
            self.stormy_since = s.stormy_since.filter(|&t| t <= clock_min);
        }
        self.last_clock = Some(clock_min);
        true
    }

    /// Weather minutes until the spell ends.
    pub fn spell_left(&self, l: &Look) -> Option<i64> {
        self.spell.map(|s| s.end_min - l.clock_min)
    }

    /// Weather minutes until the weather changes (unsettled spells).
    pub fn weather_left(&self, l: &Look) -> Option<i64> {
        self.current.map(|_| self.current_end_min - l.clock_min)
    }

    /// A stretch of rain and storms has run its two days (or close): the next weather is calmer.
    fn too_stormy(&self, l: &Look) -> bool {
        self.stormy_since.is_some_and(|since| l.clock_min - since >= MAX_STORMY_MIN - MIN_TAIL_MIN)
    }

    /// Watches our blend: the game seen on its way to our weather, and whether it has left that
    /// way since, because something else changed the weather (a menu, a script). A blend broken off
    /// is dropped with our hold, so ours is blended to again from what the game shows; held when
    /// our time was up, it would snap there at once. A game whose weather can't be read is never
    /// seen on its way, so its blends run as before.
    fn watch_blend(&mut self, l: &Look) {
        let Some(b) = self.blend.as_mut() else { return };
        let to = kind_hash(b.to, SeasonProfile::of(l.season, self.tuning.climate)).unwrap_or(b.to.hash());
        if l.from == to || l.to == to {
            b.seen = true;
        } else if b.seen {
            self.blend = None;
            self.held = None;
            self.blends_broken += 1;
        }
    }

    /// The season profile of a look at `season` under the engine's climate setting.
    fn profile_at(&self, season: Season) -> SeasonProfile {
        SeasonProfile::of(season, self.tuning.climate)
    }

    /// Weather `k`'s hash in the season: the game's own type of that season.
    fn hash_of(&self, k: Kind, season: Season) -> u32 {
        kind_hash(k, self.profile_at(season)).unwrap_or(k.hash())
    }

    fn ours(&self) -> bool {
        self.held.is_some() || self.blend.is_some()
    }

    /// Lets go of the weather; whether a hold of ours has to be released.
    fn let_go(&mut self, l: &Look) -> bool {
        let ours = self.ours();
        self.held = None;
        self.blend = None;
        ours && matches!(l.holder, Holder::Us | Holder::Unknown)
    }

    /// Picks the next spell kind. Fair and unsettled spells are drawn alike in length, so the time
    /// share follows how often each comes: up to a 50% share, a fair spell is always followed by
    /// an unsettled one (so sun never outlasts one spell) and an unsettled one by a fair one with
    /// odds `s / (1 - s)`; above 50%, every unsettled spell is followed by a fair one and a fair
    /// one by another with odds `2 - 1/s`. A storm system is never followed by another. The share
    /// and how often storm systems come are the season's (`profile`).
    fn draw_spell_kind(&mut self, previous: Option<SpellKind>, profile: SeasonProfile) -> SpellKind {
        let s = profile.fair_share(self.tuning.fair_share) as f64 / 100.0;
        let fair_odds = match previous {
            Some(SpellKind::Fair) if s <= 0.5 => 0.0,
            Some(SpellKind::Fair) => (2.0 - 1.0 / s).clamp(0.0, 1.0),
            Some(_) if s >= 0.5 => 1.0,
            Some(_) => s / (1.0 - s),
            None => s,
        };
        if s >= 1.0 || (self.rng.below(1_000_000) as f64) < fair_odds * 1_000_000.0 {
            return SpellKind::Fair;
        }
        if previous != Some(SpellKind::StormSystem) && self.rng.chance(profile.storm_system_percent(self.tuning.variance)) {
            SpellKind::StormSystem
        } else {
            SpellKind::Mixed
        }
    }

    /// Starts a spell of `kind` now. With `snap` (coming in), somewhere in its course: its first
    /// weather from anywhere in its range, there at once.
    fn begin_spell(&mut self, kind: SpellKind, l: &Look, snap: bool) -> Act {
        let profile = self.profile_at(l.season);
        let len = self.tuning.spell_minutes(&mut self.rng) as i64;
        let into = if snap { self.rng.below(len as u64 * 2 / 3) as i64 } else { 0 };
        self.spell = Some(Spell { kind, start_min: l.clock_min - into, end_min: l.clock_min - into + len });
        self.spells += 1;
        if kind == SpellKind::Fair {
            self.current = None;
            self.stormy_since = None;
            let release = self.let_go(l);
            return Act::Fair { release };
        }
        if snap {
            if let Some(k) = pick_any(kind, l.hour, self.tuning.hurricanes, &self.available, profile, &mut self.rng) {
                return self.change_to(k, l, true);
            }
        }
        let calm = self.too_stormy(l);
        // Coming out of fair weather, clouds usually build first; now and then a squall. Which
        // light weathers build is the season's: clouds and overcast where it has them, mist and
        // haze when the season and the hour bring them.
        let from = self.held.or(self.current).or_else(|| Kind::from_hash(l.shown())).unwrap_or(Kind::Sunny);
        let first = if from.is_fair() && !self.rng.chance(30) {
            let build: Vec<(Kind, u64)> = [Kind::Clouds, Kind::Overcast, Kind::DarkOvercast, Kind::Misty, Kind::Haze]
                .into_iter()
                .map(|k| (k, spell_weight(SpellKind::Mixed, k, l.hour, true, profile)))
                .filter(|(k, w)| self.available.contains(k) && *w > 0)
                .collect();
            self.rng.pick(&build)
        } else {
            None
        };
        let first =
            first.or_else(|| pick_next_calm(kind, from, l.hour, self.tuning.hurricanes, &self.available, profile, calm, &mut self.rng));
        match first {
            Some(k) => self.change_to(k, l, false),
            None => Act::Nothing,
        }
    }

    /// Blends to `k` (in an unsettled spell; with `snap`, holds it at once) and times how long it
    /// lasts.
    fn change_to(&mut self, k: Kind, l: &Look, snap: bool) -> Act {
        let profile = self.profile_at(l.season);
        let spell = self.spell.map_or(SpellKind::Mixed, |s| s.kind);
        let mins = self.tuning.weather_minutes(k, spell, profile, &mut self.rng) as i64;
        let mut end = l.clock_min + mins;
        if let Some(s) = self.spell.as_mut() {
            // No scrap of a weather at the end of a spell: one ending within the last hour runs to
            // the end; with less than an hour left, the spell runs on an hour.
            if s.end_min - l.clock_min < MIN_TAIL_MIN {
                s.end_min = l.clock_min + MIN_TAIL_MIN;
            }
            if s.end_min - end < MIN_TAIL_MIN {
                end = s.end_min;
            }
        }
        // Rain and storms: one stretch lasts two days at most.
        if is_stormy_stretch(k) {
            let since = *self.stormy_since.get_or_insert(l.clock_min);
            end = end.min(since + MAX_STORMY_MIN);
        } else {
            self.stormy_since = None;
        }
        self.current = Some(k);
        self.current_end_min = end.max(l.clock_min + 1);
        if snap {
            self.blend = None;
            self.held = Some(k);
            self.changes += 1;
            return Act::Hold(k);
        }
        let from = self.held.map(|h| self.hash_of(h, l.season)).unwrap_or_else(|| l.shown());
        let (lo, hi) = self.tuning.blend_ms;
        let len = self.rng.between(lo, hi).max(1);
        self.blend = Some(Blend { from, to: k, start_ms: l.now_ms, len_ms: len, seen: false });
        Act::Step { from, to: k, t: 0.0, len_ms: len }
    }

    /// Switches the engine off (it lets go) or on again.
    pub fn set_on(&mut self, on: bool, l: &Look) -> Act {
        self.on = on;
        if on {
            self.idle = Idle::Running;
            self.spell = None; // a fresh spell at the next tick
            Act::Nothing
        } else {
            self.idle = Idle::Off;
            if self.let_go(l) { Act::Release } else { Act::Nothing }
        }
    }

    /// Development: the next weather now (an unsettled spell starts if it was fair).
    pub fn next_now(&mut self, l: &Look) -> Act {
        if !self.on || l.busy || l.quiet {
            return Act::Nothing;
        }
        self.settle_until = None;
        let profile = self.profile_at(l.season);
        match self.spell {
            Some(s) if s.kind != SpellKind::Fair => {
                let from = self.current.unwrap_or(Kind::Clouds);
                let calm = self.too_stormy(l);
                match pick_next_calm(s.kind, from, l.hour, self.tuning.hurricanes, &self.available, profile, calm, &mut self.rng) {
                    Some(k) => self.change_to(k, l, false),
                    None => Act::Nothing,
                }
            }
            _ => self.begin_spell(SpellKind::Mixed, l, false),
        }
    }

    /// Development: a storm system now, starting with `k`.
    pub fn storm_now(&mut self, l: &Look, k: Kind) -> Act {
        if !self.on || l.busy || l.quiet || !self.available.contains(&k) {
            return Act::Nothing;
        }
        self.settle_until = None;
        let len = self.tuning.spell_minutes(&mut self.rng) as i64;
        self.spell = Some(Spell { kind: SpellKind::StormSystem, start_min: l.clock_min, end_min: l.clock_min + len });
        self.spells += 1;
        self.change_to(k, l, false)
    }

    /// Development: end the spell now; the next is of the other sort (fair <-> unsettled).
    pub fn new_spell_now(&mut self, l: &Look) -> Act {
        if !self.on || l.busy || l.quiet {
            return Act::Nothing;
        }
        let profile = self.profile_at(l.season);
        let kind = match self.spell.map(|s| s.kind) {
            Some(SpellKind::Fair) => {
                if self.rng.chance(profile.storm_system_percent(self.tuning.variance)) { SpellKind::StormSystem } else { SpellKind::Mixed }
            }
            _ => SpellKind::Fair,
        };
        self.begin_spell(kind, l, false)
    }

    /// One tick.
    pub fn tick(&mut self, l: &Look) -> Act {
        if !self.on {
            self.idle = Idle::Off;
            return Act::Nothing;
        }
        // A save loaded (the clock went back): start afresh.
        if let Some(last) = self.last_clock {
            if l.clock_min < last - CLOCK_BACK_MIN {
                self.spell = None;
                self.current = None;
                self.held = None;
                self.blend = None;
                self.stormy_since = None;
            }
        }
        self.last_clock = Some(l.clock_min);

        if l.busy {
            self.idle = Idle::Busy;
            self.settle_until = None;
            return if self.let_go(l) { Act::Release } else { Act::Nothing };
        }
        if self.idle == Idle::Busy {
            self.idle = Idle::Settling;
            self.settle_until = Some(l.now_ms + SETTLE_MS);
        }
        if let Some(until) = self.settle_until {
            if l.now_ms < until {
                self.idle = Idle::Settling;
                return Act::Nothing;
            }
            self.settle_until = None;
        }
        if l.quiet {
            // A load or a fade: whatever is gone afterwards comes back at once.
            self.snap = true;
            return Act::Nothing;
        }
        self.idle = Idle::Running;
        let snap = std::mem::take(&mut self.snap);

        // A forced weather: blend to it once (quickly), then keep holding it.
        if let Some(k) = self.forced {
            self.watch_blend(l);
            if let Some(b) = self.blend {
                let t = l.now_ms.saturating_sub(b.start_ms) as f32 / b.len_ms as f32;
                if t >= 1.0 {
                    self.blend = None;
                    self.held = Some(b.to);
                    self.changes += 1;
                    return Act::Hold(b.to);
                }
                return Act::Step { from: b.from, to: b.to, t: t.clamp(0.0, 1.0), len_ms: b.len_ms };
            }
            if self.held == Some(k) && !matches!(l.holder, Holder::Nobody | Holder::Other) {
                return Act::Nothing;
            }
            self.held = None;
            self.current = Some(k);
            self.current_end_min = i64::MAX;
            if snap {
                self.held = Some(k);
                self.changes += 1;
                return Act::Hold(k);
            }
            let from = l.shown();
            let len = FORCED_BLEND_MS;
            self.blend = Some(Blend { from, to: k, start_ms: l.now_ms, len_ms: len, seen: false });
            return Act::Step { from, to: k, t: 0.0, len_ms: len };
        }

        // A new spell when there is none or it is over.
        let spell = match self.spell {
            Some(s) if l.clock_min < s.end_min => s,
            prev => {
                let profile = self.profile_at(l.season);
                let kind = self.draw_spell_kind(prev.map(|s| s.kind), profile);
                return self.begin_spell(kind, l, snap);
            }
        };
        if spell.kind == SpellKind::Fair {
            return Act::Nothing;
        }

        // A blend in progress: a step, or done and held.
        self.watch_blend(l);
        if let Some(b) = self.blend {
            let t = l.now_ms.saturating_sub(b.start_ms) as f32 / b.len_ms as f32;
            if t >= 1.0 {
                self.blend = None;
                self.held = Some(b.to);
                self.changes += 1;
                return Act::Hold(b.to);
            }
            return Act::Step { from: b.from, to: b.to, t: t.clamp(0.0, 1.0), len_ms: b.len_ms };
        }

        // Our hold is gone (a load, a mission's weather): blend back to the spell's weather.
        if self.held.is_some() && matches!(l.holder, Holder::Nobody | Holder::Other) {
            self.held = None;
        }
        if self.held.is_none() {
            let k = self.current.unwrap_or(Kind::Clouds);
            let end = self.current_end_min;
            if snap {
                // Coming in on a weather already decided (a restart, a load): hold it as it is,
                // with the time it has left, and draw nothing for what it is not.
                self.blend = None;
                self.held = Some(k);
                self.changes += 1;
                if is_stormy_stretch(k) {
                    self.stormy_since.get_or_insert(l.clock_min);
                } else {
                    self.stormy_since = None;
                }
                self.current_end_min = end.max(l.clock_min + 1);
                return Act::Hold(k);
            }
            let act = self.change_to(k, l, false);
            self.current_end_min = end.max(l.clock_min + 1);
            return act;
        }

        // The weather's time is up: the next.
        if l.clock_min >= self.current_end_min {
            let from = self.current.unwrap_or(Kind::Clouds);
            let calm = self.too_stormy(l);
            let profile = self.profile_at(l.season);
            if let Some(k) = pick_next_calm(spell.kind, from, l.hour, self.tuning.hurricanes, &self.available, profile, calm, &mut self.rng) {
                return self.change_to(k, l, false);
            }
        }
        Act::Nothing
    }
}

// ------------------------------------------------------------------------------------------------
// Seasons
// ------------------------------------------------------------------------------------------------

pub const WINTER: u32 = 0x3EAC_282A; // joaat("winter")
pub const SPRING: u32 = 0x6A4F_DBC9; // joaat("spring")
pub const SUMMER: u32 = 0x91F6_D955; // joaat("summer")
pub const AUTUMN: u32 = 0x6C51_F409; // joaat("autumn")

/// A season and one of its weather cycles, as the game's season script sets them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Season {
    pub season: u32,
    pub cycle: u32,
    pub name: &'static str,
}

/// The game's own (season, cycle) pairs for chapters 1 to 5.
pub const SEASONS: [Season; 5] = [
    Season { season: WINTER, cycle: 0xD74C_17E3, name: "Winter (chapter 1)" },
    Season { season: SPRING, cycle: 0x011C_FBC6, name: "Spring (chapter 2)" },
    Season { season: SPRING, cycle: 0x6F9D_6D8A, name: "Spring (chapter 3)" },
    Season { season: SUMMER, cycle: 0xE402_EEEA, name: "Summer (chapter 4)" },
    Season { season: AUTUMN, cycle: 0xB0F3_4E0C, name: "Autumn (chapter 5)" },
];

/// Chapter 1's season.
pub const CHAPTER_ONE: Season = SEASONS[0];

/// The story flag set when each chapter is reached (latest first), and that chapter's season:
/// the table the game's own season script uses (as VIper's Weather Fix found it).
pub const CHAPTER_FLAGS: [(u32, u8, Season); 5] = [
    (0x9817_5B29, 5, SEASONS[4]),
    (0x47B0_3A5C, 4, SEASONS[3]),
    (0x35C1_167E, 3, SEASONS[2]),
    (0x63F7_F2EB, 2, SEASONS[1]),
    (0x0161_2DBB, 1, SEASONS[0]),
];

/// The chapter reached and its season: the furthest chapter whose flag `is_set` says is set,
/// else the chapter whose season the game is on, else `None` (before chapter 1, or a season of
/// a mission's own).
pub fn chapter_season(mut is_set: impl FnMut(u32) -> bool, season: u32, cycle: u32) -> Option<(u8, Season)> {
    CHAPTER_FLAGS
        .iter()
        .find(|(flag, _, _)| is_set(*flag))
        .or_else(|| CHAPTER_FLAGS.iter().find(|(_, _, s)| s.season == season && s.cycle == cycle))
        .map(|&(_, n, s)| (n, s))
}

pub fn season_name(season: u32, cycle: u32) -> &'static str {
    if let Some(s) = SEASONS.iter().find(|s| s.season == season && s.cycle == cycle) {
        return s.name;
    }
    match season {
        WINTER => "Winter (start-up cycle)",
        SPRING => "Spring (other cycle)",
        SUMMER => "Summer (other cycle)",
        AUTUMN => "Autumn (other cycle)",
        0 => "not loaded",
        _ => "unknown",
    }
}

// ------------------------------------------------------------------------------------------------
// Seasons: the Florida year
// ------------------------------------------------------------------------------------------------

/// How the weather runs through the year: one set all year (`Classic`, `climate = off`) or one
/// per season the save is on (`Winter` to `Autumn`, the Florida year, `climate = florida`).
///
/// The game ships a weather type for each season (its `am_*_sp`, `am_*_su` and `am_*_au` names;
/// the plain `am_*` types are winter's), and they already tell the Florida year: spring has no
/// thunder type at all, summer has thunderstorms and tropical storms but no hurricane and no
/// fog, autumn has hurricanes, thunderstorms and fog. The profiles take it from there: how fair
/// the season is, how often storm systems come, what each weather weighs through the day, and
/// how long it lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeasonProfile {
    /// `climate = off`: the weather does not change with the season.
    Classic,
    /// Winter (chapter 1): the dry season. Mostly fair; unsettled spells are cold-front weather
    /// (clouds, overcast, drizzle, rain, heavy rain, showers), fog and mist in the morning, and
    /// the rare thunder and the rare off-season tropical storm.
    Winter,
    /// Early spring (chapter 2): the dry season ending. Bright and breezy: clouds, showers, sun
    /// showers, rain; fog and mist at dawn. The game has no spring thunder type, so none here.
    SpringEarly,
    /// Late spring (chapter 3): the wet season arriving. The same spring weather, wetter, with
    /// more showers in the afternoon and heavy rain in storm systems.
    SpringLate,
    /// Summer (chapter 4): the wet season. Heat haze, sun showers, heavy rain, thunderstorms that
    /// build through the afternoon (13:00 to 19:00), tropical storms; no fog, no hurricane (the
    /// game has neither in summer).
    Summer,
    /// Autumn (chapter 5): the hurricane season. The full autumn set: thunderstorms, tropical
    /// storms and hurricanes in storm systems, fog and mist back in the small hours.
    Autumn,
}

impl SeasonProfile {
    /// The profiles of the Florida year, in order.
    pub const FLORIDA: [SeasonProfile; 5] =
        [SeasonProfile::Winter, SeasonProfile::SpringEarly, SeasonProfile::SpringLate, SeasonProfile::Summer, SeasonProfile::Autumn];

    /// The profile of the season `season` under `climate`.
    pub fn of(season: Season, climate: Climate) -> SeasonProfile {
        if climate == Climate::Off {
            return SeasonProfile::Classic;
        }
        match season.season {
            WINTER => SeasonProfile::Winter,
            // The two spring cycles are chapter 2's (early spring) and chapter 3's (late spring).
            SPRING => if season.cycle == SEASONS[2].cycle { SeasonProfile::SpringLate } else { SeasonProfile::SpringEarly },
            SUMMER => SeasonProfile::Summer,
            AUTUMN => SeasonProfile::Autumn,
            _ => SeasonProfile::Winter,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            SeasonProfile::Classic => "all year (climate off)",
            SeasonProfile::Winter => "winter (chapter 1)",
            SeasonProfile::SpringEarly => "early spring (chapter 2)",
            SeasonProfile::SpringLate => "late spring (chapter 3)",
            SeasonProfile::Summer => "summer (chapter 4)",
            SeasonProfile::Autumn => "autumn (chapter 5)",
        }
    }

    /// Percent of the time in fair spells: the `fair_share` setting, leaned by the season. The
    /// drier the season, the more fair time it keeps: winter +28 points, early spring +22, late
    /// spring +12, summer +5, autumn as set. 0 and 100 stay as they are, and the dry seasons
    /// stop at 95 (unsettled spells always keep a place).
    pub const fn fair_share(self, set: u64) -> u64 {
        if set == 0 || set >= 100 {
            return if set == 0 { 0 } else { 100 };
        }
        let bonus = match self {
            SeasonProfile::Classic => 0,
            SeasonProfile::Winter => 28,
            SeasonProfile::SpringEarly => 22,
            SeasonProfile::SpringLate => 12,
            SeasonProfile::Summer => 5,
            SeasonProfile::Autumn => 0,
        };
        let share = set + bonus;
        if set <= 95 && share > 95 { 95 } else if share > 100 { 100 } else { share }
    }

    /// Percent of unsettled spells that are storm systems, from the `variance` setting: the dry
    /// seasons have fewer (winter 35% of it, early spring 45%, late spring 60%), summer 90%,
    /// autumn the most (130%, up to 60%).
    pub const fn storm_system_percent(self, variance: Variance) -> u64 {
        let base = variance.storm_system_percent();
        match self {
            SeasonProfile::Classic => base,
            SeasonProfile::Winter => base * 35 / 100,
            SeasonProfile::SpringEarly => base * 45 / 100,
            SeasonProfile::SpringLate => base * 60 / 100,
            SeasonProfile::Summer => base * 90 / 100,
            SeasonProfile::Autumn => {
                let pct = base * 130 / 100;
                if pct > 60 { 60 } else { pct }
            }
        }
    }

    /// Percent of the variance's usual length one weather lasts: winter's fronts linger (115%),
    /// summer's showers and thunderstorms pass quicker (90%).
    pub const fn weather_scale(self) -> u64 {
        match self {
            SeasonProfile::Winter => 115,
            SeasonProfile::Summer => 90,
            _ => 100,
        }
    }

    /// (weight in unsettled spells, weight in storm systems) before the hour of day and the step
    /// from the current weather. `Classic` has its own table (see `spell_weight`).
    fn weight(self, k: Kind) -> (u64, u64) {
        use Kind::*;
        match self {
            SeasonProfile::Classic => (0, 0),
            SeasonProfile::Winter => match k {
                Clouds => (16, 0),
                Overcast => (16, 10),
                DarkOvercast => (6, 8),
                Misty => (5, 0),
                Fog => (3, 0),
                Haze => (3, 0),
                Drizzle => (12, 12),
                Shower => (12, 10),
                Rain => (15, 30),
                HeavyRain => (5, 22),
                Thunder => (2, 3),
                Thunderstorm => (1, 2),
                TropicalStorm => (0, 1),
                Hurricane => (0, 1),
                _ => (0, 0),
            },
            SeasonProfile::SpringEarly => match k {
                Clouds => (18, 0),
                Misty => (5, 0),
                Fog => (3, 0),
                Drizzle => (12, 14),
                Shower => (15, 24),
                ShowerMixed => (10, 18),
                SunShower => (6, 0),
                Rain => (16, 28),
                HeavyRain => (5, 16),
                _ => (0, 0),
            },
            SeasonProfile::SpringLate => match k {
                Clouds => (15, 0),
                Misty => (5, 0),
                Fog => (2, 0),
                Drizzle => (10, 10),
                Shower => (15, 20),
                ShowerMixed => (11, 18),
                SunShower => (7, 0),
                Rain => (17, 26),
                HeavyRain => (9, 26),
                _ => (0, 0),
            },
            SeasonProfile::Summer => match k {
                Clouds => (10, 0),
                Overcast => (8, 4),
                Haze => (5, 0),
                Drizzle => (4, 0),
                Shower => (10, 0),
                ShowerMixed => (6, 0),
                SunShower => (8, 0),
                Rain => (10, 10),
                HeavyRain => (8, 16),
                Thunder => (6, 6),
                ThunderLightning => (5, 6),
                Thunderstorm => (12, 24),
                TropicalStorm => (2, 16),
                _ => (0, 0),
            },
            SeasonProfile::Autumn => match k {
                Clouds => (10, 0),
                Overcast => (14, 6),
                Misty => (4, 0),
                Fog => (2, 0),
                Haze => (3, 0),
                Drizzle => (8, 2),
                Shower => (10, 6),
                ShowerMixed => (6, 0),
                SunShower => (5, 0),
                Rain => (13, 12),
                HeavyRain => (8, 12),
                Thunder => (5, 5),
                ThunderLightning => (4, 4),
                Thunderstorm => (10, 20),
                TropicalStorm => (3, 22),
                Hurricane => (0, 6),
                _ => (0, 0),
            },
        }
    }

    /// Percent the hour of the day scales a weather's weight by (100: as it is). The seasons
    /// shape their days like Florida's: fog and mist at dawn, fronts in the night and morning in
    /// winter, showers and sun showers in the afternoon in spring, thunderstorms in the afternoon
    /// in summer (13:00 to 19:00), thunderstorms in the afternoon and evening in autumn.
    fn hour_percent(self, k: Kind, hour: u32) -> u64 {
        use Kind::*;
        let dawn = (4..=9).contains(&hour);
        let late = hour >= 22;
        match self {
            SeasonProfile::Classic => 100,
            SeasonProfile::Winter => match k {
                Misty => if late || hour <= 9 { 150 } else { 30 },
                Fog => if dawn { 200 } else if late || hour <= 3 { 100 } else { 0 },
                Overcast | DarkOvercast | Drizzle | Rain | HeavyRain => {
                    if hour <= 10 { 130 } else if (13..=17).contains(&hour) { 80 } else { 100 }
                }
                Shower => if hour <= 10 { 120 } else if (14..=17).contains(&hour) { 90 } else { 100 },
                Thunder | Thunderstorm => if (13..=18).contains(&hour) { 130 } else { 70 },
                Haze => if (11..=16).contains(&hour) { 120 } else { 70 },
                _ => 100,
            },
            SeasonProfile::SpringEarly => match k {
                Misty => if late || hour <= 8 { 150 } else { 30 },
                Fog => if (4..=8).contains(&hour) { 200 } else if late || hour <= 3 { 80 } else { 0 },
                Shower | ShowerMixed | SunShower => if (12..=18).contains(&hour) { 130 } else { 90 },
                Rain | HeavyRain => if hour <= 9 { 120 } else if (12..=17).contains(&hour) { 90 } else { 100 },
                Drizzle if hour <= 9 => 130,
                Drizzle => 100,
                _ => 100,
            },
            SeasonProfile::SpringLate => match k {
                Misty => if late || hour <= 8 { 150 } else { 30 },
                Fog => if (4..=8).contains(&hour) { 200 } else if late || hour <= 3 { 80 } else { 0 },
                Shower | ShowerMixed => {
                    if (12..=19).contains(&hour) { 150 } else if (6..=11).contains(&hour) { 80 } else { 100 }
                }
                SunShower => {
                    if (12..=19).contains(&hour) { 160 } else if (6..=11).contains(&hour) { 70 } else { 90 }
                }
                Rain | HeavyRain => if hour <= 9 { 120 } else if (12..=18).contains(&hour) { 110 } else { 100 },
                Drizzle => if hour <= 9 { 120 } else { 90 },
                _ => 100,
            },
            SeasonProfile::Summer => match k {
                Thunder | ThunderLightning | Thunderstorm => match hour {
                    13..=19 => 350,
                    12 | 20..=22 => 150,
                    6..=11 => 20,
                    _ => 35,
                },
                Shower | ShowerMixed | Rain | HeavyRain | Drizzle => match hour {
                    13..=19 => 180,
                    20..=22 => 110,
                    6..=11 => 50,
                    _ => 70,
                },
                SunShower => match hour {
                    13..=18 => 170,
                    19..=21 => 120,
                    7..=12 => 70,
                    _ => 40,
                },
                Haze => match hour {
                    11..=17 => 180,
                    7..=10 => 80,
                    _ => 30,
                },
                Clouds => if (6..=11).contains(&hour) { 120 } else { 100 },
                Overcast => if (6..=11).contains(&hour) { 80 } else if (13..=19).contains(&hour) { 110 } else { 100 },
                _ => 100,
            },
            SeasonProfile::Autumn => match k {
                Misty => if late || hour <= 9 { 150 } else { 30 },
                Fog => if dawn { 200 } else if late || hour <= 3 { 100 } else { 0 },
                Thunder | ThunderLightning | Thunderstorm => {
                    if (14..=20).contains(&hour) { 170 } else if (6..=11).contains(&hour) { 60 } else { 100 }
                }
                Rain | HeavyRain | Shower | ShowerMixed => if hour <= 10 || (14..=19).contains(&hour) { 110 } else { 100 },
                SunShower => if (12..=18).contains(&hour) { 150 } else { 80 },
                Haze => if (11..=16).contains(&hour) { 150 } else { 70 },
                Drizzle => if hour <= 9 { 120 } else { 90 },
                _ => 100,
            },
        }
    }
}

/// The game's hash for `kind` in `profile`'s season: the game's own type for it (`am_rain_su` and
/// the like; the plain types in winter). `None` when the season has no such type (the game's
/// spring has no thunder, its summer no fog or hurricane, its winter no sun shower), and for the
/// kinds the classic weather doesn't use.
pub fn kind_hash(kind: Kind, profile: SeasonProfile) -> Option<u32> {
    use Kind::*;
    let h = |name: &str| Some(joaat(name));
    match profile {
        SeasonProfile::Classic => match kind {
            Haze | HeavyRain | ThunderLightning | SunShower | ShowerMixed => None,
            _ => Some(kind.hash()),
        },
        SeasonProfile::Winter => match kind {
            Sunny | Clear | Misty | Fog | Clouds | Overcast | DarkOvercast | Drizzle | Shower | Rain | Thunder | Thunderstorm
            | TropicalStorm | Hurricane => Some(kind.hash()),
            Haze => h("am_haze"),
            HeavyRain => h("am_heavyrain"),
            ThunderLightning => h("am_thunder_lightning"),
            ShowerMixed | SunShower => None,
        },
        SeasonProfile::SpringEarly | SeasonProfile::SpringLate => match kind {
            Sunny => h("am_sunny_sp"),
            Clear => h("am_clear_sp"),
            Misty => h("am_misty_sp"),
            Fog => h("am_fog_sp"),
            Clouds => h("am_clouds_sp"),
            Drizzle => h("am_drizzle_sp"),
            Shower => h("am_shower_sp"),
            ShowerMixed => h("am_shower_mixed_sp"),
            SunShower => h("am_shower_clear_sp"),
            Rain => h("am_rain_sp"),
            HeavyRain => h("am_heavyrain_sp"),
            _ => None,
        },
        SeasonProfile::Summer => match kind {
            Sunny => h("am_sunny_su"),
            Clear => h("am_clear_su"),
            Clouds => h("am_clouds_su"),
            Overcast => h("am_overcast_su"),
            Haze => h("am_haze_su"),
            Drizzle => h("am_drizzle_su"),
            Shower => h("am_shower_su"),
            ShowerMixed => h("am_shower_mixed_su"),
            SunShower => h("am_shower_clear_su"),
            Rain => h("am_rain_su"),
            HeavyRain => h("am_heavyrain_su"),
            Thunder => h("am_thunder_su"),
            ThunderLightning => h("am_thunder_lightning_su"),
            Thunderstorm => h("am_thunder_storm_su"),
            TropicalStorm => h("am_tropical_storm_su"),
            _ => None,
        },
        SeasonProfile::Autumn => match kind {
            Sunny => h("am_sunny_au"),
            Clear => h("am_clear_au"),
            Misty => h("am_misty_au"),
            Fog => h("am_fog_au"),
            Clouds => h("am_clouds_au"),
            Overcast => h("am_overcast_au"),
            Haze => h("am_haze_au"),
            Drizzle => h("am_drizzle_au"),
            Shower => h("am_shower_au"),
            ShowerMixed => h("am_shower_mixed_au"),
            SunShower => h("am_shower_clear_au"),
            Rain => h("am_rain_au"),
            HeavyRain => h("am_heavyrain_au"),
            Thunder => h("am_thunder_au"),
            ThunderLightning => h("am_thunder_lightning_au"),
            Thunderstorm => h("am_thunder_storm_au"),
            TropicalStorm => h("am_tropical_storm_au"),
            Hurricane => h("am_hurricane_au"),
            _ => None,
        },
    }
}

/// In-game minutes from the game's date and clock (31-day months: enough to count forward).
pub fn clock_minutes(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> i64 {
    ((year as i64 * 12 + month as i64) * 31 + day as i64) * 1440 + hour as i64 * 60 + minute as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn tuning(v: Variance) -> Tuning {
        Tuning::new(v, true, 40, (240, 2880), false)
    }

    fn look(now: u64, min: i64, busy: bool, holder: Holder) -> Look {
        Look {
            now_ms: now,
            clock_min: min,
            busy,
            quiet: false,
            from: hash::SUNNY,
            to: hash::SUNNY,
            blend: 0.0,
            holder,
            hour: 12,
            season: CHAPTER_ONE,
        }
    }

    #[test]
    fn hashes_are_the_joaat_of_the_names() {
        fn joaat(s: &str) -> u32 {
            let mut h: u32 = 0;
            for b in s.to_ascii_lowercase().bytes() {
                h = h.wrapping_add(b as u32);
                h = h.wrapping_add(h << 10);
                h ^= h >> 6;
            }
            h = h.wrapping_add(h << 3);
            h ^= h >> 11;
            h.wrapping_add(h << 15)
        }
        assert_eq!(joaat("winter"), WINTER);
        assert_eq!(joaat("spring"), SPRING);
        assert_eq!(joaat("summer"), SUMMER);
        assert_eq!(joaat("autumn"), AUTUMN);
        assert_eq!(joaat("sunny"), hash::SUNNY);
        assert_eq!(joaat("thunderstorm"), hash::THUNDERSTORM);
        assert_eq!(joaat("hurricane"), hash::HURRICANE);
        assert_eq!(joaat("rain"), hash::RAIN);
        // The finer kinds: the game's own `am_` types (their hashes as its type table lists them).
        assert_eq!(joaat("am_heavyrain"), hash::HEAVY_RAIN);
        assert_eq!(joaat("am_haze"), hash::HAZE);
        assert_eq!(joaat("am_thunder_lightning"), hash::THUNDER_LIGHTNING);
        assert_eq!(joaat("am_shower_clear_su"), hash::SUN_SHOWER);
        assert_eq!(joaat("am_shower_mixed_su"), hash::SHOWER_MIXED);
    }

    #[test]
    fn game_type_names() {
        assert_eq!(hash_name(joaat("am_thunder_storm")), "am_thunder_storm");
        assert_eq!(joaat("am_rain"), 0x2F55_E2BE);
        assert_eq!(joaat("am_thunder_storm"), 0xFA4D_667F);
        assert_eq!(hash_name(0x1234_5678), "0x12345678");
    }

    #[test]
    fn every_kind_round_trips() {
        for k in Kind::ALL {
            assert_eq!(Kind::from_hash(k.hash()), Some(k));
            assert_eq!(Kind::parse(k.name()), Some(k));
        }
        assert_eq!(Kind::parse("dark_overcast"), Some(Kind::DarkOvercast));
        assert_eq!(Kind::parse("heavy_rain"), Some(Kind::HeavyRain));
        assert_eq!(Kind::parse("Thunder and lightning"), Some(Kind::ThunderLightning));
        // A seasonal type the game reports is still a weather the mod knows.
        assert_eq!(Kind::from_hash(joaat("am_rain_su")), Some(Kind::Rain));
        assert_eq!(Kind::from_hash(joaat("am_hurricane_au")), Some(Kind::Hurricane));
        assert_eq!(Kind::from_hash(joaat("am_thunder_lightning_au")), Some(Kind::ThunderLightning));
        assert_eq!(Kind::from_hash(joaat("am_shower_clear_sp")), Some(Kind::SunShower));
    }

    /// The game's season for a profile's tests.
    fn season_of(p: SeasonProfile) -> Season {
        match p {
            SeasonProfile::Summer => SEASONS[3],
            SeasonProfile::Autumn => SEASONS[4],
            SeasonProfile::Winter | SeasonProfile::Classic => CHAPTER_ONE,
            SeasonProfile::SpringEarly => SEASONS[1],
            SeasonProfile::SpringLate => SEASONS[2],
        }
    }

    /// Runs the engine over `days` in-game days, a tick every 5 in-game minutes (blends finish at
    /// once), in `profile`'s season under `climate`, with `share` for `fair_share`. Returns the
    /// minutes per spell kind, and each weather shown in turn with its minutes (`None` = a fair
    /// spell).
    fn simulate_in(
        profile: SeasonProfile,
        climate: Climate,
        v: Variance,
        share: u64,
        seed: u64,
        days: i64,
    ) -> (HashMap<SpellKind, i64>, Vec<(Option<Kind>, i64)>) {
        let mut t = tuning(v);
        t.fair_share = share;
        t.climate = climate;
        let mut e = Engine::new(t, seed, Kind::ALL.to_vec());
        let season = season_of(profile);
        let mut by_spell = HashMap::new();
        let mut runs: Vec<(Option<Kind>, i64)> = Vec::new();
        let (mut now, mut min) = (0u64, 1_000_000i64);
        let end = min + days * 1440;
        while min < end {
            let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
            let mut l = look(now, min, false, holder);
            l.hour = ((min / 60) % 24) as u32;
            l.season = season;
            let _ = e.tick(&l);
            if e.blend.is_some() {
                now += 200_000;
                let mut l2 = l;
                l2.now_ms = now;
                let _ = e.tick(&l2);
            }
            let spell = e.spell.unwrap().kind;
            *by_spell.entry(spell).or_insert(0) += 5;
            let shown = if spell == SpellKind::Fair { None } else { e.current };
            match runs.last_mut() {
                Some((k, m)) if *k == shown => *m += 5,
                _ => runs.push((shown, 5)),
            }
            min += 5;
            now += 1_000;
        }
        (by_spell, runs)
    }

    /// The winter default settings, as most playthroughs see them.
    fn simulate(v: Variance, seed: u64, days: i64) -> (HashMap<SpellKind, i64>, Vec<(Option<Kind>, i64)>) {
        simulate_in(SeasonProfile::Winter, Climate::Florida, v, 40, seed, days)
    }

    fn fair_percent(by: &HashMap<SpellKind, i64>) -> f64 {
        let total: i64 = by.values().sum();
        *by.get(&SpellKind::Fair).unwrap_or(&0) as f64 * 100.0 / total as f64
    }

    #[test]
    fn each_season_keeps_its_share_of_fair_weather() {
        for profile in SeasonProfile::FLORIDA {
            let want = profile.fair_share(40) as f64;
            for seed in [1, 2] {
                let (by, _) = simulate_in(profile, Climate::Florida, Variance::High, 40, seed, 2000);
                let fair = fair_percent(&by);
                assert!((fair - want).abs() <= 6.0, "{} seed {seed}: fair share {fair:.1}% (wanted {want}%)", profile.name());
            }
        }
        // Winter, the dry season, keeps the most fair weather; autumn the least.
        assert!(SeasonProfile::Winter.fair_share(40) > SeasonProfile::SpringEarly.fair_share(40));
        assert!(SeasonProfile::SpringEarly.fair_share(40) > SeasonProfile::SpringLate.fair_share(40));
        assert!(SeasonProfile::SpringLate.fair_share(40) > SeasonProfile::Summer.fair_share(40));
        assert!(SeasonProfile::Summer.fair_share(40) > SeasonProfile::Autumn.fair_share(40));
        // 0 and 100 stay as they are.
        assert_eq!(SeasonProfile::Winter.fair_share(0), 0);
        assert_eq!(SeasonProfile::Winter.fair_share(100), 100);
        assert_eq!(SeasonProfile::Winter.fair_share(80), 95);
    }

    #[test]
    fn climate_off_keeps_one_weather_all_year() {
        // As before: 40% fair in any season, the same weights, the same hashes.
        for seed in [1, 2, 3] {
            let (by, _) = simulate_in(SeasonProfile::Summer, Climate::Off, Variance::High, 40, seed, 2000);
            let fair = fair_percent(&by);
            assert!((fair - 40.0).abs() <= 6.0, "seed {seed}: fair share {fair:.1}%");
        }
        let p = SeasonProfile::Classic;
        assert_eq!(p.fair_share(40), 40);
        assert_eq!(p.storm_system_percent(Variance::High), 35);
        assert_eq!(kind_hash(Kind::Rain, p), Some(hash::RAIN));
        assert_eq!(kind_hash(Kind::Hurricane, p), Some(hash::HURRICANE));
        assert_eq!(kind_hash(Kind::SunShower, p), None);
        // The old weights, to the number.
        let w = |spell, k| spell_weight(spell, k, 12, true, SeasonProfile::Classic);
        assert_eq!(w(SpellKind::Mixed, Kind::Clouds), 14);
        assert_eq!(w(SpellKind::Mixed, Kind::Overcast), 16);
        assert_eq!(w(SpellKind::Mixed, Kind::DarkOvercast), 12);
        assert_eq!(w(SpellKind::Mixed, Kind::Drizzle), 10);
        assert_eq!(w(SpellKind::Mixed, Kind::Shower), 12);
        assert_eq!(w(SpellKind::Mixed, Kind::Rain), 14);
        assert_eq!(w(SpellKind::Mixed, Kind::Thunder), 10);
        assert_eq!(w(SpellKind::Mixed, Kind::Thunderstorm), 11);
        assert_eq!(w(SpellKind::Mixed, Kind::TropicalStorm), 3);
        assert_eq!(w(SpellKind::Mixed, Kind::Hurricane), 0);
        assert_eq!(w(SpellKind::Mixed, Kind::HeavyRain), 0);
        assert_eq!(w(SpellKind::StormSystem, Kind::Rain), 22);
        assert_eq!(w(SpellKind::StormSystem, Kind::Thunderstorm), 22);
        assert_eq!(w(SpellKind::StormSystem, Kind::Hurricane), 3);
        // Fog belongs to the night, as it did.
        assert_eq!(spell_weight(SpellKind::Mixed, Kind::Fog, 13, true, SeasonProfile::Classic), 0);
        assert_eq!(spell_weight(SpellKind::Mixed, Kind::Fog, 23, true, SeasonProfile::Classic), 6);
        assert_eq!(spell_weight(SpellKind::Mixed, Kind::Misty, 13, true, SeasonProfile::Classic), 2);
    }

    #[test]
    fn spells_last_up_to_two_days_and_no_longer() {
        let t = tuning(Variance::High);
        let mut rng = Rng::new(9);
        let (mut longest, mut shortest) = (0, u64::MAX);
        for _ in 0..5000 {
            let m = t.spell_minutes(&mut rng);
            longest = longest.max(m);
            shortest = shortest.min(m);
        }
        assert!(longest <= 48 * 60 && longest > 40 * 60, "{longest}");
        assert!(shortest >= 4 * 60, "{shortest}");
    }

    #[test]
    fn never_sunny_in_unsettled_spells() {
        let (_, runs) = simulate(Variance::Extreme, 4, 1000);
        for k in runs.into_iter().filter_map(|(k, _)| k) {
            assert!(!k.is_fair(), "{k:?}");
        }
    }

    #[test]
    fn the_weather_wanders_back_and_forth() {
        let (_, runs) = simulate(Variance::High, 5, 1500);
        let seq: Vec<Kind> = runs.iter().filter_map(|(k, _)| *k).collect();
        assert!(seq.windows(2).any(|w| (w[0].level() - w[1].level()).abs() >= 3), "no big jumps");
        assert!(seq.windows(3).any(|w| w[0].is_stormy() && w[1] == Kind::Rain && w[2].is_stormy()), "no storm-rain-storm");
        let ups = seq.windows(2).filter(|w| w[1].level() > w[0].level()).count();
        let downs = seq.windows(2).filter(|w| w[1].level() < w[0].level()).count();
        assert!(ups > 50 && downs > 50, "{ups} up, {downs} down");
        // Every weather a season has a type for, and keeps in its books, comes up in it.
        for profile in SeasonProfile::FLORIDA {
            let (_, runs) = simulate_in(profile, Climate::Florida, Variance::High, 40, 15, 2500);
            let seq: Vec<Kind> = runs.iter().filter_map(|(k, _)| *k).collect();
            for k in Kind::ALL.iter().filter(|k| !k.is_fair() && kind_hash(**k, profile).is_some()) {
                let (mixed, storm) = profile.weight(*k);
                if mixed.max(storm) >= 5 {
                    assert!(seq.contains(k), "{}: {k:?} never", profile.name());
                }
            }
        }
    }

    /// Lengths of consecutive runs matching `f`.
    fn stretches(runs: &[(Option<Kind>, i64)], f: impl Fn(Option<Kind>) -> bool) -> Vec<i64> {
        let mut out = Vec::new();
        let mut cur = 0;
        for (k, m) in runs {
            if f(*k) {
                cur += m;
            } else if cur > 0 {
                out.push(cur);
                cur = 0;
            }
        }
        out
    }

    #[test]
    fn storms_and_sun_can_last_a_long_time() {
        let (_, runs) = simulate(Variance::High, 6, 3000);
        let storms = stretches(&runs, |k| k.is_some_and(is_stormy_stretch));
        let longest_storm = *storms.iter().max().unwrap();
        assert!(longest_storm >= 24 * 60, "the longest storm stretch is only {} h", longest_storm / 60);
        assert!(longest_storm <= MAX_STORMY_MIN, "a storm stretch of {} h", longest_storm / 60);
        let fair = stretches(&runs, |k| k.is_none());
        let longest_fair = *fair.iter().max().unwrap();
        assert!(longest_fair >= 24 * 60, "the longest fair stretch is only {} h", longest_fair / 60);
        // Winter keeps the most fair weather, and above a 50% share one fair spell may follow
        // another (a dry spell); even so, not for ever.
        assert!(longest_fair <= 12 * 24 * 60, "a fair stretch of {} h", longest_fair / 60);
        // A single weather never outlasts two days.
        for (k, m) in &runs {
            if k.is_some() {
                assert!(*m <= 48 * 60, "{k:?} for {} h", m / 60);
            }
        }
    }

    #[test]
    fn no_scraps_of_weather() {
        for seed in [7, 8, 9] {
            let (_, runs) = simulate(Variance::High, seed, 1000);
            // Each weather lasts at least most of an hour (the first and last runs aside).
            for (k, m) in &runs[1..runs.len() - 1] {
                assert!(*m >= 30, "seed {seed}: {k:?} for {m} min");
            }
        }
    }

    #[test]
    fn the_share_holds_for_other_settings() {
        for profile in [SeasonProfile::Winter, SeasonProfile::Summer, SeasonProfile::Autumn] {
            for share in [0u64, 20, 40, 60, 80] {
                let mut t = Tuning::new(Variance::High, true, share, (240, 2880), false);
                t.climate = Climate::Florida;
                let mut e = Engine::new(t, share + 1, Kind::ALL.to_vec());
                let season = season_of(profile);
                let (mut fair, mut total) = (0i64, 0i64);
                let (mut now, mut min) = (0u64, 0i64);
                while min < 2000 * 1440 {
                    let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
                    let mut l = look(now, min, false, holder);
                    l.season = season;
                    e.tick(&l);
                    if e.blend.is_some() {
                        now += 200_000;
                        let mut l2 = l;
                        l2.now_ms = now;
                        e.tick(&l2);
                    }
                    if e.spell.unwrap().kind == SpellKind::Fair {
                        fair += 10;
                    }
                    total += 10;
                    min += 10;
                    now += 1_000;
                }
                let got = fair as f64 * 100.0 / total as f64;
                let want = profile.fair_share(share) as f64;
                assert!((got - want).abs() <= 6.0, "{} fair_share {share}: got {got:.1}% (wanted {want}%)", profile.name());
            }
        }
    }

    #[test]
    fn weathers_inside_a_spell_usually_last_hours() {
        let (_, runs) = simulate(Variance::High, 7, 1000);
        let mut lens: Vec<i64> = runs.iter().filter(|(k, _)| k.is_some()).map(|(_, m)| *m).collect();
        lens.sort();
        let median = lens[lens.len() / 2];
        assert!((120..=10 * 60).contains(&median), "median {median} min");
    }

    #[test]
    fn storm_systems_stay_stormy() {
        let mut rng = Rng::new(11);
        for profile in SeasonProfile::FLORIDA {
            let mut from = Kind::Rain;
            for _ in 0..2000 {
                from = pick_next(SpellKind::StormSystem, from, 12, true, &Kind::ALL, profile, &mut rng).unwrap();
                assert!(from.level() >= 2, "{}: {from:?}", profile.name());
            }
        }
    }

    #[test]
    fn hurricanes_only_when_allowed() {
        let mut rng = Rng::new(12);
        for profile in SeasonProfile::FLORIDA {
            let mut from = Kind::Thunderstorm;
            for _ in 0..5000 {
                from = pick_next(SpellKind::StormSystem, from, 12, false, &Kind::ALL, profile, &mut rng).unwrap();
                assert_ne!(from, Kind::Hurricane, "{}", profile.name());
            }
        }
    }

    #[test]
    fn only_available_weathers() {
        let avail = [Kind::Sunny, Kind::Clouds, Kind::Rain, Kind::Thunder];
        let mut rng = Rng::new(13);
        let mut from = Kind::Clouds;
        for _ in 0..1000 {
            from = pick_next(SpellKind::Mixed, from, 12, true, &avail, SeasonProfile::Winter, &mut rng).unwrap();
            assert!(avail.contains(&from) && !from.is_fair());
        }
    }

    #[test]
    fn no_fog_by_day() {
        let mut rng = Rng::new(14);
        for profile in SeasonProfile::FLORIDA {
            for hour in 10..=21 {
                for _ in 0..600 {
                    if let Some(k) = pick_next(SpellKind::Mixed, Kind::Clouds, hour, true, &Kind::ALL, profile, &mut rng) {
                        assert_ne!(k, Kind::Fog, "{} at {hour}:00", profile.name());
                    }
                }
            }
        }
    }

    #[test]
    fn every_season_uses_the_games_own_types_for_it() {
        for profile in SeasonProfile::FLORIDA {
            for k in Kind::ALL {
                if let Some(h) = kind_hash(k, profile) {
                    assert_eq!(Kind::from_hash(h), Some(k), "{}: {k:?} -> {h:#010x}", profile.name());
                    // The seasonal types and the finer kinds are named in the game's type table;
                    // a few of the old plain hashes are the game's data's own and have no name
                    // among the candidates (dark_overcast and the like).
                    let seasonal = profile != SeasonProfile::Winter;
                    let fine = matches!(k, Kind::Haze | Kind::HeavyRain | Kind::ThunderLightning | Kind::SunShower | Kind::ShowerMixed);
                    if seasonal || fine {
                        let name = hash_name(h);
                        assert!(GAME_TYPE_NAMES.contains(&name.as_str()), "{}: {k:?} -> {name}", profile.name());
                    }
                }
            }
        }
        // A few the game's names make plain.
        let h = |k, p| kind_hash(k, p);
        assert_eq!(h(Kind::Thunderstorm, SeasonProfile::Summer), Some(joaat("am_thunder_storm_su")));
        assert_eq!(h(Kind::Hurricane, SeasonProfile::Autumn), Some(joaat("am_hurricane_au")));
        assert_eq!(h(Kind::SunShower, SeasonProfile::Summer), Some(joaat("am_shower_clear_su")));
        assert_eq!(h(Kind::ShowerMixed, SeasonProfile::Summer), Some(joaat("am_shower_mixed_su")));
        assert_eq!(h(Kind::Haze, SeasonProfile::Summer), Some(joaat("am_haze_su")));
        assert_eq!(h(Kind::HeavyRain, SeasonProfile::Autumn), Some(joaat("am_heavyrain_au")));
        assert_eq!(h(Kind::ThunderLightning, SeasonProfile::Autumn), Some(joaat("am_thunder_lightning_au")));
        assert_eq!(h(Kind::Rain, SeasonProfile::Winter), Some(hash::RAIN));
        assert_eq!(h(Kind::Rain, SeasonProfile::Classic), Some(hash::RAIN));
        // What a season has not got, it has not got: the game's spring has no thunder, its
        // summer no fog and no hurricane, its winter no sun shower.
        for k in [Kind::Thunder, Kind::ThunderLightning, Kind::Thunderstorm, Kind::TropicalStorm, Kind::Hurricane] {
            assert_eq!(h(k, SeasonProfile::SpringEarly), None, "{k:?}");
            assert_eq!(h(k, SeasonProfile::SpringLate), None, "{k:?}");
        }
        for k in [Kind::Misty, Kind::Fog, Kind::DarkOvercast, Kind::Hurricane] {
            assert_eq!(h(k, SeasonProfile::Summer), None, "{k:?}");
        }
        for k in [Kind::SunShower, Kind::ShowerMixed] {
            assert_eq!(h(k, SeasonProfile::Winter), None, "{k:?}");
        }
    }

    #[test]
    fn every_weather_a_season_weighs_has_a_type_in_it() {
        for profile in SeasonProfile::FLORIDA {
            for k in Kind::ALL {
                let (mixed, storm) = profile.weight(k);
                if mixed > 0 || storm > 0 {
                    assert!(kind_hash(k, profile).is_some(), "{}: {k:?} is weighed but has no type", profile.name());
                    assert!(!k.is_fair(), "{}: {k:?}", profile.name());
                }
                // And what a season has no type for, it never weighs.
                if kind_hash(k, profile).is_none() && !k.is_fair() {
                    assert_eq!((mixed, storm), (0, 0), "{}: {k:?} has no type but is weighed", profile.name());
                }
            }
        }
    }

    /// Counts what `pick` returns over `n` draws.
    fn tally(n: usize, mut pick: impl FnMut(&mut Rng) -> Kind) -> HashMap<Kind, usize> {
        let mut rng = Rng::new(21);
        let mut out = HashMap::new();
        for _ in 0..n {
            *out.entry(pick(&mut rng)).or_insert(0) += 1;
        }
        out
    }

    #[test]
    fn spring_has_no_thunder_and_summer_no_fog() {
        for profile in [SeasonProfile::SpringEarly, SeasonProfile::SpringLate] {
            for hour in 0..24 {
                for from in Kind::ALL {
                    for spell in [SpellKind::Mixed, SpellKind::StormSystem] {
                        for _ in 0..30 {
                            let mut rng = Rng::new(hour as u64 * 31 + 7);
                            let k = pick_next(spell, from, hour, true, &Kind::ALL, profile, &mut rng).unwrap();
                            assert!(!matches!(k, Kind::Thunder | Kind::ThunderLightning | Kind::Thunderstorm | Kind::TropicalStorm | Kind::Hurricane), "{} {spell:?} at {hour}: {k:?}", profile.name());
                        }
                        let k = pick_any(spell, hour, true, &Kind::ALL, profile, &mut Rng::new(hour as u64 + 3)).unwrap();
                        assert!(!matches!(k, Kind::Thunder | Kind::ThunderLightning | Kind::Thunderstorm | Kind::TropicalStorm | Kind::Hurricane), "{} {spell:?} at {hour}: {k:?}", profile.name());
                    }
                }
            }
        }
        let summer = tally(20_000, |rng| pick_any(SpellKind::Mixed, 8, true, &Kind::ALL, SeasonProfile::Summer, rng).unwrap());
        for k in [Kind::Fog, Kind::Misty, Kind::DarkOvercast, Kind::Hurricane] {
            assert!(!summer.contains_key(&k), "summer at 8:00: {k:?}");
        }
        for k in [Kind::SunShower, Kind::Haze, Kind::ThunderLightning, Kind::ShowerMixed] {
            assert!(summer.get(&k).is_some_and(|&n| n > 0), "summer at 8:00: {k:?} never");
        }
    }

    #[test]
    fn summer_storms_come_in_the_afternoon() {
        let count = |hour: u32, kinds: &[Kind]| {
            let t = tally(20_000, |rng| pick_any(SpellKind::Mixed, hour, true, &Kind::ALL, SeasonProfile::Summer, rng).unwrap());
            kinds.iter().map(|k| t.get(k).copied().unwrap_or(0)).sum::<usize>()
        };
        let thunder = [Kind::Thunder, Kind::ThunderLightning, Kind::Thunderstorm];
        let (afternoon, morning) = (count(16, &thunder), count(8, &thunder));
        assert!(afternoon > morning * 4, "afternoon {afternoon}, morning {morning}");
        // Most of a summer afternoon among unsettled weathers is not thunder, but thunder is
        // far likelier there than it is at eight in the morning.
        assert!(afternoon * 4 > 20_000, "afternoon thunder {afternoon} of 20000");
    }

    #[test]
    fn autumn_is_the_hurricane_season() {
        // In autumn a storm system turns tropical now and then; in winter rarely, in summer and
        // spring never (and the game has no type for it then either).
        let hurricanes = |profile: SeasonProfile, hurricanes: bool| {
            tally(40_000, |rng| pick_next(SpellKind::StormSystem, Kind::Thunderstorm, 15, hurricanes, &Kind::ALL, profile, rng).unwrap())
                .get(&Kind::Hurricane)
                .copied()
                .unwrap_or(0)
        };
        let autumn = hurricanes(SeasonProfile::Autumn, true);
        let winter = hurricanes(SeasonProfile::Winter, true);
        assert!(autumn > 500, "autumn hurricanes {autumn}");
        assert!(winter * 4 < autumn, "winter {winter} vs autumn {autumn}");
        assert_eq!(hurricanes(SeasonProfile::Summer, true), 0);
        assert_eq!(hurricanes(SeasonProfile::SpringLate, true), 0);
        assert_eq!(hurricanes(SeasonProfile::Autumn, false), 0);
        // Autumn's share of storm systems that could turn is the highest.
        assert!(SeasonProfile::Autumn.storm_system_percent(Variance::High) > SeasonProfile::Summer.storm_system_percent(Variance::High));
        assert!(SeasonProfile::Summer.storm_system_percent(Variance::High) > SeasonProfile::SpringEarly.storm_system_percent(Variance::High));
        assert!(SeasonProfile::SpringEarly.storm_system_percent(Variance::High) > SeasonProfile::Winter.storm_system_percent(Variance::High));
        // And no setting may make storm systems most of the time.
        for v in [Variance::Low, Variance::Medium, Variance::High, Variance::Extreme] {
            for p in SeasonProfile::FLORIDA {
                assert!(p.storm_system_percent(v) <= 60, "{v:?} {}", p.name());
            }
        }
    }

    #[test]
    fn winter_is_the_dry_season() {
        // Winter's storm systems are frontal: rain, heavy rain, showers, cloud, drizzle; thunder
        // seldom; a hurricane or tropical storm all but never.
        let t = tally(20_000, |rng| pick_any(SpellKind::StormSystem, 14, true, &Kind::ALL, SeasonProfile::Winter, rng).unwrap());
        let share = |kinds: &[Kind]| kinds.iter().map(|k| t.get(k).copied().unwrap_or(0)).sum::<usize>();
        let rain = share(&[Kind::Rain, Kind::HeavyRain]);
        let thunder = share(&[Kind::Thunder, Kind::ThunderLightning, Kind::Thunderstorm]);
        let tropical = share(&[Kind::TropicalStorm, Kind::Hurricane]);
        let total: usize = t.values().sum();
        assert!(rain * 100 >= total * 35, "rain {rain}/{total}");
        assert!(thunder * 10 <= total, "thunder {thunder}/{total}");
        assert!(tropical * 25 <= total, "tropical {tropical}/{total}");
        // Spring and summer storms, on the other hand, are thunderstorms.
        let summer = tally(20_000, |rng| pick_any(SpellKind::StormSystem, 16, true, &Kind::ALL, SeasonProfile::Summer, rng).unwrap());
        let s_thunder: usize = [Kind::Thunder, Kind::ThunderLightning, Kind::Thunderstorm].iter().map(|k| summer.get(k).copied().unwrap_or(0)).sum();
        let s_total: usize = summer.values().sum();
        assert!(s_thunder * 100 >= s_total * 30, "summer thunder {s_thunder}/{s_total}");
        // Winter weather is gentler: spells last a little longer than in summer.
        assert!(SeasonProfile::Winter.weather_scale() > SeasonProfile::Summer.weather_scale());
    }

    #[test]
    fn winter_has_its_fog_at_dawn_and_not_all_day() {
        let mut rng = Rng::new(31);
        for hour in [13u32, 15, 20] {
            for _ in 0..1000 {
                if let Some(k) = pick_next(SpellKind::Mixed, Kind::Clouds, hour, true, &Kind::ALL, SeasonProfile::Winter, &mut rng) {
                    assert_ne!(k, Kind::Fog, "winter at {hour}:00");
                }
            }
        }
        let dawn = tally(20_000, |rng| pick_any(SpellKind::Mixed, 5, true, &Kind::ALL, SeasonProfile::Winter, rng).unwrap());
        assert!(dawn.get(&Kind::Fog).copied().unwrap_or(0) > 300, "winter dawn fog: {:?}", dawn.get(&Kind::Fog));
        let dusk = tally(20_000, |rng| pick_any(SpellKind::Mixed, 20, true, &Kind::ALL, SeasonProfile::Winter, rng).unwrap());
        assert_eq!(dusk.get(&Kind::Fog).copied().unwrap_or(0), 0, "winter fog at 20:00");
    }

    #[test]
    fn a_fair_spell_lets_go_and_a_new_spell_follows_when_it_ends() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 100, (240, 240), false), 1, Kind::ALL.to_vec());
        assert_eq!(e.tick(&look(0, 0, false, Holder::Nobody)), Act::Fair { release: false });
        assert_eq!(e.tick(&look(1, 100, false, Holder::Nobody)), Act::Nothing);
        assert_eq!(e.tick(&look(2, 240, false, Holder::Nobody)), Act::Fair { release: false });
    }

    #[test]
    fn an_unsettled_spell_blends_holds_and_changes_on_the_clock() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 2, Kind::ALL.to_vec());
        let to = match e.tick(&look(0, 0, false, Holder::Nobody)) {
            Act::Step { from, to, t, .. } => {
                assert_eq!((from, t), (hash::SUNNY, 0.0));
                assert!(!to.is_fair());
                to
            }
            a => panic!("{a:?}"),
        };
        let len = e.blend.unwrap().len_ms;
        assert!(matches!(e.tick(&look(len / 2, 1, false, Holder::Nobody)), Act::Step { .. }));
        assert_eq!(e.tick(&look(len, 2, false, Holder::Nobody)), Act::Hold(to));
        let end = e.current_end_min;
        assert_eq!(e.tick(&look(len + 10, end - 1, false, Holder::Us)), Act::Nothing);
        match e.tick(&look(len + 20, end, false, Holder::Us)) {
            Act::Step { from, to: next, .. } => {
                assert_eq!(from, to.hash());
                assert_ne!(next, to);
            }
            a => panic!("{a:?}"),
        }
    }

    #[test]
    fn a_mission_takes_the_weather_and_gives_it_back() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 3, Kind::ALL.to_vec());
        e.tick(&look(0, 0, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        let held = match e.tick(&look(len, 1, false, Holder::Nobody)) {
            Act::Hold(k) => k,
            a => panic!("{a:?}"),
        };
        assert_eq!(e.tick(&look(len + 10, 2, true, Holder::Us)), Act::Release);
        assert_eq!(e.idle, Idle::Busy);
        assert_eq!(e.tick(&look(len + 20, 3, true, Holder::Other)), Act::Nothing);
        let end = len + 100_000;
        assert_eq!(e.tick(&look(end, 60, false, Holder::Other)), Act::Nothing);
        assert_eq!(e.idle, Idle::Settling);
        match e.tick(&look(end + SETTLE_MS, 61, false, Holder::Other)) {
            Act::Step { to, .. } => assert_eq!(to, held),
            a => panic!("{a:?}"),
        }
    }

    /// Look of a game heading to (or showing) `k`, as during our blend to it.
    fn heading(now: u64, min: i64, k: Kind) -> Look {
        Look { from: k.hash(), to: k.hash(), blend: 0.02, ..look(now, min, false, Holder::Other) }
    }

    #[test]
    fn a_blend_someone_else_breaks_off_is_blended_again_not_snapped() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 3, Kind::ALL.to_vec());
        let k = match e.tick(&look(0, 0, false, Holder::Nobody)) {
            Act::Step { to, .. } => to,
            a => panic!("{a:?}"),
        };
        assert_ne!(k.hash(), hash::SUNNY);
        let len = e.blend.unwrap().len_ms;
        // The game is on its way to ours.
        assert!(matches!(e.tick(&heading(len / 2, 1, k)), Act::Step { .. }));
        // A menu puts the sun on before our blend is done: blend again from the sun, no snap to ours.
        match e.tick(&look(len, 2, false, Holder::Other)) {
            Act::Step { from, to, t, .. } => assert_eq!((from, to, t), (hash::SUNNY, k, 0.0)),
            a => panic!("{a:?}"),
        }
        // The new blend runs its length, then ours is held.
        let len2 = e.blend.unwrap().len_ms;
        assert!(matches!(e.tick(&heading(len + len2 / 2, 3, k)), Act::Step { .. }));
        assert_eq!(e.tick(&heading(len + len2, 4, k)), Act::Hold(k));
    }

    #[test]
    fn a_forced_blend_someone_else_breaks_off_is_blended_again_not_snapped() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 4, Kind::ALL.to_vec());
        e.forced = Some(Kind::Thunder);
        assert!(matches!(e.tick(&look(0, 0, false, Holder::Nobody)), Act::Step { to: Kind::Thunder, .. }));
        assert!(matches!(e.tick(&heading(FORCED_BLEND_MS / 2, 1, Kind::Thunder)), Act::Step { .. }));
        match e.tick(&look(FORCED_BLEND_MS, 2, false, Holder::Other)) {
            Act::Step { from, to, t, .. } => assert_eq!((from, to, t), (hash::SUNNY, Kind::Thunder, 0.0)),
            a => panic!("{a:?}"),
        }
        assert_eq!(e.tick(&heading(2 * FORCED_BLEND_MS, 3, Kind::Thunder)), Act::Hold(Kind::Thunder));
    }

    #[test]
    fn someone_elses_hold_is_never_released() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 5, Kind::ALL.to_vec());
        e.tick(&look(0, 0, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        e.tick(&look(len, 1, false, Holder::Nobody));
        assert_eq!(e.tick(&look(len + 5, 2, true, Holder::Other)), Act::Nothing);
    }

    #[test]
    fn a_fair_spell_after_ours_releases_it() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (240, 240), false), 6, Kind::ALL.to_vec());
        e.tick(&look(0, 0, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        e.tick(&look(len, 1, false, Holder::Nobody));
        e.tuning.fair_share = 100;
        assert_eq!(e.tick(&look(len + 5, 240, false, Holder::Us)), Act::Fair { release: true });
        assert!(e.held.is_none());
    }

    #[test]
    fn a_load_starts_afresh() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 7, Kind::ALL.to_vec());
        e.tick(&look(0, 10_000, false, Holder::Nobody));
        let first = e.spell.unwrap();
        let a = e.tick(&look(1_000, 5_000, false, Holder::Nobody));
        assert!(matches!(a, Act::Step { .. }));
        assert_ne!(e.spell.unwrap().start_min, first.start_min);
    }

    #[test]
    fn a_fade_or_load_waits_without_letting_go() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 8, Kind::ALL.to_vec());
        e.tick(&look(0, 0, false, Holder::Nobody));
        let mut q = look(5_000, 1, false, Holder::Nobody);
        q.quiet = true;
        assert_eq!(e.tick(&q), Act::Nothing);
        assert!(e.blend.is_some());
        assert!(matches!(e.tick(&look(6_000, 2, false, Holder::Nobody)), Act::Step { .. }));
    }

    #[test]
    fn development_keys() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 100, (240, 2880), true), 9, Kind::ALL.to_vec());
        assert!(matches!(e.tick(&look(0, 0, false, Holder::Nobody)), Act::Fair { .. }));
        assert!(matches!(e.next_now(&look(10, 1, false, Holder::Nobody)), Act::Step { .. }));
        assert_ne!(e.spell.unwrap().kind, SpellKind::Fair);
        match e.storm_now(&look(20, 2, false, Holder::Nobody), Kind::Thunderstorm) {
            Act::Step { to, .. } => assert_eq!(to, Kind::Thunderstorm),
            a => panic!("{a:?}"),
        }
        assert_eq!(e.spell.unwrap().kind, SpellKind::StormSystem);
        assert!(matches!(e.new_spell_now(&look(30, 3, false, Holder::Us)), Act::Fair { .. }));
        assert_eq!(e.next_now(&look(40, 4, true, Holder::Nobody)), Act::Nothing);
        e.storm_now(&look(50, 5, false, Holder::Nobody), Kind::Rain);
        assert_eq!(e.set_on(false, &look(60, 6, false, Holder::Us)), Act::Release);
        assert_eq!(e.set_on(true, &look(70, 7, false, Holder::Nobody)), Act::Nothing);
        assert!(e.spell.is_none());
    }

    #[test]
    fn a_forced_weather_is_held_and_comes_back() {
        let mut e = Engine::new(tuning(Variance::High), 1, Kind::ALL.to_vec());
        e.forced = Some(Kind::Hurricane);
        match e.tick(&look(0, 0, false, Holder::Nobody)) {
            Act::Step { to, len_ms, .. } => assert_eq!((to, len_ms), (Kind::Hurricane, FORCED_BLEND_MS)),
            a => panic!("{a:?}"),
        }
        assert_eq!(e.tick(&look(FORCED_BLEND_MS, 10_000, false, Holder::Nobody)), Act::Hold(Kind::Hurricane));
        // Days later it is still the hurricane.
        assert_eq!(e.tick(&look(FORCED_BLEND_MS + 10, 100_000, false, Holder::Us)), Act::Nothing);
        // A mission lets go; afterwards the hurricane comes back.
        assert_eq!(e.tick(&look(FORCED_BLEND_MS + 20, 100_001, true, Holder::Us)), Act::Release);
        let t = FORCED_BLEND_MS + 100_000;
        e.tick(&look(t, 100_100, false, Holder::Other));
        match e.tick(&look(t + SETTLE_MS, 100_200, false, Holder::Other)) {
            Act::Step { to, .. } => assert_eq!(to, Kind::Hurricane),
            a => panic!("{a:?}"),
        }
    }

    #[test]
    fn the_chapter_decides_the_fair_season() {
        // Chapter 3 reached (flags of 1 to 3 set), the save stuck on chapter 1's winter: spring.
        let set = [0x0161_2DBB, 0x63F7_F2EB, 0x35C1_167E];
        let (n, s) = chapter_season(|f| set.contains(&f), WINTER, 0xD74C_17E3).unwrap();
        assert_eq!((n, s.season, s.cycle), (3, SPRING, 0x6F9D_6D8A));
        // No flags readable: the chapter whose season it is on.
        let (n, _) = chapter_season(|_| false, SUMMER, 0xE402_EEEA).unwrap();
        assert_eq!(n, 4);
        // Before chapter 1 (start-up winter cycle): nothing to set.
        assert_eq!(chapter_season(|_| false, WINTER, 0xB0DC_B669), None);
    }

    #[test]
    fn fast_blends_are_short() {
        assert!(Tuning::new(Variance::Low, true, 40, (240, 2880), true).blend_ms.1 <= 30_000);
    }

    #[test]
    fn coming_in_the_weather_is_there_at_once_partway_through_a_spell() {
        let mut partway = 0;
        for seed in 0..40 {
            let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), seed, Kind::ALL.to_vec());
            e.snap_next();
            match e.tick(&look(0, 10_000, false, Holder::Nobody)) {
                Act::Hold(k) => {
                    assert!(!k.is_fair());
                    assert_eq!((e.held, e.blend), (Some(k), None));
                }
                a => panic!("{a:?}"),
            }
            let s = e.spell.unwrap();
            assert!(s.start_min <= 10_000 && s.end_min > 10_000);
            if s.start_min < 10_000 {
                partway += 1;
            }
            // Later changes blend as usual.
            let end = e.current_end_min;
            assert!(matches!(e.tick(&look(1_000, end, false, Holder::Us)), Act::Step { .. }));
        }
        assert!(partway > 30, "{partway}");
    }

    #[test]
    fn after_a_load_the_weather_is_back_at_once_but_not_after_a_mission() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 21, Kind::ALL.to_vec());
        e.tick(&look(0, 0, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        let held = match e.tick(&look(len, 1, false, Holder::Nobody)) {
            Act::Hold(k) => k,
            a => panic!("{a:?}"),
        };
        // A save loads: the screen goes quiet and the game's weather comes back with it.
        let mut q = look(len + 10, 2, false, Holder::Nobody);
        q.quiet = true;
        assert_eq!(e.tick(&q), Act::Nothing);
        assert_eq!(e.tick(&look(len + 20, 3, false, Holder::Nobody)), Act::Hold(held));
        // A mission: given back, then blended back in.
        assert_eq!(e.tick(&look(len + 30, 4, true, Holder::Us)), Act::Release);
        e.tick(&look(len + 40, 5, false, Holder::Other));
        match e.tick(&look(len + 40 + SETTLE_MS, 6, false, Holder::Other)) {
            Act::Step { to, .. } => assert_eq!(to, held),
            a => panic!("{a:?}"),
        }
    }

    #[test]
    fn a_forced_weather_is_there_at_once_when_coming_in() {
        let mut e = Engine::new(tuning(Variance::High), 1, Kind::ALL.to_vec());
        e.forced = Some(Kind::Hurricane);
        e.snap_next();
        assert_eq!(e.tick(&look(0, 0, false, Holder::Nobody)), Act::Hold(Kind::Hurricane));
        assert_eq!(e.tick(&look(10, 1, false, Holder::Us)), Act::Nothing);
    }

    #[test]
    fn the_weather_carries_on_after_a_restart() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 22, Kind::ALL.to_vec());
        e.tick(&look(0, 500, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        e.tick(&look(len, 501, false, Holder::Nobody));
        let saved = e.saved();
        // The game restarts: a new engine carries on from the saved weather at once.
        let mut f = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 99, Kind::ALL.to_vec());
        assert!(f.restore(saved, 600));
        f.snap_next();
        assert_eq!(f.tick(&look(0, 600, false, Holder::Nobody)), Act::Hold(saved.current.unwrap()));
        assert_eq!(f.spell, saved.spell);
        assert_eq!(f.current_end_min, saved.current_end_min);
        // Same choices from then on as the old engine would have made.
        let end = saved.current_end_min;
        let a = e.tick(&look(len + 10, end, false, Holder::Us));
        let b = f.tick(&look(10, end, false, Holder::Us));
        match (a, b) {
            (Act::Step { to: x, .. }, Act::Step { to: y, .. }) => assert_eq!(x, y),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_saved_spell_that_no_longer_fits_is_dropped() {
        let spell = |kind| Some(Spell { kind, start_min: 0, end_min: 1_000 });
        let saved = |kind, current| Saved { spell: spell(kind), current, current_end_min: 500, stormy_since: None, rng: 5 };
        let engine = |share| Engine::new(Tuning::new(Variance::High, true, share, (240, 480), false), 1, Kind::ALL.to_vec());
        assert!(!engine(0).restore(saved(SpellKind::Fair, None), 100));
        assert!(!engine(100).restore(saved(SpellKind::Mixed, Some(Kind::Rain)), 100));
        assert!(!engine(40).restore(saved(SpellKind::Mixed, Some(Kind::Sunny)), 100));
        assert!(!engine(40).restore(saved(SpellKind::Mixed, None), 100));
        assert!(!engine(40).restore(saved(SpellKind::Mixed, Some(Kind::Rain)), 1_000));
        let mut only_rain = Engine::new(Tuning::new(Variance::High, true, 40, (240, 480), false), 1, vec![Kind::Rain, Kind::Clouds, Kind::Thunder]);
        assert!(!only_rain.restore(saved(SpellKind::Mixed, Some(Kind::Hurricane)), 100));
        // Longer than the settings allow now: cut to the longest.
        let mut e = engine(40);
        assert!(e.restore(saved(SpellKind::Mixed, Some(Kind::Rain)), 100));
        assert_eq!(e.spell.unwrap().end_min, 100 + 480 + MIN_TAIL_MIN);
        let mut f = engine(40);
        assert!(f.restore(saved(SpellKind::Fair, None), 100));
        assert_eq!(f.tick(&look(0, 101, false, Holder::Nobody)), Act::Nothing);
    }

    #[test]
    fn the_mission_flag_counts_once_it_has_been_seen_off() {
        let mut f = MissionFlag::default();
        // On from the start (a script that never let go of it): not taken as a mission.
        assert!(!f.update(Some(true), 0));
        assert!(!f.update(Some(false), 1_000));
        assert!(f.update(Some(true), 2_000));
        assert!(!f.update(Some(false), 3_000));
        assert!(!f.update(None, 4_000));
    }

    #[test]
    fn a_mission_flag_left_on_for_an_hour_stops_counting_until_it_goes_off() {
        let mut f = MissionFlag::default();
        f.update(Some(false), 0);
        assert!(f.update(Some(true), 10));
        assert!(f.update(Some(true), 10 + MissionFlag::STUCK_MS - 1));
        assert!(!f.stuck);
        assert!(!f.update(Some(true), 10 + MissionFlag::STUCK_MS));
        assert!(f.stuck);
        assert!(!f.update(Some(true), 10 + 2 * MissionFlag::STUCK_MS));
        assert!(!f.update(Some(false), 20 + 2 * MissionFlag::STUCK_MS));
        assert!(!f.stuck);
        assert!(f.update(Some(true), 30 + 2 * MissionFlag::STUCK_MS));
    }
}
