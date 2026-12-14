//! What the weather should do next: pure logic, no game calls, so every rule is tested on the host.
//!
//! Two parts, both optional:
//!
//! * [`Seasons`]: the game's own weather picks each day from the active season (winter, spring,
//!   summer, autumn, each with Rockstar's authored day patterns). On 1.0.2.1 the story never moves
//!   the season on, and chapter 1 is a mostly clear winter. This hands the game a season, not tied
//!   to the chapter: a new one every few in-game days, never the same twice in a row.
//! * [`Engine`]: weather of its own on top, in free roam: a weather graph (fair -> clouds ->
//!   overcast -> showers -> rain -> thunder -> storm, and back) with a hold time and a blend for each
//!   change, its spread set by [`Variance`]. During story missions (and loading / faded screens) it
//!   lets go, so the mission's own weather plays; it takes over again a little after.
//!
//! The weather graph and its weights follow the VIper community Weather Fix's former v0.1 model
//! (GPL-3.0-or-later), retuned for more variance; the season table is the one the game's own season
//! script uses (found by the PS5 VI-Patch "Weather fix" authors: ZiZc3, TaPiOn-, idarius).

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
    pub const HAIL: u32 = 0x75A9_E268;
    pub const SANDSTORM: u32 = 0xB17F_6111;
}

/// The weathers the engine moves between.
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
    Hurricane,
}

impl Kind {
    pub const ALL: [Kind; 13] = [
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
            Kind::Hurricane => "Hurricane",
        }
    }

    pub fn parse(s: &str) -> Option<Kind> {
        let t: String = s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        Kind::ALL.iter().copied().find(|k| {
            let n: String = k.name().chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
            n == t
        })
    }

    pub const fn is_fair(self) -> bool {
        matches!(self, Kind::Sunny | Kind::Clear)
    }

    pub const fn is_wet(self) -> bool {
        matches!(
            self,
            Kind::Drizzle | Kind::Shower | Kind::Rain | Kind::Thunder | Kind::Thunderstorm | Kind::Hurricane
        )
    }

    pub const fn is_stormy(self) -> bool {
        matches!(self, Kind::Thunder | Kind::Thunderstorm | Kind::Hurricane)
    }
}

/// A name for any weather hash the game reports.
pub fn hash_name(h: u32) -> &'static str {
    match Kind::from_hash(h) {
        Some(k) => k.name(),
        None => match h {
            hash::HAIL => "Hail",
            hash::SANDSTORM => "Sandstorm",
            0 => "none",
            _ => "other",
        },
    }
}

/// How much the weather moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variance {
    /// Close to a real Florida winter: long fair spells, the odd shower.
    Low,
    /// Changes every 10 to 20 minutes, rain now and then, a storm once in a while.
    Medium,
    /// Changes every 5 to 12 minutes, rain and storms often.
    High,
    /// Changes every 2 to 6 minutes, can jump straight to anything, storms a lot.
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

    /// Real milliseconds a weather is held before the next change (min, max).
    pub const fn hold_ms(self) -> (u64, u64) {
        const MIN: u64 = 60_000;
        match self {
            Variance::Low => (20 * MIN, 40 * MIN),
            Variance::Medium => (10 * MIN, 20 * MIN),
            Variance::High => (5 * MIN, 12 * MIN),
            Variance::Extreme => (2 * MIN, 6 * MIN),
        }
    }

    /// Real milliseconds a change blends over (min, max).
    pub const fn blend_ms(self) -> (u64, u64) {
        match self {
            Variance::Low => (90_000, 150_000),
            Variance::Medium => (60_000, 120_000),
            Variance::High => (45_000, 90_000),
            Variance::Extreme => (25_000, 60_000),
        }
    }

    /// Weight multipliers in tenths: (wet and stormy, fair).
    const fn bias(self) -> (u32, u32) {
        match self {
            Variance::Low => (6, 14),
            Variance::Medium => (10, 10),
            Variance::High => (16, 6),
            Variance::Extreme => (22, 4),
        }
    }

    /// Fair weathers in a row before the next change has to bring clouds.
    const fn max_fair_run(self) -> u8 {
        match self {
            Variance::Low => 3,
            Variance::Medium => 2,
            Variance::High | Variance::Extreme => 1,
        }
    }

    /// Percent chance a change ignores the graph and jumps to any weather.
    const fn jump_percent(self) -> u32 {
        match self {
            Variance::Extreme => 25,
            Variance::High => 5,
            _ => 0,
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
}

/// Night and dawn (22:00 to 07:59): mist and fog can form.
pub const fn foggy_hour(hour: u32) -> bool {
    hour >= 22 || hour <= 7
}

/// The neighbours of `from` in the weather graph and their weights, before the variance bias.
/// A change goes to a neighbour: fair weather builds through clouds before it rains, storms
/// break up through rain and overcast.
fn neighbours(from: Kind, hour: u32) -> [(Kind, u32); 6] {
    use Kind::*;
    let fog = foggy_hour(hour);
    let f = |w: u32| if fog { w } else { 0 };
    match from {
        Sunny => [(Clear, 22), (Clouds, 58), (Misty, f(12)), (Sunny, 8), (Overcast, 6), (Fog, 0)],
        Clear => [(Sunny, 20), (Clouds, 56), (Misty, f(16)), (Clear, 8), (Overcast, 6), (Fog, 0)],
        Misty => [(Fog, f(30)), (Clouds, 35), (Clear, 25), (Sunny, 10), (Overcast, 10), (Drizzle, 6)],
        Fog => [(Misty, 42), (Clouds, 28), (Overcast, 18), (Clear, 12), (Drizzle, 6), (Sunny, 0)],
        Clouds => [(Overcast, 38), (Sunny, 26), (Clear, 18), (Drizzle, 12), (Misty, f(6)), (Shower, 8)],
        Overcast => [(DarkOvercast, 26), (Drizzle, 24), (Shower, 18), (Clouds, 26), (Fog, f(6)), (Rain, 8)],
        DarkOvercast => [(Rain, 32), (Shower, 24), (Drizzle, 16), (Thunder, 14), (Overcast, 14), (Thunderstorm, 6)],
        Drizzle => [(Overcast, 32), (Shower, 28), (Rain, 20), (Clouds, 20), (DarkOvercast, 8), (Thunder, 0)],
        Shower => [(Rain, 30), (Overcast, 28), (Drizzle, 18), (Clouds, 16), (Thunder, 8), (DarkOvercast, 6)],
        Rain => [(Shower, 28), (Thunder, 24), (Thunderstorm, 16), (DarkOvercast, 18), (Overcast, 14), (Drizzle, 8)],
        Thunder => [(Thunderstorm, 34), (Rain, 30), (DarkOvercast, 20), (Shower, 16), (Overcast, 6), (Hurricane, 0)],
        Thunderstorm => [(Rain, 42), (Thunder, 26), (DarkOvercast, 24), (Hurricane, 8), (Shower, 6), (Overcast, 0)],
        Hurricane => [(Thunderstorm, 50), (Rain, 32), (DarkOvercast, 18), (Thunder, 0), (Shower, 0), (Overcast, 0)],
    }
}

/// Settings the engine needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub variance: Variance,
    /// Hurricanes allowed at all.
    pub hurricanes: bool,
    /// Development: quick changes (holds of 40 to 80 s, blends of 10 to 15 s).
    pub fast: bool,
}

