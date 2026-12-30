//! The Linux library: a native mod for PengVIn. Its host loads the `.so` before the game starts,
//! calls [`pengvin_mod_entry`], then [`tick`] every frame on the game's script thread, so there is
//! no thread of our own, no search for the image and no detour here.
//!
//! The tables below are the part of PengVIn's mod ABI v1 this mod uses. The ABI only ever grows at
//! the end; what is skipped is kept as reserved space.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::brain::Variance;
use crate::config::Config;
use crate::{NAME, VERSION, feedback, game, hook, log, runtime};

const ABI_VERSION: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Utf8 {
    data: *const u8,
    len: usize,
}

impl Utf8 {
    fn new(s: &str) -> Utf8 {
        Utf8 { data: s.as_ptr(), len: s.len() }
    }

    /// # Safety
    /// The view is readable (the host's own strings are, for as long as the mod runs).
    unsafe fn text(&self) -> Option<&str> {
        if self.data.is_null() || self.len == 0 {
            return None;
        }
        // SAFETY: as the caller vouches.
        std::str::from_utf8(unsafe { std::slice::from_raw_parts(self.data, self.len) }).ok()
    }
}

#[repr(C)]
pub struct NativesApi {
    _resolve: usize,
    pub exists: extern "C" fn(id: u64) -> bool,
    pub invoke: unsafe extern "C" fn(id: u64, args: *const u64, argc: usize, ret: *mut u64, retc: usize) -> bool,
    _script_thread: [usize; 2],
}

#[repr(C)]
pub struct MemoryApi {
    pub read: unsafe extern "C" fn(addr: usize, out: *mut u8, len: usize) -> bool,
    _write_to_find: [usize; 3],
    pub call_win64:
        unsafe extern "C" fn(f: usize, args: *const u64, argc: usize, rax: *mut u64, signal: *mut u32) -> bool,
    _threads: [usize; 2],
}

