//! `general.descriptives.robust_location`: outlier-resistant location estimates of numeric
//! variables (median, MAD, Hodges-Lehmann, trimmed and Winsorised means, Huber's M-estimate).

use std::cmp::Ordering;

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::{PROFILES, Unit, no_values, table};
use crate::frame::{
    check_numeric, groups, listwise, missing_option, numeric_slot, result_of, split_cells,
    split_columns, variable, w,
};
use crate::sample::Sample;

const SLOT: &str = "variables";

/// The most distinct values for which all Walsh averages are formed.
const WALSH_LIMIT: usize = 2000;

/// Eight times the machine epsilon, as in `sample`: a rank within this distance of a cumulative
/// weight counts as that weight.
const SLACK: f64 = 8.0 * f64::EPSILON;

pub(crate) struct RobustLocation;

impl Method for RobustLocation {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.robust_location",
            "Lokasi tahan pencilan",
            "Robust location",
        )
        .with_description(
            "Memperkirakan pusat variabel numerik dengan penduga yang tahan pencilan: median, \
             Hodges-Lehmann, rata-rata terpangkas dan Winsor, serta penduga-M Huber.",
            "Estimates the centre of numeric variables with outlier-resistant estimators: the \
             median, Hodges-Lehmann, the trimmed and Winsorised means, and Huber's M-estimate.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(
            OptionSpec::float(
                "trim_percent",
                "Pangkasan di tiap ujung (%)",
                "Trimming at each end (%)",
                20.0,
            )
            .with_range(Some(0.0), Some(45.0)),
        )
        .with_option(
            OptionSpec::float(
                "huber_tuning",
                "Konstanta Huber",
                "Huber constant",
                1.345,
            )
            .with_range(Some(0.0), Some(10.0))
            .advanced(),
        )
        .with_option(missing_option("pairwise"))
        .with_reference(
            Reference::new(
                "hodges_lehmann_1963",
                "Hodges, J. L., & Lehmann, E. L. (1963). Estimates of location based on rank tests. \
                 The Annals of Mathematical Statistics, 34(2), 598-611.",
                "Definisi penduga Hodges-Lehmann dari rata-rata Walsh.",
                "Definition of the Hodges-Lehmann estimator from Walsh averages.",
            )
            .with_doi("10.1214/aoms/1177704172")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "huber_1964",
                "Huber, P. J. (1964). Robust estimation of a location parameter. The Annals of \
                 Mathematical Statistics, 35(1), 73-101.",
                "Penduga-M dengan skor yang dipangkas pada konstanta Huber.",
                "The M-estimator with the score clipped at Huber's constant.",
            )
            .with_doi("10.1214/aoms/1177703732")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "dixon_tukey_1968",
                "Dixon, W. J., & Tukey, J. W. (1968). Approximate behavior of the distribution of \
                 Winsorized t (Trimming/Winsorization 2). Technometrics, 10(1), 83-98.",
                "Interval rata-rata terpangkas dari jumlah kuadrat Winsor.",
                "Interval of the trimmed mean from the Winsorised sum of squares.",
            )
            .with_doi("10.1080/00401706.1968.10490537")
            .verified(),
        )
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "SciPy 1.17.1 on a 13-case twin sample: mstats.winsorize mean agrees with the \
                 Winsorised mean here; stats.trim_mean differs by its integer trimming",
                "Independent Python implementation of the median of Walsh averages and of Huber's \
                 iteratively reweighted mean, unweighted and weighted",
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
        let trim = request.option_f64("trim_percent").unwrap_or(20.0);
        if !(0.0..50.0).contains(&trim) {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "\"trim_percent\" harus antara 0 dan 50.",
                "\"trim_percent\" must be between 0 and 50.",
            ));
        }
        let constant = request.option_f64("huber_tuning").unwrap_or(1.345);
        if constant.partial_cmp(&0.0) != Some(Ordering::Greater) || !constant.is_finite() {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "\"huber_tuning\" harus bilangan positif.",
                "\"huber_tuning\" must be a positive number.",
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
                units.push(Unit::new(
                    lead,
                    label,
                    group.values(name, |_| true, usable)?,
                ));
            }
        }
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        result.push(robust_table(&units, &lead, trim, constant));
        Ok(result)
    }
}

