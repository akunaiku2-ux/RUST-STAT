//! Headless motion harness and deterministic idle evidence.

use std::time::Duration;

use app_designsystem::motion::{
    AnimationRequest, Frame, MotionError, MotionPolicy, MotionScheduler, RedrawCause, RedrawRequest,
    StartOutcome,
};

use crate::clock::DeterministicClock;

/// Owns a manual clock and a scheduler, recording every host-visible frame and redraw.
pub struct MotionHarness {
    clock: DeterministicClock,
    scheduler: MotionScheduler,
    frames: Vec<Frame>,
    redraws: Vec<RedrawRequest>,
}

impl MotionHarness {
    pub fn new(policy: MotionPolicy) -> Self {
        Self {
            clock: DeterministicClock::default(),
            scheduler: MotionScheduler::new(policy),
            frames: Vec::new(),
            redraws: Vec::new(),
        }
    }

    pub fn with_frame_budget(policy: MotionPolicy, budget: Duration) -> Self {
        Self {
            clock: DeterministicClock::default(),
            scheduler: MotionScheduler::with_frame_budget(policy, budget),
            frames: Vec::new(),
            redraws: Vec::new(),
        }
    }

    pub fn clock(&self) -> &DeterministicClock {
        &self.clock
    }

    pub fn scheduler(&self) -> &MotionScheduler {
        &self.scheduler
    }

    pub fn scheduler_mut(&mut self) -> &mut MotionScheduler {
        &mut self.scheduler
    }

    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    pub fn redraws(&self) -> &[RedrawRequest] {
        &self.redraws
    }

    pub fn start(&mut self, request: AnimationRequest) -> Result<StartOutcome, MotionError> {
        let outcome = self.scheduler.start(request, self.clock.now())?;
        self.redraws.extend(outcome.redraws.iter().copied());
        Ok(outcome)
    }

    pub fn advance(&mut self, delta: Duration) -> Frame {
        let now = self.clock.advance(delta);
        self.tick_at(now)
    }

    pub fn advance_millis(&mut self, delta: u64) -> Frame {
        self.advance(Duration::from_millis(delta))
    }

    pub fn tick(&mut self) -> Frame {
        let now = self.clock.now();
        self.tick_at(now)
    }

    pub fn observe_frame(&mut self, frame_duration: Duration) -> Frame {
        let now = self.clock.now();
        let frame = self.scheduler.observe_frame(frame_duration, now);
        self.record(frame)
    }

    pub fn set_policy(&mut self, policy: MotionPolicy) -> Frame {
        let now = self.clock.now();
        let frame = self.scheduler.set_policy(policy, now);
        self.record(frame)
    }

    pub fn cancel(&mut self, id: u64) -> Result<Frame, MotionError> {
        let now = self.clock.now();
        let frame = self.scheduler.cancel(id, now)?;
        Ok(self.record(frame))
    }

    /// Advance to each active deadline, with a bounded number of iterations for finite work.
    /// Looping progress must be cancelled explicitly and therefore is not silently run to idle.
    pub fn run_until_idle(&mut self, maximum_steps: usize) -> usize {
        let mut steps = 0;
        while !self.scheduler.is_idle() && steps < maximum_steps {
            let now = self.clock.now();
            let delta = self
                .scheduler
                .next_deadline()
                .map(|deadline| deadline.saturating_duration_since(now))
                .unwrap_or(Duration::ZERO);
            // A zero delta can occur when degradation made an active item due immediately.
            self.advance(if delta.is_zero() {
                Duration::from_nanos(1)
            } else {
                delta
            });
            steps += 1;
        }
        steps
    }

