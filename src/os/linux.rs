//! The same calls as `guard.c` and Windows give the DLL, through PengVIn's mod host. Its guarded
//! calls use the game's (Windows x64) calling convention and report a fault instead of crashing.

use std::ffi::c_void;
use std::fs::File;
use std::os::unix::fs::FileExt;
use std::sync::OnceLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::game::NativeCtx;
use crate::pengvin::host;

/// Any failure the host gives no code for.
const FAILED: i32 = -1;

/// Calls script command `id`. 0, or [`FAILED`].
///
/// # Safety
/// On a game script thread (the host's tick), with a context the command takes.
pub unsafe fn call_command(id: u64, _handler: usize, ctx: &mut NativeCtx) -> i32 {
    let Some(h) = host() else { return FAILED };
    // SAFETY: the context's slots are the caller's, with their counts.
    let ok = unsafe { (h.natives.invoke)(id, ctx.args, ctx.argc as usize, ctx.ret, ctx.retc as usize) };
    if ok { 0 } else { FAILED }
}

/// Copies `n` bytes from game memory. 0, or [`FAILED`] (the destination is then zeroed).
///
/// # Safety
/// `dst` takes `n` bytes.
pub unsafe fn vwe_read(dst: *mut c_void, src: *const c_void, n: usize) -> i32 {
    let dst = dst as *mut u8;
    let ok = match host() {
        // SAFETY: the host checks the source; the destination is the caller's.
        Some(h) => unsafe { (h.memory.read)(src as usize, dst, n) },
        // Without the host (examples/offline_check.rs): the kernel checks the source.
        None => {
            static MEM: OnceLock<Option<File>> = OnceLock::new();
            MEM.get_or_init(|| File::open("/proc/self/mem").ok()).as_ref().is_some_and(|f| {
                let mut buf = vec![0u8; n];
                let read = f.read_exact_at(&mut buf, src as u64).is_ok();
                // SAFETY: `n` bytes of our own into the caller's destination.
                unsafe { std::ptr::copy_nonoverlapping(buf.as_ptr(), dst, n) };
                read
            })
        }
    };
    if ok {
        return 0;
    }
    // SAFETY: as above.
    unsafe { std::ptr::write_bytes(dst, 0, n) };
    FAILED
}

/// A guarded call of a game function: its `rax`, or the signal it raised.
unsafe fn call(f: *mut c_void, args: &[u64]) -> Result<u64, i32> {
    let Some(h) = host() else { return Err(FAILED) };
    let (mut rax, mut signal) = (0u64, 0u32);
    // SAFETY: guarded by the host; the caller vouches for the function and its arguments.
    let ok = unsafe { (h.memory.call_win64)(f as usize, args.as_ptr(), args.len(), &mut rax, &mut signal) };
    if ok { Ok(rax) } else { Err(if signal == 0 { FAILED } else { signal as i32 }) }
}

/// # Safety
/// `f` is a game function `i32 (u32)`.
pub unsafe fn vwe_call_i32_u32(f: *mut c_void, a: u32, out: &mut i32) -> i32 {
    // SAFETY: as the caller vouches.
    match unsafe { call(f, &[a as u64]) } {
        Ok(rax) => {
            *out = rax as i32;
            0
        }
        Err(code) => {
            *out = -1;
            code
        }
    }
}

/// # Safety
/// `f` is a game function `void (u8)`.
pub unsafe fn vwe_call_void_u8(f: *mut c_void, a: u8) -> i32 {
    // SAFETY: as the caller vouches.
    unsafe { call(f, &[a as u64]) }.err().unwrap_or(0)
}

/// # Safety
/// `f` is a game function `void (u32, u8)`.
pub unsafe fn vwe_call_void_u32_u8(f: *mut c_void, a: u32, b: u8) -> i32 {
    // SAFETY: as the caller vouches.
    unsafe { call(f, &[a as u64, b as u64]) }.err().unwrap_or(0)
}

/// # Safety
/// `f` is a game function `void ()`.
pub unsafe fn vwe_call_void(f: *mut c_void) -> i32 {
    // SAFETY: as the caller vouches.
    unsafe { call(f, &[]) }.err().unwrap_or(0)
}

/// Real ms, from an arbitrary start.
pub fn ticks_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    // Not from 0: the tick compares with a last time of 0.
    START.get_or_init(Instant::now).elapsed().as_millis() as u64 + 60_000
}

pub fn seed() -> u64 {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    t ^ ((std::process::id() as u64) << 32)
}

/// Whether the game's window is in front.
pub fn game_in_front() -> bool {
    host().is_some_and(|h| (h.input.window_focused)())
}

pub fn key_down(vk: u32) -> bool {
    u8::try_from(vk).is_ok_and(|vk| host().is_some_and(|h| (h.input.is_key_down)(vk)))
}

/// Tells the player a development key was taken.
pub fn key_taken() {
    crate::pengvin::toast("VarIable Weather: key taken");
}
