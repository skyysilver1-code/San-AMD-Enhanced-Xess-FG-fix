//! Optional late camera rotation for the primary presentation plane.
//! The input provider only peeks at unconsumed counts. No camera or simulation writes.
use std::sync::{LazyLock, OnceLock};
mod controller;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

// Count events only. No raw stick positions, user names or game paths.
#[derive(Clone, Copy)]
pub(crate) enum Event {
    Poll, NoPad, Unfocused, Menu, Trainer, Moving, Fresh, Stale, NoMotion,
    Camera, Fallback, Mouse, Internal, Capture, Denied, Format, Pipeline, Recorded, Submitted,
}
use Event::*;
static COUNTS: [AtomicU64; Submitted as usize + 1] =
    [const { AtomicU64::new(0) }; Submitted as usize + 1];

pub(crate) fn count(e: Event) {
    COUNTS[e as usize].fetch_add(1, Relaxed);
}

pub fn input_gate(connected: bool, focused: bool, menu: bool, trainer: bool) -> bool {
    count(Poll);
    let reason = if !connected { NoPad } else if trainer { Trainer } else if !focused { Unfocused }
        else if menu { Menu } else { return true };
    count(reason);
    false
}

/// Called on the serialized presentation path, including internal FG.
pub(crate) fn report(format: i32) {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let now = START.elapsed().as_secs();
    if now < NEXT.load(Relaxed) { return; }
    NEXT.store(now + 5, Relaxed);
    let get = |e: Event| COUNTS[e as usize].swap(0, Relaxed);
    tracing::info!(
        master = OPTIONS.is_some(), pad = PAD.is_some(), allow_xess = OPTIONS.is_some_and(|o| o.xess),
        lead_ms = PAD.map_or(0., |cfg| cfg.lead * 1000.), deadzone = PAD.map_or(0., |cfg| cfg.deadzone),
        intel = crate::xefg::presents(), xess_requested = crate::xefg::on(),
        internal = ?crate::dlssfg::running(), fsr_proxy = crate::fsrfg::proxy(), format,
        internal_bypass = get(Internal), capture = get(Capture), denied_srv = get(Denied),
        unsupported_format = get(Format), pipeline_unavailable = get(Pipeline),
        "Frame Warp: presentation"
    );
    tracing::info!(
        polls = get(Poll), no_pad = get(NoPad), unfocused = get(Unfocused),
        menu = get(Menu), trainer = get(Trainer), moving_polls = get(Moving),
        fresh = get(Fresh), stale = get(Stale), no_motion = get(NoMotion),
        camera_samples = get(Camera), fallback_samples = get(Fallback), mouse_samples = get(Mouse),
        recorded = get(Recorded), submitted = get(Submitted),
        "Frame Warp: interval"
    );
}


static PAD: LazyLock<Option<controller::Config>> = LazyLock::new(|| {
    (OPTIONS.is_some() && !std::env::var("LARP_FRAME_WARP_PAD").is_ok_and(|v| v.trim() == "0"))
        .then(|| controller::Config {
            deadzone: number("LARP_FRAME_WARP_PAD_DEADZONE", 0.18, 0.0, 0.9),
            invert: std::env::var("LARP_FRAME_WARP_PAD_INVERT_Y").is_ok_and(|v| v.trim() == "1"),
            lead: number("LARP_FRAME_WARP_PAD_MS", 12.0, 0.0, 30.0) * 0.001,
        })
});

pub fn controller_enabled() -> bool {
    PAD.is_some()
}

/// Called after menu filtering and before keyboard emulation.
pub fn gamepads(pads: [Option<[f32; 2]>; 4]) {
    if let Some(cfg) = *PAD {
        controller::update(pads, cfg);
    }
}

pub(crate) fn camera(matrix: [[f32; 4]; 4], fov: f32, reset: bool) {
    controller::camera(matrix, fov, reset);
}

type Peek = fn() -> Option<[f32; 2]>;
static PEEK: OnceLock<Peek> = OnceLock::new();

/// Register a nonblocking source of pending camera angles (right, down), in radians.
pub fn set_source(peek: Peek) {
    let _ = PEEK.set(peek);
}

#[derive(Clone, Copy)]
struct Options {
    xess: bool,
    gain: f32,
    limit: f32,
    fov: f32,
}