#[repr(C)]
pub struct InputApi {
    _ctx_to_block: [usize; 3],
    pub is_key_down: extern "C" fn(vk: u8) -> bool,
    _pads_and_pointer: [usize; 4],
    pub window_focused: extern "C" fn() -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyChord {
    pub vk: u8,
    pub modifiers: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PadChord {
    pub buttons: u32,
}

pub type ActionFn = unsafe extern "C" fn(user: usize, id: u32);
pub type ConfigBoolFn = unsafe extern "C" fn(user: usize, id: u32, value: bool);
pub type ConfigIntFn = unsafe extern "C" fn(user: usize, id: u32, value: i64);
pub type ConfigFloatFn = unsafe extern "C" fn(user: usize, id: u32, value: f64);
pub type ConfigChoiceFn = unsafe extern "C" fn(user: usize, id: u32, index: u32);
pub type ConfigButtonFn = unsafe extern "C" fn(user: usize, id: u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionDesc {
    pub size: u32,
    pub id: Utf8,
    pub label: Utf8,
    pub description: Utf8,
    pub default_key: KeyChord,
    pub consume: bool,
    pub default_pad: PadChord,
    pub callback: Option<ActionFn>,
    pub user: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionsApi {
    pub ctx: usize,
    pub register: unsafe extern "C" fn(ctx: usize, desc: *const ActionDesc) -> u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConfigApi {
    pub ctx: usize,
    pub register_bool: unsafe extern "C" fn(
        ctx: usize,
        key: Utf8,
        label: Utf8,
        description: Utf8,
        default_val: bool,
        on_change: Option<ConfigBoolFn>,
        user: usize,
    ) -> u32,
    pub register_int: unsafe extern "C" fn(
        ctx: usize,
        key: Utf8,
        label: Utf8,
        description: Utf8,
        default_val: i64,
        min: i64,
        max: i64,
        step: i64,
        on_change: Option<ConfigIntFn>,
        user: usize,
    ) -> u32,
    pub register_float: unsafe extern "C" fn(
        ctx: usize,
        key: Utf8,
        label: Utf8,
        description: Utf8,
        default_val: f64,
        min: f64,
        max: f64,
        step: f64,
        on_change: Option<ConfigFloatFn>,
        user: usize,
    ) -> u32,
    pub register_choice: unsafe extern "C" fn(
        ctx: usize,
        key: Utf8,
        label: Utf8,
        description: Utf8,
        options: *const Utf8,
        option_count: usize,
        default_index: u32,
        on_change: Option<ConfigChoiceFn>,
        user: usize,
    ) -> u32,
    pub register_button: unsafe extern "C" fn(
        ctx: usize,
        key: Utf8,
        label: Utf8,
        description: Utf8,
        on_press: Option<ConfigButtonFn>,
        user: usize,
    ) -> u32,
    pub get_bool: extern "C" fn(ctx: usize, id: u32) -> bool,
    pub set_bool: extern "C" fn(ctx: usize, id: u32, value: bool) -> bool,
    pub get_int: extern "C" fn(ctx: usize, id: u32) -> i64,
    pub set_int: extern "C" fn(ctx: usize, id: u32, value: i64) -> bool,
    pub get_float: extern "C" fn(ctx: usize, id: u32) -> f64,
    pub set_float: extern "C" fn(ctx: usize, id: u32, value: f64) -> bool,
    pub get_choice: extern "C" fn(ctx: usize, id: u32) -> u32,
    pub set_choice: extern "C" fn(ctx: usize, id: u32, index: u32) -> bool,
}

#[repr(C)]
pub struct HostApi {
    abi_version: u32,
    size: u32,
    title_base: usize,
    title_image_size: u32,
    title_timestamp: u32,
    _mod_id: Utf8,
    data_dir: Utf8,
    ctx: usize,
    log: unsafe extern "C" fn(ctx: usize, level: u8, msg: Utf8),
    toast: unsafe extern "C" fn(ctx: usize, msg: Utf8, ms: u32),
    pub actions: ActionsApi,
    pub config: ConfigApi,
    pub natives: NativesApi,
    pub memory: MemoryApi,
    _hooks: [u8; 64],
    pub input: InputApi,
    _audio_events_world: [u8; 264],
    mod_dir: Utf8,
}

#[repr(C)]
pub struct ModCallbacks {
    size: u32,
    user: usize,
    tick: Option<unsafe extern "C" fn(user: usize, frame: u32, dt: f64, player_ready: bool)>,
    _overlay_and_input: [usize; 4],
    shutdown: Option<unsafe extern "C" fn(user: usize)>,
}

const _: () = {
    use std::mem::offset_of;
    assert!(offset_of!(HostApi, log) == 64);
    assert!(offset_of!(HostApi, actions) == 80);
    assert!(offset_of!(HostApi, config) == 96);
    assert!(offset_of!(HostApi, natives) == 208);
    assert!(offset_of!(HostApi, memory) == 248);
    assert!(offset_of!(HostApi, input) == 368);
    assert!(offset_of!(HostApi, mod_dir) == 704);
    assert!(size_of::<HostApi>() == 720);
    assert!(offset_of!(ActionDesc, default_key) == 56);
    assert!(offset_of!(ActionDesc, consume) == 58);
    assert!(offset_of!(ActionDesc, default_pad) == 60);
    assert!(offset_of!(ActionDesc, callback) == 64);
    assert!(offset_of!(ActionDesc, user) == 72);
    assert!(size_of::<ActionDesc>() == 80);
    assert!(offset_of!(ModCallbacks, tick) == 16);
    assert!(offset_of!(ModCallbacks, shutdown) == 56);
    assert!(size_of::<ModCallbacks>() == 64);
};

struct HostPtr(*const HostApi);
// SAFETY: the host keeps its table in place and unchanged until after `shutdown`, and its functions
// may be called from any thread (script commands only on the script thread, which `tick` is on).
unsafe impl Send for HostPtr {}
unsafe impl Sync for HostPtr {}

static HOST: OnceLock<HostPtr> = OnceLock::new();
/// The settings, until the first tick starts the mod with them.
static WAITING: Mutex<Option<Config>> = Mutex::new(None);
/// Bitmask of pending action triggers from PengVIn's Hotkeys system (bits 0..5).
static PENDING_ACTIONS: AtomicU8 = AtomicU8::new(0);
static CFG_ENABLED_ID: AtomicU32 = AtomicU32::new(0);

pub fn take_pending_actions() -> u8 {
    PENDING_ACTIONS.swap(0, Ordering::AcqRel)
}

pub fn sync_enabled_config(on: bool) {
    let id = CFG_ENABLED_ID.load(Ordering::Relaxed);
    if id != 0
        && let Some(h) = host()
    {
        let _ = (h.config.set_bool)(h.config.ctx, id, on);
    }
}

fn variance_to_index(v: Variance) -> u32 {
    match v {
        Variance::Low => 0,
        Variance::Medium => 1,
        Variance::High => 2,
        Variance::Extreme => 3,
    }
}

fn index_to_variance(idx: u32) -> Variance {
    match idx {
        0 => Variance::Low,
        1 => Variance::Medium,
        2 => Variance::High,
        _ => Variance::Extreme,
    }
}

fn register_action(h: &HostApi, id: &str, label: &str, description: &str, vk: u8, slot: usize) {
    let desc = ActionDesc {
        size: size_of::<ActionDesc>() as u32,
        id: Utf8::new(id),
        label: Utf8::new(label),
        description: Utf8::new(description),
        default_key: KeyChord { vk, modifiers: 0 },
        consume: false,
        default_pad: PadChord { buttons: 0 },
        callback: Some(on_action_trigger),
        user: slot,
    };
    // SAFETY: `desc` and its UTF-8 views remain live for the synchronous registration call.
    let _ = unsafe { (h.actions.register)(h.actions.ctx, &desc) };
}

/// PengVIn's callback for a pressed hotkey (`user`: its slot); the next tick does what it asks.
pub(crate) unsafe extern "C" fn on_action_trigger(user: usize, _id: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        if user < 5 {
            PENDING_ACTIONS.fetch_or(1u8 << user, Ordering::AcqRel);
        }
    }));
}

fn apply_config_update(f: impl FnOnce(&mut Config) + Clone) {
    if let Ok(mut guard) = WAITING.lock()
        && let Some(ref mut cfg) = *guard
    {
        f.clone()(cfg);
    }
    runtime::update_config(f);
}

unsafe extern "C" fn on_enabled_change(_user: usize, _id: u32, value: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        apply_config_update(move |cfg| cfg.enabled = value);
    }));
}

