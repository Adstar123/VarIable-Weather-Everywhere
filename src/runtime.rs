//! Each tick: look at the game, let the brain decide, do it.

use std::collections::HashMap;
use std::sync::Mutex;

use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use crate::brain::{self, Act, Holder, Kind, Look, SeasonLook};
use crate::config::Config;
use crate::game::{self, Natives, bool_arg, f32_arg, id, u32_arg};
use crate::{dlog, log};

/// The story-mission controller script: loaded while a story mission runs (VIper's finding).
const MISSION_CONTROLLER: u32 = 0xB63F_E7D7;
const MISSION_CHECK_MS: u64 = 500;
const SEASON_CHECK_MS: u64 = 1_000;
const DATA_CHECK_MS: u64 = 1_000;

pub struct Runtime {
    pub cfg: Config,
    pub n: Natives,
    pub eng: game::Engine,
    seed: u64,
    /// The dynamic weather can run in this build (set up once the game's weather data is loaded).
    pub weather_possible: bool,
    pub weather: Option<brain::Engine>,
    pub seasons: Option<brain::Seasons>,
    pub index: HashMap<Kind, i32>,
    data_ready: bool,
    last_data_check: u64,
    hold_by_engine: bool,
    clear_by_engine: bool,
    last_mission_check: u64,
    in_mission: bool,
    mission_known: bool,
    last_season_check: u64,
    last_status: u64,
    last_idle: Option<brain::Idle>,
    keys_down: [bool; 5],
    ticks: u64,
    first_tick_logged: bool,
    last_weather_logged: (u32, u32),
    bad_from_logged: bool,
    /// The last blend start checked against the game's types (checked once per blend).
    checked_from: Option<(u32, bool)>,
}

static RT: Mutex<Option<Runtime>> = Mutex::new(None);

impl Runtime {
    pub fn new(cfg: Config, n: Natives, eng: game::Engine, seed: u64) -> Runtime {
        Runtime {
            cfg,
            n,
            eng,
            seed,
            weather_possible: false,
            weather: None,
            seasons: None,
            index: HashMap::new(),
            data_ready: false,
            last_data_check: 0,
            hold_by_engine: false,
            clear_by_engine: false,
            last_mission_check: 0,
            in_mission: false,
            mission_known: false,
            last_season_check: 0,
            last_status: 0,
            last_idle: None,
            keys_down: [false; 5],
            ticks: 0,
            first_tick_logged: false,
            last_weather_logged: (0, 0),
            bad_from_logged: false,
            checked_from: None,
        }
    }

    /// What this build allows (before the game's data is loaded). `false`: nothing to do.
    pub fn prepare(&mut self) -> bool {
        let cfg = self.cfg.clone();
        self.hold_by_engine =
            self.eng.reset_forced_fn.is_some() && self.eng.set_now_persist_fn.is_some() && self.eng.index_fn.is_some();
        self.clear_by_engine = self.eng.clear_persist_fn.is_some();
        let can_step = self.n.has(id::SET_CURR_WEATHER_STATE) && self.n.has(id::GET_CURR_WEATHER_STATE);
        let can_hold = self.hold_by_engine || self.n.has(id::SET_WEATHER_TYPE);
        let can_clear = self.clear_by_engine || self.n.has(id::CLEAR_WEATHER_TYPE_PERSIST);
        // Without the index function a blend could hand the game a weather it lacks (its blend
        // stores the indices unchecked), so the dynamic weather needs it.
        let can_check = self.eng.index_fn.is_some();
        log!(
            "holding the weather: {}; letting go: {}; who holds it: {}; weathers checkable: {}",
            if self.n.has(id::SET_WEATHER_TYPE) { "script command" } else if can_hold { "engine" } else { "NOT POSSIBLE" },
            if self.n.has(id::CLEAR_WEATHER_TYPE_PERSIST) { "script command" } else if can_clear { "engine" } else { "NOT POSSIBLE" },
            if self.eng.persist.is_some() { "readable" } else { "not readable" },
            if can_check { "yes" } else { "no" }
        );
        if cfg.dynamic {
            self.weather_possible = can_step && can_hold && can_clear && can_check;
            if self.weather_possible {
                log!("dynamic weather: on, variance {} (starts once the game's weather is loaded)", cfg.variance.name());
            } else {
                log!("dynamic weather: OFF (a command or engine function it needs is missing in this build)");
            }
        } else {
            log!("dynamic weather: off (setting)");
        }

        if cfg.seasons {
            let ok = [id::GET_SEASON, id::GET_SEASON_CYCLE, id::SET_SEASON_AND_CYCLE, id::GET_CLOCK_DAY_OF_MONTH, id::GET_CLOCK_MONTH, id::GET_CLOCK_YEAR]
                .iter()
                .all(|&i| self.n.has(i));
            if ok {
                let every_ms = if cfg.dev { cfg.dev_season_seconds * 1000 } else { 0 };
                self.seasons = Some(brain::Seasons::new(true, cfg.season_days, every_ms, cfg.variance, self.seed));
                if every_ms > 0 {
                    log!("seasons: on, a new one every {} s (development)", cfg.dev_season_seconds);
                } else {
                    log!("seasons: on, a new one every {} in-game day(s)", cfg.season_days);
                }
            } else {
                log!("seasons: OFF (a season command is missing in this build)");
            }
        } else {
            log!("seasons: off (setting)");
        }
        if self.eng.threads.is_none() {
            log!("story missions can't be told apart in this build: the mod changes the weather in missions too");
        }
        self.weather_possible || self.seasons.is_some()
    }