fn number(key: &str, default: f32, lo: f32, hi: f32) -> f32 {
    std::env::var(key)
        .ok()
        .and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|x| x.is_finite())
        .unwrap_or(default)
        .clamp(lo, hi)
}

static OPTIONS: LazyLock<Option<Options>> = LazyLock::new(|| {
    let on = |key| std::env::var(key).is_ok_and(|s| s.trim() == "1");
    on("LARP_FRAME_WARP").then(|| Options {
        xess: on("LARP_FRAME_WARP_XESS"),
        gain: number("LARP_FRAME_WARP_GAIN", 0.65, 0.0, 1.0),
        limit: number("LARP_FRAME_WARP_MAX_DEG", 1.5, 0.1, 4.0).to_radians(),
        fov: number("LARP_FRAME_WARP_VFOV", 60.0, 20.0, 120.0),
    })
});

// Two rows of root constants. All zeros select the original shader path.
fn rotation([x, y]: [f32; 2], aspect: f32, opt: &Options) -> Option<[f32; 8]> {
    let length = x.hypot(y);
    if !length.is_finite() || length == 0.0 || opt.gain == 0.0 || !(0.2..=8.0).contains(&aspect) {
        return None;
    }
    let scale = opt.gain.min(opt.limit / length);
    let (sy, cy) = (x * scale).sin_cos();
    let (sp, cp) = (y * scale).sin_cos();
    let v = (opt.fov.to_radians() * 0.5).tan();
    Some([sy, cy, sp, cp, v * aspect, v, 0.0, 0.0])
}

pub(crate) fn sample(size: [u32; 2]) -> Option<[f32; 8]> {
    let opts = OPTIONS.as_ref()?;
    if crate::fsrfg::proxy() || crate::dlssfg::generated_each() != 0 {
        return None;
    }
    let intel = crate::xefg::presents();
    if intel && !opts.xess {
        static WARN: std::sync::Once = std::sync::Once::new();
        WARN.call_once(|| tracing::info!("Frame Warp bypassed on XeSS FG; experimental combination requires LARP_FRAME_WARP_XESS=1"));
        return None;
    }
    let mut effective = *opts;
    if intel {
        // Depth and motion vectors still describe the original view.
        effective.limit = effective.limit.min(0.5f32.to_radians());
    }
    let aspect = size[0] as f32 / size[1] as f32;
    if let Some(params) = PEEK
        .get()
        .and_then(|peek| peek())
        .and_then(|xy| rotation(xy, aspect, &effective))
    {
        count(Mouse);
        static MOUSE: std::sync::Once = std::sync::Once::new();
        MOUSE.call_once(|| tracing::info!(intel, "Frame Warp: first late mouse rotation"));
        return Some(params);
    }
    let (xy, fov) = controller::predict((*PAD)?)?;
    if let Some(v) = fov {
        effective.fov = v;
    }
    let Some(params) = rotation(xy, aspect, &effective) else {
        count(NoMotion);
        return None;
    };
    count(if fov.is_some() { Camera } else { Fallback });
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        tracing::info!(
            intel,
            camera = fov.is_some(),
            "Frame Warp: first controller rotation"
        )
    });
    Some(params)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controller_input_is_gated() {
        assert!(input_gate(true, true, false, false));
        assert!(!input_gate(false, true, false, false));
        assert!(!input_gate(true, false, false, false));
        assert!(!input_gate(true, true, true, false));
        assert!(!input_gate(true, true, false, true));
    }

    fn options() -> Options {
        Options {
            xess: false,
            gain: 1.0,
            limit: 0.03,
            fov: 60.0,
        }
    }
    #[test]
    fn idle_and_invalid_input_bypass() {
        for xy in [[0.0; 2], [f32::NAN, 1.0], [1.0, f32::INFINITY]] {
            assert!(rotation(xy, 1.0, &options()).is_none());
        }
        assert!(rotation([1.0; 2], 0.0, &options()).is_none());
    }
    #[test]
    fn diagonal_limit_and_signs() {
        let [sy, cy, sp, cp, h, v, ..] = rotation([3.0, -4.0], 2.0, &options()).unwrap();
        assert!((sy.atan2(cy) - 0.018).abs() < 1e-6);
        assert!((sp.atan2(cp) + 0.024).abs() < 1e-6);
        assert!((h - 2.0 * v).abs() < 1e-6);
    }
}