unsafe extern "C" fn on_fair_share_change(_user: usize, _id: u32, value: i64) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let v = value.clamp(0, 100) as u64;
        apply_config_update(move |cfg| cfg.fair_share = v);
    }));
}

unsafe extern "C" fn on_spell_min_change(_user: usize, _id: u32, value: i64) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let v = value.clamp(1, 240) as u64;
        apply_config_update(move |cfg| {
            cfg.spell_minutes_min = v;
            if cfg.spell_minutes_max < cfg.spell_minutes_min {
                cfg.spell_minutes_max = cfg.spell_minutes_min;
            }
        });
    }));
}

unsafe extern "C" fn on_spell_max_change(_user: usize, _id: u32, value: i64) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let v = value.clamp(1, 360) as u64;
        apply_config_update(move |cfg| {
            cfg.spell_minutes_max = v.max(cfg.spell_minutes_min);
        });
    }));
}

unsafe extern "C" fn on_manual_change(_user: usize, _id: u32, value: i64) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let v = value.clamp(0, 120) as u64;
        apply_config_update(move |cfg| cfg.manual_minutes = v);
    }));
}

unsafe extern "C" fn on_variance_change(_user: usize, _id: u32, index: u32) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let v = index_to_variance(index);
        apply_config_update(move |cfg| cfg.variance = v);
    }));
}

unsafe extern "C" fn on_hurricanes_change(_user: usize, _id: u32, value: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        apply_config_update(move |cfg| cfg.hurricanes = value);
    }));
}

unsafe extern "C" fn on_rain_fix_change(_user: usize, _id: u32, value: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        apply_config_update(move |cfg| cfg.rain_fix = value);
    }));
}

unsafe extern "C" fn on_dev_change(_user: usize, _id: u32, value: bool) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        crate::log::set_verbose(value);
        apply_config_update(move |cfg| cfg.dev = value);
    }));
}

/// PengVIn's host, once it has loaded the mod.
pub fn host() -> Option<&'static HostApi> {
    // SAFETY: checked in the entry, and never freed while the mod runs.
    HOST.get().map(|p| unsafe { &*p.0 })
}

/// One line in the mod's log (`.pengvin/logs/` in the mods folder).
pub fn write_log(line: &str) {
    const INFO: u8 = 2;
    match host() {
        // SAFETY: the host copies the line during the call.
        Some(h) => unsafe { (h.log)(h.ctx, INFO, Utf8::new(line)) },
        None => eprintln!("{line}"),
    }
}

/// Long enough to read the longest message.
const TOAST_MS: u32 = 4_000;

pub fn toast(text: &str) {
    if let Some(h) = host() {
        // SAFETY: as above.
        unsafe { (h.toast)(h.ctx, Utf8::new(text), TOAST_MS) };
    }
}

