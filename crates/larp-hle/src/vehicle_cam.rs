//! Vehicle camera recenter on a button (build 1.0.2.1 only; RVAs from the
//! preferred base `0x140000000`). Off unless `LARP_VEHICLE_RECENTER=1` and a
//! button or key is bound:
//!
//! - `LARP_RECENTER_PAD`: a controller button (`a`, `b`, `x`, `y`, `lb`,
//!   `rb`, `lt`, `rt`, `ls`, `rs`, `view`, `menu`, `up`, `down`, `left`,
//!   `right`; `none` or unset: no button).
//! - `LARP_RECENTER_KEY`: a Windows virtual-key code (decimal or `0x..`;
//!   unset or `0`: no key).
//! - `LARP_RECENTER_MS`: how long the swing back takes, 100 to 2000 ms
//!   (300 by default): eased in and out, not a snap.
//!
//! In a vehicle, a press swings the follow camera back behind the vehicle:
//! the auto-center's heading and pitch (relative to the vehicle) go from
//! where they are to 0 along a smoothstep curve over `LARP_RECENTER_MS`, its
//! springs at rest on the way, and the title's own camera carries on from
//! there. While the player is in a vehicle the bound button or key is not
//! given to the title (on foot it is, as before).
//!
//! The hook is the follow camera's call to its auto-center update
//! (`0x1407c5ee1: call 0x140b69900`, `rcx` = the auto-center, `dl` = a flag),
//! and the auto-center's layout and the seat read are those of larp's
//! `vehicle.rs` (larpcity/larp, ported from Darner, GPL-3.0, TrustNo1):
//! `[ac + 0xd8]` / `[ac + 0xe0]` point at the heading / pitch it follows,
//! `[ac + 0xe8]` and `ac + 0xf0` hold its output, and four damped springs
//! lie at `+0x48`, `+0x64`, `+0x80` (heading), `+0x9c` (pitch).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use larp_loader::callhook::{self, Regs};

/// The first 16 hex digits of build 1.0.2.1's BLAKE3 hash.
const BUILD_1_0_2_1: &str = "b99f876b74d4a77f";

const AUTO_CENTER_CALL_SITE: usize = 0x007c_5ee1;
const AUTO_CENTER_UPDATE: usize = 0x00b6_9900;

const UI_FRONTEND_ACTIVE: usize = 0x0984_8c01;
const USER_PAUSE: usize = 0x0abb_e2e0;
const MENU_PAUSE: usize = 0x0abb_e2e1;
const SYS_PAUSE: usize = 0x0744_6278;
const LOCAL_PLAYER: usize = 0x0ab5_6e38;

const ENTITY_TYPE_VEHICLE: u8 = 2;
const ENTITY_TYPE_PED: u8 = 3;
const INVALID_HANDLE_IDX: u32 = 0x0001_ffff;
const PED_COMP_STRIDE: usize = 0x0abb_eecc;
const PED_COMP_MAP: usize = 0x0abb_eed8;
const PED_COMP_POOLS: usize = 0x0abb_eee8;
const PED_COMP_VEH_ALT: usize = 0x46;
const PED_COMP_VEHICLE: usize = 0x47;
const PED_IN_VEHICLE_BIT: u32 = 0x20;

/// The controller buttons a binding can name (the title's GameInput bits),
/// and the two triggers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadBind {
    Buttons(u32),
    LeftTrigger,
    RightTrigger,
}

/// What `LARP_RECENTER_PAD` / `LARP_RECENTER_KEY` bind.
#[derive(Clone, Copy, Debug, Default)]
pub struct Binding {
    pub pad: Option<PadBind>,
    pub key: Option<u8>,
}

/// The image, once the hook is in (0: not hooked).
static BASE: AtomicUsize = AtomicUsize::new(0);
static AFTER: AtomicUsize = AtomicUsize::new(0);
/// A press waiting for the next auto-center update.
static REQUEST: AtomicBool = AtomicBool::new(false);

/// A swing under way: `(auto_center, start, heading, pitch)`.
static SWING: Mutex<Option<(u64, Instant, f32, f32)>> = Mutex::new(None);

thread_local! {
    /// Auto-center updates under way on this thread: `(real_ret, auto_center, flag)`.
    static CALLS: RefCell<Vec<(u64, u64, u64)>> = const { RefCell::new(Vec::new()) };
}

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        matches!(
            std::env::var("LARP_VEHICLE_RECENTER").ok().as_deref().map(str::trim),
            Some("1" | "true" | "on" | "yes")
        )
    })
}

