//! Functions of a numeric variable.

/// Values with their frequencies in ascending order.
pub(crate) struct Sorted {
    values: Vec<f64>,
    /// Sum of the frequencies up to and including each value.
    cumulative: Vec<f64>,
}

impl Sorted {
    pub fn new(x: &[f64], frequencies: Option<&[f64]>) -> Self {
        let mut pairs: Vec<(f64, f64)> = (x.iter().enumerate())
            .map(|(i, &x)| (x, frequencies.map_or(1.0, |f| f[i])))
            .collect();
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut total = 0.0;
        let cumulative = (pairs.iter())
            .map(|p| {
                total += p.1;
                total
            })
            .collect();
        Self {
            values: pairs.iter().map(|p| p.0).collect(),
            cumulative,
        }
    }

    pub fn size(&self) -> f64 {
        self.cumulative.last().copied().unwrap_or(0.0)
    }

    /// The `rank`-th smallest value, counted from 1.
    pub fn at(&self, rank: f64) -> f64 {
        let i = self.cumulative.partition_point(|c| *c < rank);
        self.values[i.min(self.values.len() - 1)]
    }

    /// Interpolates between neighbours at a position between 1 and the size.
    pub fn percentile(&self, position: f64) -> f64 {
        let position = position.min(self.size()).max(1.0);
        let below = position.floor();
        let (low, high) = (self.at(below), self.at(below + 1.0));
        low + (position - below) * (high - low)
    }
}

/// Polynomials that are orthonormal in the data. Each one is `x` times the previous one, minus its
/// projections on all earlier ones.
#[derive(Debug, Clone)]
pub(crate) struct OrthogonalPolynomials {
    centre: f64,
    scale: f64,
    constant: f64,
    /// For every degree the projections and the norm of the rest.
    steps: Vec<(Vec<f64>, f64)>,
}

impl OrthogonalPolynomials {
    /// `None` if there are not more than `degree` different values.
    pub fn new(x: &[f64], weights: Option<&[f64]>, degree: usize) -> Option<Self> {
        let mut distinct = x.to_vec();
        distinct.sort_by(f64::total_cmp);
        distinct.dedup();
        if distinct.len() <= degree {
            return None;
        }
        let (low, high) = (distinct[0], distinct[distinct.len() - 1]);
        let centre = 0.5 * low + 0.5 * high;
        let scale = if high > low {
            0.5 * high - 0.5 * low
        } else {
            1.0
        };
        let weight = |i: usize| weights.map_or(1.0, |w| w[i]);
        let total: f64 = (0..x.len()).map(weight).sum();
        let inner =
            |a: &[f64], b: &[f64]| -> f64 { (0..x.len()).map(|i| weight(i) * a[i] * b[i]).sum() };
        let z: Vec<f64> = x.iter().map(|x| (x - centre) / scale).collect();
        let constant = 1.0 / total.sqrt();
        let mut basis = vec![vec![constant; x.len()]];
        let mut steps = Vec::with_capacity(degree);
        for j in 0..degree {
            let mut next: Vec<f64> = basis[j].iter().zip(&z).map(|(p, z)| p * z).collect();
            let mut projections = vec![0.0; j + 1];
            // The second pass removes what rounding left over in the first.
            for _ in 0..2 {
                for (projection, p) in projections.iter_mut().zip(&basis) {
                    let part = inner(&next, p);
                    *projection += part;
                    for (next, p) in next.iter_mut().zip(p) {
                        *next -= part * p;
                    }
                }
            }
            let norm = inner(&next, &next).sqrt();
            if norm <= 0.0 || !norm.is_finite() {
                return None;
            }
            next.iter_mut().for_each(|v| *v /= norm);
            basis.push(next);
            steps.push((projections, norm));
        }
        Some(Self {
            centre,
            scale,
            constant,
            steps,
        })
    }

    pub fn degree(&self) -> usize {
        self.steps.len()
    }

    /// Values of the degrees from 1.
    pub fn evaluate(&self, x: f64) -> Vec<f64> {
        let z = (x - self.centre) / self.scale;
        let mut values = vec![self.constant];
        for (j, (projections, norm)) in self.steps.iter().enumerate() {
            let parts: f64 = projections.iter().zip(&values).map(|(a, b)| a * b).sum();
            values.push((z * values[j] - parts) / norm);
        }
        values.remove(0);
        values
    }
}