impl Tuning {
    pub fn hold_ms(&self) -> (u64, u64) {
        if self.fast { (40_000, 80_000) } else { self.variance.hold_ms() }
    }

    pub fn blend_ms(&self) -> (u64, u64) {
        if self.fast { (10_000, 15_000) } else { self.variance.blend_ms() }
    }
}

/// The weights of each next weather from `from`, after the variance bias and the rules. Kinds not
/// in `available` get none.
pub fn weights(from: Kind, hour: u32, fair_run: u8, t: &Tuning, available: &[Kind]) -> Vec<(Kind, u32)> {
    let (wet, fair) = t.variance.bias();
    let mut out: Vec<(Kind, u32)> = Vec::with_capacity(6);
    for (k, w) in neighbours(from, hour) {
        if w == 0 || !available.contains(&k) {
            continue;
        }
        if k == Kind::Hurricane && (!t.hurricanes || matches!(t.variance, Variance::Low | Variance::Medium)) {
            continue;
        }
        let w = if k.is_wet() || matches!(k, Kind::DarkOvercast | Kind::Overcast) {
            w * wet / 10
        } else if k.is_fair() {
            w * fair / 10
        } else {
            w
        };
        if w == 0 {
            continue;
        }
        match out.iter_mut().find(|(o, _)| *o == k) {
            Some(e) => e.1 += w,
            None => out.push((k, w)),
        }
    }
    // A fair spell long enough: the next change brings clouds (or mist at night).
    if from.is_fair() && fair_run >= t.variance.max_fair_run() {
        out.retain(|(k, _)| !k.is_fair());
    }
    if out.is_empty() {
        let fallback = [Kind::Clouds, Kind::Overcast, Kind::Sunny];
        if let Some(k) = fallback.iter().copied().find(|k| available.contains(k) && *k != from) {
            out.push((k, 1));
        }
    }
    out
}

/// The next weather after `from`.
pub fn pick_next(from: Kind, hour: u32, fair_run: u8, t: &Tuning, available: &[Kind], rng: &mut Rng) -> Kind {
    // Now and then (more variance, more often) anything at all, the same weather excepted.
    let jump = t.variance.jump_percent();
    if jump > 0 && rng.below(100) < jump as u64 {
        // Weighted towards wet and stormy weather: a jump is the dramatic kind of change.
        let w = |k: Kind| -> u64 {
            if k.is_wet() { 3 } else if matches!(k, Kind::Overcast | Kind::DarkOvercast | Kind::Fog) { 2 } else { 1 }
        };
        let pool: Vec<Kind> = available
            .iter()
            .copied()
            .filter(|&k| k != from && (k != Kind::Hurricane || (t.hurricanes && t.variance == Variance::Extreme)))
            .collect();
        let total: u64 = pool.iter().map(|&k| w(k)).sum();
        if total > 0 {
            let mut roll = rng.below(total);
            for &k in &pool {
                if roll < w(k) {
                    return k;
                }
                roll -= w(k);
            }
        }
    }
    let table = weights(from, hour, fair_run, t, available);
    let total: u64 = table.iter().map(|&(_, w)| w as u64).sum();
    if total == 0 {
        return from;
    }
    let mut roll = rng.below(total);
    for (k, w) in &table {
        if roll < *w as u64 {
            return *k;
        }
        roll -= *w as u64;
    }
    table[table.len() - 1].0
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
    /// Can't be told (the holder couldn't be read).
    Unknown,
}