fn parse_pad(text: &str) -> Option<PadBind> {
    // The title's GameInput button bits (`gameinput.rs`).
    let bit = match text.trim().to_ascii_lowercase().as_str() {
        "menu" | "start" => 0x1,
        "view" | "back" | "select" => 0x2,
        "a" => 0x4,
        "b" => 0x8,
        "x" => 0x10,
        "y" => 0x20,
        "up" | "dpad_up" => 0x40,
        "down" | "dpad_down" => 0x80,
        "left" | "dpad_left" => 0x100,
        "right" | "dpad_right" => 0x200,
        "lb" | "l1" => 0x400,
        "rb" | "r1" => 0x800,
        "ls" | "l3" => 0x1000,
        "rs" | "r3" => 0x2000,
        "lt" | "l2" => return Some(PadBind::LeftTrigger),
        "rt" | "r2" => return Some(PadBind::RightTrigger),
        _ => return None,
    };
    Some(PadBind::Buttons(bit))
}

fn parse_key(text: &str) -> Option<u8> {
    let t = text.trim();
    let v = if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        t.parse::<u32>().ok()?
    };
    (1..=0xfe).contains(&v).then_some(v as u8)
}

/// The binding, when the feature is on and something is bound.
pub fn binding() -> Option<Binding> {
    static B: OnceLock<Option<Binding>> = OnceLock::new();
    *B.get_or_init(|| {
        if !enabled() {
            return None;
        }
        let pad = std::env::var("LARP_RECENTER_PAD").ok().and_then(|v| parse_pad(&v));
        let key = std::env::var("LARP_RECENTER_KEY").ok().and_then(|v| parse_key(&v));
        (pad.is_some() || key.is_some()).then_some(Binding { pad, key })
    })
}

fn duration_s() -> f32 {
    static MS: OnceLock<u32> = OnceLock::new();
    let ms = *MS.get_or_init(|| {
        std::env::var("LARP_RECENTER_MS")
            .ok()
            .and_then(|v| v.trim().parse::<u32>().ok())
            .map(|v| v.clamp(100, 2000))
            .unwrap_or(300)
    });
    ms as f32 / 1000.0
}

/// The hook is in and the player is in a vehicle: the bound input
/// recenters and is kept from the title.
pub fn active_now() -> bool {
    BASE.load(Ordering::Acquire) != 0 && in_vehicle()
}

/// A press of the bound button or key (from the input poll).
pub fn request() {
    if active_now() {
        REQUEST.store(true, Ordering::Release);
    }
}

fn ptr_ok(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 3) == 0
}

fn ptr_ok_u16(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 1) == 0
}

/// Places the hook when the feature is on, something is bound, and the
/// image is build 1.0.2.1.
///
/// # Safety
/// `base` is the mapped title image and no title thread runs yet.
pub unsafe fn install(blake3_hex: &str, base: usize) {
    let Some(b) = binding() else {
        if enabled() {
            tracing::warn!("vehicle recenter: on, but no button (LARP_RECENTER_PAD) or key (LARP_RECENTER_KEY) bound");
        }
        return;
    };
    if !blake3_hex.to_ascii_lowercase().starts_with(BUILD_1_0_2_1) {
        tracing::warn!("vehicle recenter: not for this build, left off");
        return;
    }
    let stub = match callhook::after_stub(returned) {
        Ok(stub) => stub,
        Err(e) => {
            tracing::warn!(error = %e, "vehicle recenter: not hooked (after_stub failed)");
            return;
        }
    };
    AFTER.store(stub, Ordering::Relaxed);
    BASE.store(base, Ordering::Release);
    // SAFETY: the caller's promise; `redirect_call` checks the 5 bytes are
    // that call before it writes anything.
    match unsafe { callhook::redirect_call(base + AUTO_CENTER_CALL_SITE, base + AUTO_CENTER_UPDATE, entered) } {
        Ok(()) => tracing::info!(
            pad = ?b.pad,
            key = ?b.key,
            ms = (duration_s() * 1000.0) as u32,
            "vehicle recenter: camera auto-center hook installed"
        ),
        Err(e) => {
            BASE.store(0, Ordering::Release);
            tracing::warn!(error = %e, "vehicle recenter: auto-center call not hooked, left off");
        }
    }
}

unsafe extern "C" fn entered(regs: *mut Regs) {
    // SAFETY: `callhook`'s saved volatile registers and stack return slot.
    let regs = unsafe { &mut *regs };
    CALLS.with(|c| c.borrow_mut().push((regs.ret, regs.rcx, regs.rdx)));
    regs.ret = AFTER.load(Ordering::Relaxed) as u64;
}

unsafe extern "C" fn returned(_rax: u64, slot: *mut u64) {
    let Some((ret, ac, flag)) = CALLS.with(|c| c.borrow_mut().pop()) else {
        // The return address is lost: nothing can go on (as `mousehook`).
        tracing::error!("vehicle recenter: a hooked call's return address was lost");
        std::process::abort();
    };
    // SAFETY: the after stub's return-address slot on the stack.
    unsafe { *slot = ret };
    let _ = std::panic::catch_unwind(|| swing(ac, flag));
}

