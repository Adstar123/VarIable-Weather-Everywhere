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
    pub const HAIL: u32 = 0x75A9_E268;
    pub const SANDSTORM: u32 = 0xB17F_6111;
}

/// The weathers the mod uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Sunny,
    Clear,
    Misty,
    Fog,
    Clouds,
    Overcast,
    DarkOvercast,
    Drizzle,
    Shower,
    Rain,
    Thunder,
    Thunderstorm,
    TropicalStorm,
    Hurricane,
}

impl Kind {
    pub const ALL: [Kind; 14] = [
        Kind::Sunny,
        Kind::Clear,
        Kind::Misty,
        Kind::Fog,
        Kind::Clouds,
        Kind::Overcast,
        Kind::DarkOvercast,
        Kind::Drizzle,
        Kind::Shower,
        Kind::Rain,
        Kind::Thunder,
        Kind::Thunderstorm,
        Kind::TropicalStorm,
        Kind::Hurricane,
    ];

    pub const fn hash(self) -> u32 {
        match self {
            Kind::Sunny => hash::SUNNY,
            Kind::Clear => hash::CLEAR,
            Kind::Misty => hash::MISTY,
            Kind::Fog => hash::FOG,
            Kind::Clouds => hash::CLOUDS,
            Kind::Overcast => hash::OVERCAST,
            Kind::DarkOvercast => hash::DARK_OVERCAST,
            Kind::Drizzle => hash::DRIZZLE,
            Kind::Shower => hash::SHOWER,
            Kind::Rain => hash::RAIN,
            Kind::Thunder => hash::THUNDER,
            Kind::Thunderstorm => hash::THUNDERSTORM,
            Kind::TropicalStorm => hash::TROPICAL_STORM,
            Kind::Hurricane => hash::HURRICANE,
        }
    }