fn load(h: &HostApi) -> bool {
    // SAFETY: the host's own string.
    let Some(dir) = (unsafe { h.mod_dir.text() }).map(PathBuf::from) else {
        log!("the host gave no mod folder: the mod stays off");
        return false;
    };
    log!("VarIable Weather Everywhere {VERSION} ({NAME}.so) loaded from {}", dir.display());
    let mut cfg = crate::load_config(&dir);

    register_action(
        h,
        "next_weather",
        "Next weather",
        "Starts blending to another unsettled weather over 45 to 90 seconds (starts an unsettled spell if it was fair).",
        cfg.key_next as u8,
        0,
    );
    register_action(
        h,
        "storm_now",
        "Start storm system",
        "Starts a storm system, blending in over 45 to 90 seconds.",
        cfg.key_storm as u8,
        1,
    );
    register_action(
        h,
        "new_spell",
        "New weather spell",
        "Ends the current weather spell and switches between fair and unsettled.",
        cfg.key_spell as u8,
        2,
    );
    register_action(
        h,
        "toggle_mod",
        "Toggle VarIable Weather",
        "Turns VarIable Weather on or off (hands weather back to the game when off).",
        cfg.key_toggle as u8,
        3,
    );
    register_action(
        h,
        "log_status",
        "Log weather status",
        "Writes a detailed weather status line to the mod log.",
        cfg.key_status as u8,
        4,
    );

    // SAFETY: all strings and option slices live for the synchronous registration calls.
    unsafe {
        let id = (h.config.register_bool)(
            h.config.ctx,
            Utf8::new("enabled"),
            Utf8::new("Enable VarIable Weather"),
            Utf8::new("Turns dynamic weather spells on or off."),
            cfg.enabled,
            Some(on_enabled_change),
            0,
        );
        if id != 0 {
            CFG_ENABLED_ID.store(id, Ordering::Relaxed);
            cfg.enabled = (h.config.get_bool)(h.config.ctx, id);
        }

        let id = (h.config.register_int)(
            h.config.ctx,
            Utf8::new("fair_share"),
            Utf8::new("Fair weather share (%)"),
            Utf8::new("Percentage of play time spent in fair spells."),
            cfg.fair_share as i64,
            0,
            100,
            5,
            Some(on_fair_share_change),
            0,
        );
        if id != 0 {
            cfg.fair_share = (h.config.get_int)(h.config.ctx, id).clamp(0, 100) as u64;
        }

        let id = (h.config.register_int)(
            h.config.ctx,
            Utf8::new("spell_minutes_min"),
            Utf8::new("Min spell length (min)"),
            Utf8::new("Minimum real minutes of play a weather spell lasts."),
            cfg.spell_minutes_min as i64,
            1,
            240,
            5,
            Some(on_spell_min_change),
            0,
        );
        if id != 0 {
            cfg.spell_minutes_min = (h.config.get_int)(h.config.ctx, id).clamp(1, 240) as u64;
        }

        let id = (h.config.register_int)(
            h.config.ctx,
            Utf8::new("spell_minutes_max"),
            Utf8::new("Max spell length (min)"),
            Utf8::new("Maximum real minutes of play a weather spell lasts."),
            cfg.spell_minutes_max as i64,
            1,
            360,
            5,
            Some(on_spell_max_change),
            0,
        );
        if id != 0 {
            cfg.spell_minutes_max = (h.config.get_int)(h.config.ctx, id)
                .clamp(1, 360)
                .max(cfg.spell_minutes_min as i64) as u64;
        }

        let id = (h.config.register_int)(
            h.config.ctx,
            Utf8::new("manual_minutes"),
            Utf8::new("Trainer weather stays (min)"),
            Utf8::new("Real minutes a weather set in a trainer stays before the spells go on. 0: not at all."),
            cfg.manual_minutes as i64,
            0,
            120,
            5,
            Some(on_manual_change),
            0,
        );
        if id != 0 {
            cfg.manual_minutes = (h.config.get_int)(h.config.ctx, id).clamp(0, 120) as u64;
        }

        let opts = [
            Utf8::new("Low"),
            Utf8::new("Medium"),
            Utf8::new("High"),
            Utf8::new("Extreme"),
        ];
        let id = (h.config.register_choice)(
            h.config.ctx,
            Utf8::new("variance"),
            Utf8::new("Weather variance"),
            Utf8::new("How restless unsettled spells are and how often storms form."),
            opts.as_ptr(),
            opts.len(),
            variance_to_index(cfg.variance),
            Some(on_variance_change),
            0,
        );
        if id != 0 {
            cfg.variance = index_to_variance((h.config.get_choice)(h.config.ctx, id));
        }

        let id = (h.config.register_bool)(
            h.config.ctx,
            Utf8::new("hurricanes"),
            Utf8::new("Allow hurricanes"),
            Utf8::new("Allows rare hurricanes to form during storm systems."),
            cfg.hurricanes,
            Some(on_hurricanes_change),
            0,
        );
        if id != 0 {
            cfg.hurricanes = (h.config.get_bool)(h.config.ctx, id);
        }

        let id = (h.config.register_bool)(
            h.config.ctx,
            Utf8::new("rain_fix"),
            Utf8::new("Rain precipitation fix"),
            Utf8::new("Assigns wet precipitation presets to rain weathers in free roam."),
            cfg.rain_fix,
            Some(on_rain_fix_change),
            0,
        );
        if id != 0 {
            cfg.rain_fix = (h.config.get_bool)(h.config.ctx, id);
        }

        let id = (h.config.register_bool)(
            h.config.ctx,
            Utf8::new("dev_mode"),
            Utf8::new("Development mode"),
            Utf8::new("Enables verbose weather logging and 2x fast clock."),
            cfg.dev,
            Some(on_dev_change),
            0,
        );
        if id != 0 {
            cfg.dev = (h.config.get_bool)(h.config.ctx, id);
        }
    }

    crate::log::set_verbose(cfg.dev);
    if cfg.dev {
        log!("DEVELOPMENT MODE: fast changes, keys on, detailed log.");
    }
    *WAITING.lock().unwrap_or_else(|e| e.into_inner()) = Some(cfg);
    true
}

