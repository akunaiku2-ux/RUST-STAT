//! Semantic motion tokens accepted by APP-0004.
//!
//! These are Nalar product tokens, not a claim that a UI framework implements them. Feature code
//! must use these values rather than introducing one-off durations or easing literals.

use std::time::Duration;

/// The six accepted duration tokens. `Instant` is also used for non-animated state updates.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DurationToken {
    Instant,
    Micro,
    Standard,
    Panel,
    Large,
    Maximum,
}

impl DurationToken {
    pub const ALL: &'static [Self] = &[
        Self::Instant,
        Self::Micro,
        Self::Standard,
        Self::Panel,
        Self::Large,
        Self::Maximum,
    ];

    pub const fn milliseconds(self) -> u64 {
        match self {
            Self::Instant => 0,
            Self::Micro => 100,
            Self::Standard => 200,
            Self::Panel => 250,
            Self::Large => 300,
            Self::Maximum => 400,
        }
    }

    pub const fn duration(self) -> Duration {
        Duration::from_millis(self.milliseconds())
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Instant => "motion.instant",
            Self::Micro => "motion.micro",
            Self::Standard => "motion.standard",
            Self::Panel => "motion.panel",
            Self::Large => "motion.large",
            Self::Maximum => "motion.maximum",
        }
    }
}

pub const MOTION_INSTANT: Duration = DurationToken::Instant.duration();
pub const MOTION_MICRO: Duration = DurationToken::Micro.duration();
pub const MOTION_STANDARD: Duration = DurationToken::Standard.duration();
pub const MOTION_PANEL: Duration = DurationToken::Panel.duration();
pub const MOTION_LARGE: Duration = DurationToken::Large.duration();
pub const MOTION_MAXIMUM: Duration = DurationToken::Maximum.duration();

/// A result card has a deliberately smaller per-card cap than the standard token.
pub const RESULT_CARD_DURATION: Duration = Duration::from_millis(120);
/// Delay between the first three result cards; later cards share a bounded final delay.
pub const RESULT_CARD_STAGGER: Duration = Duration::from_millis(20);
/// The complete result-card sequence, including the per-card duration, may not exceed this.
pub const RESULT_CARD_TOTAL: Duration = Duration::from_millis(200);
/// The latest start offset that still lets a 120 ms card finish within the 200 ms envelope.
pub const RESULT_CARD_MAX_DELAY: Duration = Duration::from_millis(80);

/// Return the bounded start offset for a zero-based result-card index.
///
/// The first three cards are 20 ms apart. The offset is capped at 80 ms, so cards after the
/// fifth share the last offset instead of creating an unbounded tail. With a 120 ms card this
/// finishes at 200 ms. Reduced motion and frame-budget degradation are applied by the scheduler.
pub fn result_card_delay(index: usize) -> Duration {
    let steps = index.min(4) as u64;
    Duration::from_millis(steps * RESULT_CARD_STAGGER.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_duration_scale_is_exact() {
        let values: Vec<u64> = DurationToken::ALL
            .iter()
            .map(|token| token.milliseconds())
            .collect();
        assert_eq!(values, [0, 100, 200, 250, 300, 400]);
    }

    #[test]
    fn result_card_sequence_is_bounded() {
        assert_eq!(result_card_delay(0), Duration::ZERO);
        assert_eq!(result_card_delay(1), Duration::from_millis(20));
        assert_eq!(result_card_delay(2), Duration::from_millis(40));
        assert_eq!(result_card_delay(3), Duration::from_millis(60));
        assert_eq!(result_card_delay(4), Duration::from_millis(80));
        assert_eq!(result_card_delay(1000), RESULT_CARD_MAX_DELAY);
        for index in 0..128 {
            assert!(result_card_delay(index) + RESULT_CARD_DURATION <= RESULT_CARD_TOTAL);
        }
    }
}