fn robust_table(units: &[Unit], lead: &[Column], trim: f64, constant: f64) -> stat_contract::Table {
    let trimmed: Vec<_> = units.iter().map(|u| u.sample.trimmed(trim)).collect();
    let decimals = decimals_for(trimmed.iter().map(|t| t.se)).max(super::scale_decimals(units));
    let num = |key: &str, label| Column::num(key, label, decimals);
    let mut builder = table(
        "robust_location",
        w("Lokasi tahan pencilan", "Robust location"),
        lead,
    )
    .column(Column::int("n", w("N", "N")))
    .column(Column::int("missing", w("Hilang", "Missing")))
    .column(num("median", w("Median", "Median")))
    .column(num("mad", Words::same("MAD")))
    .column(num("hodges_lehmann", w("Hodges-Lehmann", "Hodges-Lehmann")))
    .column(num(
        "trimmed_mean",
        Words::new(
            format!("Rata-rata terpangkas {trim}%"),
            format!("{trim}% trimmed mean"),
        ),
    ))
    .column(num("trimmed_se", w("Galat baku", "Std. error")))
    .column(num(
        "winsorised_mean",
        w("Rata-rata Winsor", "Winsorised mean"),
    ))
    .column(num("huber", w("Huber", "Huber")));
    builder.note(Words::new(
        format!(
            "Rata-rata terpangkas membuang {trim}% di tiap ujung dengan bobot pecahan pada kasus \
             batas; galat bakunya berasal dari jumlah kuadrat Winsor."
        ),
        format!(
            "The trimmed mean drops {trim}% at each end with fractional weight on the boundary \
             case; its standard error comes from the Winsorised sum of squares."
        ),
    ));
    builder.note(Words::new(
        format!("Huber memakai skala 1,4826 kali MAD dan konstanta {constant}."),
        format!("Huber uses a scale of 1.4826 times the MAD and a constant of {constant}."),
    ));
    builder.note(w(
        "Penduga Hodges-Lehmann adalah median semua rata-rata Walsh; dengan bobot frekuensi ia \
         sama dengan penduga klasik dari sampel yang diperluas.",
        "The Hodges-Lehmann estimator is the median of all Walsh averages; with frequency \
         weights it equals the classical estimator of the expanded sample.",
    ));
    for (unit, trimmed) in units.iter().zip(&trimmed) {
        let empty = no_values();
        let few = if unit.sample.values().is_empty() {
            no_values()
        } else {
            w(
                "tersisa paling banyak satu kasus setelah pemangkasan",
                "at most one case is left after trimming",
            )
        };
        let median = unit.sample.median();
        let mad = mad(unit, median);
        let hodges = hodges_lehmann(&unit.sample);
        let many = w(
            "terlalu banyak nilai berbeda untuk semua rata-rata Walsh",
            "too many distinct values for all Walsh averages",
        );
        let mut row = unit.lead.clone();
        row.extend([
            Cell::Number(unit.moments.n),
            Cell::Number(unit.values.missing),
            Cell::or(median, &empty),
            Cell::or(mad, &empty),
            match hodges {
                Some(value) => Cell::or(value, &empty),
                None => Cell::Undefined(many),
            },
            Cell::or(trimmed.mean, &empty),
            Cell::or(trimmed.se, &few),
            Cell::or(winsorised_mean(&unit.sample, trim), &empty),
            Cell::or(huber_location(&unit.sample, median, mad, constant), &empty),
        ]);
        builder.row(row);
    }
    builder.build()
}