/// One look at the game, each tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The game timer in ms (stops while the game is paused).
    pub now_ms: u64,
    /// A story mission runs: the game (the mission) owns the weather.
    pub busy: bool,
    /// The screen is loading, faded out or switching characters: wait without changing anything.
    pub quiet: bool,
    /// The weather the game shows: from, to, how far (0 to 1).
    pub from: u32,
    pub to: u32,
    pub blend: f32,
    pub holder: Holder,
    /// Game clock hour.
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
    /// Show `t` of the way from `from` to `to` (a blend the engine drives, a step each tick).
    Step { from: u32, to: Kind, t: f32 },
    /// The blend reached `to`: hold it.
    Hold(Kind),
    /// Let go: the game's own weather (or the mission's) again.
    Release,
}

/// A blend the engine drives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blend {
    pub from: u32,
    pub to: Kind,
    pub start_ms: u64,
    pub len_ms: u64,
}

/// Why the engine is not changing the weather.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idle {
    Running,
    /// A mission or loading screen owns the weather.
    Busy,
    /// Waiting a moment after one ended.
    Settling,
    /// Switched off (setting or the development key).
    Off,
}

/// After a mission or a load, this long before the engine takes the weather again.
pub const SETTLE_MS: u64 = 20_000;
/// The first change after the game is up: this long in development, else a random wait up to
/// [`FIRST_CHANGE_MAX_MS`].
pub const FIRST_CHANGE_FAST_MS: u64 = 8_000;
pub const FIRST_CHANGE_MAX_MS: u64 = 90_000;

/// The weather engine's state.
#[derive(Clone, Debug)]
pub struct Engine {
    pub tuning: Tuning,
    pub rng: Rng,
    pub available: Vec<Kind>,
    pub on: bool,
    pub idle: Idle,
    /// The weather it held last (what it believes it shows).
    pub held: Option<Kind>,
    pub blend: Option<Blend>,
    pub next_change_ms: Option<u64>,
    settle_until: Option<u64>,
    pub fair_run: u8,
    pub changes: u32,
    /// The last weather it chose (even before holding it), for the log.
    pub last_pick: Option<Kind>,
}

impl Engine {
    pub fn new(tuning: Tuning, seed: u64, available: Vec<Kind>) -> Self {
        Engine {
            tuning,
            rng: Rng::new(seed),
            available,
            on: true,
            idle: Idle::Running,
            held: None,
            blend: None,
            next_change_ms: None,
            settle_until: None,
            fair_run: 0,
            changes: 0,
            last_pick: None,
        }
    }

    /// Ms until the next change, if one is planned.
    pub fn next_in(&self, now_ms: u64) -> Option<u64> {
        self.next_change_ms.map(|t| t.saturating_sub(now_ms))
    }

    fn first_wait(&mut self) -> u64 {
        if self.tuning.fast { FIRST_CHANGE_FAST_MS } else { self.rng.between(20_000, FIRST_CHANGE_MAX_MS) }
    }

    /// Lets go of the weather if it is ours: the action to take.
    fn let_go(&mut self, l: &Look) -> Act {
        let ours = self.held.is_some() || self.blend.is_some();
        self.held = None;
        self.blend = None;
        if ours && matches!(l.holder, Holder::Us | Holder::Unknown) { Act::Release } else { Act::Nothing }
    }

    /// Switches the engine off (it lets go) or on again.
    pub fn set_on(&mut self, on: bool, l: &Look) -> Act {
        self.on = on;
        if on {
            self.idle = Idle::Running;
            self.next_change_ms = Some(l.now_ms + 2_000);
            Act::Nothing
        } else {
            self.idle = Idle::Off;
            self.next_change_ms = None;
            self.let_go(l)
        }
    }

    /// Changes now (development), to `to` if given, else the next pick.
    pub fn change_now(&mut self, l: &Look, to: Option<Kind>) -> Act {
        if !self.on || l.busy || l.quiet {
            return Act::Nothing;
        }
        self.idle = Idle::Running;
        self.settle_until = None;
        self.start_blend(l, to)
    }

