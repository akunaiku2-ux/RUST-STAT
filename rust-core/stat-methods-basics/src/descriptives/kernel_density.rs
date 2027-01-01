//! `general.descriptives.kernel_density`: Gaussian-kernel density estimates of numeric
//! variables, with the Silverman and Scott bandwidth rules.

use std::cmp::Ordering;

use stat_contract::{
    Chart, ChartKind, EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult,
    OptionSpec, Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, ChartBuilder, Column, Positions, Trace, Words};

use super::{PROFILES, Unit, no_values, scale_decimals, table};
use crate::frame::{
    check_numeric, groups, listwise, missing_option, numeric_slot, result_of, split_cells,
    split_columns, split_name, variable, w,
};
use crate::sample::{QuantileRule, Sample};

const SLOT: &str = "variables";

/// The most density curves in one result.
const CHARTS: usize = 12;

pub(crate) struct KernelDensity;

/// The bandwidth, grid and densities of one unit.
struct Curve {
    bandwidth: f64,
    grid: Vec<f64>,
    densities: Vec<f64>,
}

impl Method for KernelDensity {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.kernel_density",
            "Densitas kernel",
            "Kernel density",
        )
        .with_description(
            "Memperkirakan densitas variabel numerik dengan kernel Gaussian dan menunjukkan \
             lebar pita yang dipilih serta kurva densitasnya.",
            "Estimates the density of numeric variables with a Gaussian kernel and shows the \
             chosen bandwidth and the density curve.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(OptionSpec::choice(
            "bandwidth",
            "Aturan lebar pita",
            "Bandwidth rule",
            &["silverman", "scott", "custom"],
            "silverman",
        ))
        .with_option(
            OptionSpec::float(
                "bandwidth_value",
                "Lebar pita khusus",
                "Custom bandwidth",
                1.0,
            )
            .with_range(Some(0.0), None)
            .advanced(),
        )
        .with_option(
            OptionSpec::integer(
                "points",
                "Banyaknya titik grid",
                "Number of grid points",
                100,
            )
            .with_range(Some(2.0), Some(10000.0)),
        )
        .with_option(missing_option("pairwise"))
        .with_reference(
            Reference::new(
                "silverman_1986",
                "Silverman, B. W. (1986). Density estimation for statistics and data analysis. \
                 Chapman & Hall. ISBN 0-412-24620-1.",
                "Aturan 0,9 min(simpangan baku, IQR/1,34) n^(-1/5) (persamaan 3.31).",
                "The rule 0.9 min(sd, IQR/1.34) n^(-1/5) (equation 3.31).",
            )
            .verified(),
        )
        .with_reference(
            Reference::new(
                "scott_1992",
                "Scott, D. W. (1992). Multivariate density estimation: Theory, practice, and \
                 visualization. Wiley. ISBN 0-471-54770-2.",
                "Aturan simpangan baku kali n^(-1/5) untuk satu variabel.",
                "The rule sd times n^(-1/5) for one variable.",
            )
            .verified(),
        )
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Manual Gaussian-kernel sums in Python on a 13-case twin sample, unweighted and \
                 weighted",
                "SciPy 1.17.1 gaussian_kde with the scott bandwidth: the densities agree at the \
                 same bandwidth; its silverman factor (3n/4)^(-1/5) differs from the rule here",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        check_numeric(cx, request.role(SLOT), SLOT)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let choice = request.option_str("bandwidth").unwrap_or("silverman");
        let custom = request.option_f64("bandwidth_value").unwrap_or(1.0);
        if choice == "custom"
            && (custom.partial_cmp(&0.0) != Some(Ordering::Greater) || !custom.is_finite())
        {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "\"bandwidth_value\" harus bilangan positif.",
                "\"bandwidth_value\" must be a positive number.",
            ));
        }
        let points = request.option_i64("points").unwrap_or(100);
        if !(2..=10000).contains(&points) {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "\"points\" harus antara 2 dan 10000.",
                "\"points\" must be between 2 and 10000.",
            ));
        }
        let names = request.role(SLOT);
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let steps = (groups.len() * names.len()).max(1);
        let mut units = Vec::with_capacity(steps);
        for group in &groups {
            let complete = if listwise(request) {
                Some(group.complete(names)?)
            } else {
                None
            };
            for name in names {
                cx.check_cancelled()?;
                cx.progress((90 * units.len() / steps) as u8, "variables");
                let usable = |row: usize| complete.as_ref().is_none_or(|rows| rows[row]);
                let label = variable(&cx.data, name);
                let mut lead = split_cells(&group.split);
                lead.push(Cell::Words(label.clone()));
                let values = group.values(name, |_| true, usable)?;
                let chart_name = match split_name(&group.split) {
                    Some(split) => Words::new(
                        format!("{}, {}", label.id, split.id),
                        format!("{}, {}", label.en, split.en),
                    ),
                    None => label,
                };
                units.push(Unit::new(lead, chart_name, values));
            }
        }
        let curves: Vec<Option<Curve>> = units
            .iter()
            .map(|unit| curve(unit, choice, custom, points as usize))
            .collect();
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        result.push(bandwidth_table(&units, &curves, &lead, choice));
        let mut blocks: Vec<Chart> = Vec::new();
        let mut shown = 0_usize;
        let mut omitted = false;
        for (index, (unit, curve)) in units.iter().zip(&curves).enumerate() {
            let Some(curve) = curve else {
                continue;
            };
            if shown == CHARTS {
                omitted = true;
                continue;
            }
            shown += 1;
            let mut chart = ChartBuilder::new(
                &format!("density_{}", index + 1),
                ChartKind::Generic,
                Words::new(
                    format!("Densitas kernel: {}", unit.name.id),
                    format!("Kernel density: {}", unit.name.en),
                ),
                w("Nilai", "Value"),
                w("Densitas", "Density"),
            );
            chart.series(Trace::line(
                w("Densitas", "Density"),
                Positions::Numbers(&curve.grid),
                &curve.densities,
            ));
            chart.note(Words::new(
                format!("Lebar pita {}.", curve.bandwidth),
                format!("Bandwidth {}.", curve.bandwidth),
            ));
            blocks.push(chart.build());
        }
        if omitted {
            result.warn(
                "W_CHARTS_OMITTED",
                &format!("Kurva densitas hanya dibuat untuk paling banyak {CHARTS} kelompok."),
                &format!("Density curves are only made for at most {CHARTS} groups."),
            );
        }
        for chart in blocks {
            result.push(chart);
        }
        Ok(result)
    }
}

