//! Nalar's framework-independent motion foundation (A-045).
//!
//! The module supplies semantic tokens, a typed catalogue, deterministic curves and springs,
//! reduced-motion policy, frame-budget degradation, and damage-only scheduling. It does not select
//! a UI framework or claim rendered-window, UIA, hardware-frame-rate, or measured-CPU evidence.

mod budget;
mod catalog;
mod curve;
mod policy;
mod scheduler;
mod spring;
mod token;

pub use budget::{DEFAULT_FRAME_BUDGET, DegradationLevel, FrameBudgetMonitor, RECOVERY_FRAMES};
pub use catalog::{
    DamageClass, Features, MotionId, MotionSpec, Property, ReducedBehavior, Repeat, State, catalog,
};
pub use curve::{
    ACCELERATE_MIN, CubicBezier, DECELERATE_MID, DECELERATE_MIN, EASY_EASE, LINEAR,
};
pub use policy::{
    MotionPolicy, MotionPreferenceSource, MotionSourceError, StaticMotionSource,
    SystemMotionPreference,
};
pub use scheduler::{
    AnimationId, AnimationRequest, DamageRegion, Frame, MotionError, MotionSample, MotionScheduler,
    RedrawCause, RedrawRequest, StartOutcome, StartStatus,
};
pub use spring::{MOTION_SPRING, SPRING_MAXIMUM, Spring, SpringSample};
pub use token::{
    DurationToken, MOTION_INSTANT, MOTION_LARGE, MOTION_MAXIMUM, MOTION_MICRO, MOTION_PANEL,
    MOTION_STANDARD, RESULT_CARD_DURATION, RESULT_CARD_MAX_DELAY, RESULT_CARD_STAGGER,
    RESULT_CARD_TOTAL, result_card_delay,
};

/// Windows `UISettings.AnimationsEnabled` input, isolated from the deterministic policy engine.
///
/// The source is pollable at startup and from a host preference-change callback. It deliberately
/// does not create a timer or subscribe a repaint loop itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsMotionSource;

impl MotionPreferenceSource for WindowsMotionSource {
    fn read(&self) -> Result<bool, MotionSourceError> {
        platform::read_animations_enabled()
    }
}

#[cfg(windows)]
mod platform {
    use super::MotionSourceError;
    use windows::UI::ViewManagement::UISettings;

    pub fn read_animations_enabled() -> Result<bool, MotionSourceError> {
        let settings = UISettings::new().map_err(|_| MotionSourceError::QueryFailed)?;
        settings
            .AnimationsEnabled()
            .map_err(|_| MotionSourceError::QueryFailed)
    }
}

#[cfg(not(windows))]
mod platform {
    use super::MotionSourceError;

    pub fn read_animations_enabled() -> Result<bool, MotionSourceError> {
        Err(MotionSourceError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_windows_source_is_explicitly_unavailable() {
        #[cfg(not(windows))]
        {
            let source = WindowsMotionSource;
            assert_eq!(source.read(), Err(MotionSourceError::Unsupported));
            assert!(MotionPolicy::from_source(&source, false).reduced_motion());
        }
    }
}