/// On the first tick: the game is laid out and its script commands can be looked up.
fn start(h: &HostApi, cfg: Config) {
    let img = game::Image {
        base: h.title_base,
        size: h.title_image_size,
        name: "PengVIn".into(),
        build: h.title_timestamp,
        text: (0, 0), // only for the DLL's own search for the commands
    };
    let found = game::id::ALL.iter().filter(|(id, _)| (h.natives.exists)(*id)).map(|&(id, _)| (id, 0)).collect();
    // Not in the mod's folder: replacing that for an update would start the weather over.
    // SAFETY: the host's own strings.
    let dir = unsafe { h.data_dir.text().or_else(|| h.mod_dir.text()) }.map(PathBuf::from).unwrap_or_default();
    if crate::bring_up(cfg, &img, found, dir.join(format!("{NAME}.state"))) {
        log!("running on the game's script thread");
    }
}

unsafe extern "C" fn tick(_user: usize, _frame: u32, _dt: f64, _player_ready: bool) {
    let ran = catch_unwind(|| {
        let cfg = WAITING.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let (Some(h), Some(cfg)) = (host(), cfg) {
            start(h, cfg);
        }
    });
    if ran.is_err() {
        hook::stop("start-up panicked");
    }
    hook::maybe_tick();
    // Nothing is left to take the keys: say so instead of ignoring them.
    if PENDING_ACTIONS.load(Ordering::Relaxed) != 0 && (hook::stopped() || !runtime::installed()) {
        take_pending_actions();
        toast(&feedback::blocked("not running (the mod's log says why)"));
    }
}

/// # Safety
/// Called by PengVIn's mod host, with its tables.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pengvin_mod_entry(api: *const HostApi, callbacks: *mut ModCallbacks) -> bool {
    if api.is_null() || callbacks.is_null() {
        return false;
    }
    // SAFETY: the version and size come first in every version; the rest is read once they fit.
    let fits = unsafe {
        (&raw const (*api).abi_version).read() == ABI_VERSION
            && (&raw const (*api).size).read() as usize >= size_of::<HostApi>()
            && (&raw const (*callbacks).size).read() as usize >= size_of::<ModCallbacks>()
    };
    if !fits || HOST.set(HostPtr(api)).is_err() {
        return false;
    }
    let Some(h) = host() else { return false };
    if !catch_unwind(|| load(h)).unwrap_or(false) {
        return false;
    }
    // SAFETY: checked above, and ours to fill in during this call.
    unsafe { (&raw mut (*callbacks).tick).write(Some(tick)) };
    true
}