    /// Once the game's weather data is loaded: which weathers it has; the dynamic weather starts.
    fn resolve_data(&mut self, now: u64) {
        if self.data_ready || now.wrapping_sub(self.last_data_check) < DATA_CHECK_MS && self.last_data_check != 0 {
            return;
        }
        self.last_data_check = now.max(1);
        let types = self.eng.weather_types();
        if types.is_empty() || self.eng.weather_index(Kind::Sunny.hash()).is_none() && self.eng.weather_index(Kind::Clear.hash()).is_none() {
            return; // not loaded yet
        }
        self.data_ready = true;
        let names: Vec<String> = types.iter().map(|&h| format!("{} ({h:#010x})", brain::hash_name(h))).collect();
        log!("the game's weather is loaded: {} types: {}", types.len(), names.join(", "));
        let table = self.eng.season_table();
        if !table.is_empty() {
            let list: Vec<String> = table
                .iter()
                .map(|(s, cycles)| {
                    format!(
                        "{} [{}]",
                        brain::season_name(*s, 0).split(' ').next().unwrap_or("?"),
                        cycles
                            .iter()
                            .map(|c| {
                                let known = brain::SEASONS.iter().any(|k| k.season == *s && k.cycle == *c);
                                format!("{c:#010x}{}", if known { "*" } else { "" })
                            })
                            .collect::<Vec<_>>()
                            .join(" ")
                    )
                })
                .collect();
            log!("the game's seasons and cycles (* = the story's own, the ones the mod uses): {}", list.join("; "));
            for k in brain::SEASONS {
                let there = table.iter().any(|(s, c)| *s == k.season && c.contains(&k.cycle));
                if !there {
                    log!("season pair {} ({:#010x}/{:#010x}) is not in this game's table", k.name, k.season, k.cycle);
                }
            }
        }
        let mut available = Vec::new();
        for k in Kind::ALL {
            if let Some(i) = self.eng.weather_index(k.hash()) {
                self.index.insert(k, i);
                available.push(k);
            }
        }
        let missing: Vec<&str> = Kind::ALL.iter().filter(|k| !available.contains(k)).map(|k| k.name()).collect();
        log!(
            "weathers the mod can use: {}{}",
            available.iter().map(|k| format!("{} (#{})", k.name(), self.index[k])).collect::<Vec<_>>().join(", "),
            if missing.is_empty() { String::new() } else { format!("; not in this game: {}", missing.join(", ")) }
        );
        if self.weather_possible {
            if available.len() >= 3 {
                let tuning = brain::Tuning {
                    variance: self.cfg.variance,
                    hurricanes: self.cfg.hurricanes,
                    fast: self.cfg.dev && self.cfg.dev_fast,
                };
                self.weather = Some(brain::Engine::new(tuning, self.seed, available));
                log!("dynamic weather: running{}", if tuning.fast { " (development: fast changes)" } else { "" });
            } else {
                log!("dynamic weather: OFF (fewer than three usable weathers)");
            }
        }
    }

    // --- Reading the game --------------------------------------------------------------------------

