use stat_math::random::RandomBits;

use crate::error::ResampleError;

/// How a bootstrap sample is drawn. All draws are with replacement.
#[derive(Debug, Clone, PartialEq)]
pub enum Scheme {
    /// Single observations out of `n`.
    Independent { n: usize },
    /// As many observations from every stratum as it has. Each entry holds the rows of a stratum.
    Stratified(Vec<Vec<usize>>),
    /// Whole clusters, as many as there are. Each entry holds the rows of a cluster. The size of the
    /// sample varies if the clusters differ in size.
    Clustered(Vec<Vec<usize>>),
    /// Blocks of a series of length `n` that start anywhere they fit (Künsch 1989). Observations near
    /// the ends are drawn less often.
    MovingBlocks { n: usize, length: usize },
    /// Blocks that continue at the beginning of the series when they reach its end (Politis and
    /// Romano 1992).
    CircularBlocks { n: usize, length: usize },
    /// Circular blocks of random length with a geometric distribution, which makes the bootstrap
    /// series stationary (Politis and Romano 1994).
    StationaryBlocks { n: usize, mean_length: f64 },
}

impl Scheme {
    /// Must succeed before [`Self::draw`] is used.
    pub fn check(&self) -> Result<(), ResampleError> {
        let (n, valid_length) = match self {
            Self::Independent { n } => (*n, true),
            Self::Stratified(groups) | Self::Clustered(groups) => {
                if groups.iter().any(Vec::is_empty) {
                    return Err(ResampleError::Invalid("a group has no observations"));
                }
                (groups.len(), true)
            }
            Self::MovingBlocks { n, length } | Self::CircularBlocks { n, length } => {
                (*n, (1..=*n).contains(length))
            }
            Self::StationaryBlocks { n, mean_length } => {
                (*n, *mean_length >= 1.0 && mean_length.is_finite())
            }
        };
        if n == 0 {
            Err(ResampleError::TooFew("there is nothing to draw from"))
        } else if valid_length {
            Ok(())
        } else {
            Err(ResampleError::Invalid(
                "the block length is not between 1 and the length of the series",
            ))
        }
    }

    /// Rows of one bootstrap sample.
    pub fn draw(&self, random: &mut impl RandomBits) -> Vec<usize> {
        match self {
            Self::Independent { n } => (0..*n).map(|_| index(random, *n)).collect(),
            Self::Stratified(groups) => groups
                .iter()
                .flat_map(|rows| {
                    rows.iter()
                        .map(|_| rows[index(random, rows.len())])
                        .collect::<Vec<_>>()
                })
                .collect(),
            Self::Clustered(groups) => groups
                .iter()
                .flat_map(|_| groups[index(random, groups.len())].iter().copied())
                .collect(),
            Self::MovingBlocks { n, length } => {
                blocks(*n, *length, || index(random, n - length + 1))
            }
            Self::CircularBlocks { n, length } => blocks(*n, *length, || index(random, *n)),
            Self::StationaryBlocks { n, mean_length } => {
                let mut rows = Vec::with_capacity(*n);
                let mut row = index(random, *n);
                for _ in 0..*n {
                    rows.push(row);
                    // The two draws are always made, which keeps the stream simple to follow.
                    let start = index(random, *n);
                    let ends = random.uniform() * mean_length < 1.0;
                    row = if ends { start } else { (row + 1) % n };
                }
                rows
            }
        }
    }
}

fn index(random: &mut impl RandomBits, n: usize) -> usize {
    random.below(n as u64) as usize
}

/// Blocks one after the other; the last one is cut off at the length of the series.
fn blocks(n: usize, length: usize, mut start: impl FnMut() -> usize) -> Vec<usize> {
    let mut rows = Vec::with_capacity(n);
    while rows.len() < n {
        let first = start();
        let size = length.min(n - rows.len());
        rows.extend((first..first + size).map(|row| row % n));
    }
    rows
}
