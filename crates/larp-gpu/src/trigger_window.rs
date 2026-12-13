//! Compare half a second of frame times after a left-trigger press with the
//! preceding half second. The trigger is also used for braking and menus.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

static DOWN: AtomicBool = AtomicBool::new(false);
static PRESSES: AtomicU64 = AtomicU64::new(0);

/// Record only the edge count, with hysteresis for analog controllers.
pub fn note_left_trigger(value: f32) {
    if value >= 0.5 {
        if !DOWN.load(Relaxed) && !DOWN.swap(true, Relaxed) {
            PRESSES.fetch_add(1, Relaxed);
        }
    } else if value <= 0.25 && DOWN.load(Relaxed) {
        DOWN.store(false, Relaxed);
    }
}

#[derive(Default)]
pub(crate) struct Probe {
    seen: u64,
    recent: VecDeque<u32>,
    recent_us: u64,
    active: Option<Sample>,
    textures: [u64; 2],
}

#[derive(Default, Debug)]
pub(crate) struct Sample {
    pub before_us: u32,
    pub peak_us: u32,
    pub over_50: u32,
    pub frames: u32,
    pub made_ahead: u64,
    pub made_inline: u64,
    elapsed: u64,
}

const WINDOW_US: u64 = 500_000;

impl Probe {
    pub(crate) fn frame(&mut self, us: u32, totals: [u64; 2]) -> Option<Sample> {
        self.record(PRESSES.load(Relaxed), us, totals)
    }

    fn record(&mut self, presses: u64, us: u32, totals: [u64; 2]) -> Option<Sample> {
        if presses != self.seen {
            self.seen = presses;
            // Include the interval containing the press. Group rapid taps.
            if self.active.is_none() {
                self.active = Some(Sample {
                    before_us: self.recent.iter().copied().max().unwrap_or(0),
                    ..Default::default()
                });
            }
        }
        self.recent.push_back(us);
        self.recent_us += u64::from(us);
        while self.recent.len() > 512 || self.recent.front().is_some_and(|&first| self.recent_us - u64::from(first) >= WINDOW_US) {
            self.recent_us -= u64::from(self.recent.pop_front().unwrap());
        }
        let previous = std::mem::replace(&mut self.textures, totals);
        let sample = self.active.as_mut()?;
        sample.elapsed += u64::from(us);
        sample.frames += 1;
        sample.peak_us = sample.peak_us.max(us);
        sample.over_50 += u32::from(us > 50_000);
        sample.made_ahead += totals[0].saturating_sub(previous[0]);
        sample.made_inline += totals[1].saturating_sub(previous[1]);
        if sample.elapsed >= WINDOW_US { self.active.take() } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trigger_crossings_do_not_repeat_until_released() {
        for v in [0.0, 0.5, 0.4, 0.9, 0.25, 1.0, 1.0] {
            note_left_trigger(v);
        }
        assert_eq!(PRESSES.load(Relaxed), 2);
    }
    #[test]
    fn includes_press_interval_and_skips_stale_peaks() {
        let mut p = Probe::default();
        p.record(0, 90_000, [0, 0]);
        for _ in 0..20 {
            assert!(p.record(0, 25_000, [100, 35]).is_none());
        }
        assert!(p.record(1, 75_000, [115, 37]).is_none());
        for _ in 0..16 {
            assert!(p.record(2, 25_000, [120, 38]).is_none());
        }
        let s = p.record(2, 25_000, [121, 39]).unwrap();
        assert_eq!((s.before_us, s.peak_us, s.over_50, s.frames), (25_000, 75_000, 1, 18));
        assert_eq!((s.made_ahead, s.made_inline), (21, 4));
        assert!(p.record(2, 510_000, [121, 39]).is_none());
    }
}
