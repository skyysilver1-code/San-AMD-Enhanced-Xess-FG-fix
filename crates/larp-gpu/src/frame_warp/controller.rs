//! Predict a small angular lead from the most recent gamepad poll. A camera
//! sample is optional and is only read on the upscaler recording thread.
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(super) struct Config {
    pub deadzone: f32,
    pub invert: bool,
    pub lead: f32,
}

type Axes = [f32; 2];
type Matrix = [[f32; 4]; 4];

fn shape([x, y]: Axes, cfg: Config) -> Option<Axes> {
    let r = x.hypot(y);
    if !r.is_finite() || r <= cfg.deadzone {
        return None;
    }
    let gain = (r.min(1.0) - cfg.deadzone) / ((1.0 - cfg.deadzone) * r);
    Some([x * gain, if cfg.invert { y } else { -y } * gain])
}

#[derive(Default)]
struct Tracker {
    stick: Option<(Instant, usize, Axes)>,
    camera: Option<(Instant, Matrix, f32)>,
    // Smoothed angular speed and the stick used for that camera frame.
    motion: Option<(Axes, Axes)>,
}

static TRACKER: Mutex<Tracker> = Mutex::new(Tracker {
    stick: None,
    camera: None,
    motion: None,
});

impl Tracker {
    fn update(&mut self, now: Instant, pads: [Option<Axes>; 4], cfg: Config) {
        let latest = pads
            .into_iter()
            .enumerate()
            .find_map(|(i, p)| Some((now, i, shape(p?, cfg)?)));
        if !matches!((self.stick, latest), (Some((t,i,a)),Some((_,j,b))) if i==j
            && now.saturating_duration_since(t) <= Duration::from_millis(50)
            && a[0]*b[0]+a[1]*b[1] > 0.0)
        {
            self.motion = None;
        }
        if latest.is_some() { super::count(super::Moving); }
        self.stick = latest;
    }

    fn camera(&mut self, now: Instant, m: Matrix, fov: f32, reset: bool) {
        let dot = |a: [f32; 4], b: [f32; 4]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        if !(15.0..=140.0).contains(&fov)
            || m[..3]
                .iter()
                .any(|&row| !(0.96..=1.04).contains(&dot(row, row)))
            || dot(m[0], m[1]).abs() > 0.02
            || dot(m[1], m[2]).abs() > 0.02
            || dot(m[0], m[2]).abs() > 0.02
        {
            self.camera = None;
            self.motion = None;
            return;
        }
        let prev = self.camera.replace((now, m, fov));
        let old = self.motion.take();
        let (Some((time, base, prev_fov)), Some((_, _, stick))) = (prev, self.stick) else {
            return;
        };
        let dt = now.saturating_duration_since(time).as_secs_f32();
        if reset || !(0.002..=0.100).contains(&dt) || (prev_fov - fov).abs() > 3.0 {
            return;
        }
        // Rows are camera right, up, back. Project the new forward vector
        // into the old basis. The shader uses positive Y down.
        let z = dot(m[2], base[2]);
        if z < 0.94 {
            return;
        }
        let mut rate = [
            -dot(m[2], base[0]).atan2(z) / dt,
            dot(m[2], base[1]).atan2(z) / dt,
        ];
        if let Some((previous, _)) = old {
            for i in 0..2 {
                let tau = if rate[i].abs() < 0.35 { 0.12 } else { 0.025 };
                if previous[i] * rate[i] > 0.0 {
                    rate[i] += (previous[i] - rate[i]) * (-dt / tau).exp();
                }
            }
        }
        self.motion = Some((rate, stick));
    }

