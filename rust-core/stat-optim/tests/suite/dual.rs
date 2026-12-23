//! Numbers that carry their derivatives, so that the tests need no derivative formulas.

// The product and quotient rules mix the operators.
#![allow(clippy::suspicious_arithmetic_impl)]

use std::ops::{Add, Div, Mul, Neg, Sub};

/// A value and its derivatives with respect to at most ten parameters.
#[derive(Clone, Copy)]
pub struct Dual {
    pub value: f64,
    pub slopes: [f64; 10],
}

impl From<f64> for Dual {
    fn from(value: f64) -> Self {
        Self {
            value,
            slopes: [0.0; 10],
        }
    }
}

impl Dual {
    /// The parameters `x` as independent variables.
    pub fn variables(x: &[f64]) -> Vec<Self> {
        let mut variables: Vec<Self> = x.iter().map(|&x| x.into()).collect();
        for (j, variable) in variables.iter_mut().enumerate() {
            variable.slopes[j] = 1.0;
        }
        variables
    }

    /// `f` applied to the value, where `slope` is the derivative of `f` there.
    fn map(self, value: f64, slope: f64) -> Self {
        Self {
            value,
            slopes: self.slopes.map(|s| slope * s),
        }
    }

    pub fn exp(self) -> Self {
        let value = libm::exp(self.value);
        self.map(value, value)
    }

    pub fn ln(self) -> Self {
        self.map(libm::log(self.value), 1.0 / self.value)
    }

    pub fn sin(self) -> Self {
        self.map(libm::sin(self.value), libm::cos(self.value))
    }

    pub fn cos(self) -> Self {
        self.map(libm::cos(self.value), -libm::sin(self.value))
    }

    pub fn atan(self) -> Self {
        self.map(
            libm::atan(self.value),
            1.0 / (1.0 + self.value * self.value),
        )
    }

    pub fn sqrt(self) -> Self {
        let value = self.value.sqrt();
        self.map(value, 0.5 / value)
    }

    /// Positive base.
    pub fn pow(self, exponent: impl Into<Self>) -> Self {
        (self.ln() * exponent).exp()
    }
}

impl Neg for Dual {
    type Output = Self;

    fn neg(self) -> Self {
        self.map(-self.value, -1.0)
    }
}

impl<T: Into<Dual>> Add<T> for Dual {
    type Output = Self;

    fn add(self, other: T) -> Self {
        let other = other.into();
        Self {
            value: self.value + other.value,
            slopes: std::array::from_fn(|j| self.slopes[j] + other.slopes[j]),
        }
    }
}

impl<T: Into<Dual>> Sub<T> for Dual {
    type Output = Self;

    fn sub(self, other: T) -> Self {
        self + -other.into()
    }
}

impl<T: Into<Dual>> Mul<T> for Dual {
    type Output = Self;

    fn mul(self, other: T) -> Self {
        let other = other.into();
        Self {
            value: self.value * other.value,
            slopes: std::array::from_fn(|j| {
                self.slopes[j] * other.value + self.value * other.slopes[j]
            }),
        }
    }
}

impl<T: Into<Dual>> Div<T> for Dual {
    type Output = Self;

    fn div(self, other: T) -> Self {
        let other = other.into();
        let value = self.value / other.value;
        Self {
            value,
            slopes: std::array::from_fn(|j| {
                (self.slopes[j] - value * other.slopes[j]) / other.value
            }),
        }
    }
}