/// The median absolute deviation from `median`; case weights count.
fn mad(unit: &Unit, median: f64) -> f64 {
    let deviations: Vec<f64> = unit
        .values
        .values
        .iter()
        .map(|x| (x - median).abs())
        .collect();
    Sample::new(deviations, unit.values.weights.clone()).median()
}

/// The Hodges-Lehmann estimator: the weighted median of the Walsh averages of the distinct
/// values. A pair of distinct values with weights `a` and `b` counts `a * b` times; a value with
/// itself counts `a * (a + 1) / 2`, so frequency weights reproduce the classical estimator.
/// `None` when there are too many distinct values to form every pair.
fn hodges_lehmann(sample: &Sample) -> Option<f64> {
    let pairs = sample.distinct();
    if pairs.len() > WALSH_LIMIT {
        return None;
    }
    let mut values = Vec::with_capacity(pairs.len() * (pairs.len() + 1) / 2);
    let mut weights = Vec::with_capacity(pairs.len() * (pairs.len() + 1) / 2);
    for (i, &(vi, wi)) in pairs.iter().enumerate() {
        for (j, &(vj, wj)) in pairs.iter().enumerate().skip(i) {
            values.push(0.5 * (vi + vj));
            weights.push(if i == j {
                wi * (wi + 1.0) / 2.0
            } else {
                wi * wj
            });
        }
    }
    Some(Sample::new(values, Some(weights)).median())
}

/// The mean of the sample with the cut share at each end replaced by the boundary values, as in
/// the Winsorised sum of squares of [`Sample::trimmed`].
fn winsorised_mean(sample: &Sample, percent: f64) -> f64 {
    let pairs = sample.distinct();
    if pairs.is_empty() {
        return f64::NAN;
    }
    let total = sample.n();
    let cut = total * percent / 100.0;
    let at = |rank: f64| {
        let mut upto = 0.0;
        for &(value, weight) in &pairs {
            upto += weight;
            if upto * (1.0 + SLACK) >= rank {
                return value;
            }
        }
        pairs[pairs.len() - 1].0
    };
    let after = |rank: f64| {
        let mut upto = 0.0;
        for &(value, weight) in &pairs {
            if upto > rank * (1.0 + SLACK) {
                return value;
            }
            upto += weight;
        }
        pairs[pairs.len() - 1].0
    };
    let (low, high) = (after(cut), at(total - cut));
    pairs
        .iter()
        .map(|&(value, weight)| weight * value.clamp(low, high))
        .sum::<f64>()
        / total
}

/// Huber's M-estimate of location, iterated from the median with the MAD scale.
fn huber_location(sample: &Sample, median: f64, mad: f64, constant: f64) -> f64 {
    let scale = 1.4826 * mad;
    if scale.partial_cmp(&0.0) != Some(Ordering::Greater) {
        return median;
    }
    let pairs = sample.distinct();
    let mut centre = median;
    for _ in 0..100 {
        let (mut weighted, mut total) = (0.0, 0.0);
        for &(value, weight) in &pairs {
            let away = (value - centre).abs() / scale;
            let factor = if away > constant {
                constant / away
            } else {
                1.0
            };
            weighted += weight * factor * value;
            total += weight * factor;
        }
        let next = weighted / total;
        let done = (next - centre).abs() <= 1e-12 * (1.0 + next.abs());
        centre = next;
        if done {
            break;
        }
    }
    centre
}

#[cfg(test)]
mod tests {
    use super::*;
    use stat_contract::Profile;

    #[test]
    fn the_options_have_the_same_default_under_every_profile() {
        let descriptor = RobustLocation.descriptor();
        let default = |key: &str, profile| {
            descriptor
                .options
                .iter()
                .find(|option| option.key == key)
                .expect("an option")
                .default_for(profile)
                .clone()
        };
        for profile in [Profile::Neutral, Profile::Spss, Profile::Stata] {
            assert_eq!(default("trim_percent", profile), 20.0);
            assert_eq!(default("huber_tuning", profile), 1.345);
        }
    }
}