    fn predict(&self, now: Instant, cfg: Config) -> Option<(Axes, Option<f32>)> {
        let (t, _, stick) = self.stick?;
        if now.saturating_duration_since(t) > Duration::from_millis(50) {
            super::count(super::Stale);
            return None;
        }
        super::count(super::Fresh);
        if let Some((_, _, fov)) = self
            .camera
            .filter(|(at, _, _)| now.saturating_duration_since(*at) < Duration::from_millis(120))
        {
            let Some((rate, held)) = self.motion else {
                super::count(super::NoMotion);
                return None;
            };
            let mut result = [0.0; 2];
            for i in 0..2 {
                if rate[i] * stick[i] > 0.0 && held[i] * stick[i] > 0.0 && rate[i].abs() > 0.018 {
                    let ratio = (stick[i] / held[i]).min(1.25);
                    result[i] = rate[i].clamp(-5.0, 5.0) * ratio * cfg.lead;
                }
            }
            return Some((result, Some(fov)));
        }
        // Without a layer upscaler there is no viewport sample.
        Some(([stick[0] * 2.1 * cfg.lead, stick[1] * 1.4 * cfg.lead], None))
    }
}

pub(super) fn update(pads: [Option<Axes>; 4], cfg: Config) {
    if let Ok(mut t) = TRACKER.lock() {
        t.update(Instant::now(), pads, cfg);
    }
}
pub(super) fn camera(matrix: Matrix, fov: f32, reset: bool) {
    if let Ok(mut t) = TRACKER.try_lock() {
        t.camera(Instant::now(), matrix, fov, reset);
    }
}
pub(super) fn predict(cfg: Config) -> Option<(Axes, Option<f32>)> {
    TRACKER.try_lock().ok()?.predict(Instant::now(), cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    const CFG: Config = Config {
        deadzone: 0.18,
        lead: 0.012,
        invert: false,
    };
    fn pad(x: f32) -> [Option<Axes>; 4] {
        [None, Some([x, 0.0]), None, None]
    }
    fn yaw(theta: f32) -> Matrix {
        let (s, c) = theta.sin_cos();
        [
            [c, 0., s, 0.],
            [0., 1., 0., 0.],
            [-s, 0., c, 0.],
            [0., 0., 0., 1.],
        ]
    }
    #[test]
    fn sticks() {
        assert!(shape([0.1, 0.1], CFG).is_none());
        assert!(shape([f32::NAN, 0.0], CFG).is_none());
        let [x, y] = shape([1., 1.], CFG).unwrap();
        assert!(x > 0. && y < 0. && (x.hypot(y) - 1.).abs() < 1e-5);
        assert_eq!(
            shape(
                [0., 1.],
                Config {
                    invert: true,
                    ..CFG
                }
            ),
            Some([0., 1.])
        );
    }
    #[test]
    fn stale_disconnect_and_center() {
        let mut t = Tracker::default();
        let at = Instant::now();
        t.update(at, pad(0.8), CFG);
        let (xy, fov) = t.predict(at, CFG).unwrap();
        assert!(xy[0] > 0.0 && fov.is_none());
        assert!(t.predict(at + Duration::from_millis(51), CFG).is_none());
        t.update(at, pad(0.0), CFG);
        assert!(t.predict(at, CFG).is_none());
        t.update(at, pad(1.0), CFG);
        t.update(at, [None; 4], CFG);
        assert!(t.predict(at, CFG).is_none());
    }
    #[test]
    fn camera_speed_release_reversal_reset() {
        let mut t = Tracker::default();
        let at = Instant::now();
        let step = Duration::from_millis(20);
        t.update(at, pad(0.7), CFG);
        t.camera(at, yaw(0.), 70., false);
        t.camera(at + step, yaw(0.02), 70., false);
        let (angles, fov) = t.predict(at + step, CFG).unwrap();
        assert_eq!(fov, Some(70.));
        assert!((angles[0] - 0.012).abs() < 1e-5);
        t.update(at + step, pad(-0.7), CFG);
        assert!(t.predict(at + step, CFG).is_none());
        t.camera(at + step * 2, yaw(0.), 70., false);
        assert!(t.predict(at + step * 2, CFG).unwrap().0[0] < 0.);
        t.camera(at + step * 3, yaw(-0.02), 70., true);
        assert!(t.predict(at + step * 3, CFG).is_none());
        t.update(at + step * 3, pad(0.), CFG);
        assert!(t.predict(at + step * 3, CFG).is_none());
    }
}