    fn now_ms(&mut self) -> u64 {
        // SAFETY: on the tick (a game script thread); no arguments.
        match unsafe { self.n.u32(id::GET_GAME_TIMER, &[]) } {
            Some(t) => t as u64,
            None => unsafe { GetTickCount64() },
        }
    }

    fn weather_state(&mut self) -> (u32, u32, f32) {
        let mut out = [0u64; 3];
        let p = out.as_mut_ptr() as u64;
        // SAFETY: three writable slots of ours (the command writes 4 bytes through each).
        let r = unsafe { self.n.call(id::GET_CURR_WEATHER_STATE, &[p, p + 8, p + 16]) };
        if r.is_none() {
            return (0, 0, 0.0);
        }
        (out[0] as u32, out[1] as u32, f32::from_bits(out[2] as u32))
    }

    fn hour(&mut self) -> u32 {
        // SAFETY: no arguments.
        unsafe { self.n.u32(id::GET_CLOCK_HOURS, &[]) }.unwrap_or(12).min(23)
    }

    fn quiet(&mut self) -> bool {
        // SAFETY: no arguments.
        unsafe {
            self.n.bool(id::IS_SCREEN_FADED_OUT).unwrap_or(false)
                || self.n.bool(id::GET_IS_LOADING_SCREEN_ACTIVE).unwrap_or(false)
                || self.n.bool(id::IS_PLAYER_SWITCH_IN_PROGRESS).unwrap_or(false)
        }
    }

    fn check_mission(&mut self, now: u64) {
        if now.wrapping_sub(self.last_mission_check) < MISSION_CHECK_MS && self.last_mission_check != 0 {
            return;
        }
        self.last_mission_check = now.max(1);
        let Some(scripts) = self.eng.running_scripts() else {
            if self.mission_known {
                log!("the script table stopped being readable: missions can't be told apart now");
            }
            self.mission_known = false;
            self.in_mission = false;
            return;
        };
        if !self.mission_known {
            log!("script table readable: {} scripts running", scripts.len());
        }
        self.mission_known = true;
        let m = scripts.contains(&MISSION_CONTROLLER);
        if m != self.in_mission {
            log!("{}", if m { "story mission started: the mission's weather plays" } else { "story mission over" });
        }
        self.in_mission = m;
    }

    fn holder(&self) -> Holder {
        let Some(p) = self.eng.persisting() else { return Holder::Unknown };
        if p < 0 {
            return Holder::Nobody;
        }
        let held = self.weather.as_ref().and_then(|w| w.held);
        match held.and_then(|k| self.index.get(&k)) {
            Some(&i) if i == p => Holder::Us,
            _ => Holder::Other,
        }
    }

    // --- Doing ----------------------------------------------------------------------------------------

    fn apply(&mut self, act: Act) {
        match act {
            Act::Nothing => {}
            Act::Step { from, to, t } => {
                // The game's blend stores both indices unchecked: only weathers it has.
                let from_ok = match self.checked_from {
                    Some((h, ok)) if h == from => ok,
                    _ => {
                        let ok = from != 0 && self.eng.weather_index(from).is_some();
                        self.checked_from = Some((from, ok));
                        ok
                    }
                };
                if !from_ok || !self.index.contains_key(&to) {
                    if !self.bad_from_logged {
                        self.bad_from_logged = true;
                        log!("blend skipped: {:#010x} -> {} is not a pair of weathers this game has", from, to.name());
                    }
                    return;
                }
                if t == 0.0 {
                    log!("weather: {} -> {} (blending)", brain::hash_name(from), to.name());
                }
                // SAFETY: (u32 from, u32 to, f32 blend, bool), both weathers checked above.
                unsafe {
                    self.n.call(id::SET_CURR_WEATHER_STATE, &[u32_arg(from), u32_arg(to.hash()), f32_arg(t), bool_arg(false)])
                };
            }
            Act::Hold(k) => {
                // The game's own command first: under the weather lock it resets the forced
                // transition and holds the type now (Weather_SetNowPersist, flags 0), as VIper's
                // engine call does. The engine call is the fallback.
                let by_command = self.index.contains_key(&k)
                    && self.n.has(id::SET_WEATHER_TYPE)
                    // SAFETY: (u32 weather, bool now, bool hold, bool blend, f32 seconds, bool flags, bool).
                    && unsafe {
                        self.n.call(
                            id::SET_WEATHER_TYPE,
                            &[u32_arg(k.hash()), bool_arg(true), bool_arg(true), bool_arg(false), f32_arg(0.0), bool_arg(false), bool_arg(false)],
                        )
                    }
                    .is_some();
                if !by_command && self.hold_by_engine {
                    if let Some(&i) = self.index.get(&k) {
                        self.eng.hold(i);
                    }
                }
                let next = self.weather.as_ref().and_then(|w| w.next_change_ms).unwrap_or(0);
                let now = self.now_ms();
                log!("weather: now {} (held; next change in {} s)", k.name(), next.saturating_sub(now) / 1000);
            }
            Act::Release => {
                // The game's own command first: it finds where the natural cycle should be, blends
                // there and then clears the hold. The engine call (an abrupt clear) is the fallback.
                // SAFETY: no arguments.
                let by_command = self.n.has(id::CLEAR_WEATHER_TYPE_PERSIST)
                    && unsafe { self.n.call(id::CLEAR_WEATHER_TYPE_PERSIST, &[]) }.is_some();
                if !by_command && self.clear_by_engine {
                    self.eng.clear();
                }
                log!("weather: handed back to the game");
            }
        }
    }