/// A finite positive bandwidth, or `None`.
fn positive(value: f64) -> Option<f64> {
    (value.partial_cmp(&0.0) == Some(Ordering::Greater) && value.is_finite()).then_some(value)
}

/// The interquartile range of the type 8 rule.
fn iqr8(sample: &Sample) -> f64 {
    sample.percentile(75.0, QuantileRule::MedianUnbiased)
        - sample.percentile(25.0, QuantileRule::MedianUnbiased)
}

/// The bandwidth of the chosen rule; `None` when it is not a positive number.
fn bandwidth(unit: &Unit, choice: &str, custom: f64) -> Option<f64> {
    let total = unit.moments.n;
    match choice {
        "scott" => positive(unit.moments.sd * libm::pow(total, -1.0 / 5.0)),
        "custom" => positive(custom),
        _ => {
            let spread = iqr8(&unit.sample) / 1.34;
            let (sd, spread) = (unit.moments.sd, spread);
            // When either part is zero the other one carries the rule, as in R's bw.nrd0.
            let base = if sd == 0.0 || spread == 0.0 {
                sd.max(spread)
            } else {
                sd.min(spread)
            };
            positive(0.9 * base * libm::pow(total, -1.0 / 5.0))
        }
    }
}

/// The bandwidth, grid and densities of one unit, when a density exists: a positive bandwidth
/// and at least one value.
fn curve(unit: &Unit, choice: &str, custom: f64, points: usize) -> Option<Curve> {
    if unit.sample.values().is_empty() {
        return None;
    }
    let wide = bandwidth(unit, choice, custom)?;
    let sample = &unit.sample;
    let (min, max) = (sample.min(), sample.max());
    let step = (max - min) / (points - 1) as f64;
    let grid: Vec<f64> = (0..points)
        .map(|k| {
            if k + 1 == points {
                max
            } else {
                min + step * k as f64
            }
        })
        .collect();
    let pairs = sample.distinct();
    let norm = 1.0 / (wide * std::f64::consts::TAU.sqrt() * sample.n());
    let densities: Vec<f64> = grid
        .iter()
        .map(|&x| {
            pairs
                .iter()
                .map(|&(value, weight)| {
                    let z = (x - value) / wide;
                    weight * libm::exp(-0.5 * z * z)
                })
                .sum::<f64>()
                * norm
        })
        .collect();
    Some(Curve {
        bandwidth: wide,
        grid,
        densities,
    })
}

fn bandwidth_table(
    units: &[Unit],
    curves: &[Option<Curve>],
    lead: &[Column],
    choice: &str,
) -> Table {
    let decimals = scale_decimals(units);
    let num = |key: &str, label| Column::num(key, label, decimals);
    let mut builder = table("bandwidth", w("Lebar pita", "Bandwidth"), lead)
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(num("sd", w("Simpangan baku", "Std. deviation")))
        .column(num("iqr", w("Rentang antarkuartil", "Interquartile range")))
        .column(num("bandwidth", w("Lebar pita", "Bandwidth")));
    builder.note(match choice {
        "scott" => Words::new(
            "Aturan Scott: simpangan baku kali n pangkat -1/5, dengan n jumlah bobot.",
            "Scott's rule: the standard deviation times n to the power -1/5, with n the sum of \
             the weights.",
        ),
        "custom" => w(
            "Lebar pita khusus dari opsi bandwidth_value.",
            "Custom bandwidth from the bandwidth_value option.",
        ),
        _ => Words::new(
            "Aturan Silverman: 0,9 kali min(simpangan baku, IQR/1,34) kali n pangkat -1/5, \
             dengan IQR tipe 8 dan n jumlah bobot.",
            "Silverman's rule: 0.9 times min(sd, IQR/1.34) times n to the power -1/5, with the \
             type 8 IQR and n the sum of the weights.",
        ),
    });
    for (unit, curve) in units.iter().zip(curves) {
        let mut row = unit.lead.clone();
        let two = unit.reason("two", "dua");
        row.extend([
            Cell::Number(unit.moments.n),
            Cell::Number(unit.values.missing),
            Cell::or(unit.moments.sd, &two),
            Cell::or(iqr8(&unit.sample), &no_values()),
            match curve {
                Some(curve) => Cell::Number(curve.bandwidth),
                None => Cell::Undefined(two),
            },
        ]);
        builder.row(row);
    }
    builder.build()
}
