//! Chart-side recording clock: display, warning and the one closing Stop.
//!
//! The session owner decides when a capture reaches its limit; this clock only
//! mirrors effective recording time for the countdown and never stops a capture
//! on its own.

use clicksync_core::RecordingLimits;
use std::time::Instant;

pub(crate) struct RecordingLimitState {
    limits: RecordingLimits,
    accumulated_ms: u64,
    segment_started: Option<Instant>,
    stop_issued: bool,
    reached: bool,
    warning: bool,
}

impl Default for RecordingLimitState {
    fn default() -> Self {
        Self::live()
    }
}

impl RecordingLimitState {
    pub(crate) fn live() -> Self {
        Self::new(RecordingLimits::LIVE)
    }

    pub(crate) fn chart() -> Self {
        Self::new(RecordingLimits::CHART)
    }

    fn new(limits: RecordingLimits) -> Self {
        Self {
            limits,
            accumulated_ms: 0,
            segment_started: None,
            stop_issued: false,
            reached: false,
            warning: false,
        }
    }

    pub(crate) fn limits(&self) -> RecordingLimits {
        self.limits
    }

    /// A fresh recording replaces the previous clock and its notices.
    pub(crate) fn start(&mut self, now: Instant) {
        self.accumulated_ms = 0;
        self.segment_started = Some(now);
        self.stop_issued = false;
        self.reached = false;
        self.warning = false;
    }

    pub(crate) fn pause(&mut self, now: Instant) {
        if let Some(started) = self.segment_started.take() {
            self.accumulated_ms = self
                .accumulated_ms
                .saturating_add(now.saturating_duration_since(started).as_millis() as u64);
        }
    }

    pub(crate) fn resume(&mut self, now: Instant) {
        self.segment_started = Some(now);
    }

    pub(crate) fn finish(&mut self, now: Instant, reached: bool) {
        self.pause(now);
        self.reached |= reached;
    }

    pub(crate) fn clear(&mut self) {
        self.accumulated_ms = 0;
        self.segment_started = None;
        self.stop_issued = false;
        self.reached = false;
        self.warning = false;
    }

    pub(crate) fn started(&self) -> bool {
        self.segment_started.is_some() || self.accumulated_ms > 0 || self.reached
    }

    pub(crate) fn elapsed_ms(&self, now: Instant) -> u64 {
        self.accumulated_ms
            .saturating_add(self.segment_started.map_or(0, |started| {
                now.saturating_duration_since(started).as_millis() as u64
            }))
    }

    pub(crate) fn remaining_ms(&self, now: Instant) -> u64 {
        if self.limits.max_active_ms == 0 {
            return 0;
        }
        self.limits
            .max_active_ms
            .saturating_sub(self.elapsed_ms(now))
    }

    pub(crate) fn warning_due(&self, now: Instant, total_events: usize) -> bool {
        if self.warning || self.reached {
            return false;
        }
        let time_due = self.limits.max_active_ms > 0
            && self.elapsed_ms(now) >= self.limits.max_active_ms.saturating_mul(8) / 10;
        time_due || total_events >= self.limits.warning_events_per_device
    }

    pub(crate) fn mark_warning(&mut self) {
        self.warning = true;
    }

    pub(crate) fn stop_issued(&self) -> bool {
        self.stop_issued
    }

    pub(crate) fn mark_stop_issued(&mut self) {
        self.stop_issued = true;
    }

    #[cfg(feature = "ui-restoration-probe")]
    pub(crate) fn preview_seed(&mut self, elapsed_ms: u64, warning: bool, reached: bool) {
        self.accumulated_ms = elapsed_ms;
        self.segment_started = Some(Instant::now());
        self.warning = warning;
        self.reached = reached;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn elapsed_time_counts_only_collecting_segments() {
        let mut state = RecordingLimitState::chart();
        let start = Instant::now();
        state.start(start);
        state.pause(start + Duration::from_secs(30));
        // Resume much later: the paused half hour is wall time, not recording time.
        state.resume(start + Duration::from_secs(600));
        assert_eq!(state.elapsed_ms(start + Duration::from_secs(630)), 60_000);
        assert_eq!(state.remaining_ms(start + Duration::from_secs(630)), 0);
    }

    #[test]
    fn warning_fires_once_at_eighty_percent_of_time_or_events() {
        let mut state = RecordingLimitState::chart();
        let start = Instant::now();
        state.start(start);
        assert!(!state.warning_due(start + Duration::from_millis(47_999), 0));
        assert!(state.warning_due(start + Duration::from_millis(48_000), 0));
        assert!(!state.warning_due(start, 399_999));
        assert!(state.warning_due(start, 400_000));

        let mut state = RecordingLimitState::chart();
        state.start(start);
        state.mark_warning();
        assert!(!state.warning_due(start + Duration::from_secs(60), 500_000));
    }

    #[test]
    fn clearing_returns_the_clock_to_its_initial_state() {
        let mut state = RecordingLimitState::chart();
        let start = Instant::now();
        state.start(start);
        state.mark_stop_issued();
        state.finish(start + Duration::from_secs(3), true);
        state.clear();
        assert!(!state.started());
        assert!(!state.stop_issued());
        assert_eq!(state.elapsed_ms(start), 0);
    }
}
