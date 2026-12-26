//! Tokenized, deterministic spring motion.
//!
//! The accepted Nalar spring is critically damped: stiffness 400, damping 40, mass 1. The
//! implementation also handles other finite parameter sets so tests can distinguish critical,
//! under-damped, and over-damped behavior without a physics dependency.

use std::time::Duration;

use super::token::MOTION_MAXIMUM;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    stiffness: f64,
    damping: f64,
    mass: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringSample {
    pub value: f64,
    pub velocity: f64,
}

impl Spring {
    pub const fn new(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            stiffness,
            damping,
            mass,
        }
    }

    pub const fn stiffness(self) -> f64 {
        self.stiffness
    }

    pub const fn damping(self) -> f64 {
        self.damping
    }

    pub const fn mass(self) -> f64 {
        self.mass
    }

    pub fn is_valid(self) -> bool {
        self.stiffness.is_finite()
            && self.damping.is_finite()
            && self.mass.is_finite()
            && self.stiffness > 0.0
            && self.damping >= 0.0
            && self.mass > 0.0
    }

    pub fn damping_ratio(self) -> f64 {
        self.damping / (2.0 * (self.stiffness * self.mass).sqrt())
    }

    /// Sample the analytical spring at `elapsed`, with `initial_velocity` in value units/second.
    /// The scheduler applies the 400 ms hard cap and supplies the exact final value at that cap.
    pub fn sample(
        self,
        elapsed: Duration,
        from: f64,
        to: f64,
        initial_velocity: f64,
    ) -> SpringSample {
        assert!(
            self.is_valid(),
            "spring parameters must be finite and positive"
        );
        assert!(from.is_finite() && to.is_finite() && initial_velocity.is_finite());
        let t = elapsed.as_secs_f64();
        if t <= 0.0 {
            return SpringSample {
                value: from,
                velocity: initial_velocity,
            };
        }

        let displacement = from - to;
        let omega = (self.stiffness / self.mass).sqrt();
        let zeta = self.damping_ratio();
        let decay = zeta * omega;

        if (zeta - 1.0).abs() < 1e-12 {
            // Critical damping: d(t) = (A + Bt)e^(-omega*t).
            let a = displacement;
            let b = initial_velocity + omega * a;
            let exponential = (-omega * t).exp();
            let d = (a + b * t) * exponential;
            let velocity = (b - omega * (a + b * t)) * exponential;
            return SpringSample {
                value: to + d,
                velocity,
            };
        }

        if zeta < 1.0 {
            // Under-damped: d(t) = e^(-decay*t) (A cos(wt) + B sin(wt)).
            let omega_d = omega * (1.0 - zeta * zeta).sqrt();
            let a = displacement;
            let b = (initial_velocity + decay * a) / omega_d;
            let angle = omega_d * t;
            let (sin, cos) = angle.sin_cos();
            let exponential = (-decay * t).exp();
            let d = exponential * (a * cos + b * sin);
            let derivative =
                exponential * ((b * omega_d - decay * a) * cos - (a * omega_d + decay * b) * sin);
            SpringSample {
                value: to + d,
                velocity: derivative,
            }
        } else {
            // Over-damped: two real roots, with coefficients fixed by d(0) and d'(0).
            let root = (decay * decay - omega * omega).sqrt();
            let r1 = -decay + root;
            let r2 = -decay - root;
            let c1 = (initial_velocity - r2 * displacement) / (r1 - r2);
            let c2 = displacement - c1;
            let e1 = (r1 * t).exp();
            let e2 = (r2 * t).exp();
            SpringSample {
                value: to + c1 * e1 + c2 * e2,
                velocity: c1 * r1 * e1 + c2 * r2 * e2,
            }
        }
    }
}

pub const MOTION_SPRING: Spring = Spring::new(400.0, 40.0, 1.0);
pub const SPRING_MAXIMUM: Duration = MOTION_MAXIMUM;

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-8,
            "actual={actual}, expected={expected}"
        );
    }

    #[test]
    fn accepted_spring_is_critical_and_bounded() {
        assert!(MOTION_SPRING.is_valid());
        close(MOTION_SPRING.damping_ratio(), 1.0);
        close(
            2.0 * (MOTION_SPRING.stiffness() * MOTION_SPRING.mass()).sqrt(),
            40.0,
        );
        assert_eq!(SPRING_MAXIMUM, Duration::from_millis(400));
    }

    #[test]
    fn initial_sample_preserves_value_and_release_velocity() {
        let sample = MOTION_SPRING.sample(Duration::ZERO, 2.0, 10.0, 3.5);
        close(sample.value, 2.0);
        close(sample.velocity, 3.5);
    }

    #[test]
    fn critical_spring_does_not_oscillate_past_target() {
        let mut previous = 0.0;
        for millis in 0..=400 {
            let sample = MOTION_SPRING.sample(Duration::from_millis(millis), 0.0, 10.0, 0.0);
            assert!(sample.value >= previous);
            assert!(sample.value <= 10.0 + 1e-8);
            previous = sample.value;
        }
        assert!(
            MOTION_SPRING
                .sample(Duration::from_millis(400), 0.0, 10.0, 0.0)
                .value
                > 9.0
        );
    }

    #[test]
    fn release_velocity_changes_the_trajectory() {
        let slow = MOTION_SPRING.sample(Duration::from_millis(40), 0.0, 10.0, 0.0);
        let fast = MOTION_SPRING.sample(Duration::from_millis(40), 0.0, 10.0, 100.0);
        assert!(fast.value > slow.value);
    }

    #[test]
    fn other_damping_regimes_are_finite() {
        for spring in [Spring::new(400.0, 10.0, 1.0), Spring::new(400.0, 80.0, 1.0)] {
            let sample = spring.sample(Duration::from_millis(50), 0.0, 1.0, 0.0);
            assert!(sample.value.is_finite());
            assert!(sample.velocity.is_finite());
        }
    }
}
