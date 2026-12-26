//! Framework-independent animation scheduling and damage-only redraw requests.
//!
//! The scheduler has no thread, timer, or wall-clock read. A host supplies a timestamp to `start`,
//! `tick`, and `observe_frame`. `next_deadline` is `None` at rest, so a host can keep its event loop
//! idle instead of manufacturing animation frames.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::time::Duration;

use super::budget::{DegradationLevel, FrameBudgetMonitor};
use super::catalog::{Curve, MotionId, MotionSpec, ReducedBehavior, Repeat};
use super::policy::MotionPolicy;

pub type AnimationId = u64;

/// A non-empty logical-pixel rectangle. The scheduler never substitutes a full-window region.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DamageRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl DamageRegion {
    pub const fn new(x: i32, y: i32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn is_valid(self) -> bool {
        self.width > 0 && self.height > 0
    }

    pub const fn area(self) -> u64 {
        self.width as u64 * self.height as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationRequest {
    pub motion: MotionId,
    pub from: f64,
    pub to: f64,
    pub initial_velocity: f64,
    pub delay: Duration,
    pub damage: DamageRegion,
}

impl AnimationRequest {
    pub const fn new(motion: MotionId, from: f64, to: f64, damage: DamageRegion) -> Self {
        Self {
            motion,
            from,
            to,
            initial_velocity: 0.0,
            delay: Duration::ZERO,
            damage,
        }
    }

    pub const fn with_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    pub const fn with_initial_velocity(mut self, velocity: f64) -> Self {
        self.initial_velocity = velocity;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSample {
    pub value: f64,
    pub velocity: f64,
    pub progress: f64,
}

impl MotionSample {
    const fn new(value: f64, velocity: f64, progress: f64) -> Self {
        Self {
            value,
            velocity,
            progress,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RedrawCause {
    AnimationFrame,
    StateChange,
    DirectManipulation,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RedrawRequest {
    pub animation_id: Option<AnimationId>,
    pub region: DamageRegion,
    pub cause: RedrawCause,
    pub sample: MotionSample,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartStatus {
    Running,
    Completed,
    Static,
    Direct,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StartOutcome {
    pub animation_id: Option<AnimationId>,
    pub status: StartStatus,
    pub sample: MotionSample,
    pub redraws: Vec<RedrawRequest>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub redraws: Vec<RedrawRequest>,
    pub completed: Vec<AnimationId>,
    pub cancelled: Vec<AnimationId>,
    pub active: usize,
    pub next_deadline: Option<Duration>,
    pub timer_required: bool,
    pub degradation: DegradationLevel,
}

impl Frame {
    fn new(degradation: DegradationLevel) -> Self {
        Self {
            redraws: Vec::new(),
            completed: Vec::new(),
            cancelled: Vec::new(),
            active: 0,
            next_deadline: None,
            timer_required: false,
            degradation,
        }
    }

    pub fn is_idle(&self) -> bool {
        self.active == 0 && self.next_deadline.is_none() && !self.timer_required
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotionError {
    InvalidValue,
    InvalidRegion,
    InvalidCurve,
    UnknownAnimation,
}

impl Display for MotionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidValue => {
                formatter.write_str("animation values and velocity must be finite")
            }
            Self::InvalidRegion => formatter.write_str("damage region must be non-empty"),
            Self::InvalidCurve => formatter.write_str("animation curve parameters are invalid"),
            Self::UnknownAnimation => formatter.write_str("animation ID is not active"),
        }
    }
}

impl Error for MotionError {}

#[derive(Clone, Copy, Debug)]
struct ActiveAnimation {
    request: AnimationRequest,
    spec: MotionSpec,
    started_at: Duration,
    last_sample: Option<MotionSample>,
}

#[derive(Clone, Copy, Debug)]
struct ActiveSample {
    sample: MotionSample,
    finished: bool,
    force_redraw: bool,
    before_delay: bool,
}

/// A deterministic scheduler. Cloning is intentionally not exposed: animation IDs and deadlines
/// belong to one host event loop.
pub struct MotionScheduler {
    policy: MotionPolicy,
    budget: FrameBudgetMonitor,
    animations: BTreeMap<AnimationId, ActiveAnimation>,
    next_id: AnimationId,
    now: Duration,
}

impl MotionScheduler {
    pub fn new(policy: MotionPolicy) -> Self {
        Self::with_frame_budget(policy, super::budget::DEFAULT_FRAME_BUDGET)
    }

    pub fn with_frame_budget(policy: MotionPolicy, budget: Duration) -> Self {
        Self {
            policy,
            budget: FrameBudgetMonitor::new(budget),
            animations: BTreeMap::new(),
            next_id: 1,
            now: Duration::ZERO,
        }
    }

    pub const fn policy(&self) -> MotionPolicy {
        self.policy
    }

    pub const fn degradation(&self) -> DegradationLevel {
        self.budget.level()
    }

    pub fn active_len(&self) -> usize {
        self.animations.len()
    }

    pub fn is_idle(&self) -> bool {
        self.animations.is_empty()
    }

    /// Start one catalog entry. Immediate state changes return one `StateChange` redraw; running
    /// animations return no redraw until `tick`, which makes initial-state observation explicit.
    pub fn start(
        &mut self,
        request: AnimationRequest,
        now: Duration,
    ) -> Result<StartOutcome, MotionError> {
        self.now = now;
        validate_request(request)?;
        let spec = request.motion.spec();
        validate_spec(spec)?;

        if spec.is_direct() {
            let sample = MotionSample::new(request.to, 0.0, 1.0);
            return Ok(StartOutcome {
                animation_id: None,
                status: StartStatus::Direct,
                sample,
                redraws: vec![RedrawRequest {
                    animation_id: None,
                    region: request.damage,
                    cause: RedrawCause::DirectManipulation,
                    sample,
                }],
            });
        }

        let duration = self.effective_duration(spec);
        let static_indicator = spec.repeat == Repeat::Loop
            && (self.policy.reduced_motion() || self.degradation() == DegradationLevel::Off);
        if duration.is_zero() || matches!(spec.curve, Curve::Discrete) {
            let sample = if static_indicator
                || spec.reduced == ReducedBehavior::StaticIndicator && self.policy.reduced_motion()
            {
                MotionSample::new(request.from, 0.0, 0.0)
            } else {
                final_sample(request)
            };
            let status = if static_indicator
                || spec.reduced == ReducedBehavior::StaticIndicator && self.policy.reduced_motion()
            {
                StartStatus::Static
            } else {
                StartStatus::Completed
            };
            return Ok(StartOutcome {
                animation_id: None,
                status,
                sample,
                redraws: vec![RedrawRequest {
                    animation_id: None,
                    region: request.damage,
                    cause: RedrawCause::StateChange,
                    sample,
                }],
            });
        }

        let id = self.next_id;
        self.next_id = self
            .next_id
            .checked_add(1)
            .expect("animation ID space exhausted");
        self.animations.insert(
            id,
            ActiveAnimation {
                request,
                spec,
                started_at: now,
                last_sample: None,
            },
        );
        let sample = MotionSample::new(request.from, request.initial_velocity, 0.0);
        Ok(StartOutcome {
            animation_id: Some(id),
            status: StartStatus::Running,
            sample,
            redraws: Vec::new(),
        })
    }

    /// Advance all active animations to `now`. Idle calls are harmless and produce no redraw or
    /// deadline; well-behaved hosts should not call this when `next_deadline` is `None`.
    pub fn tick(&mut self, now: Duration) -> Frame {
        self.now = now;
        let mut frame = Frame::new(self.degradation());
        let ids: Vec<AnimationId> = self.animations.keys().copied().collect();
        for id in ids {
            let Some(active) = self.animations.get(&id).copied() else {
                continue;
            };
            let sampled = self.sample_active(active, now);
            if sampled.before_delay {
                continue;
            }
            let changed = active
                .last_sample
                .is_none_or(|previous| !same_sample(previous, sampled.sample));
            if changed || sampled.force_redraw || sampled.finished {
                frame.redraws.push(RedrawRequest {
                    animation_id: Some(id),
                    region: active.request.damage,
                    cause: RedrawCause::AnimationFrame,
                    sample: sampled.sample,
                });
                if let Some(current) = self.animations.get_mut(&id) {
                    current.last_sample = Some(sampled.sample);
                }
            }
            if sampled.finished {
                frame.completed.push(id);
                self.animations.remove(&id);
            }
        }
        self.finish_frame(&mut frame);
        frame
    }

    /// Observe a host frame duration and apply degradation immediately. `Off` finishes active
    /// optional motion with exact final values; `Reduced` shortens the remaining timeline.
    pub fn observe_frame(&mut self, frame_duration: Duration, now: Duration) -> Frame {
        self.now = now;
        let previous = self.degradation();
        let next = self.budget.observe(frame_duration);
        if next == DegradationLevel::Off && previous != DegradationLevel::Off {
            self.finish_all(now)
        } else {
            self.tick(now)
        }
    }

    /// Apply a new OS/user policy. Turning reduction on settles active optional motion immediately;
    /// turning it off does not restart animations that were already settled.
    pub fn set_policy(&mut self, policy: MotionPolicy, now: Duration) -> Frame {
        self.policy = policy;
        self.now = now;
        if policy.reduced_motion() {
            self.finish_all(now)
        } else {
            self.tick(now)
        }
    }

    /// Cancel one active animation, preserving its current value and emitting only its damage.
    pub fn cancel(&mut self, id: AnimationId, now: Duration) -> Result<Frame, MotionError> {
        self.now = now;
        let active = self
            .animations
            .remove(&id)
            .ok_or(MotionError::UnknownAnimation)?;
        let sampled = self.sample_active(active, now);
        let sample = if sampled.before_delay {
            MotionSample::new(active.request.from, active.request.initial_velocity, 0.0)
        } else {
            sampled.sample
        };
        let mut frame = Frame::new(self.degradation());
        frame.cancelled.push(id);
        frame.redraws.push(RedrawRequest {
            animation_id: Some(id),
            region: active.request.damage,
            cause: RedrawCause::StateChange,
            sample,
        });
        self.finish_frame(&mut frame);
        Ok(frame)
    }

    /// Return the next host deadline, or `None` when no animation timer is needed.
    pub fn next_deadline(&self) -> Option<Duration> {
        let mut next: Option<Duration> = None;
        for active in self.animations.values() {
            let candidate = self.active_deadline(active);
            next = Some(next.map_or(candidate, |current| current.min(candidate)));
        }
        next
    }

    /// Inspect a sample without advancing or emitting a redraw. Before a delayed start this
    /// returns `None`; after a finite animation has completed its ID is no longer present.
    pub fn sample(&self, id: AnimationId, now: Duration) -> Option<MotionSample> {
        let active = self.animations.get(&id).copied()?;
        let sampled = self.sample_active(active, now);
        (!sampled.before_delay).then_some(sampled.sample)
    }

    fn effective_duration(&self, spec: MotionSpec) -> Duration {
        if spec.essential {
            return spec.duration;
        }
        if self.policy.reduced_motion() {
            return Duration::ZERO;
        }
        self.degradation().duration(spec.duration)
    }

    fn effective_delay(&self, spec: MotionSpec, delay: Duration) -> Duration {
        if spec.essential {
            return delay;
        }
        if self.policy.reduced_motion() {
            return Duration::ZERO;
        }
        self.degradation().duration(delay)
    }

    fn sample_active(&self, active: ActiveAnimation, now: Duration) -> ActiveSample {
        let delay = self.effective_delay(active.spec, active.request.delay);
        let start = active.started_at.saturating_add(delay);
        if now < start {
            return ActiveSample {
                sample: MotionSample::new(
                    active.request.from,
                    active.request.initial_velocity,
                    0.0,
                ),
                finished: false,
                force_redraw: false,
                before_delay: true,
            };
        }
        let elapsed = now.saturating_sub(start);
        let duration = self.effective_duration(active.spec);
        if duration.is_zero() {
            let static_indicator = active.spec.repeat == Repeat::Loop
                && (self.policy.reduced_motion() || self.degradation() == DegradationLevel::Off);
            return ActiveSample {
                sample: if static_indicator {
                    MotionSample::new(active.request.from, 0.0, 0.0)
                } else {
                    final_sample(active.request)
                },
                finished: true,
                force_redraw: true,
                before_delay: false,
            };
        }

        if active.spec.repeat == Repeat::Loop {
            let duration_nanos = duration.as_nanos();
            let elapsed_nanos = elapsed.as_nanos();
            let phase_nanos = elapsed_nanos % duration_nanos;
            let phase = duration_from_nanos(phase_nanos);
            let t = phase_nanos as f64 / duration_nanos as f64;
            let sample = sample_curve(active.request, active.spec, t, phase);
            return ActiveSample {
                sample,
                finished: false,
                force_redraw: phase_nanos == 0 && elapsed_nanos != 0,
                before_delay: false,
            };
        }

        if elapsed >= duration {
            return ActiveSample {
                sample: final_sample(active.request),
                finished: true,
                force_redraw: true,
                before_delay: false,
            };
        }
        let t = elapsed.as_secs_f64() / duration.as_secs_f64();
        ActiveSample {
            sample: sample_curve(active.request, active.spec, t, elapsed),
            finished: false,
            force_redraw: false,
            before_delay: false,
        }
    }

    fn active_deadline(&self, active: &ActiveAnimation) -> Duration {
        let delay = self.effective_delay(active.spec, active.request.delay);
        let start = active.started_at.saturating_add(delay);
        if self.now < start {
            return start;
        }
        let duration = self.effective_duration(active.spec);
        if duration.is_zero() {
            return self.now;
        }
        let elapsed = self.now.saturating_sub(start);
        if active.spec.repeat == Repeat::Loop {
            let duration_nanos = duration.as_nanos();
            let phase_nanos = elapsed.as_nanos() % duration_nanos;
            let remaining = duration_nanos - phase_nanos;
            return self.now.saturating_add(duration_from_nanos(remaining));
        }
        let end = start.saturating_add(duration);
        if end > self.now { end } else { self.now }
    }

    fn finish_all(&mut self, now: Duration) -> Frame {
        self.now = now;
        let mut frame = Frame::new(self.degradation());
        let animations = std::mem::take(&mut self.animations);
        for (id, active) in animations {
            let static_indicator = active.spec.repeat == Repeat::Loop
                && (self.policy.reduced_motion() || self.degradation() == DegradationLevel::Off);
            let sample = if static_indicator {
                MotionSample::new(active.request.from, 0.0, 0.0)
            } else {
                final_sample(active.request)
            };
            frame.completed.push(id);
            frame.redraws.push(RedrawRequest {
                animation_id: Some(id),
                region: active.request.damage,
                cause: RedrawCause::StateChange,
                sample,
            });
        }
        self.finish_frame(&mut frame);
        frame
    }

    fn finish_frame(&self, frame: &mut Frame) {
        frame.active = self.animations.len();
        frame.next_deadline = self.next_deadline();
        frame.timer_required = !self.animations.is_empty();
        frame.degradation = self.degradation();
    }
}

impl Default for MotionScheduler {
    fn default() -> Self {
        Self::new(MotionPolicy::new(
            super::policy::SystemMotionPreference::Enabled,
            false,
        ))
    }
}

fn validate_request(request: AnimationRequest) -> Result<(), MotionError> {
    if !request.from.is_finite() || !request.to.is_finite() || !request.initial_velocity.is_finite()
    {
        return Err(MotionError::InvalidValue);
    }
    if !request.damage.is_valid() {
        return Err(MotionError::InvalidRegion);
    }
    Ok(())
}

fn validate_spec(spec: MotionSpec) -> Result<(), MotionError> {
    match spec.curve {
        Curve::Cubic(curve) if !curve.is_valid() => Err(MotionError::InvalidCurve),
        Curve::Spring(spring) if !spring.is_valid() => Err(MotionError::InvalidCurve),
        _ => Ok(()),
    }
}

fn final_sample(request: AnimationRequest) -> MotionSample {
    MotionSample::new(request.to, 0.0, 1.0)
}

fn sample_curve(
    request: AnimationRequest,
    spec: MotionSpec,
    t: f64,
    elapsed: Duration,
) -> MotionSample {
    match spec.curve {
        Curve::Cubic(curve) => {
            let progress = curve.evaluate(t);
            MotionSample::new(
                interpolate(request.from, request.to, progress),
                0.0,
                progress,
            )
        }
        Curve::Spring(spring) => {
            let sample = spring.sample(elapsed, request.from, request.to, request.initial_velocity);
            let progress = if request.from == request.to {
                t
            } else {
                (sample.value - request.from) / (request.to - request.from)
            };
            MotionSample::new(sample.value, sample.velocity, progress)
        }
        Curve::Discrete => {
            if t >= 1.0 {
                final_sample(request)
            } else {
                MotionSample::new(request.from, 0.0, 0.0)
            }
        }
        Curve::Direct => MotionSample::new(request.to, 0.0, 1.0),
    }
}

fn interpolate(from: f64, to: f64, progress: f64) -> f64 {
    if progress <= 0.0 {
        from
    } else if progress >= 1.0 {
        to
    } else {
        from + (to - from) * progress
    }
}

fn same_sample(left: MotionSample, right: MotionSample) -> bool {
    left.value.to_bits() == right.value.to_bits()
        && left.velocity.to_bits() == right.velocity.to_bits()
        && left.progress.to_bits() == right.progress.to_bits()
}

fn duration_from_nanos(nanos: u128) -> Duration {
    let seconds = nanos / 1_000_000_000;
    let subsecond = (nanos % 1_000_000_000) as u32;
    if seconds > u64::MAX as u128 {
        Duration::MAX
    } else {
        Duration::new(seconds as u64, subsecond)
    }
}

#[cfg(test)]
mod tests {
    use super::super::catalog::MotionId;
    use super::super::policy::SystemMotionPreference;
    use super::super::token::result_card_delay;
    use super::*;

    fn region(x: i32) -> DamageRegion {
        DamageRegion::new(x, 10, 20, 30)
    }

    fn full() -> MotionPolicy {
        MotionPolicy::new(SystemMotionPreference::Enabled, false)
    }

    fn reduced() -> MotionPolicy {
        MotionPolicy::new(SystemMotionPreference::Disabled, false)
    }

    #[test]
    fn finite_animation_has_exact_initial_and_final_states() {
        let mut scheduler = MotionScheduler::new(full());
        let request = AnimationRequest::new(MotionId::PanelOpen, 2.0, 8.0, region(1));
        let started = scheduler.start(request, Duration::ZERO).unwrap();
        let id = started.animation_id.unwrap();
        assert_eq!(started.status, StartStatus::Running);
        assert_eq!(started.sample.value, 2.0);
        let initial = scheduler.tick(Duration::ZERO);
        assert_eq!(initial.redraws.len(), 1);
        assert_eq!(initial.redraws[0].sample.value, 2.0);
        assert_eq!(initial.redraws[0].region, region(1));
        assert!(initial.next_deadline.is_some());
        let final_frame = scheduler.tick(MotionId::PanelOpen.spec().duration);
        assert_eq!(final_frame.completed, [id]);
        assert_eq!(final_frame.redraws.last().unwrap().sample.value, 8.0);
        assert!(final_frame.is_idle());
        assert!(scheduler.next_deadline().is_none());
        let idle =
            scheduler.tick(MotionId::PanelOpen.spec().duration + Duration::from_millis(1000));
        assert!(idle.redraws.is_empty());
        assert!(idle.is_idle());
    }

    #[test]
    fn every_finite_catalog_entry_reaches_its_requested_final_value() {
        for spec in super::super::catalog::catalog() {
            if spec.repeat == Repeat::Loop || spec.is_direct() || spec.duration.is_zero() {
                continue;
            }
            let mut scheduler = MotionScheduler::new(full());
            let request = AnimationRequest::new(spec.id, -3.0, 7.0, region(2));
            let started = scheduler.start(request, Duration::ZERO).unwrap();
            let id = started.animation_id.unwrap();
            let initial = scheduler.tick(Duration::ZERO);
            assert_eq!(initial.redraws[0].sample.value, -3.0, "{:?}", spec.id);
            let final_frame = scheduler.tick(spec.duration + Duration::from_millis(1));
            assert_eq!(final_frame.completed, [id], "{:?}", spec.id);
            assert_eq!(
                final_frame.redraws.last().unwrap().sample.value,
                7.0,
                "{:?}",
                spec.id
            );
            assert!(scheduler.is_idle(), "{:?}", spec.id);
        }
    }

    #[test]
    fn reduced_motion_is_instant_and_has_no_animation_timer() {
        let mut scheduler = MotionScheduler::new(reduced());
        for spec in super::super::catalog::catalog() {
            if spec.is_direct() {
                continue;
            }
            let request = AnimationRequest::new(spec.id, 1.0, 9.0, region(3));
            let outcome = scheduler.start(request, Duration::ZERO).unwrap();
            assert_eq!(outcome.animation_id, None, "{:?}", spec.id);
            assert!(scheduler.is_idle(), "{:?}", spec.id);
            assert!(outcome.redraws.iter().all(|redraw| {
                redraw.cause == RedrawCause::StateChange && redraw.region == region(3)
            }));
            if spec.repeat == Repeat::Loop {
                assert_eq!(outcome.status, StartStatus::Static);
            } else {
                assert_eq!(outcome.sample.value, 9.0, "{:?}", spec.id);
            }
        }
    }

    #[test]
    fn policy_change_settles_running_animation_and_preserves_final_state() {
        let mut scheduler = MotionScheduler::new(full());
        let request = AnimationRequest::new(MotionId::DialogOpen, 0.0, 1.0, region(4));
        scheduler.start(request, Duration::ZERO).unwrap();
        scheduler.tick(Duration::from_millis(50));
        let frame = scheduler.set_policy(reduced(), Duration::from_millis(75));
        assert!(frame.is_idle());
        assert_eq!(frame.redraws.len(), 1);
        assert_eq!(frame.redraws[0].cause, RedrawCause::StateChange);
        assert_eq!(frame.redraws[0].sample.value, 1.0);
        assert!(scheduler.next_deadline().is_none());
    }

    #[test]
    fn redraws_are_limited_to_each_damaged_region() {
        let mut scheduler = MotionScheduler::new(full());
        scheduler
            .start(
                AnimationRequest::new(MotionId::PanelOpen, 0.0, 1.0, region(10)),
                Duration::ZERO,
            )
            .unwrap();
        scheduler
            .start(
                AnimationRequest::new(MotionId::ToastOpen, 0.0, 1.0, region(20)),
                Duration::ZERO,
            )
            .unwrap();
        let frame = scheduler.tick(Duration::from_millis(20));
        assert_eq!(frame.redraws.len(), 2);
        assert!(
            frame
                .redraws
                .iter()
                .any(|redraw| redraw.region == region(10))
        );
        assert!(
            frame
                .redraws
                .iter()
                .any(|redraw| redraw.region == region(20))
        );
        assert!(
            frame
                .redraws
                .iter()
                .all(|redraw| redraw.region.area() == 600)
        );
    }

    #[test]
    fn delayed_result_cards_have_bounded_stagger() {
        let mut scheduler = MotionScheduler::new(full());
        for index in 0..12 {
            scheduler
                .start(
                    AnimationRequest::new(
                        MotionId::ResultCardEnter,
                        0.0,
                        1.0,
                        region(index as i32),
                    )
                    .with_delay(result_card_delay(index)),
                    Duration::ZERO,
                )
                .unwrap();
        }
        let before = scheduler.tick(Duration::from_millis(19));
        assert_eq!(before.redraws.len(), 1); // only card zero has started
        let all_done = scheduler.tick(super::super::token::RESULT_CARD_TOTAL);
        assert_eq!(all_done.completed.len(), 12);
        assert!(all_done.is_idle());
    }

    #[test]
    fn frame_budget_degrades_active_and_new_animations() {
        let mut scheduler = MotionScheduler::with_frame_budget(full(), Duration::from_millis(16));
        scheduler
            .start(
                AnimationRequest::new(MotionId::PanelOpen, 0.0, 1.0, region(1)),
                Duration::ZERO,
            )
            .unwrap();
        let reduced_frame = scheduler.observe_frame(Duration::from_millis(20), Duration::ZERO);
        assert_eq!(reduced_frame.degradation, DegradationLevel::Reduced);
        let done = scheduler.tick(Duration::from_millis(125));
        assert!(
            done.completed.len() == 1,
            "panel should finish at half duration"
        );
        scheduler
            .start(
                AnimationRequest::new(MotionId::ToastOpen, 0.0, 1.0, region(2)),
                Duration::from_millis(125),
            )
            .unwrap();
        let off = scheduler.observe_frame(Duration::from_millis(20), Duration::from_millis(125));
        assert_eq!(off.degradation, DegradationLevel::Off);
        assert!(off.is_idle());
        assert_eq!(off.redraws[0].sample.value, 1.0);
    }

    #[test]
    fn budget_recovery_changes_new_animation_deadlines_gradually() {
        let mut scheduler = MotionScheduler::with_frame_budget(full(), Duration::from_millis(16));
        scheduler.observe_frame(Duration::from_millis(20), Duration::ZERO);
        scheduler.observe_frame(Duration::from_millis(20), Duration::ZERO);
        assert_eq!(scheduler.degradation(), DegradationLevel::Off);
        for now in 1..=4 {
            scheduler.observe_frame(Duration::from_millis(1), Duration::from_millis(now));
        }
        assert_eq!(scheduler.degradation(), DegradationLevel::Reduced);
        let reduced = scheduler
            .start(
                AnimationRequest::new(MotionId::PanelOpen, 0.0, 1.0, region(2)),
                Duration::from_millis(4),
            )
            .unwrap();
        assert_eq!(
            scheduler.next_deadline(),
            Some(Duration::from_millis(129))
        );
        scheduler
            .cancel(reduced.animation_id.unwrap(), Duration::from_millis(4))
            .unwrap();
        for now in 5..=8 {
            scheduler.observe_frame(Duration::from_millis(1), Duration::from_millis(now));
        }
        assert_eq!(scheduler.degradation(), DegradationLevel::Full);
        scheduler
            .start(
                AnimationRequest::new(MotionId::ToastOpen, 0.0, 1.0, region(3)),
                Duration::from_millis(8),
            )
            .unwrap();
        assert_eq!(
            scheduler.next_deadline(),
            Some(Duration::from_millis(208))
        );
    }

    #[test]
    fn construct_release_scheduler_uses_initial_velocity() {
        let sample = |velocity| {
            let mut scheduler = MotionScheduler::new(full());
            scheduler
                .start(
                    AnimationRequest::new(MotionId::ConstructRelease, 0.0, 10.0, region(4))
                        .with_initial_velocity(velocity),
                    Duration::ZERO,
                )
                .unwrap();
            scheduler.tick(Duration::from_millis(40)).redraws[0]
                .sample
                .value
        };
        let without_release_velocity = sample(0.0);
        let with_release_velocity = sample(100.0);
        assert!(with_release_velocity > without_release_velocity);
    }

    #[test]
    fn indeterminate_progress_loops_only_until_cancelled() {
        let mut scheduler = MotionScheduler::new(full());
        let request = AnimationRequest::new(MotionId::ProgressIndeterminate, 0.0, 1.0, region(8));
        let started = scheduler.start(request, Duration::ZERO).unwrap();
        let id = started.animation_id.unwrap();
        let first = scheduler.tick(Duration::from_millis(100));
        assert_eq!(first.active, 1);
        assert!(first.next_deadline.is_some());
        let wrapped = scheduler.tick(Duration::from_millis(400));
        assert_eq!(wrapped.active, 1);
        assert_eq!(wrapped.redraws[0].sample.value, 0.0);
        let cancelled = scheduler.cancel(id, Duration::from_millis(450)).unwrap();
        assert!(cancelled.is_idle());
        assert_eq!(cancelled.cancelled, [id]);
        assert!(
            scheduler
                .tick(Duration::from_millis(1000))
                .redraws
                .is_empty()
        );
    }

    #[test]
    fn direct_drag_never_creates_a_spring_or_timer() {
        let mut scheduler = MotionScheduler::new(full());
        let outcome = scheduler
            .start(
                AnimationRequest::new(MotionId::ConstructDrag, 4.0, 5.0, region(9)),
                Duration::ZERO,
            )
            .unwrap();
        assert_eq!(outcome.status, StartStatus::Direct);
        assert_eq!(outcome.redraws[0].cause, RedrawCause::DirectManipulation);
        assert!(scheduler.is_idle());
        assert!(scheduler.next_deadline().is_none());
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let mut scheduler = MotionScheduler::new(full());
        assert_eq!(
            scheduler.start(
                AnimationRequest::new(MotionId::PanelOpen, f64::NAN, 1.0, region(1)),
                Duration::ZERO,
            ),
            Err(MotionError::InvalidValue)
        );
        assert_eq!(
            scheduler.start(
                AnimationRequest::new(
                    MotionId::PanelOpen,
                    0.0,
                    1.0,
                    DamageRegion::new(0, 0, 0, 10),
                ),
                Duration::ZERO,
            ),
            Err(MotionError::InvalidRegion)
        );
    }
}
