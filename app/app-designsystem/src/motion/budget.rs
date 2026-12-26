//! Deterministic frame-budget degradation.
//!
//! The monitor consumes durations supplied by the host. It never reads a wall clock itself, so the
//! same frame sequence produces the same policy on every runner.

use std::time::Duration;

pub const DEFAULT_FRAME_BUDGET: Duration = Duration::from_millis(16);
pub const RECOVERY_FRAMES: u8 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DegradationLevel {
    Full,
    Reduced,
    Off,
}

impl DegradationLevel {
    pub fn duration(self, duration: Duration) -> Duration {
        match self {
            Self::Full => duration,
            Self::Reduced => duration / 2,
            Self::Off => Duration::ZERO,
        }
    }
}

/// A latched, hysteretic monitor: one slow frame reduces duration, two consecutive slow frames
/// switch optional motion off, and four consecutive fast frames recover one level at a time.
#[derive(Clone, Debug)]
pub struct FrameBudgetMonitor {
    budget: Duration,
    level: DegradationLevel,
    slow_frames: u8,
    fast_frames: u8,
}

impl FrameBudgetMonitor {
    pub fn new(budget: Duration) -> Self {
        assert!(!budget.is_zero(), "frame budget must be non-zero");
        Self {
            budget,
            level: DegradationLevel::Full,
            slow_frames: 0,
            fast_frames: 0,
        }
    }

    pub const fn budget(&self) -> Duration {
        self.budget
    }

    pub const fn level(&self) -> DegradationLevel {
        self.level
    }

    pub const fn slow_frames(&self) -> u8 {
        self.slow_frames
    }

    pub const fn fast_frames(&self) -> u8 {
        self.fast_frames
    }

    pub fn observe(&mut self, frame: Duration) -> DegradationLevel {
        if frame > self.budget {
            self.fast_frames = 0;
            self.slow_frames = self.slow_frames.saturating_add(1);
            self.level = if self.slow_frames >= 2 {
                DegradationLevel::Off
            } else {
                DegradationLevel::Reduced
            };
        } else {
            self.slow_frames = 0;
            self.fast_frames = self.fast_frames.saturating_add(1);
            if self.fast_frames >= RECOVERY_FRAMES {
                self.fast_frames = 0;
                self.level = match self.level {
                    DegradationLevel::Full => DegradationLevel::Full,
                    DegradationLevel::Reduced => DegradationLevel::Full,
                    DegradationLevel::Off => DegradationLevel::Reduced,
                };
            }
        }
        self.level
    }

    /// Explicitly reset after a host workload change. Normal recovery uses `observe` instead.
    pub fn reset(&mut self) {
        self.level = DegradationLevel::Full;
        self.slow_frames = 0;
        self.fast_frames = 0;
    }
}

impl Default for FrameBudgetMonitor {
    fn default() -> Self {
        Self::new(DEFAULT_FRAME_BUDGET)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_frames_reduce_then_disable() {
        let mut monitor = FrameBudgetMonitor::default();
        assert_eq!(
            monitor.observe(Duration::from_millis(16)),
            DegradationLevel::Full
        );
        assert_eq!(
            monitor.observe(Duration::from_millis(17)),
            DegradationLevel::Reduced
        );
        assert_eq!(
            monitor.observe(Duration::from_millis(17)),
            DegradationLevel::Off
        );
        assert_eq!(
            monitor.level().duration(Duration::from_millis(200)),
            Duration::ZERO
        );
    }

    #[test]
    fn a_fast_frame_breaks_the_consecutive_slow_sequence() {
        let mut monitor = FrameBudgetMonitor::default();
        monitor.observe(Duration::from_millis(20));
        monitor.observe(Duration::from_millis(1));
        assert_eq!(
            monitor.observe(Duration::from_millis(20)),
            DegradationLevel::Reduced
        );
    }

    #[test]
    fn recovery_is_gradual_and_deterministic() {
        let mut monitor = FrameBudgetMonitor::default();
        monitor.observe(Duration::from_millis(20));
        monitor.observe(Duration::from_millis(20));
        assert_eq!(monitor.level(), DegradationLevel::Off);
        for _ in 0..4 {
            monitor.observe(Duration::from_millis(1));
        }
        assert_eq!(monitor.level(), DegradationLevel::Reduced);
        for _ in 0..4 {
            monitor.observe(Duration::from_millis(1));
        }
        assert_eq!(monitor.level(), DegradationLevel::Full);
    }

    #[test]
    fn reduced_duration_is_half_without_changing_tokens() {
        assert_eq!(
            DegradationLevel::Reduced.duration(Duration::from_millis(250)),
            Duration::from_millis(125)
        );
        assert_eq!(
            DegradationLevel::Full.duration(Duration::from_millis(250)),
            Duration::from_millis(250)
        );
    }
}
