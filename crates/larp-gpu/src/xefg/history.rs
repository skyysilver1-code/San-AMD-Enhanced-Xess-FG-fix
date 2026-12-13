//! Hold tags through six subsequent presents AND completion of the copy submission.
//! The submission number covers our list only. It is not an Intel queue fence.

use std::collections::VecDeque;

const EXTRA_PRESENTS: u64 = 6;

pub(super) struct History<T> {
    present: u64,
    pending: Option<T>,
    kept: VecDeque<(u64, u64, T)>,
}

impl<T> History<T> {
    pub(super) fn new() -> Self {
        Self { present: 0, pending: None, kept: VecDeque::with_capacity(EXTRA_PRESENTS as usize + 1) }
    }

    pub(super) fn tag(&mut self, inputs: T) {
        debug_assert!(self.pending.is_none());
        self.pending = Some(inputs);
    }

    // Called even when generation paused. A synchronous submission has number zero.
    pub(super) fn presented(&mut self, submission: u64, finished: u64) {
        let now = self.present;
        while self.kept.front().is_some_and(|&(at, number, _)| now.wrapping_sub(at) >= EXTRA_PRESENTS && number <= finished) {
            self.kept.pop_front();
        }
        if let Some(inputs) = self.pending.take() {
            self.kept.push_back((now, submission, inputs));
        }
        self.present = now.wrapping_add(1);
    }

    // After the host drains submissions, before ResizeBuffers.
    pub(super) fn clear(&mut self) {
        self.pending = None;
        self.kept.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_through_six_more_presents_even_without_inputs() {
        let mut history = History::new();
        history.tag(1);
        history.presented(0, 0);
        for _ in 1..6 {
            history.presented(0, 0);
            assert_eq!(history.kept.len(), 1);
        }
        history.presented(0, 0);
        assert!(history.kept.is_empty());
    }

    #[test]
    fn a_late_copy_outlives_the_present_window() {
        let mut history = History::new();
        for n in 1..=12 {
            history.tag(n);
            history.presented(n, 0);
        }
        assert_eq!(history.kept.len(), 12);
        history.presented(0, 3);
        assert_eq!(history.kept.front().unwrap().2, 4);
        history.presented(0, 12);
        assert_eq!(history.kept.front().unwrap().2, 9);
    }

    #[test]
    fn normal_stream_is_bounded_and_resize_drops_back_buffers() {
        let mut history = History::new();
        history.present = u64::MAX - 3;
        for n in 0..100 {
            history.tag(n);
            history.presented(n, n);
        }
        assert_eq!(history.kept.len(), 6);
        history.tag(100);
        history.clear();
        assert!(history.kept.is_empty() && history.pending.is_none());
    }
}
