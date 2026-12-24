//! Random variates from a stream of random bits.
//!
//! The stream itself comes from the caller. The conversions are defined here, so a new version of a
//! random number crate cannot change results for a given seed.

/// A source of independent, uniformly distributed bits.
pub trait RandomBits {
    fn next_u64(&mut self) -> u64;

    /// Uniform value in the open interval `(0, 1)`: the midpoints of `2^52` equal cells.
    fn uniform(&mut self) -> f64 {
        const CELL: f64 = 1.0 / (1_u64 << 52) as f64;
        ((self.next_u64() >> 12) as f64 + 0.5) * CELL
    }

    /// Standard normal value (polar method, Marsaglia and Bray 1964, doi:10.1137/1006063).
    fn normal(&mut self) -> f64 {
        loop {
            let u = 2.0 * self.uniform() - 1.0;
            let v = 2.0 * self.uniform() - 1.0;
            let s = u * u + v * v;
            if s < 1.0 && s > 0.0 {
                // The second value of the pair is discarded, which keeps the source stateless.
                return u * (-2.0 * libm::log(s) / s).sqrt();
            }
        }
    }

    /// Exponential value with mean 1.
    fn exponential(&mut self) -> f64 {
        -libm::log(self.uniform())
    }

    /// Uniform integer in `0..bound` without bias (Lemire 2019, doi:10.1145/3230636).
    ///
    /// # Panics
    ///
    /// If `bound` is zero.
    fn below(&mut self, bound: u64) -> u64 {
        assert!(bound > 0, "there is no integer below zero");
        loop {
            let product = u128::from(self.next_u64()) * u128::from(bound);
            // The low half tells whether this value belongs to the surplus that causes the bias.
            // The remainder is needed only in rare cases.
            let low = product as u64;
            if low >= bound || low >= bound.wrapping_neg() % bound {
                return (product >> 64) as u64;
            }
        }
    }

    /// Brings the values into a random order, all orders being equally likely (Fisher and Yates).
    fn shuffle<T>(&mut self, values: &mut [T])
    where
        Self: Sized,
    {
        for last in (1..values.len()).rev() {
            let chosen = self.below(last as u64 + 1) as usize;
            values.swap(last, chosen);
        }
    }

    /// Logarithm of a gamma value with scale 1 (Marsaglia and Tsang 2000,
    /// doi:10.1145/358407.358414). The value itself can underflow for a small shape.
    fn ln_gamma_variate(&mut self, shape: f64) -> f64 {
        if shape < 1.0 {
            // If G has shape a + 1 and U is uniform, then G U^(1/a) has shape a.
            return self.ln_gamma_variate(shape + 1.0) - self.exponential() / shape;
        }
        let d = shape - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        loop {
            let x = self.normal();
            let root = 1.0 + c * x;
            if root <= 0.0 {
                continue;
            }
            let ln_v = 3.0 * libm::log(root);
            let v = root * root * root;
            if libm::log(self.uniform()) < 0.5 * x * x + d * (1.0 - v + ln_v) {
                return libm::log(d) + ln_v;
            }
        }
    }
}

impl<R: RandomBits + ?Sized> RandomBits for &mut R {
    fn next_u64(&mut self) -> u64 {
        (**self).next_u64()
    }
}

/// Value of a log-concave distribution on the integers with the given mode, by rejection
/// (Devroye 1987, doi:10.1007/BF02307716). It needs at most five trials on average.
pub(crate) fn log_concave(
    random: &mut (impl RandomBits + ?Sized),
    mode: u64,
    ln_pmf: impl Fn(u64) -> f64,
) -> u64 {
    let ln_top = ln_pmf(mode);
    let top = libm::exp(ln_top);
    let w = 1.0 + 0.5 * top;
    loop {
        let y = if random.uniform() <= w / (1.0 + w) {
            random.uniform() * w / top
        } else {
            (w + random.exponential()) / top
        };
        let distance = y.round();
        let negative = random.uniform() < 0.5;
        let ln_height = libm::log(random.uniform()) + (w - top * y).min(0.0);
        // Distances beyond the range of u64 have a probability far below 2^-52.
        if distance >= 9e18 {
            continue;
        }
        let distance = distance as u64;
        let candidate = if negative {
            mode.checked_sub(distance)
        } else {
            mode.checked_add(distance)
        };
        if let Some(candidate) = candidate
            && ln_height <= ln_pmf(candidate) - ln_top
        {
            return candidate;
        }
    }
}
