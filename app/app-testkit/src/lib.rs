//! Headless test utilities for Nalar's framework-independent application foundation.
//!
//! This crate intentionally contains no production fake engine or window. A-045 currently needs
//! only the deterministic clock, preference fake, and motion harness; other test doubles can be
//! added by their owning tasks without changing the motion scheduler.

mod clock;
mod harness;
mod source;

pub use clock::{Clock, DeterministicClock, ManualClock};
pub use harness::{IdleEvidence, MotionHarness};
pub use source::FakeMotionSource;

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use app_designsystem::motion::{
        AnimationRequest, DamageRegion, DegradationLevel, MotionId, MotionPolicy, MotionScheduler,
        RedrawCause, SystemMotionPreference, catalog,
    };

    use crate::{FakeMotionSource, MotionHarness};

    fn full() -> MotionPolicy {
        MotionPolicy::new(SystemMotionPreference::Enabled, false)
    }

    fn region(id: i32) -> DamageRegion {
        DamageRegion::new(id, 0, 24, 24)
    }

    #[test]
    fn complete_catalog_has_deterministic_initial_final_and_idle_evidence() {
        let mut checked = 0usize;
        for spec in catalog() {
            let mut harness = MotionHarness::new(full());
            let request = AnimationRequest::new(spec.id, 2.0, 6.0, region(checked as i32));
            let outcome = harness.start(request).unwrap();
            if spec.is_direct() {
                assert_eq!(outcome.redraws[0].cause, RedrawCause::DirectManipulation);
            } else if spec.duration.is_zero() {
                assert_eq!(outcome.sample.value, 6.0, "{:?}", spec.id);
            } else {
                let id = outcome.animation_id.unwrap();
                let initial = harness.tick();
                assert_eq!(initial.redraws[0].sample.value, 2.0, "{:?}", spec.id);
                if spec.repeat == app_designsystem::motion::Repeat::Loop {
                    harness.advance(spec.duration);
                    assert!(!harness.scheduler().is_idle());
                    harness.cancel(id).unwrap();
                } else {
                    harness.advance(spec.duration);
                    assert_eq!(
                        harness.redraws().last().unwrap().sample.value,
                        6.0,
                        "{:?}",
                        spec.id
                    );
                }
            }
            assert!(harness.scheduler().is_idle(), "{:?}", spec.id);
            let idle = harness.probe_idle(Duration::from_millis(64), Duration::from_millis(16));
            assert!(idle.is_scheduler_idle(), "{:?}", spec.id);
            assert_eq!(idle.cpu_percent, None);
            checked += 1;
        }
        assert_eq!(checked, app_designsystem::motion::MotionId::ALL.len());
    }

    #[test]
    fn reduced_source_change_finishes_active_work_without_restart() {
        let source = FakeMotionSource::new(true);
        let mut harness = MotionHarness::new(MotionPolicy::from_source(&source, false));
        harness
            .start(AnimationRequest::new(
                MotionId::InfoBarOpen,
                0.0,
                1.0,
                region(1),
            ))
            .unwrap();
        harness.advance_millis(20);
        source.set_enabled(false);
        let policy = MotionPolicy::from_source(&source, false);
        let frame = harness.set_policy(policy);
        assert!(frame.is_idle());
        assert_eq!(frame.redraws[0].sample.value, 1.0);
        let outcome = harness
            .start(AnimationRequest::new(
                MotionId::PanelOpen,
                0.0,
                1.0,
                region(2),
            ))
            .unwrap();
        assert_eq!(outcome.animation_id, None);
        assert_eq!(outcome.sample.value, 1.0);
    }

    #[test]
    fn budget_sequence_is_reproducible_across_two_harnesses() {
        let run = || {
            let mut harness = MotionHarness::with_frame_budget(full(), Duration::from_millis(16));
            harness
                .start(AnimationRequest::new(
                    MotionId::PanelOpen,
                    0.0,
                    1.0,
                    region(1),
                ))
                .unwrap();
            let first = harness.observe_frame(Duration::from_millis(20));
            harness.advance_millis(125);
            harness
                .start(AnimationRequest::new(
                    MotionId::ToastOpen,
                    0.0,
                    1.0,
                    region(2),
                ))
                .unwrap();
            let second = harness.observe_frame(Duration::from_millis(20));
            (
                first.degradation,
                second.degradation,
                harness.redraws().to_vec(),
            )
        };
        let left = run();
        let right = run();
        assert_eq!(left.0, DegradationLevel::Reduced);
        assert_eq!(left.1, DegradationLevel::Off);
        assert_eq!(left, right);
    }

    #[test]
    fn scheduler_can_be_driven_without_harness_or_wall_clock() {
        let mut scheduler = MotionScheduler::new(full());
        let request = AnimationRequest::new(MotionId::TabChange, 0.0, 1.0, region(1));
        scheduler
            .start(request, Duration::from_millis(100))
            .unwrap();
        assert!(scheduler.next_deadline().is_some());
        scheduler.tick(Duration::from_millis(350));
        assert!(scheduler.is_idle());
    }
}