    /// Probe an idle event loop without using wall time.
    ///
    /// When a deadline exists, the probe records that a host timer would be needed and does not
    /// call it an idle pass. When no deadline exists, it defensively calls `tick` to demonstrate
    /// that even an unnecessary host call emits no animation redraw. `cpu_percent` is always
    /// `None`: these counters are scheduler evidence, not a hardware CPU measurement (A-034).
    pub fn probe_idle(&mut self, duration: Duration, step: Duration) -> IdleEvidence {
        assert!(!step.is_zero(), "idle probe step must be non-zero");
        let mut evidence = IdleEvidence {
            observed_for: duration,
            defensive_ticks: 0,
            timer_requests: 0,
            animation_redraws: 0,
            state_change_redraws: 0,
            active_animations: 0,
            next_deadline: None,
            cpu_percent: None,
        };
        let steps = duration.as_nanos() / step.as_nanos();
        for _ in 0..steps {
            self.clock.advance(step);
            if self.scheduler.next_deadline().is_some() {
                evidence.timer_requests += 1;
                continue;
            }
            evidence.defensive_ticks += 1;
            let frame = self.scheduler.tick(self.clock.now());
            for redraw in frame.redraws {
                match redraw.cause {
                    RedrawCause::AnimationFrame => evidence.animation_redraws += 1,
                    RedrawCause::StateChange | RedrawCause::DirectManipulation => {
                        evidence.state_change_redraws += 1;
                    }
                }
            }
        }
        evidence.active_animations = self.scheduler.active_len();
        evidence.next_deadline = self.scheduler.next_deadline();
        evidence
    }

    fn tick_at(&mut self, now: Duration) -> Frame {
        let frame = self.scheduler.tick(now);
        self.record(frame)
    }

    fn record(&mut self, frame: Frame) -> Frame {
        self.redraws.extend(frame.redraws.iter().copied());
        self.frames.push(frame.clone());
        frame
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdleEvidence {
    pub observed_for: Duration,
    pub defensive_ticks: usize,
    pub timer_requests: usize,
    pub animation_redraws: usize,
    pub state_change_redraws: usize,
    pub active_animations: usize,
    pub next_deadline: Option<Duration>,
    /// Deliberately `None`: no hardware/process CPU percentage is claimed by this deterministic
    /// probe. A-034 owns real process and frame measurements on named hardware.
    pub cpu_percent: Option<f64>,
}

impl IdleEvidence {
    pub fn is_scheduler_idle(&self) -> bool {
        self.active_animations == 0
            && self.next_deadline.is_none()
            && self.timer_requests == 0
            && self.animation_redraws == 0
            && self.state_change_redraws == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_designsystem::motion::{
        AnimationRequest, DamageRegion, MotionId, SystemMotionPreference,
    };

    fn policy() -> MotionPolicy {
        MotionPolicy::new(SystemMotionPreference::Enabled, false)
    }

    #[test]
    fn harness_uses_only_the_manual_clock() {
        let mut harness = MotionHarness::new(policy());
        harness
            .start(AnimationRequest::new(
                MotionId::PanelOpen,
                0.0,
                1.0,
                DamageRegion::new(0, 0, 10, 10),
            ))
            .unwrap();
        assert_eq!(harness.clock().now(), Duration::ZERO);
        harness.advance_millis(250);
        assert_eq!(harness.clock().now(), Duration::from_millis(250));
        assert!(harness.scheduler().is_idle());
    }

    #[test]
    fn idle_probe_has_no_timer_or_redraw_and_does_not_invent_cpu_data() {
        let mut harness = MotionHarness::new(policy());
        let evidence = harness.probe_idle(
            Duration::from_millis(1000),
            Duration::from_millis(16),
        );
        assert_eq!(evidence.defensive_ticks, 62);
        assert_eq!(evidence.timer_requests, 0);
        assert_eq!(evidence.animation_redraws, 0);
        assert_eq!(evidence.state_change_redraws, 0);
        assert_eq!(evidence.active_animations, 0);
        assert_eq!(evidence.next_deadline, None);
        assert_eq!(evidence.cpu_percent, None);
        assert!(evidence.is_scheduler_idle());
    }

    #[test]
    fn idle_probe_reports_active_work_instead_of_calling_it_idle() {
        let mut harness = MotionHarness::new(policy());
        harness
            .start(AnimationRequest::new(
                MotionId::ProgressIndeterminate,
                0.0,
                1.0,
                DamageRegion::new(0, 0, 10, 10),
            ))
            .unwrap();
        let evidence = harness.probe_idle(Duration::from_millis(100), Duration::from_millis(10));
        assert!(evidence.timer_requests > 0);
        assert!(!evidence.is_scheduler_idle());
    }
}
