use stat_math::random::RandomBits;

/// Distribution of the random weights of the wild bootstrap. All have mean 0 and variance 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WildWeights {
    /// -1 or 1. The best choice in most cases (Davidson and Flachaire 2008).
    Rademacher,
    /// Two values with third moment 1 (Mammen 1993).
    Mammen,
    /// Six values, for fewer than about a dozen clusters (Webb).
    Webb,
    Normal,
}

impl WildWeights {
    pub fn draw(self, random: &mut impl RandomBits) -> f64 {
        match self {
            Self::Rademacher => sign(random.below(2) == 0),
            Self::Mammen => {
                let root = 5.0_f64.sqrt();
                if random.uniform() * 2.0 * root < root + 1.0 {
                    0.5 * (1.0 - root)
                } else {
                    0.5 * (1.0 + root)
                }
            }
            Self::Webb => {
                let value = random.below(6);
                sign(value < 3) * (0.5 * (value % 3 + 1) as f64).sqrt()
            }
            Self::Normal => random.normal(),
        }
    }

    /// Number of different samples of `count` weights if all are equally likely and few enough to
    /// be computed one by one. Only for Rademacher weights.
    pub fn patterns(self, count: usize) -> Option<u64> {
        (self == Self::Rademacher && count < 40).then(|| 1 << count)
    }

    /// Rademacher weight of an element in one of all [`Self::patterns`]. In pattern 0 all weights
    /// are 1.
    pub fn pattern_weight(pattern: u64, element: usize) -> f64 {
        sign((pattern >> element) & 1 == 0)
    }
}

fn sign(positive: bool) -> f64 {
    if positive { 1.0 } else { -1.0 }
}
