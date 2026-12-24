//! Charts of one variable: histogram, normal Q-Q plot and box plot.

use stat_contract::{Chart, ChartKind};
use stat_math::distribution::{Continuous, Normal};
use stat_report::{ChartBuilder, Positions, Trace, Words};

use super::Unit;
use crate::frame::w;

/// The most points of a Q-Q plot, and the most outliers of one box.
const POINTS: usize = 500;

/// The most bars of a histogram, apart from one more through rounding.
const BARS: f64 = 60.0;

fn title(id: &str, en: &str, name: &Words) -> Words {
    Words::new(format!("{id}: {}", name.id), format!("{en}: {}", name.en))
}

/// `raw` rounded to 1, 2 or 5 times a power of ten; upwards if `up`.
fn nice(raw: f64, up: bool) -> f64 {
    let power = libm::exp10(libm::floor(libm::log10(raw)));
    let lead = raw / power;
    let steps = if up {
        [1.0, 2.0, 5.0]
    } else {
        // The midpoints on a logarithmic scale.
        [1.5, 3.2, 7.1]
    };
    let factor = match steps.iter().position(|&step| lead <= step) {
        Some(0) => 1.0,
        Some(1) => 2.0,
        Some(2) => 5.0,
        _ => 10.0,
    };
    factor * power
}

/// The lower end of the first bar, the width, and the number of cases of each bar.
///
/// The width follows Freedman and Diaconis (1981), or Sturges when half of the values are equal.
/// `None` for a constant sample and for values outside the range of the calculation.
pub(super) fn bars(unit: &Unit) -> Option<(f64, f64, Vec<f64>)> {
    let sample = &unit.sample;
    let range = sample.max() - sample.min();
    let spread = {
        let (lower, upper) = sample.hinges();
        upper - lower
    };
    let raw = if spread > 0.0 {
        2.0 * spread / libm::cbrt(sample.n())
    } else {
        range / (libm::log2(sample.n().max(1.0)) + 1.0)
    };
    if sample.is_constant() || !raw.is_normal() || !range.is_finite() {
        return None;
    }
    let width = if range / raw > BARS {
        nice(range / BARS, true)
    } else {
        nice(raw, false)
    };
    // A value on the boundary belongs to the upper bar, also when the quotient is rounded down.
    let index = |x: f64| (x / width + 1e-9).floor();
    let first = index(sample.min());
    let count = index(sample.max()) - first + 1.0;
    if !(width.is_normal() && count <= 2.0 * BARS) {
        return None;
    }
    let mut counts = vec![0.0; count as usize];
    for (value, weight) in sample.distinct() {
        counts[(index(value) - first) as usize] += weight;
    }
    Some((first * width, width, counts))
}

pub(super) fn histogram(id: &str, name: &Words, unit: &Unit) -> Option<Chart> {
    let (start, width, counts) = bars(unit)?;
    let centres: Vec<f64> = (0..counts.len())
        .map(|index| start + (index as f64 + 0.5) * width)
        .collect();
    let mut chart = ChartBuilder::new(
        id,
        ChartKind::Generic,
        title("Histogram", "Histogram", name),
        w("Nilai", "Value"),
        w("Frekuensi", "Frequency"),
    );
    chart.series(Trace::bars(
        w("Frekuensi", "Frequency"),
        Positions::Numbers(&centres),
        &counts,
    ));
    chart.note(Words::new(
        format!("Lebar batang {width}."),
        format!("Bar width {width}."),
    ));
    Some(chart.build())
}

/// Observed values against the normal scores of their mean ranks, `(rank - 3/8) / (n + 1/4)`.
///
/// Equal values share a point. Of many points, a selection that is evenly spaced in rank order is
/// drawn, together with the first and the last.
pub(super) fn normal_scores(unit: &Unit) -> (Vec<f64>, Vec<f64>) {
    let n = unit.sample.n();
    let normal = Normal::standard();
    let mut before = 0.0_f64;
    let points: Vec<(f64, f64)> = unit
        .sample
        .distinct()
        .into_iter()
        .map(|(value, weight)| {
            let rank = before + (weight + 1.0) / 2.0;
            before += weight;
            (value, (rank - 0.375) / (n + 0.25))
        })
        .collect();
    let last = points.len().saturating_sub(1);
    let shown = points.len().min(POINTS);
    (0..shown)
        .map(|k| {
            points[if shown == 1 {
                0
            } else {
                k * last / (shown - 1)
            }]
        })
        .map(|(value, p)| (value, normal.quantile(p)))
        .unzip()
}