/// Percentiles recommended by Harrell for 3 to 7 knots.
const PERCENTILES: [&[f64]; 5] = [
    &[10.0, 50.0, 90.0],
    &[5.0, 35.0, 65.0, 95.0],
    &[5.0, 27.5, 50.0, 72.5, 95.0],
    &[5.0, 23.0, 41.0, 59.0, 77.0, 95.0],
    &[2.5, 18.33, 34.17, 50.0, 65.83, 81.67, 97.5],
];

pub(crate) fn default_knots(sorted: &Sorted, count: usize) -> Result<Vec<f64>, &'static str> {
    let Some(percentiles) = count.checked_sub(3).and_then(|i| PERCENTILES.get(i)) else {
        return Err("a restricted cubic spline has 3 to 7 knots unless their positions are given");
    };
    let n = sorted.size();
    if n < 5.0 {
        return Err("a spline needs at least five values");
    }
    let mut knots: Vec<f64> = percentiles
        .iter()
        .map(|p| sorted.percentile((n + 1.0) * p / 100.0))
        .collect();
    knots[0] = knots[0].max(sorted.at(5.0));
    knots[count - 1] = knots[count - 1].min(sorted.at(n - 4.0));
    if increasing(&knots) {
        Ok(knots)
    } else {
        Err("there are too few different values for this number of knots")
    }
}

pub(crate) fn increasing(knots: &[f64]) -> bool {
    knots.iter().all(|k| k.is_finite()) && knots.windows(2).all(|pair| pair[0] < pair[1])
}

/// Restricted cubic spline for at least three increasing knots.
pub(crate) fn restricted_cubic(x: f64, knots: &[f64]) -> Vec<f64> {
    let k = knots.len();
    let (first, before, last) = (knots[0], knots[k - 2], knots[k - 1]);
    let scale = (last - first) * (last - first);
    let cube = |u: f64| if u > 0.0 { u * u * u } else { 0.0 };
    let curved = knots[..k - 2].iter().map(|&t| {
        let value = if x >= last {
            // The cubes cancel. Differences keep the digits.
            (before - t) * (last - t) * ((x - t) + (x - before) + (x - last))
        } else {
            cube(x - t) - cube(x - before) * (last - t) / (last - before)
        };
        value / scale
    });
    std::iter::once(x).chain(curved).collect()
}

/// Cubic B-splines on the range of the data.
#[derive(Debug, Clone)]
pub(crate) struct BSplines {
    /// With the outer knots four times.
    knots: Vec<f64>,
}

const DEGREE: usize = 3;

impl BSplines {
    pub fn new(sorted: &Sorted, columns: usize) -> Result<Self, &'static str> {
        if columns < DEGREE {
            return Err("a cubic B-spline has at least 3 columns");
        }
        let n = sorted.size();
        let inner = columns - DEGREE;
        let positions = (0..=inner + 1).map(|i| i as f64 / (inner + 1) as f64);
        let main: Vec<f64> = positions
            .map(|p| sorted.percentile(1.0 + (n - 1.0) * p))
            .collect();
        if !increasing(&main) {
            return Err("there are too few different values for this number of columns");
        }
        let mut knots = vec![main[0]; DEGREE];
        knots.extend(&main);
        knots.extend([main[inner + 1]; DEGREE]);
        Ok(Self { knots })
    }

    pub fn columns(&self) -> usize {
        self.knots.len() - DEGREE - 2
    }

    /// All functions except the first, or `None` outside the range.
    pub fn evaluate(&self, x: f64) -> Option<Vec<f64>> {
        let t = &self.knots;
        let count = t.len() - DEGREE - 1;
        if !(t[0]..=t[count]).contains(&x) {
            return None;
        }
        // The interval that contains x; the last one is closed.
        let interval = (t.partition_point(|t| *t <= x) - 1).min(count - 1);
        let mut values = vec![0.0; count];
        values[interval] = 1.0;
        for d in 1..=DEGREE {
            for i in interval - d..=interval {
                let mut value = 0.0;
                if t[i + d] > t[i] {
                    value += (x - t[i]) / (t[i + d] - t[i]) * values[i];
                }
                if i < interval && t[i + d + 1] > t[i + 1] {
                    value += (t[i + d + 1] - x) / (t[i + d + 1] - t[i + 1]) * values[i + 1];
                }
                values[i] = value;
            }
        }
        values.remove(0);
        Some(values)
    }
}
