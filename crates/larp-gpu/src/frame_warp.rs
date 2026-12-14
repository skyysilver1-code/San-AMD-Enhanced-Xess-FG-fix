//! Optional late camera rotation for the primary presentation plane.
//! The input provider only peeks at unconsumed counts. No camera or simulation writes.
use std::sync::{LazyLock, OnceLock};
mod controller;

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
        static MOUSE: std::sync::Once = std::sync::Once::new();
        MOUSE.call_once(|| tracing::info!(intel, "Frame Warp: first late mouse rotation"));
        return Some(params);
    }
    let (xy, fov) = controller::predict((*PAD)?)?;
    if let Some(v) = fov {
        effective.fov = v;
    }
    let params = rotation(xy, aspect, &effective)?;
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