    fn seasons_tick(&mut self, now: u64, busy: bool) {
        if self.seasons.is_none() || now.wrapping_sub(self.last_season_check) < SEASON_CHECK_MS && self.last_season_check != 0 {
            return;
        }
        self.last_season_check = now.max(1);
        // SAFETY: no arguments.
        let (season, cycle, day) = unsafe {
            let s = self.n.u32(id::GET_SEASON, &[]).unwrap_or(0);
            let c = self.n.u32(id::GET_SEASON_CYCLE, &[]).unwrap_or(0);
            let d = self.n.u32(id::GET_CLOCK_DAY_OF_MONTH, &[]).unwrap_or(0);
            let m = self.n.u32(id::GET_CLOCK_MONTH, &[]).unwrap_or(0);
            let y = self.n.u32(id::GET_CLOCK_YEAR, &[]).unwrap_or(0);
            (s, c, brain::day_number(y, m, d))
        };
        let look = SeasonLook { now_ms: now, busy, season, cycle, day };
        let Some(s) = self.seasons.as_mut().and_then(|p| p.tick(&look)) else { return };
        // SAFETY: (u32 season, u32 cycle): the command the game's own season script uses; an
        // unknown pair is looked up and ignored by the game.
        unsafe { self.n.call(id::SET_SEASON_AND_CYCLE, &[u32_arg(s.season), u32_arg(s.cycle)]) };
        let (ns, nc) = unsafe { (self.n.u32(id::GET_SEASON, &[]).unwrap_or(0), self.n.u32(id::GET_SEASON_CYCLE, &[]).unwrap_or(0)) };
        let took = self.seasons.as_mut().is_some_and(|p| p.after(&look, s, ns, nc));
        log!(
            "season: {} -> {}: {}",
            brain::season_name(season, cycle),
            s.name,
            if took { "taken".to_string() } else { format!("not taken (the game reports {}), will retry", brain::season_name(ns, nc)) }
        );
    }

    fn keys(&mut self, look: &Look) {
        // Only while the game is in front.
        // SAFETY: plain window queries.
        let front = unsafe {
            let w = GetForegroundWindow();
            let mut pid = 0u32;
            GetWindowThreadProcessId(w, &mut pid);
            !w.is_null() && pid == GetCurrentProcessId()
        };
        let codes = [self.cfg.key_next, self.cfg.key_storm, self.cfg.key_season, self.cfg.key_toggle, self.cfg.key_status];
        for (i, &vk) in codes.iter().enumerate() {
            // SAFETY: a key state query.
            let down = front && unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000 != 0;
            let pressed = down && !self.keys_down[i];
            self.keys_down[i] = down;
            if !pressed {
                continue;
            }
            // SAFETY: a system sound.
            unsafe { MessageBeep(0) };
            match i {
                0 | 1 => {
                    let to = (i == 1).then_some(self.cfg.storm_kind).filter(|k| self.index.contains_key(k));
                    match self.weather.as_mut() {
                        Some(w) => {
                            let act = w.change_now(look, to);
                            if act == Act::Nothing {
                                log!(
                                    "key: no change now ({})",
                                    if look.busy { "a story mission runs" } else if look.quiet { "the screen is loading or faded" } else { "the mod is switched off" }
                                );
                            } else {
                                log!("key: change now{}", to.map(|k| format!(" to {}", k.name())).unwrap_or_default());
                            }
                            self.apply(act);
                        }
                        None => log!("key: dynamic weather is not running"),
                    }
                }
                2 => match self.seasons.as_mut() {
                    Some(s) => {
                        s.force();
                        self.last_season_check = 0;
                        log!("key: new season asked for");
                    }
                    None => log!("key: seasons are off"),
                },
                3 => {
                    if let Some(w) = self.weather.as_mut() {
                        let on = !w.on;
                        let act = w.set_on(on, look);
                        log!("key: dynamic weather {}", if on { "on" } else { "off (the game's own weather)" });
                        self.apply(act);
                    }
                }
                _ => self.status(look),
            }
        }
    }