    fn start_blend(&mut self, l: &Look, to: Option<Kind>) -> Act {
        let from_kind = self.held.or_else(|| Kind::from_hash(l.shown())).unwrap_or(Kind::Sunny);
        let to = to.unwrap_or_else(|| {
            pick_next(from_kind, l.hour, self.fair_run, &self.tuning, &self.available, &mut self.rng)
        });
        let (lo, hi) = self.tuning.blend_ms();
        let len = self.rng.between(lo, hi);
        // From what is on screen: the held weather, else what the game shows.
        let from = self.held.map(Kind::hash).unwrap_or_else(|| l.shown());
        self.blend = Some(Blend { from, to, start_ms: l.now_ms, len_ms: len.max(1) });
        self.next_change_ms = None;
        self.last_pick = Some(to);
        self.fair_run = if to.is_fair() { self.fair_run.saturating_add(1) } else { 0 };
        Act::Step { from, to, t: 0.0 }
    }

    /// One tick.
    pub fn tick(&mut self, l: &Look) -> Act {
        if !self.on {
            self.idle = Idle::Off;
            return Act::Nothing;
        }
        if l.busy {
            self.idle = Idle::Busy;
            self.settle_until = None;
            self.next_change_ms = None;
            return self.let_go(l);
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
            self.next_change_ms = Some(l.now_ms + 1_000);
        }
        if l.quiet {
            return Act::Nothing;
        }
        self.idle = Idle::Running;

        if let Some(b) = self.blend {
            let t = (l.now_ms.saturating_sub(b.start_ms)) as f32 / b.len_ms as f32;
            if t >= 1.0 {
                self.blend = None;
                self.held = Some(b.to);
                self.changes += 1;
                let (lo, hi) = self.tuning.hold_ms();
                self.next_change_ms = Some(l.now_ms + self.rng.between(lo, hi));
                return Act::Hold(b.to);
            }
            return Act::Step { from: b.from, to: b.to, t: t.clamp(0.0, 1.0) };
        }

        // Our hold is gone (a load, or something else set the weather): start over from what shows.
        if self.held.is_some() && matches!(l.holder, Holder::Nobody | Holder::Other) {
            self.held = None;
            self.next_change_ms = Some(l.now_ms + 3_000);
        }

        match self.next_change_ms {
            None => {
                let wait = self.first_wait();
                self.next_change_ms = Some(l.now_ms + wait);
                Act::Nothing
            }
            Some(at) if l.now_ms >= at => self.start_blend(l, None),
            Some(_) => Act::Nothing,
        }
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

/// The game's own (season, cycle) pairs: the ones its season script picks for chapters 1 to 5.
pub const SEASONS: [Season; 5] = [
    Season { season: WINTER, cycle: 0xD74C_17E3, name: "Winter" },
    Season { season: SPRING, cycle: 0x011C_FBC6, name: "Spring (early)" },
    Season { season: SPRING, cycle: 0x6F9D_6D8A, name: "Spring (late)" },
    Season { season: SUMMER, cycle: 0xE402_EEEA, name: "Summer" },
    Season { season: AUTUMN, cycle: 0xB0F3_4E0C, name: "Autumn" },
];

pub fn season_name(season: u32, cycle: u32) -> &'static str {
    if let Some(s) = SEASONS.iter().find(|s| s.season == season && s.cycle == cycle) {
        return s.name;
    }
    match season {
        WINTER => "Winter (other cycle)",
        SPRING => "Spring (other cycle)",
        SUMMER => "Summer (other cycle)",
        AUTUMN => "Autumn (other cycle)",
        0 => "not loaded",
        _ => "unknown",
    }
}

/// Days counted from the game's date (31-day months are enough to see a new day).
pub fn day_number(year: u32, month: u32, day: u32) -> i64 {
    (year as i64 * 12 + month as i64) * 31 + day as i64
}

/// One look for the seasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeasonLook {
    pub now_ms: u64,
    pub busy: bool,
    /// The game's season and cycle (0 while its weather data is not loaded).
    pub season: u32,
    pub cycle: u32,
    pub day: i64,
}

/// Hands the game a new season every few days.
#[derive(Clone, Debug)]
pub struct Seasons {
    pub on: bool,
    /// In-game days between changes (1 = every day).
    pub every_days: u32,
    /// Development: every this many real ms instead of days (0 = days).
    pub every_ms: u64,
    pub variance: Variance,
    rng: Rng,
    loaded: bool,
    last_day: Option<i64>,
    last_ms: u64,
    pending: bool,
    pub asked: Option<Season>,
    misses: u8,
}

/// Times the game may refuse a season before the planner stops asking until the next change.
pub const SEASON_MISSES: u8 = 5;

impl Seasons {
    pub fn new(on: bool, every_days: u32, every_ms: u64, variance: Variance, seed: u64) -> Self {
        Seasons {
            on,
            every_days: every_days.max(1),
            every_ms,
            variance,
            rng: Rng::new(seed ^ 0x5EA5_0115),
            loaded: false,
            last_day: None,
            last_ms: 0,
            pending: false,
            asked: None,
            misses: 0,
        }
    }