/// The heading / pitch the auto-center at `ac` follows now.
fn current(ac: u64) -> Option<(f32, f32)> {
    if !ptr_ok(ac) {
        return None;
    }
    // SAFETY: `ac + 0xd8` / `ac + 0xe0` hold pointers to them (1.0.2.1), each checked.
    unsafe {
        let h_ptr = ((ac + 0xd8) as *const u64).read_unaligned();
        let p_ptr = ((ac + 0xe0) as *const u64).read_unaligned();
        if !ptr_ok(h_ptr) || !ptr_ok(p_ptr) {
            return None;
        }
        let h = (h_ptr as *const f32).read_unaligned();
        let p = (p_ptr as *const f32).read_unaligned();
        (h.is_finite() && p.is_finite()).then_some((h, p))
    }
}

/// `a` in `(-pi, pi]`.
fn wrap(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let r = (a + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
    if r <= -std::f32::consts::PI { r + tau } else { r }
}

/// Eased in and out: 0 at 0, 1 at 1, flat at both ends.
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// After an auto-center update: starts a swing on a press, and moves one on.
fn swing(ac: u64, flag: u64) {
    if (flag & 0xff) != 0 || !ptr_ok(ac) {
        return;
    }
    let mut swing = SWING.lock().unwrap_or_else(|e| e.into_inner());
    if REQUEST.swap(false, Ordering::AcqRel) {
        match current(ac) {
            // Out of range: not angles in radians; nothing is changed.
            Some((h, p)) if h.abs() <= 4.0 * std::f32::consts::PI && p.abs() <= std::f32::consts::PI => {
                let h0 = wrap(h);
                tracing::info!(heading = h, pitch = p, "vehicle recenter: swing back from");
                *swing = Some((ac, Instant::now(), h0, p));
            }
            other => {
                tracing::info!(?other, "vehicle recenter: the camera's heading / pitch were not readable; no swing");
            }
        }
    }
    let Some((at, start, h0, p0)) = *swing else { return };
    if at != ac {
        // Another camera now: the swing is left.
        *swing = None;
        return;
    }
    if !in_vehicle() {
        *swing = None;
        return;
    }
    let t = start.elapsed().as_secs_f32() / duration_s();
    let left = 1.0 - smoothstep(t);
    // SAFETY: `ac` is the live auto-center whose update just returned.
    unsafe { hold(ac, h0 * left, p0 * left) };
    if t >= 1.0 {
        *swing = None;
    }
}

/// A damped spring (0x1c bytes) at rest at `val`.
///
/// # Safety
/// `spring` is one.
unsafe fn reset_spring(spring: *mut u8, val: f32) {
    // SAFETY: the caller's.
    unsafe {
        spring.cast::<f32>().write_unaligned(val);
        spring.add(0x04).cast::<f32>().write_unaligned(0.0);
        spring.add(0x10).cast::<f32>().write_unaligned(val);
        spring.add(0x18).cast::<f32>().write_unaligned(1.0);
    }
}

/// The auto-center's outputs at `(h, p)`, its springs at rest there.
///
/// # Safety
/// `ac` is the live auto-center whose update just returned.
unsafe fn hold(ac: u64, h: f32, p: f32) {
    let out = [h, p, 0.0f32, 0.0f32];
    // SAFETY: the caller's; the output pointer is checked before use.
    unsafe {
        let out_ptr = ((ac + 0xe8) as *const u64).read_unaligned();
        if ptr_ok(out_ptr) {
            (out_ptr as *mut [f32; 4]).write_unaligned(out);
        }
        let a = ac as *mut u8;
        a.add(0xf0).cast::<[f32; 4]>().write_unaligned(out);
        reset_spring(a.add(0x48), 0.0);
        reset_spring(a.add(0x64), 0.0);
        reset_spring(a.add(0x80), h);
        reset_spring(a.add(0x9c), p);
        a.add(0x178).cast::<f32>().write_unaligned(0.0);
    }
}

/// The title is in play: no front end or pause, and a local player.
fn in_play(base: usize) -> bool {
    // SAFETY: `.data` globals of the 1.0.2.1 image.
    unsafe {
        *((base + UI_FRONTEND_ACTIVE) as *const u8) == 0
            && *((base + USER_PAUSE) as *const u8) == 0
            && *((base + MENU_PAUSE) as *const u8) == 0
            && *((base + SYS_PAUSE) as *const u8) == 0
            && ((base + LOCAL_PLAYER) as *const u64).read_unaligned() != 0
    }
}

/// The local player sits in a vehicle (any seat), in play.
pub fn in_vehicle() -> bool {
    let base = BASE.load(Ordering::Acquire);
    if base == 0 || !in_play(base) {
        return false;
    }
    // SAFETY: the 1.0.2.1 image's local player, each pointer checked.
    unsafe {
        let player = ((base + LOCAL_PLAYER) as *const u64).read_unaligned();
        if !ptr_ok(player) {
            return false;
        }
        let ped_handle = ((player + 0x9c) as *const u32).read_unaligned();
        vehicle_ped_is_in(base, player, ped_handle).is_some()
    }
}

/// # Safety
/// `map` and `pools` may be any values.
unsafe fn ecs_slot_ptr(ent_idx: usize, stride: usize, map: u64, pools: u64, comp_id: usize) -> Option<u64> {
    if ent_idx == INVALID_HANDLE_IDX as usize || !(1..=512).contains(&stride) || comp_id >= stride || !ptr_ok_u16(map) || !ptr_ok(pools) {
        return None;
    }
    // SAFETY: pointer-shaped tables, the component below the stride.
    unsafe {
        let slot = (map as *const u16).add(ent_idx * stride + comp_id).read_unaligned();
        if slot == 0xffff {
            return None;
        }
        let pool_base = ((pools + (comp_id * 16) as u64) as *const u64).read_unaligned();
        let elem_size = ((pools + (comp_id * 16 + 8) as u64) as *const u64).read_unaligned();
        if !ptr_ok(pool_base) || !(1..=0x4_0000).contains(&elem_size) {
            return None;
        }
        let comp = pool_base.checked_add(u64::from(slot).checked_mul(elem_size)?)?;
        ptr_ok(comp).then_some(comp)
    }
}

/// # Safety
/// `base` is the 1.0.2.1 image.
unsafe fn ped_comp(base: usize, ped_handle: u32, comp_id: usize) -> Option<u64> {
    if (ped_handle & 0x003e_0000) != 0x0006_0000 {
        return None;
    }
    // SAFETY: `.data` globals of the image.
    unsafe {
        let stride = ((base + PED_COMP_STRIDE) as *const u32).read_unaligned() as usize;
        let map = ((base + PED_COMP_MAP) as *const u64).read_unaligned();
        let pools = ((base + PED_COMP_POOLS) as *const u64).read_unaligned();
        ecs_slot_ptr((ped_handle & INVALID_HANDLE_IDX) as usize, stride, map, pools, comp_id)
    }
}

/// # Safety
/// `base` is the 1.0.2.1 image; `player` a checked pointer.
unsafe fn vehicle_ped_is_in(base: usize, player: u64, ped_handle: u32) -> Option<u64> {
    // SAFETY: the player checked a ped, then its vehicle components.
    unsafe {
        if ((player + 0x30) as *const u8).read() != ENTITY_TYPE_PED {
            return None;
        }
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEHICLE) {
            let flags = ((comp + 0x10) as *const u32).read_unaligned();
            let veh = ((comp + 0x898) as *const u64).read_unaligned();
            if flags & PED_IN_VEHICLE_BIT != 0 && ptr_ok(veh) && ((veh + 0x30) as *const u8).read() == ENTITY_TYPE_VEHICLE {
                return Some(veh);
            }
        }
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEH_ALT)
            && ((comp + 0xdb2) as *const u8).read() & 1 != 0
        {
            let veh = ((comp + 0xda0) as *const u64).read_unaligned();
            if ptr_ok(veh) && ((veh + 0x30) as *const u8).read() == ENTITY_TYPE_VEHICLE {
                return Some(veh);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_and_keys_parse() {
        assert_eq!(parse_pad("RS"), Some(PadBind::Buttons(0x2000)));
        assert_eq!(parse_pad("dpad_up"), Some(PadBind::Buttons(0x40)));
        assert_eq!(parse_pad("lt"), Some(PadBind::LeftTrigger));
        assert_eq!(parse_pad("none"), None);
        assert_eq!(parse_key("82"), Some(82));
        assert_eq!(parse_key("0x52"), Some(0x52));
        assert_eq!(parse_key("0"), None);
        assert_eq!(parse_key("300"), None);
    }

    #[test]
    fn the_swing_eases_in_and_out_and_takes_the_short_way() {
        assert_eq!(smoothstep(0.0), 0.0);
        assert_eq!(smoothstep(1.0), 1.0);
        assert!((smoothstep(0.5) - 0.5).abs() < 1e-6);
        assert!(smoothstep(0.1) < 0.1, "slow start");
        assert!(smoothstep(0.9) > 0.9, "slow finish");
        let pi = std::f32::consts::PI;
        assert!((wrap(1.5 * pi) + 0.5 * pi).abs() < 1e-5, "270 degrees swings back 90 the other way");
        assert!((wrap(-0.25 * pi) + 0.25 * pi).abs() < 1e-6);
    }
}