    pub fn from_hash(h: u32) -> Option<Kind> {
        Kind::ALL.iter().copied().find(|k| k.hash() == h)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Kind::Sunny => "Sunny",
            Kind::Clear => "Clear",
            Kind::Misty => "Misty",
            Kind::Fog => "Fog",
            Kind::Clouds => "Clouds",
            Kind::Overcast => "Overcast",
            Kind::DarkOvercast => "Dark overcast",
            Kind::Drizzle => "Drizzle",
            Kind::Shower => "Shower",
            Kind::Rain => "Rain",
            Kind::Thunder => "Thunder",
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
                | Kind::Rain
                | Kind::Thunder
                | Kind::Thunderstorm
                | Kind::TropicalStorm
                | Kind::Hurricane
        )
    }

    pub const fn is_stormy(self) -> bool {
        matches!(self, Kind::Thunder | Kind::Thunderstorm | Kind::TropicalStorm | Kind::Hurricane)
    }

    /// How rough it is, 0 (fair) to 9 (hurricane): nearby levels are likelier next.
    pub const fn level(self) -> i32 {
        match self {
            Kind::Sunny | Kind::Clear => 0,
            Kind::Misty | Kind::Fog | Kind::Clouds => 1,
            Kind::Overcast => 2,
            Kind::DarkOvercast | Kind::Drizzle => 3,
            Kind::Shower => 4,
            Kind::Rain => 5,
            Kind::Thunder => 6,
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

/// How likely each weather is in a spell, before the step from the current one.
fn spell_weight(spell: SpellKind, k: Kind, hour: u32, hurricanes: bool) -> u64 {
    use Kind::*;
    let night = foggy_hour(hour);
    match spell {
        SpellKind::Fair => 0,
        SpellKind::Mixed => match k {
            Sunny | Clear => 0,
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
            Sunny | Clear | Misty | Fog | Clouds => 0,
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
    matches!(k, Kind::Rain | Kind::Thunder | Kind::Thunderstorm | Kind::TropicalStorm | Kind::Hurricane)
}

/// The next weather in a spell, never the same as `from`, only from `available`.
pub fn pick_next(spell: SpellKind, from: Kind, hour: u32, hurricanes: bool, available: &[Kind], rng: &mut Rng) -> Option<Kind> {
    pick_next_calm(spell, from, hour, hurricanes, available, false, rng)
}

/// As [`pick_next`]; with `calm`, no rain or storms (a stormy stretch has lasted long enough).
pub fn pick_next_calm(
    spell: SpellKind,
    from: Kind,
    hour: u32,
    hurricanes: bool,
    available: &[Kind],
    calm: bool,
    rng: &mut Rng,
) -> Option<Kind> {
    let table: Vec<(Kind, u64)> = available
        .iter()
        .copied()
        .filter(|&k| k != from && !(calm && is_stormy_stretch(k)))
        .map(|k| (k, spell_weight(spell, k, hour, hurricanes) * step_weight(from, k)))
        .collect();
    rng.pick(&table).or_else(|| {
        // A storm system has nothing calm enough: overcast is.
        calm.then(|| [Kind::DarkOvercast, Kind::Overcast, Kind::Clouds].into_iter().find(|k| available.contains(k) && *k != from))
            .flatten()
    })
}

/// A weather from anywhere in a spell's range (no step from a current one): coming in partway.
pub fn pick_any(spell: SpellKind, hour: u32, hurricanes: bool, available: &[Kind], rng: &mut Rng) -> Option<Kind> {
    let table: Vec<(Kind, u64)> = available.iter().map(|&k| (k, spell_weight(spell, k, hour, hurricanes))).collect();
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
    /// Real ms the engine leaves a weather alone that somebody else set (a trainer); 0: takes it back at once.
    pub manual_ms: u64,
}

impl Tuning {
    pub fn new(variance: Variance, hurricanes: bool, fair_share: u64, spell_min: (u64, u64), fast: bool) -> Self {
        Tuning {
            variance,
            hurricanes,
            fair_share: fair_share.min(100),
            spell_min,
            blend_ms: if fast { (20_000, 30_000) } else { (45_000, 90_000) },
            manual_ms: 0,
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
    pub fn weather_minutes(&self, k: Kind, spell: SpellKind, rng: &mut Rng) -> u64 {
        let (lo, hi) = self.variance.usual_minutes();
        let long_pct = match (spell, k.is_stormy() || k == Kind::Rain) {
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
    readable: bool,
    on_since: Option<u64>,
    /// On for too long: taken as left on by a script.
    pub stuck: bool,
}

/// Who holds the weather, from the game's held type index (`persisting`: `None` unreadable, -1
/// none), the index of the weather the engine holds, and the one it last let go of. Letting go
/// with the game's command, the game may keep that hold while it blends back to its cycle: it is
/// nobody's then, not another script's.
pub fn holder_of(persisting: Option<i32>, held: Option<i32>, released: Option<i32>) -> Holder {
    match persisting {
        None => Holder::Unknown,
        Some(p) if p < 0 => Holder::Nobody,
        Some(p) if Some(p) == held => Holder::Us,
        Some(p) if Some(p) == released => Holder::Nobody,
        Some(_) => Holder::Other,
    }
}

/// Whether a running mission has the weather. A mission that leaves the weather alone (a side
/// job) doesn't stop the spells; one that sets its own weather, or clears the engine's, keeps the
/// weather until it ends.
#[derive(Clone, Copy, Debug, Default)]
pub struct MissionWeather {
    took: bool,
}

impl MissionWeather {
    /// `holder`: who holds the weather now; `ours`: whether the engine holds one
    /// ([`Engine::holding`]).
    /// `picked`: the weather was set by hand and no mission is certain ([`Engine::picked`]).
    /// `true`: the mission has the weather (the engine steps aside).
    pub fn update(&mut self, in_mission: bool, holder: Holder, ours: bool, picked: bool) -> bool {
        if !in_mission || picked {
            self.took = false;
            return false;
        }
        if !self.took {
            self.took = match holder {
                Holder::Us => false,
                Holder::Nobody => ours,
                Holder::Other | Holder::Unknown => true,
            };
        }
        self.took
    }
}

impl MissionFlag {
    /// Three hours of game time: longer than any story mission takes.
    pub const STUCK_MS: u64 = 3 * 60 * 60_000;

    /// `on`: the flag now (`None`: it can't be read). `true`: a mission is running.
    pub fn update(&mut self, on: Option<bool>, now_ms: u64) -> bool {
        self.readable = on.is_some();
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

    /// Whether the flag can currently tell missions apart (readable and already seen off).
    pub fn usable(&self) -> bool {
        self.readable && self.seen_off
    }

    /// Whether a mission runs, `flag` being what [`MissionFlag::update`] just said and
    /// `controller` whether the story mission controller script is loaded. Free roam loads that
    /// script too, so it only counts while the flag can't tell (unreadable, or not seen off yet).
    /// A flag left on for too long says no mission: the script would say there is one for good.
    pub fn in_mission(&self, flag: bool, controller: bool) -> bool {
        if self.usable() { flag } else { flag || controller }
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
    /// The index of the weather held now, whoever holds it (-1: none), where it can be read.
    pub persist: Option<i32>,
    pub hour: u32,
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
    /// Somebody else (a trainer) set the weather: it stays for a while.
    Manual,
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
    /// Until when (real ms) a weather somebody else set stays.
    pub manual_until: Option<u64>,
    /// A mission has just ended: a weather still held then may be a pick made during it.
    after_mission: bool,
    /// Switched back on: take the weather back on the first spell, even if it is fair.
    taking_over: bool,
    last_persist: Option<i32>,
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
            manual_until: None,
            after_mission: false,
            taking_over: false,
            last_persist: None,
        }
    }

    /// Whether the weather somebody else holds now is a pick made by hand, going by when it came:
    /// for "missions" only told by the loaded controller script, which free roam loads too.
    pub fn picked(&self, holder: Holder, persist: Option<i32>) -> bool {
        self.on
            && self.tuning.manual_ms != 0
            && self.forced.is_none()
            && holder == Holder::Other
            && (self.manual_until.is_some()
                || self.ours()
                // Still a pick on the frames after the one it came in.
                || (self.after_mission && self.idle == Idle::Settling)
                || matches!((self.last_persist, persist), (Some(a), Some(b)) if a != b))
    }

    /// Whether somebody else has just set and held a weather (not a load, not a mission).
    fn taken_over(&mut self, l: &Look, before: Option<i32>) -> bool {
        if l.holder != Holder::Other {
            return false;
        }
        let changed = matches!((before, l.persist), (Some(a), Some(b)) if a != b);
        if self.blend.is_some() {
            // Held by somebody else while ours blends in, even if it doesn't show yet.
            if changed {
                self.blends_broken += 1;
                return true;
            }
            let broken = self.blends_broken;
            self.watch_blend(l);
            return self.blends_broken != broken;
        }
        self.held.is_some() || changed
    }

    /// The time of somebody else's weather. `Some`: what to do this tick, `None`: go on as usual.
    fn manual(&mut self, l: &Look, before: Option<i32>, snap: bool) -> Option<Act> {
        let after_mission = std::mem::take(&mut self.after_mission);
        let len = self.tuning.manual_ms;
        if len == 0 || self.forced.is_some() {
            self.manual_until = None;
            // No waiting: in a fair spell nothing of ours would replace it, so let the game have the weather.
            let fair = self.spell.is_some_and(|s| s.kind == SpellKind::Fair && l.clock_min < s.end_min);
            let theirs = l.holder == Holder::Other && l.persist.is_some_and(|p| p >= 0);
            return (self.forced.is_none() && fair && theirs).then_some(Act::Fair { release: true });
        }
        if let Some(until) = self.manual_until {
            // Handed back (the trainer's own way back to normal, or a load dropped it).
            if l.persist.is_some_and(|p| p < 0) {
                self.manual_until = None;
                return None;
            }
            // Another pick starts the time again.
            let until = if !snap && matches!((before, l.persist), (Some(a), Some(b)) if a != b) { l.now_ms + len } else { until.min(l.now_ms + len) };
            if l.now_ms < until {
                self.manual_until = Some(until);
                self.idle = Idle::Manual;
                return Some(Act::Nothing);
            }
            self.manual_until = None;
            // In a fair spell nothing of ours would replace it: let the game have the weather.
            if let Some(s) = self.spell.filter(|s| l.clock_min < s.end_min) {
                return (s.kind == SpellKind::Fair).then_some(Act::Fair { release: true });
            }
            let kind = self.draw_spell_kind(self.spell.map(|s| s.kind));
            return Some(match self.begin_spell(kind, l, false) {
                Act::Fair { .. } => Act::Fair { release: true },
                act => act,
            });
        }
        // During a mission a pick looks like the mission's own weather. What is still held once the
        // mission is over gets its time then.
        let left_held = after_mission && l.holder == Holder::Other && l.persist.is_some_and(|p| p >= 0);
        if !left_held && (snap || !self.taken_over(l, before)) {
            return None;
        }
        self.held = None;
        self.blend = None;
        self.manual_until = Some(l.now_ms + len);
        self.idle = Idle::Manual;
        Some(Act::Nothing)
    }

    /// The next take-over of the weather is at once (the game just started).
    pub fn snap_next(&mut self) {
        self.snap = true;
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
        let to = b.to.hash();
        if l.from == to || l.to == to {
            b.seen = true;
        } else if b.seen {
            self.blend = None;
            self.held = None;
            self.blends_broken += 1;
        }
    }

    fn ours(&self) -> bool {
        self.held.is_some() || self.blend.is_some()
    }

    /// Whether the engine holds a weather (one blending in from the cycle is not held yet: then
    /// nobody holds the weather, and that is the engine's own doing).
    pub fn holding(&self) -> bool {
        self.held.is_some()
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
    /// one by another with odds `2 - 1/s`. A storm system is never followed by another.
    fn draw_spell_kind(&mut self, previous: Option<SpellKind>) -> SpellKind {
        let s = self.tuning.fair_share as f64 / 100.0;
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
        if previous != Some(SpellKind::StormSystem) && self.rng.chance(self.tuning.variance.storm_system_percent()) {
            SpellKind::StormSystem
        } else {
            SpellKind::Mixed
        }
    }

    /// Starts a spell of `kind` now. With `snap` (coming in), somewhere in its course: its first
    /// weather from anywhere in its range, there at once.
    fn begin_spell(&mut self, kind: SpellKind, l: &Look, snap: bool) -> Act {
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
            if let Some(k) = pick_any(kind, l.hour, self.tuning.hurricanes, &self.available, &mut self.rng) {
                return self.change_to(k, l, true);
            }
        }
        let calm = self.too_stormy(l);
        // Coming out of fair weather, clouds usually build first; now and then a squall.
        let from = self.held.or(self.current).or_else(|| Kind::from_hash(l.shown())).unwrap_or(Kind::Sunny);
        let first = if from.is_fair() && !self.rng.chance(30) {
            let night = foggy_hour(l.hour);
            let build: Vec<(Kind, u64)> =
                [(Kind::Clouds, 5), (Kind::Overcast, 4), (Kind::DarkOvercast, 2), (Kind::Misty, if night { 2 } else { 0 })]
                    .into_iter()
                    .filter(|(k, _)| self.available.contains(k) && spell_weight(kind, *k, l.hour, true) > 0)
                    .collect();
            self.rng.pick(&build)
        } else {
            None
        };
        let first =
            first.or_else(|| pick_next_calm(kind, from, l.hour, self.tuning.hurricanes, &self.available, calm, &mut self.rng));
        match first {
            Some(k) => self.change_to(k, l, false),
            None => Act::Nothing,
        }
    }

    /// Blends to `k` (in an unsettled spell; with `snap`, holds it at once) and times how long it
    /// lasts.
    fn change_to(&mut self, k: Kind, l: &Look, snap: bool) -> Act {
        let spell = self.spell.map_or(SpellKind::Mixed, |s| s.kind);
        let mins = self.tuning.weather_minutes(k, spell, &mut self.rng) as i64;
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
        let from = self.held.map(Kind::hash).unwrap_or_else(|| l.shown());
        let (lo, hi) = self.tuning.blend_ms;
        let len = self.rng.between(lo, hi).max(1);
        self.blend = Some(Blend { from, to: k, start_ms: l.now_ms, len_ms: len, seen: false });
        Act::Step { from, to: k, t: 0.0, len_ms: len }
    }

    /// Switches the engine off (it lets go) or on again.
    pub fn set_on(&mut self, on: bool, l: &Look) -> Act {
        self.on = on;
        self.manual_until = None;
        self.key_takes_over();
        if on {
            self.idle = Idle::Running;
            self.spell = None; // a fresh spell at the next tick
            self.taking_over = true;
            Act::Nothing
        } else {
            self.idle = Idle::Off;
            if self.let_go(l) { Act::Release } else { Act::Nothing }
        }
    }

    /// A key wants the weather now: no more waiting after a mission, and what the mission left
    /// behind is no pick. `true` if something was still held from it.
    fn key_takes_over(&mut self) -> bool {
        self.settle_until = None;
        self.taking_over = false;
        if matches!(self.idle, Idle::Busy | Idle::Settling) {
            self.idle = Idle::Running;
            self.after_mission = false;
            return true;
        }
        std::mem::take(&mut self.after_mission)
    }

    /// Development: the next weather now (an unsettled spell starts if it was fair).
    pub fn next_now(&mut self, l: &Look) -> Act {
        if !self.on || l.busy || l.quiet {
            return Act::Nothing;
        }
        self.key_takes_over();
        self.manual_until = None;
        match self.spell {
            Some(s) if s.kind != SpellKind::Fair => {
                let from = self.current.unwrap_or(Kind::Clouds);
                let calm = self.too_stormy(l);
                match pick_next_calm(s.kind, from, l.hour, self.tuning.hurricanes, &self.available, calm, &mut self.rng) {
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
        self.key_takes_over();
        let len = self.tuning.spell_minutes(&mut self.rng) as i64;
        self.manual_until = None;
        self.spell = Some(Spell { kind: SpellKind::StormSystem, start_min: l.clock_min, end_min: l.clock_min + len });
        self.spells += 1;
        self.change_to(k, l, false)
    }

    /// Development: end the spell now; the next is of the other sort (fair <-> unsettled).
    pub fn new_spell_now(&mut self, l: &Look) -> Act {
        if !self.on || l.busy || l.quiet {
            return Act::Nothing;
        }
        let kind = match self.spell.map(|s| s.kind) {
            Some(SpellKind::Fair) => {
                if self.rng.chance(self.tuning.variance.storm_system_percent()) { SpellKind::StormSystem } else { SpellKind::Mixed }
            }
            _ => SpellKind::Fair,
        };
        let reenabled = self.taking_over;
        let left = (self.key_takes_over() || reenabled) && l.holder == Holder::Other;
        let manual = self.manual_until.take().is_some() || left;
        match self.begin_spell(kind, l, false) {
            Act::Fair { release } => Act::Fair { release: release || manual },
            act => act,
        }
    }

    /// One tick.
    pub fn tick(&mut self, l: &Look) -> Act {
        let before = std::mem::replace(&mut self.last_persist, l.persist);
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
                self.taking_over = false;
            }
        }
        self.last_clock = Some(l.clock_min);

        if l.busy {
            self.idle = Idle::Busy;
            self.settle_until = None;
            self.manual_until = None;
            self.taking_over = false;
            return if self.let_go(l) { Act::Release } else { Act::Nothing };
        }
        if self.idle == Idle::Busy {
            self.idle = Idle::Settling;
            self.settle_until = Some(l.now_ms + SETTLE_MS);
            self.after_mission = true;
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
        let taking_over = std::mem::take(&mut self.taking_over);
        if let Some(act) = self.manual(l, before, snap) {
            return act;
        }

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
                let kind = self.draw_spell_kind(prev.map(|s| s.kind));
                return match self.begin_spell(kind, l, snap) {
                    Act::Fair { release } => Act::Fair { release: release || (taking_over && l.holder == Holder::Other) },
                    act => act,
                };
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
            let act = self.change_to(k, l, snap);
            self.current_end_min = end.max(l.clock_min + 1);
            return act;
        }

        // The weather's time is up: the next.
        if l.clock_min >= self.current_end_min {
            let from = self.current.unwrap_or(Kind::Clouds);
            let calm = self.too_stormy(l);
            if let Some(k) = pick_next_calm(spell.kind, from, l.hour, self.tuning.hurricanes, &self.available, calm, &mut self.rng) {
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
        Look { now_ms: now, clock_min: min, busy, quiet: false, from: hash::SUNNY, to: hash::SUNNY, blend: 0.0, holder, persist: None, hour: 12 }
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
    }

    /// Runs the engine over `days` in-game days, a tick every 5 in-game minutes (blends finish at
    /// once). Returns the minutes per spell kind, and each weather shown in turn with its minutes
    /// (`None` = a fair spell).
    fn simulate(v: Variance, seed: u64, days: i64) -> (HashMap<SpellKind, i64>, Vec<(Option<Kind>, i64)>) {
        let mut e = Engine::new(tuning(v), seed, Kind::ALL.to_vec());
        let mut by_spell = HashMap::new();
        let mut runs: Vec<(Option<Kind>, i64)> = Vec::new();
        let (mut now, mut min) = (0u64, 1_000_000i64);
        let end = min + days * 1440;
        while min < end {
            let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
            let mut l = look(now, min, false, holder);
            l.hour = ((min / 60) % 24) as u32;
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

    #[test]
    fn about_forty_percent_fair() {
        for seed in [1, 2, 3] {
            let (by, _) = simulate(Variance::High, seed, 2000);
            let total: i64 = by.values().sum();
            let fair = *by.get(&SpellKind::Fair).unwrap_or(&0) as f64 / total as f64;
            assert!((0.34..=0.46).contains(&fair), "seed {seed}: fair share {fair}");
        }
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
        for k in Kind::ALL.iter().filter(|k| !k.is_fair()) {
            assert!(seq.contains(k), "{k:?} never");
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
        let storms = stretches(&runs, |k| k.is_some_and(|k| k.is_stormy() || k == Kind::Rain));
        let longest_storm = *storms.iter().max().unwrap();
        assert!(longest_storm >= 24 * 60, "the longest storm stretch is only {} h", longest_storm / 60);
        assert!(longest_storm <= MAX_STORMY_MIN, "a storm stretch of {} h", longest_storm / 60);
        let fair = stretches(&runs, |k| k.is_none());
        let longest_fair = *fair.iter().max().unwrap();
        assert!(longest_fair >= 24 * 60, "the longest fair stretch is only {} h", longest_fair / 60);
        assert!(longest_fair <= 48 * 60 + MIN_TAIL_MIN, "a fair stretch of {} h", longest_fair / 60);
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
        for share in [0u64, 20, 40, 60, 80] {
            let mut e = Engine::new(Tuning::new(Variance::High, true, share, (240, 2880), false), share + 1, Kind::ALL.to_vec());
            let (mut fair, mut total) = (0i64, 0i64);
            let (mut now, mut min) = (0u64, 0i64);
            while min < 2000 * 1440 {
                let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
                let l = look(now, min, false, holder);
                e.tick(&l);
                if e.blend.is_some() {
                    now += 200_000;
                    e.tick(&look(now, min, false, holder));
                }
                if e.spell.unwrap().kind == SpellKind::Fair {
                    fair += 10;
                }
                total += 10;
                min += 10;
                now += 1_000;
            }
            let got = fair as f64 * 100.0 / total as f64;
            assert!((got - share as f64).abs() <= 6.0, "fair_share {share}: got {got:.1}%");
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
        let mut from = Kind::Rain;
        for _ in 0..2000 {
            from = pick_next(SpellKind::StormSystem, from, 12, true, &Kind::ALL, &mut rng).unwrap();
            assert!(from.level() >= 2, "{from:?}");
        }
    }

    #[test]
    fn hurricanes_only_when_allowed() {
        let mut rng = Rng::new(12);
        let mut from = Kind::Thunderstorm;
        for _ in 0..5000 {
            from = pick_next(SpellKind::StormSystem, from, 12, false, &Kind::ALL, &mut rng).unwrap();
            assert_ne!(from, Kind::Hurricane);
        }
    }

    #[test]
    fn only_available_weathers() {
        let avail = [Kind::Sunny, Kind::Clouds, Kind::Rain, Kind::Thunder];
        let mut rng = Rng::new(13);
        let mut from = Kind::Clouds;
        for _ in 0..1000 {
            from = pick_next(SpellKind::Mixed, from, 12, true, &avail, &mut rng).unwrap();
            assert!(avail.contains(&from) && !from.is_fair());
        }
    }

    #[test]
    fn no_fog_by_day() {
        let mut rng = Rng::new(14);
        for _ in 0..3000 {
            let k = pick_next(SpellKind::Mixed, Kind::Clouds, 13, true, &Kind::ALL, &mut rng).unwrap();
            assert_ne!(k, Kind::Fog);
        }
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

    const PAUSE: u64 = 15 * 60_000;

    /// An engine that leaves a trainer's weather alone, holding its own weather, and when.
    fn holding() -> (Engine, Kind, u64) {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 3, Kind::ALL.to_vec());
        e.tuning.manual_ms = PAUSE;
        e.tick(&at(0, 0, Holder::Nobody, -1));
        let len = e.blend.unwrap().len_ms;
        let k = match e.tick(&at(len, 1, Holder::Nobody, -1)) {
            Act::Hold(k) => k,
            a => panic!("{a:?}"),
        };
        assert_eq!(e.tick(&at(len + 10, 1, Holder::Us, 7)), Act::Nothing);
        (e, k, len + 20)
    }

    fn at(now: u64, min: i64, holder: Holder, persist: i32) -> Look {
        Look { persist: Some(persist), ..look(now, min, false, holder) }
    }

    #[test]
    fn a_trainers_weather_stays_its_time_then_ours_comes_back() {
        let (mut e, k, t) = holding();
        for s in 0..900 {
            assert_eq!(e.tick(&at(t + s * 1000, 2, Holder::Other, 3)), Act::Nothing, "{s}");
            assert_eq!(e.idle, Idle::Manual);
        }
        assert!(matches!(e.tick(&at(t + PAUSE, 3, Holder::Other, 3)), Act::Step { to, t, .. } if to == k && t == 0.0));
        assert_eq!(e.idle, Idle::Running);
        // The trainer's hold stays readable while ours blends in: that is not a new pick.
        assert!(matches!(e.tick(&Look { persist: Some(3), ..heading(t + PAUSE + 1000, 3, k) }), Act::Step { .. }));
    }

    #[test]
    fn another_pick_starts_the_time_again_and_handing_back_ends_it() {
        let (mut e, _, t) = holding();
        e.tick(&at(t, 2, Holder::Other, 3));
        assert_eq!(e.tick(&at(t + PAUSE - 1000, 2, Holder::Other, 5)), Act::Nothing);
        assert_eq!(e.tick(&at(t + PAUSE + 1000, 2, Holder::Other, 5)), Act::Nothing);
        assert!(matches!(e.tick(&at(t + PAUSE + 2000, 2, Holder::Nobody, -1)), Act::Step { .. }));
    }

    #[test]
    fn a_pick_during_our_blend_or_a_fair_spell_counts() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 3, Kind::ALL.to_vec());
        e.tuning.manual_ms = PAUSE;
        let k = match e.tick(&at(0, 0, Holder::Nobody, -1)) {
            Act::Step { to, .. } => to,
            a => panic!("{a:?}"),
        };
        e.tick(&Look { persist: Some(-1), holder: Holder::Nobody, ..heading(1000, 0, k) });
        assert_eq!(e.tick(&at(2000, 0, Holder::Other, 3)), Act::Nothing);
        assert_eq!(e.idle, Idle::Manual);

        let mut e = Engine::new(Tuning::new(Variance::High, true, 100, (2880, 2880), false), 3, Kind::ALL.to_vec());
        e.tuning.manual_ms = PAUSE;
        e.tick(&at(0, 0, Holder::Nobody, -1));
        assert_eq!(e.tick(&at(1000, 1, Holder::Other, 3)), Act::Nothing);
        assert_eq!(e.idle, Idle::Manual);
        // The spell runs out meanwhile: still nothing. Then the trainer's weather is let go of.
        assert_eq!(e.tick(&at(2000, 5000, Holder::Other, 3)), Act::Nothing);
        assert_eq!(e.tick(&at(1000 + PAUSE, 5001, Holder::Other, 3)), Act::Fair { release: true });
        assert_eq!(e.tick(&at(2000 + PAUSE, 5002, Holder::Other, 3)), Act::Nothing);
        assert_eq!(e.idle, Idle::Running);
    }

    #[test]
    fn a_mission_or_a_load_is_no_pick_and_the_keys_end_the_time() {
        let (mut e, _, t) = holding();
        e.tick(&Look { quiet: true, ..at(t, 2, Holder::Nobody, -1) });
        assert!(matches!(e.tick(&at(t + 10, 2, Holder::Other, 4)), Act::Hold(_)));
        let (mut e, _, t) = holding();
        e.tick(&at(t, 2, Holder::Other, 3));
        e.tick(&Look { busy: true, ..at(t + 10, 2, Holder::Other, 9) });
        assert_eq!(e.manual_until, None);
        e.tick(&at(t + 20, 2, Holder::Other, 9));
        // Let go of with the mission: ours comes back.
        assert!(matches!(e.tick(&at(t + 20 + SETTLE_MS, 3, Holder::Nobody, -1)), Act::Step { .. }));
        let (mut e, _, t) = holding();
        e.tick(&at(t, 2, Holder::Other, 3));
        assert_eq!(e.new_spell_now(&at(t + 10, 2, Holder::Other, 3)), Act::Fair { release: true });
        assert_eq!(e.tick(&at(t + 20, 2, Holder::Nobody, -1)), Act::Nothing);
        assert_eq!(e.idle, Idle::Running);
    }

    /// The mission checks of the runtime. The controller script is always loaded, as in the game.
    #[derive(Default)]
    struct Checks {
        weather: MissionWeather,
        flag: MissionFlag,
    }

    /// One frame as the runtime runs it: who holds the weather, the mission check, the tick.
    /// `on`: the game's mission flag (`None`: it can't be read, so only the script counts).
    fn frame(e: &mut Engine, m: &mut Checks, on: Option<bool>, l: Look) -> (bool, Act) {
        let (busy, l) = check(e, m, on, l);
        (busy, e.tick(&l))
    }

    /// The part of a frame before the keys and the tick.
    fn check(e: &Engine, m: &mut Checks, on: Option<bool>, l: Look) -> (bool, Look) {
        let flag = m.flag.update(on, l.now_ms);
        let picked = !flag && e.picked(l.holder, l.persist);
        let busy = m.weather.update(m.flag.in_mission(flag, true), l.holder, e.holding(), picked);
        (busy, Look { busy, ..l })
    }

    /// Our weather held, then a story mission that sets its own (index 9) until `t`.
    fn after_a_mission(manual_ms: u64) -> (Engine, Checks, u64) {
        let (mut e, _, t) = holding();
        e.tuning.manual_ms = manual_ms;
        let mut m = Checks::default();
        assert!(!frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Us, 7)).0);
        for s in 1..100 {
            assert!(frame(&mut e, &mut m, Some(true), at(t + s * 1000, 2, Holder::Other, 9)).0);
            assert_eq!(e.idle, Idle::Busy);
        }
        (e, m, t + 100_000)
    }

    #[test]
    fn a_missions_end_frees_the_weather_with_the_controller_still_loaded() {
        // It clears its weather: ours is back after the wait.
        for manual in [PAUSE, 0] {
            let (mut e, mut m, t) = after_a_mission(manual);
            assert_eq!(frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Nobody, -1)), (false, Act::Nothing));
            assert_eq!(e.idle, Idle::Settling);
            assert!(matches!(frame(&mut e, &mut m, Some(false), at(t + SETTLE_MS, 3, Holder::Nobody, -1)), (false, Act::Step { .. })));
        }
        // It leaves its weather held: that gets the trainer's time, or none with 0 minutes.
        let (mut e, mut m, t) = after_a_mission(PAUSE);
        frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Other, 9));
        for s in 0..900 {
            assert_eq!(frame(&mut e, &mut m, Some(false), at(t + SETTLE_MS + s * 1000, 3, Holder::Other, 9)), (false, Act::Nothing));
            assert_eq!(e.idle, Idle::Manual);
        }
        assert!(matches!(frame(&mut e, &mut m, Some(false), at(t + SETTLE_MS + PAUSE, 4, Holder::Other, 9)), (false, Act::Step { .. })));
        let (mut e, mut m, t) = after_a_mission(0);
        frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Other, 9));
        assert!(matches!(frame(&mut e, &mut m, Some(false), at(t + SETTLE_MS, 3, Holder::Other, 9)), (false, Act::Step { .. })));
    }

    #[test]
    fn free_roam_never_counts_as_a_mission_once_the_flag_was_off() {
        // 0 minutes: a pick is taken back at once.
        let (mut e, _, t) = holding();
        e.tuning.manual_ms = 0;
        let mut m = Checks::default();
        frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Us, 7));
        assert!(matches!(frame(&mut e, &mut m, Some(false), at(t + 10, 2, Holder::Other, 3)), (false, Act::Step { .. })));
        // The trainer clears the weather.
        let (mut e, _, t) = holding();
        let mut m = Checks::default();
        frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Us, 7));
        assert!(matches!(frame(&mut e, &mut m, Some(false), at(t + 10, 2, Holder::Nobody, -1)), (false, Act::Step { .. })));
        // One weather forced all the time.
        let (mut e, _, t) = holding();
        e.forced = Some(Kind::Thunder);
        let mut m = Checks::default();
        assert!(matches!(frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Other, 3)), (false, Act::Step { to: Kind::Thunder, .. })));
        // Switched off, another weather picked, switched on again.
        let (mut e, _, t) = holding();
        let mut m = Checks::default();
        e.set_on(false, &at(t, 2, Holder::Us, 7));
        for s in 0..5 {
            assert!(!frame(&mut e, &mut m, Some(false), at(t + s, 2, Holder::Other, 3)).0);
        }
        e.set_on(true, &at(t + 10, 2, Holder::Other, 3));
        assert!(matches!(frame(&mut e, &mut m, Some(false), at(t + 10, 2, Holder::Other, 3)), (false, Act::Step { .. })));
        assert_eq!(e.idle, Idle::Running);
    }

    #[test]
    fn a_pick_after_busy_lasts_without_the_flag_too() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 3, Kind::ALL.to_vec());
        e.tuning.manual_ms = PAUSE;
        let mut m = Checks::default();
        for s in 0..5 {
            assert!(frame(&mut e, &mut m, None, at(s, 0, Holder::Other, 9)).0);
        }
        let end = 10 + SETTLE_MS + PAUSE;
        for now in (10..end).step_by(1000) {
            assert_eq!(frame(&mut e, &mut m, None, at(now, 1, Holder::Other, 26)), (false, Act::Nothing), "{now}");
            assert_eq!(e.idle, if now < 10 + SETTLE_MS { Idle::Settling } else { Idle::Manual }, "{now}");
        }
        assert!(matches!(frame(&mut e, &mut m, None, at(end, 2, Holder::Other, 26)), (false, Act::Step { .. })));
    }

    #[test]
    fn a_key_right_after_a_mission_is_not_cancelled() {
        type Key = fn(&mut Engine, &Look) -> Act;
        let keys: [Key; 3] = [Engine::next_now, |e, l| e.storm_now(l, Kind::Thunder), Engine::new_spell_now];
        // In the very frame the mission ends, and while waiting after it.
        for wait in [0, 5_000] {
            for (i, key) in keys.iter().enumerate() {
                let (mut e, mut m, t) = after_a_mission(PAUSE);
                if wait > 0 {
                    frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Other, 9));
                    assert_eq!(e.idle, Idle::Settling);
                }
                let (_, l) = check(&e, &mut m, Some(false), at(t + wait, 2, Holder::Other, 9));
                let said = key(&mut e, &l);
                let act = e.tick(&l);
                assert_eq!(e.idle, Idle::Running, "{i}");
                assert_eq!(e.manual_until, None, "{i}");
                match said {
                    Act::Step { to, .. } => assert!(matches!(act, Act::Step { to: now, .. } if now == to), "{i} {act:?}"),
                    a => assert_eq!((a, act), (Act::Fair { release: true }, Act::Nothing), "{i}"),
                }
            }
            // Off and on again.
            let (mut e, mut m, t) = after_a_mission(PAUSE);
            if wait > 0 {
                frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Other, 9));
            }
            let (_, l) = check(&e, &mut m, Some(false), at(t + wait, 2, Holder::Other, 9));
            e.set_on(false, &l);
            e.set_on(true, &l);
            assert!(matches!(e.tick(&l), Act::Step { .. }));
            assert_eq!(e.idle, Idle::Running);
        }
    }

    #[test]
    fn a_pick_with_only_the_controller_script_loaded_gets_its_time() {
        for fair in [0, 100] {
            let mut e = Engine::new(Tuning::new(Variance::High, true, fair, (2880, 2880), false), 3, Kind::ALL.to_vec());
            let mut m = Checks::default();
            e.tuning.manual_ms = PAUSE;
            if let (_, Act::Step { to, .. }) = frame(&mut e, &mut m, None, at(0, 0, Holder::Nobody, -1)) {
                // Ours blending in, seen by the game.
                frame(&mut e, &mut m, None, Look { persist: Some(-1), holder: Holder::Nobody, ..heading(500, 0, to) });
            }
            for s in 0..900 {
                assert_eq!(frame(&mut e, &mut m, None, at(1000 + s * 1000, 1, Holder::Other, 26)), (false, Act::Nothing), "{fair} {s}");
                assert_eq!(e.idle, Idle::Manual);
            }
            let (busy, act) = frame(&mut e, &mut m, None, at(1000 + PAUSE, 2, Holder::Other, 26));
            assert!(!busy && if fair == 100 { act == Act::Fair { release: true } } else { matches!(act, Act::Step { .. }) }, "{act:?}");
            if let Act::Step { to, .. } = act {
                // The old hold is still readable while ours blends in: the blend goes on.
                let l = Look { persist: Some(26), ..heading(2000 + PAUSE, 2, to) };
                assert!(matches!(frame(&mut e, &mut m, None, l), (false, Act::Step { .. })));
            }
        }
    }

    #[test]
    fn a_certain_mission_or_a_weather_from_before_is_no_pick() {
        // The game's own flag: the mission has its weather, also during a pick's time.
        let (mut e, _, t) = holding();
        let mut m = Checks::default();
        assert!(!frame(&mut e, &mut m, Some(false), at(t, 2, Holder::Other, 3)).0);
        assert!(frame(&mut e, &mut m, Some(true), at(t + 10, 2, Holder::Other, 3)).0);
        assert_eq!(e.idle, Idle::Busy);
        // Held before the mod looked for the first time: left to the mission as before.
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (2880, 2880), false), 3, Kind::ALL.to_vec());
        let mut m = Checks::default();
        e.tuning.manual_ms = PAUSE;
        assert!(frame(&mut e, &mut m, None, at(0, 0, Holder::Other, 9)).0);
        assert!(frame(&mut e, &mut m, None, at(10, 0, Holder::Other, 9)).0);
        // A pick after that counts.
        assert!(!frame(&mut e, &mut m, None, at(20, 0, Holder::Other, 26)).0);
    }

    #[test]
    fn a_pick_during_a_mission_gets_its_time_after_it() {
        for fair in [0, 100] {
            let mut e = Engine::new(Tuning::new(Variance::High, true, fair, (2880, 2880), false), 3, Kind::ALL.to_vec());
            e.tuning.manual_ms = PAUSE;
            e.tick(&at(0, 0, Holder::Nobody, -1));
            e.tick(&Look { busy: true, ..at(1000, 0, Holder::Other, 9) });
            assert_eq!(e.tick(&at(2000, 0, Holder::Other, 9)), Act::Nothing);
            // A fade right after the mission doesn't lose it.
            let start = 2000 + SETTLE_MS + 1000;
            assert_eq!(e.tick(&Look { quiet: true, ..at(start - 500, 0, Holder::Other, 9) }), Act::Nothing);
            for s in 0..900 {
                assert_eq!(e.tick(&at(start + s * 1000, 1, Holder::Other, 9)), Act::Nothing, "{fair} {s}");
                assert_eq!(e.idle, Idle::Manual);
            }
            let after = e.tick(&at(start + PAUSE, 2, Holder::Other, 9));
            assert!(if fair == 100 { after == Act::Fair { release: true } } else { matches!(after, Act::Step { .. }) }, "{after:?}");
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

    /// A pick that lands while ours blends in, before the weather shown moves off our target.
    #[test]
    fn a_pick_late_in_our_blend_is_not_held_over() {
        let (mut e, _, t) = holding();
        let k = e.available.iter().copied().find(|&k| Some(k) != e.current).unwrap();
        let act = e.storm_now(&at(t, 2, Holder::Us, 7), k);
        let Act::Step { to, len_ms, .. } = act else { panic!("{act:?}") };
        let on_target = |ms: u64, holder: Holder, persist: i32| Look { to: to.hash(), ..at(ms, 2, holder, persist) };
        e.tick(&on_target(t + 10, Holder::Nobody, -1));
        assert_eq!(e.tick(&on_target(t + len_ms - 10, Holder::Other, 9)), Act::Nothing);
        assert_eq!(e.idle, Idle::Manual);
        assert_eq!(e.tick(&on_target(t + len_ms + 10, Holder::Other, 9)), Act::Nothing);
    }

    #[test]
    fn with_no_minutes_a_fair_spell_lets_a_pick_go_at_once() {
        let (mut e, _, t) = holding();
        e.spell = Some(Spell { kind: SpellKind::Fair, start_min: 0, end_min: 100_000 });
        e.held = None;
        assert_eq!(e.tick(&at(t, 2, Holder::Nobody, -1)), Act::Nothing);
        assert_eq!(e.tick(&at(t + 1_000, 2, Holder::Other, 9)), Act::Nothing);
        assert_eq!(e.idle, Idle::Manual);
        // Turned down to 0 while it waits.
        e.tuning.manual_ms = 0;
        assert_eq!(e.tick(&at(t + 2_000, 2, Holder::Other, 9)), Act::Fair { release: true });
        assert_eq!(e.tick(&at(t + 2_020, 2, Holder::Nobody, -1)), Act::Nothing);
        assert_eq!(e.tick(&at(t + 3_000, 2, Holder::Other, 4)), Act::Fair { release: true });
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
    fn a_mission_flag_left_on_for_hours_stops_counting_until_it_goes_off() {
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

    #[test]
    fn a_mission_that_leaves_the_weather_alone_does_not_stop_the_spells() {
        let mut m = MissionWeather::default();
        assert!(!m.update(false, Holder::Other, true, false));
        // A side job: the mission controller runs, the engine's hold stays.
        assert!(!m.update(true, Holder::Us, true, false));
        // In a fair spell nothing is held: the cycle running is the engine's own choice.
        assert!(!m.update(true, Holder::Nobody, false, false));
    }

    #[test]
    fn a_mission_that_sets_or_clears_the_weather_keeps_it_until_it_ends() {
        let mut m = MissionWeather::default();
        assert!(m.update(true, Holder::Other, true, false));
        // The engine let go meanwhile: still the mission's.
        assert!(m.update(true, Holder::Nobody, false, false));
        assert!(m.update(true, Holder::Us, false, false));
        assert!(!m.update(false, Holder::Other, false, false));
        assert!(!m.update(true, Holder::Us, true, false));
        // Clearing the engine's hold counts too.
        assert!(m.update(true, Holder::Nobody, true, false));
        let mut u = MissionWeather::default();
        assert!(u.update(true, Holder::Unknown, true, false));
    }

    #[test]
    fn the_engines_own_blend_from_the_cycle_is_not_a_mission_clearing_its_hold() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 0, (240, 240), false), 6, Kind::ALL.to_vec());
        // A blend from the cycle: nothing is held yet, so nobody holds the weather.
        assert!(matches!(e.tick(&look(0, 0, false, Holder::Nobody)), Act::Step { .. }));
        assert!(!e.holding());
        let mut m = MissionWeather::default();
        assert!(!m.update(true, Holder::Nobody, e.holding(), false));
        // Once held, a mission clearing the hold does count.
        let len = e.blend.unwrap().len_ms;
        assert!(matches!(e.tick(&look(len, 1, false, Holder::Nobody)), Act::Hold(_)));
        assert!(e.holding());
        assert!(m.update(true, Holder::Nobody, e.holding(), false));
    }

    #[test]
    fn reenabling_into_a_fair_spell_releases_a_trainer_hold() {
        let mut e = Engine::new(Tuning::new(Variance::High, true, 100, (2880, 2880), false), 3, Kind::ALL.to_vec());
        e.tuning.manual_ms = PAUSE;
        let mut m = Checks::default();
        frame(&mut e, &mut m, Some(false), at(0, 0, Holder::Nobody, -1));
        e.set_on(false, &at(10, 0, Holder::Nobody, -1));
        for s in 0..5 {
            assert!(!frame(&mut e, &mut m, Some(false), at(20 + s, 0, Holder::Other, 3)).0);
        }
        // Re-enabling into a fair spell takes the weather back right away instead of leaving the
        // trainer's hold until the fair spell ends.
        e.set_on(true, &at(30, 0, Holder::Other, 3));
        assert_eq!(frame(&mut e, &mut m, Some(false), at(30, 0, Holder::Other, 3)), (false, Act::Fair { release: true }));
        assert_eq!(e.idle, Idle::Running);
        assert_eq!(e.manual_until, None);

        // Surviving a fade/load before the first non-quiet tick after re-enabling.
        e.set_on(false, &at(40, 0, Holder::Nobody, -1));
        frame(&mut e, &mut m, Some(false), at(50, 0, Holder::Other, 4));
        e.set_on(true, &at(60, 0, Holder::Other, 4));
        assert_eq!(e.tick(&Look { quiet: true, ..at(60, 0, Holder::Other, 4) }), Act::Nothing);
        assert_eq!(e.tick(&at(70, 0, Holder::Other, 4)), Act::Fair { release: true });

        // Home pressed on the same frame as re-enabling still releases the hold when starting Fair.
        e.set_on(false, &at(72, 0, Holder::Nobody, -1));
        frame(&mut e, &mut m, Some(false), at(74, 0, Holder::Other, 4));
        e.set_on(true, &at(76, 0, Holder::Other, 4));
        assert_eq!(e.new_spell_now(&at(76, 0, Holder::Other, 4)), Act::Fair { release: true });
        assert_eq!(e.tick(&at(76, 0, Holder::Other, 4)), Act::Nothing);

        // A mission right after re-enabling clears taking_over so leftover mission weather still
        // gets its settle/manual window.
        e.set_on(false, &at(80, 0, Holder::Nobody, -1));
        frame(&mut e, &mut m, Some(false), at(90, 0, Holder::Other, 5));
        e.set_on(true, &at(100, 0, Holder::Other, 5));
        assert_eq!(e.tick(&Look { busy: true, ..at(100, 0, Holder::Other, 5) }), Act::Nothing);
        assert_eq!(e.tick(&at(110, 0, Holder::Other, 5)), Act::Nothing);
        assert_eq!(e.idle, Idle::Settling);
        assert_eq!(e.tick(&at(110 + SETTLE_MS, 0, Holder::Other, 5)), Act::Nothing);
        assert_eq!(e.idle, Idle::Manual);
    }

    #[test]
    fn who_holds_the_weather_from_the_games_hold_and_ours() {
        assert_eq!(holder_of(None, Some(3), None), Holder::Unknown);
        assert_eq!(holder_of(Some(-1), Some(3), None), Holder::Nobody);
        assert_eq!(holder_of(Some(3), Some(3), None), Holder::Us);
        assert_eq!(holder_of(Some(5), Some(3), None), Holder::Other);
        assert_eq!(holder_of(Some(5), None, None), Holder::Other);
        // The game may keep the hold of a weather the engine let go of while it blends back to
        // its cycle: that one is nobody's.
        assert_eq!(holder_of(Some(3), None, Some(3)), Holder::Nobody);
        assert_eq!(holder_of(Some(5), None, Some(3)), Holder::Other);
    }
}