    /// A season other than the current one; stormier seasons weigh more with more variance.
    pub fn pick(&mut self, season: u32, cycle: u32) -> Season {
        let weight = |s: &Season| -> u64 {
            let wet = matches!(s.season, SUMMER | AUTUMN);
            match self.variance {
                Variance::Low => 3,
                Variance::Medium => if wet { 4 } else { 3 },
                Variance::High => if wet { 6 } else { 3 },
                Variance::Extreme => if wet { 8 } else { 2 },
            }
        };
        let pool: Vec<Season> = SEASONS.iter().copied().filter(|s| !(s.season == season && s.cycle == cycle)).collect();
        let total: u64 = pool.iter().map(weight).sum();
        let mut roll = self.rng.below(total);
        for s in &pool {
            if roll < weight(s) {
                return *s;
            }
            roll -= weight(s);
        }
        pool[pool.len() - 1]
    }

    /// Ask for a change now (development).
    pub fn force(&mut self) {
        self.pending = true;
        self.misses = 0;
    }

    /// One look: the season to ask the game for, if any.
    pub fn tick(&mut self, l: &SeasonLook) -> Option<Season> {
        if !self.on {
            return None;
        }
        if l.season == 0 || l.cycle == 0 {
            // Weather data not loaded (start, or a save loading): the next loaded look is fresh.
            self.loaded = false;
            return None;
        }
        if !self.loaded {
            self.loaded = true;
            self.pending = true;
            self.misses = 0;
        }
        let due = if self.every_ms > 0 {
            l.now_ms.saturating_sub(self.last_ms) >= self.every_ms
        } else {
            match self.last_day {
                Some(d) => l.day < d || l.day - d >= self.every_days as i64,
                None => false,
            }
        };
        if due {
            self.pending = true;
            self.misses = 0;
        }
        if !self.pending || l.busy {
            return None;
        }
        let s = self.pick(l.season, l.cycle);
        self.asked = Some(s);
        Some(s)
    }

