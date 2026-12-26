//! Deterministic clock for headless application tests.

use std::cell::Cell;
use std::time::Duration;

/// A clock source for harnesses. Production schedulers receive timestamps explicitly, so this
/// trait is intentionally small and has no sleeping or wall-clock behavior.
pub trait Clock {
    fn now(&self) -> Duration;
}

/// A manually advanced clock. It never reads `Instant`, `SystemTime`, or a platform timer.
#[derive(Debug)]
pub struct DeterministicClock {
    now: Cell<Duration>,
}

impl DeterministicClock {
    pub const fn new(start: Duration) -> Self {
        Self {
            now: Cell::new(start),
        }
    }

    pub fn from_millis(start: u64) -> Self {
        Self::new(Duration::from_millis(start))
    }

    pub fn now(&self) -> Duration {
        self.now.get()
    }

    pub fn set(&self, now: Duration) {
        self.now.set(now);
    }

    pub fn advance(&self, delta: Duration) -> Duration {
        let next = self.now.get().saturating_add(delta);
        self.now.set(next);
        next
    }

    pub fn advance_millis(&self, delta: u64) -> Duration {
        self.advance(Duration::from_millis(delta))
    }

    pub fn reset(&self) {
        self.now.set(Duration::ZERO);
    }
}

impl Default for DeterministicClock {
    fn default() -> Self {
        Self::new(Duration::ZERO)
    }
}

impl Clock for DeterministicClock {
    fn now(&self) -> Duration {
        self.now()
    }
}

/// Backwards-friendly name for callers that prefer `ManualClock` in test code.
pub type ManualClock = DeterministicClock;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_advances_only_when_asked() {
        let clock = DeterministicClock::from_millis(10);
        assert_eq!(clock.now(), Duration::from_millis(10));
        assert_eq!(clock.advance_millis(15), Duration::from_millis(25));
        assert_eq!(clock.now(), Duration::from_millis(25));
        clock.set(Duration::from_millis(100));
        assert_eq!(clock.now(), Duration::from_millis(100));
        clock.reset();
        assert_eq!(clock.now(), Duration::ZERO);
    }
}