    fn status(&mut self, l: &Look) {
        // SAFETY: no arguments.
        let (season, cycle) = unsafe { (self.n.u32(id::GET_SEASON, &[]).unwrap_or(0), self.n.u32(id::GET_SEASON_CYCLE, &[]).unwrap_or(0)) };
        let persist = self.eng.persisting();
        let w = self.weather.as_ref();
        log!(
            "status: weather {} -> {} ({:.0}%), hour {}, season {} ({season:#010x}/{cycle:#010x}), held index {:?} ({:?}), mission {}, quiet {}, dynamic {:?}, holds {:?}, next change in {} s, {} changes, {} ticks, {} faults",
            brain::hash_name(l.from),
            brain::hash_name(l.to),
            l.blend * 100.0,
            l.hour,
            brain::season_name(season, cycle),
            persist,
            l.holder,
            if self.mission_known { if l.busy { "yes" } else { "no" } } else { "unknown" },
            l.quiet,
            w.map(|w| w.idle),
            w.and_then(|w| w.held).map(|k| k.name()),
            w.and_then(|w| w.next_in(l.now_ms)).map_or("-".to_string(), |t| (t / 1000).to_string()),
            w.map_or(0, |w| w.changes),
            self.ticks,
            self.n.faults
        );
    }

    fn frame(&mut self) {
        self.ticks += 1;
        let now = self.now_ms();
        self.resolve_data(now);
        self.check_mission(now);
        let quiet = self.quiet();
        let (from, to, blend) = self.weather_state();
        let hour = self.hour();
        let look = Look { now_ms: now, busy: self.in_mission, quiet, from, to, blend, holder: self.holder(), hour };

        if !self.first_tick_logged {
            self.first_tick_logged = true;
            log!("first tick: weather {} -> {} ({:.0}%), hour {hour}", brain::hash_name(from), brain::hash_name(to), blend * 100.0);
        }
        if self.cfg.dev {
            self.keys(&look);
            if (from, to) != self.last_weather_logged && blend.is_finite() {
                dlog!("game weather: {} -> {} ({:.0}%)", brain::hash_name(from), brain::hash_name(to), blend * 100.0);
                self.last_weather_logged = (from, to);
            }
            if now.wrapping_sub(self.last_status) >= 30_000 {
                self.last_status = now;
                self.status(&look);
            }
        }

        self.seasons_tick(now, self.in_mission || quiet);

        if let Some(w) = self.weather.as_mut() {
            let act = w.tick(&look);
            let idle = w.idle;
            if self.last_idle != Some(idle) {
                log!("dynamic weather: {}", match idle {
                    brain::Idle::Running => "running",
                    brain::Idle::Busy => "paused for a story mission",
                    brain::Idle::Settling => "mission over, taking over again shortly",
                    brain::Idle::Off => "off",
                });
                self.last_idle = Some(idle);
            }
            self.apply(act);
        }
        if self.n.faults >= 20 {
            crate::hook::stop("20 faults in game commands");
        }
    }
}

pub fn install(rt: Runtime) {
    *RT.lock().unwrap_or_else(|e| e.into_inner()) = Some(rt);
}

/// One tick (from the hook, on a game script thread).
pub fn tick() {
    let mut g = match RT.try_lock() {
        Ok(g) => g,
        Err(_) => return,
    };
    if let Some(rt) = g.as_mut() {
        rt.frame();
    }
}