pub(crate) fn normal_plot(id: &str, name: &Words, unit: &Unit) -> Option<Chart> {
    let sd = unit.moments.sd;
    if unit.sample.is_constant() || !sd.is_normal() {
        return None;
    }
    let (values, scores) = normal_scores(unit);
    let mut chart = ChartBuilder::new(
        id,
        ChartKind::Qq,
        title("Plot Q-Q normal", "Normal Q-Q plot", name),
        w("Nilai teramati", "Observed value"),
        w("Skor normal harapan", "Expected normal score"),
    );
    chart.series(Trace::points(
        w("Kasus", "Cases"),
        Positions::Numbers(&values),
        &scores,
    ));
    let ends = [unit.sample.min(), unit.sample.max()];
    let line = ends.map(|x| (x - unit.moments.mean) / sd);
    chart.series(Trace::line(
        w("Distribusi normal", "Normal distribution"),
        Positions::Numbers(&ends),
        &line,
    ));
    Some(chart.build())
}

/// The parts of a box plot, with fences at 1.5 and 3 hinge spreads.
pub(super) struct Boxed {
    pub lower: f64,
    pub upper: f64,
    /// The outermost values that are not outliers.
    pub whiskers: (f64, f64),
    /// Weight of the values between the inner and outer fences, and beyond the outer ones.
    pub outside: f64,
    pub far: f64,
    /// The different values beyond the inner fences.
    pub outliers: Vec<f64>,
}

impl Boxed {
    pub fn new(unit: &Unit) -> Self {
        let sample = &unit.sample;
        let (lower, upper) = sample.hinges();
        let spread = upper - lower;
        let beyond = |x: f64, steps: f64| x < lower - steps * spread || x > upper + steps * spread;
        let mut boxed = Self {
            lower,
            upper,
            whiskers: (f64::NAN, f64::NAN),
            outside: 0.0,
            far: 0.0,
            outliers: Vec::new(),
        };
        for (value, weight) in sample.distinct() {
            if beyond(value, 1.5) {
                boxed.outliers.push(value);
                if beyond(value, 3.0) {
                    boxed.far += weight;
                } else {
                    boxed.outside += weight;
                }
            } else {
                if boxed.whiskers.0.is_nan() {
                    boxed.whiskers.0 = value;
                }
                boxed.whiskers.1 = value;
            }
        }
        boxed
    }
}

/// One box for each unit.
pub(crate) fn boxes(id: &str, name: &Words, units: &[&Unit]) -> Option<Chart> {
    let units: Vec<&&Unit> = units
        .iter()
        .filter(|unit| !unit.sample.values().is_empty())
        .collect();
    if units.is_empty() {
        return None;
    }
    let names: Vec<Words> = units.iter().map(|unit| unit.name.clone()).collect();
    let medians: Vec<f64> = units.iter().map(|unit| unit.sample.median()).collect();
    let boxes: Vec<Boxed> = units.iter().map(|unit| Boxed::new(unit)).collect();
    let pick = |part: fn(&Boxed) -> f64| boxes.iter().map(part).collect::<Vec<f64>>();
    let mut chart = ChartBuilder::new(
        id,
        ChartKind::Generic,
        title("Diagram kotak", "Box plot", name),
        w("Kelompok", "Group"),
        name.clone(),
    );
    chart.series(
        Trace::points(
            w(
                "Median dan nilai tanpa pencilan",
                "Median and values without outliers",
            ),
            Positions::Names(&names),
            &medians,
        )
        .with_interval(&pick(|b| b.whiskers.0), &pick(|b| b.whiskers.1)),
    );
    chart.series(
        Trace::points(
            w("Median dan engsel", "Median and hinges"),
            Positions::Names(&names),
            &medians,
        )
        .with_interval(&pick(|b| b.lower), &pick(|b| b.upper)),
    );
    let (mut at, mut outliers) = (Vec::new(), Vec::new());
    let mut hidden = 0;
    for (name, boxed) in names.iter().zip(&boxes) {
        // The outermost ones on both sides are drawn.
        let all = &boxed.outliers;
        let skip = all.len().saturating_sub(POINTS);
        hidden += skip;
        let half = POINTS / 2;
        for (index, &value) in all.iter().enumerate() {
            if index < half || index >= half + skip {
                at.push(name.clone());
                outliers.push(value);
            }
        }
    }
    if !outliers.is_empty() {
        chart.series(Trace::points(
            w("Pencilan", "Outliers"),
            Positions::Names(&at),
            &outliers,
        ));
    }
    if hidden > 0 {
        chart.note(Words::new(
            format!("{hidden} pencilan yang kurang ekstrem tidak digambar."),
            format!("{hidden} less extreme outliers are not drawn."),
        ));
    }
    Some(chart.build())
}