    /// What the game reports after an ask: whether it took it.
    pub fn after(&mut self, l: &SeasonLook, asked: Season, season: u32, cycle: u32) -> bool {
        let took = season == asked.season && cycle == asked.cycle;
        if took {
            self.pending = false;
            self.misses = 0;
            self.last_day = Some(l.day);
            self.last_ms = l.now_ms;
        } else {
            self.misses += 1;
            if self.misses >= SEASON_MISSES {
                self.pending = false;
                self.last_day = Some(l.day);
                self.last_ms = l.now_ms;
            }
        }
        took
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tuning(v: Variance) -> Tuning {
        Tuning { variance: v, hurricanes: true, fast: false }
    }

    fn look(now: u64, busy: bool, holder: Holder) -> Look {
        Look { now_ms: now, busy, quiet: false, from: hash::SUNNY, to: hash::SUNNY, blend: 0.0, holder, hour: 12 }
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
    fn every_kind_round_trips() {
        for k in Kind::ALL {
            assert_eq!(Kind::from_hash(k.hash()), Some(k));
            assert_eq!(Kind::parse(k.name()), Some(k));
        }
        assert_eq!(Kind::parse("dark_overcast"), Some(Kind::DarkOvercast));
        assert_eq!(Kind::parse("THUNDERSTORM"), Some(Kind::Thunderstorm));
    }

    #[test]
    fn fair_weather_builds_through_clouds() {
        let t = tuning(Variance::Medium);
        for from in [Kind::Sunny, Kind::Clear] {
            let w = weights(from, 12, 0, &t, &Kind::ALL);
            for (k, _) in &w {
                assert!(!matches!(k, Kind::Rain | Kind::Thunder | Kind::Thunderstorm | Kind::Hurricane), "{from:?} -> {k:?}");
            }
        }
    }

    #[test]
    fn a_long_fair_spell_ends() {
        let t = tuning(Variance::High);
        let w = weights(Kind::Sunny, 12, 1, &t, &Kind::ALL);
        assert!(w.iter().all(|(k, _)| !k.is_fair()));
        assert!(!w.is_empty());
    }

    #[test]
    fn no_fog_by_day() {
        let t = tuning(Variance::Medium);
        let w = weights(Kind::Misty, 13, 0, &t, &Kind::ALL);
        assert!(w.iter().all(|(k, _)| *k != Kind::Fog));
        let w = weights(Kind::Misty, 5, 0, &t, &Kind::ALL);
        assert!(w.iter().any(|(k, _)| *k == Kind::Fog));
    }

    #[test]
    fn hurricanes_only_when_allowed() {
        let mut t = tuning(Variance::High);
        assert!(weights(Kind::Thunderstorm, 12, 0, &t, &Kind::ALL).iter().any(|(k, _)| *k == Kind::Hurricane));
        t.hurricanes = false;
        assert!(weights(Kind::Thunderstorm, 12, 0, &t, &Kind::ALL).iter().all(|(k, _)| *k != Kind::Hurricane));
        let t = tuning(Variance::Medium);
        assert!(weights(Kind::Thunderstorm, 12, 0, &t, &Kind::ALL).iter().all(|(k, _)| *k != Kind::Hurricane));
    }

    #[test]
    fn only_available_weathers_are_picked() {
        let t = tuning(Variance::Extreme);
        let avail = [Kind::Sunny, Kind::Clouds, Kind::Rain];
        let mut rng = Rng::new(7);
        let mut from = Kind::Sunny;
        for _ in 0..2000 {
            from = pick_next(from, 12, 0, &t, &avail, &mut rng);
            assert!(avail.contains(&from), "{from:?}");
        }
    }

    /// Share of wet weather over a long run, for a variance.
    fn wet_share(v: Variance) -> f64 {
        let t = tuning(v);
        let mut rng = Rng::new(42);
        let (mut from, mut fair_run, mut wet) = (Kind::Sunny, 0u8, 0u32);
        let n = 20_000;
        for i in 0..n {
            let next = pick_next(from, (i % 24) as u32, fair_run, &t, &Kind::ALL, &mut rng);
            fair_run = if next.is_fair() { fair_run.saturating_add(1) } else { 0 };
            if next.is_wet() {
                wet += 1;
            }
            from = next;
        }
        wet as f64 / n as f64
    }

    #[test]
    fn more_variance_means_more_rain() {
        let (lo, med, hi, ex) =
            (wet_share(Variance::Low), wet_share(Variance::Medium), wet_share(Variance::High), wet_share(Variance::Extreme));
        assert!(lo < med && med < hi && hi < ex, "{lo} {med} {hi} {ex}");
        assert!(hi > 0.35, "high variance rains a lot: {hi}");
        assert!(lo > 0.05, "even low variance rains sometimes: {lo}");
    }

    #[test]
    fn every_weather_shows_up_at_high_variance() {
        let t = tuning(Variance::High);
        let mut rng = Rng::new(3);
        let mut seen = std::collections::HashSet::new();
        let (mut from, mut fair_run) = (Kind::Sunny, 0u8);
        for i in 0..50_000 {
            from = pick_next(from, (i % 24) as u32, fair_run, &t, &Kind::ALL, &mut rng);
            fair_run = if from.is_fair() { fair_run.saturating_add(1) } else { 0 };
            seen.insert(from);
        }
        assert_eq!(seen.len(), Kind::ALL.len(), "{seen:?}");
    }

    #[test]
    fn the_engine_waits_blends_holds_and_waits_again() {
        let mut e = Engine::new(tuning(Variance::High), 1, Kind::ALL.to_vec());
        assert_eq!(e.tick(&look(0, false, Holder::Nobody)), Act::Nothing);
        let first = e.next_change_ms.unwrap();
        assert!((20_000..=FIRST_CHANGE_MAX_MS).contains(&first));
        assert_eq!(e.tick(&look(first - 1, false, Holder::Nobody)), Act::Nothing);
        let to = match e.tick(&look(first, false, Holder::Nobody)) {
            Act::Step { from, to, t } => {
                assert_eq!(from, hash::SUNNY);
                assert_eq!(t, 0.0);
                to
            }
            a => panic!("{a:?}"),
        };
        let len = e.blend.unwrap().len_ms;
        match e.tick(&look(first + len / 2, false, Holder::Nobody)) {
            Act::Step { t, .. } => assert!((t - 0.5).abs() < 0.01),
            a => panic!("{a:?}"),
        }
        assert_eq!(e.tick(&look(first + len, false, Holder::Nobody)), Act::Hold(to));
        let next = e.next_change_ms.unwrap() - (first + len);
        let (lo, hi) = Variance::High.hold_ms();
        assert!((lo..=hi).contains(&next));
        // Held: nothing until the next change.
        assert_eq!(e.tick(&look(first + len + 1000, false, Holder::Us)), Act::Nothing);
        // The next blend starts from the held weather.
        match e.tick(&look(first + len + next, false, Holder::Us)) {
            Act::Step { from, .. } => assert_eq!(from, to.hash()),
            a => panic!("{a:?}"),
        }
    }

    #[test]
    fn a_mission_takes_the_weather_and_gives_it_back() {
        let mut e = Engine::new(tuning(Variance::High), 2, Kind::ALL.to_vec());
        e.tick(&look(0, false, Holder::Nobody));
        let at = e.next_change_ms.unwrap();
        e.tick(&look(at, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        assert!(matches!(e.tick(&look(at + len, false, Holder::Nobody)), Act::Hold(_)));
        // A mission starts: let go of ours.
        assert_eq!(e.tick(&look(at + len + 10, true, Holder::Us)), Act::Release);
        assert_eq!(e.idle, Idle::Busy);
        // Still in it: nothing more (the mission's weather is not ours to release).
        assert_eq!(e.tick(&look(at + len + 20, true, Holder::Other)), Act::Nothing);
        // Over: settle first.
        let end = at + len + 100_000;
        assert_eq!(e.tick(&look(end, false, Holder::Other)), Act::Nothing);
        assert_eq!(e.idle, Idle::Settling);
        assert_eq!(e.tick(&look(end + SETTLE_MS - 1, false, Holder::Other)), Act::Nothing);
        // Then back to work soon after.
        assert_eq!(e.tick(&look(end + SETTLE_MS, false, Holder::Other)), Act::Nothing);
        assert_eq!(e.idle, Idle::Running);
        assert!(matches!(e.tick(&look(end + SETTLE_MS + 1_000, false, Holder::Other)), Act::Step { .. }));
    }

    #[test]
    fn a_mission_mid_blend_releases_too() {
        let mut e = Engine::new(tuning(Variance::Medium), 4, Kind::ALL.to_vec());
        e.tick(&look(0, false, Holder::Nobody));
        let at = e.next_change_ms.unwrap();
        assert!(matches!(e.tick(&look(at, false, Holder::Nobody)), Act::Step { .. }));
        // Nothing held yet: nothing of ours to let go of; the blend just stops.
        assert_eq!(e.tick(&look(at + 10, true, Holder::Nobody)), Act::Nothing);
        assert!(e.blend.is_none() && e.held.is_none());
        // A blend away from a weather we held: that hold is let go.
        let mut e = Engine::new(tuning(Variance::Medium), 4, Kind::ALL.to_vec());
        e.change_now(&look(0, false, Holder::Nobody), Some(Kind::Rain));
        assert_eq!(e.tick(&look(200_000, false, Holder::Nobody)), Act::Hold(Kind::Rain));
        e.change_now(&look(200_010, false, Holder::Us), Some(Kind::Sunny));
        assert_eq!(e.tick(&look(200_020, true, Holder::Us)), Act::Release);
    }

    #[test]
    fn someone_elses_hold_is_never_released() {
        let mut e = Engine::new(tuning(Variance::Medium), 5, Kind::ALL.to_vec());
        e.tick(&look(0, false, Holder::Nobody));
        let at = e.next_change_ms.unwrap();
        e.tick(&look(at, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        e.tick(&look(at + len, false, Holder::Nobody));
        // A mission already replaced the held weather when it was seen: leave it be.
        assert_eq!(e.tick(&look(at + len + 5, true, Holder::Other)), Act::Nothing);
    }

    #[test]
    fn a_load_that_drops_the_hold_starts_over() {
        let mut e = Engine::new(tuning(Variance::High), 6, Kind::ALL.to_vec());
        e.tick(&look(0, false, Holder::Nobody));
        let at = e.next_change_ms.unwrap();
        e.tick(&look(at, false, Holder::Nobody));
        let len = e.blend.unwrap().len_ms;
        e.tick(&look(at + len, false, Holder::Nobody));
        assert!(e.held.is_some());
        // The hold is gone without a mission (a save loaded): soon a new change.
        assert_eq!(e.tick(&look(at + len + 50, false, Holder::Nobody)), Act::Nothing);
        assert!(e.held.is_none());
        assert_eq!(e.next_change_ms, Some(at + len + 50 + 3_000));
    }

    #[test]
    fn switching_off_lets_go_and_on_starts_soon() {
        let mut e = Engine::new(tuning(Variance::High), 8, Kind::ALL.to_vec());
        e.tick(&look(0, false, Holder::Nobody));
        e.change_now(&look(10, false, Holder::Nobody), Some(Kind::Rain));
        e.tick(&look(10 + 200_000, false, Holder::Nobody));
        assert_eq!(e.held, Some(Kind::Rain));
        assert_eq!(e.set_on(false, &look(300_000, false, Holder::Us)), Act::Release);
        assert_eq!(e.tick(&look(400_000, false, Holder::Nobody)), Act::Nothing);
        assert_eq!(e.set_on(true, &look(500_000, false, Holder::Nobody)), Act::Nothing);
        assert!(matches!(e.tick(&look(502_000, false, Holder::Nobody)), Act::Step { .. }));
    }

    #[test]
    fn change_now_goes_where_asked() {
        let mut e = Engine::new(tuning(Variance::Low), 9, Kind::ALL.to_vec());
        match e.change_now(&look(5, false, Holder::Nobody), Some(Kind::Thunderstorm)) {
            Act::Step { to, .. } => assert_eq!(to, Kind::Thunderstorm),
            a => panic!("{a:?}"),
        }
        // Not during a mission.
        let mut e = Engine::new(tuning(Variance::Low), 9, Kind::ALL.to_vec());
        assert_eq!(e.change_now(&look(5, true, Holder::Nobody), Some(Kind::Rain)), Act::Nothing);
    }

    #[test]
    fn a_fade_or_load_waits_without_letting_go() {
        let mut e = Engine::new(tuning(Variance::High), 12, Kind::ALL.to_vec());
        e.change_now(&look(0, false, Holder::Nobody), Some(Kind::Rain));
        let mut q = look(5_000, false, Holder::Nobody);
        q.quiet = true;
        assert_eq!(e.tick(&q), Act::Nothing);
        assert!(e.blend.is_some(), "the blend is kept");
        assert!(matches!(e.tick(&look(6_000, false, Holder::Nobody)), Act::Step { .. }));
    }

    #[test]
    fn fast_mode_changes_quickly() {
        let t = Tuning { variance: Variance::Low, hurricanes: true, fast: true };
        let mut e = Engine::new(t, 10, Kind::ALL.to_vec());
        e.tick(&look(0, false, Holder::Nobody));
        assert_eq!(e.next_change_ms, Some(FIRST_CHANGE_FAST_MS));
        e.tick(&look(FIRST_CHANGE_FAST_MS, false, Holder::Nobody));
        assert!(e.blend.unwrap().len_ms <= 15_000);
    }

    fn sl(now: u64, busy: bool, season: u32, cycle: u32, day: i64) -> SeasonLook {
        SeasonLook { now_ms: now, busy, season, cycle, day }
    }

    #[test]
    fn a_season_is_asked_once_loaded_and_never_the_same() {
        let mut s = Seasons::new(true, 1, 0, Variance::High, 1);
        assert_eq!(s.tick(&sl(0, false, 0, 0, 10)), None);
        let w = SEASONS[0];
        let a = s.tick(&sl(10, false, w.season, w.cycle, 10)).expect("asks");
        assert_ne!((a.season, a.cycle), (w.season, w.cycle));
        assert!(s.after(&sl(10, false, w.season, w.cycle, 10), a, a.season, a.cycle));
        assert_eq!(s.tick(&sl(20, false, a.season, a.cycle, 10)), None);
    }

    #[test]
    fn a_new_day_brings_a_new_season() {
        let mut s = Seasons::new(true, 1, 0, Variance::Medium, 2);
        let w = SEASONS[0];
        let a = s.tick(&sl(0, false, w.season, w.cycle, 100)).unwrap();
        s.after(&sl(0, false, w.season, w.cycle, 100), a, a.season, a.cycle);
        assert_eq!(s.tick(&sl(1, false, a.season, a.cycle, 100)), None);
        let b = s.tick(&sl(2, false, a.season, a.cycle, 101)).expect("next day");
        assert_ne!((b.season, b.cycle), (a.season, a.cycle));
    }

    #[test]
    fn every_few_days() {
        let mut s = Seasons::new(true, 3, 0, Variance::Medium, 3);
        let w = SEASONS[0];
        let a = s.tick(&sl(0, false, w.season, w.cycle, 100)).unwrap();
        s.after(&sl(0, false, w.season, w.cycle, 100), a, a.season, a.cycle);
        assert_eq!(s.tick(&sl(1, false, a.season, a.cycle, 101)), None);
        assert_eq!(s.tick(&sl(2, false, a.season, a.cycle, 102)), None);
        assert!(s.tick(&sl(3, false, a.season, a.cycle, 103)).is_some());
    }

    #[test]
    fn not_during_a_mission_but_right_after() {
        let mut s = Seasons::new(true, 1, 0, Variance::Medium, 4);
        let w = SEASONS[0];
        assert_eq!(s.tick(&sl(0, true, w.season, w.cycle, 100)), None);
        assert!(s.tick(&sl(1, false, w.season, w.cycle, 100)).is_some());
    }

    #[test]
    fn a_reload_asks_again() {
        let mut s = Seasons::new(true, 5, 0, Variance::Medium, 5);
        let w = SEASONS[0];
        let a = s.tick(&sl(0, false, w.season, w.cycle, 100)).unwrap();
        s.after(&sl(0, false, w.season, w.cycle, 100), a, a.season, a.cycle);
        // Unloaded, then the save's winter is back.
        assert_eq!(s.tick(&sl(5, false, 0, 0, 100)), None);
        assert!(s.tick(&sl(6, false, w.season, w.cycle, 100)).is_some());
    }

    #[test]
    fn refused_asks_stop() {
        let mut s = Seasons::new(true, 1, 0, Variance::Medium, 6);
        let w = SEASONS[0];
        for _ in 0..SEASON_MISSES {
            let a = s.tick(&sl(0, false, w.season, w.cycle, 100)).expect("asks");
            assert!(!s.after(&sl(0, false, w.season, w.cycle, 100), a, w.season, w.cycle));
        }
        assert_eq!(s.tick(&sl(1, false, w.season, w.cycle, 100)), None);
        assert!(s.tick(&sl(2, false, w.season, w.cycle, 101)).is_some(), "the next day tries again");
    }

    #[test]
    fn development_seasons_by_time() {
        let mut s = Seasons::new(true, 1, 60_000, Variance::Medium, 7);
        let w = SEASONS[0];
        let a = s.tick(&sl(1_000, false, w.season, w.cycle, 100)).unwrap();
        s.after(&sl(1_000, false, w.season, w.cycle, 100), a, a.season, a.cycle);
        assert_eq!(s.tick(&sl(60_999, false, a.season, a.cycle, 100)), None);
        assert!(s.tick(&sl(61_000, false, a.season, a.cycle, 100)).is_some());
    }

    #[test]
    fn stormy_seasons_weigh_more_with_variance() {
        let count = |v: Variance| {
            let mut s = Seasons::new(true, 1, 0, v, 11);
            (0..10_000).filter(|_| matches!(s.pick(0, 0).season, SUMMER | AUTUMN)).count()
        };
        assert!(count(Variance::Extreme) > count(Variance::Low));
    }
}
