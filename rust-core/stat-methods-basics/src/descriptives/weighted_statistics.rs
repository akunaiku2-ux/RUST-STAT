//! `general.descriptives.weighted_statistics`: weighted mean, frequency-weight and
//! reliability-weight variances, effective sample size, and weighted quartiles.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Reference, Table,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::{PROFILES, Unit, no_values, rule, rule_note, rule_option, scale_decimals, table};
use crate::frame::{
    check_numeric, groups, listwise, missing_option, numeric_slot, result_of, split_cells,
    split_columns, variable, w,
};
use crate::sample::QuantileRule;

const SLOT: &str = "variables";

pub(crate) struct WeightedStatistics;

/// The weighted statistics of one unit.
struct Weighted {
    cases: usize,
    sum_weights: f64,
    mean: f64,
    s: f64,
    sum_sq_weights: f64,
    p25: f64,
    p50: f64,
    p75: f64,
}

impl Weighted {
    fn new(unit: &Unit, rule: QuantileRule) -> Self {
        let mean = unit.moments.mean;
        let s = unit
            .sample
            .distinct()
            .iter()
            .map(|&(value, weight)| weight * (value - mean) * (value - mean))
            .sum();
        let sum_sq_weights = match &unit.values.weights {
            Some(weights) => weights.iter().map(|w| w * w).sum(),
            None => unit.values.values.len() as f64,
        };
        Self {
            cases: unit.values.values.len(),
            sum_weights: unit.moments.n,
            mean,
            s,
            sum_sq_weights,
            p25: unit.sample.percentile(25.0, rule),
            p50: unit.sample.percentile(50.0, rule),
            p75: unit.sample.percentile(75.0, rule),
        }
    }

    /// The frequency-weight variance: weights as frequencies, divisor `W - 1`.
    fn variance_frequency(&self) -> f64 {
        if self.sum_weights > 1.0 {
            self.s / (self.sum_weights - 1.0)
        } else {
            f64::NAN
        }
    }

    /// The reliability-weight variance, with divisor `W - sum(w^2) / W`.
    fn variance_reliability(&self) -> f64 {
        let divisor = self.sum_weights - self.sum_sq_weights / self.sum_weights;
        if divisor > 0.0 {
            self.s / divisor
        } else {
            f64::NAN
        }
    }

    /// Kish's effective sample size, `(sum w)^2 / sum(w^2)`.
    fn effective(&self) -> f64 {
        self.sum_weights * self.sum_weights / self.sum_sq_weights
    }
}

impl Method for WeightedStatistics {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.weighted_statistics",
            "Statistik berbobot",
            "Weighted statistics",
        )
        .with_description(
            "Ringkasan berbobot variabel numerik: rata-rata berbobot, varians bobot frekuensi \
             dan reliabilitas, ukuran sampel efektif, dan kuartil berbobot.",
            "Weighted summaries of numeric variables: the weighted mean, frequency-weight and \
             reliability-weight variances, the effective sample size, and weighted quartiles.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(OptionSpec::choice(
            "variance",
            "Varians",
            "Variance",
            &["both", "frequency", "reliability"],
            "both",
        ))
        .with_option(missing_option("pairwise"))
        .with_option(rule_option())
        .with_reference(
            Reference::new(
                "cochran_1977",
                "Cochran, W. G. (1977). Sampling techniques (3rd ed.). Wiley. \
                 ISBN 0-471-16240-X.",
                "Penduga varians untuk bobot reliabilitas.",
                "Variance estimator for reliability weights.",
            )
            .verified(),
        )
        .with_reference(
            Reference::new(
                "kish_1965",
                "Kish, L. (1965). Survey sampling. Wiley. ISBN 0-471-48900-X.",
                "Ukuran sampel efektif (jumlah bobot)^2 / jumlah bobot kuadrat.",
                "Effective sample size (sum of weights)^2 over sum of squared weights.",
            )
            .verified(),
        )
        .with_reference(super::hyndman_fan())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Independent Python computation on a 13-case twin sample: the frequency-weight \
                 variance equals the variance of the expanded sample",
                "Weighted percentiles mirror the type rules of Hyndman and Fan on the weighted \
                 sample",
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
        let which = request.option_str("variance").unwrap_or("both");
        let show_frequency = which != "reliability";
        let show_reliability = which != "frequency";
        let rule = rule(request);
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
        let weighted: Vec<Weighted> = units.iter().map(|unit| Weighted::new(unit, rule)).collect();
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        result.push(weighted_table(
            &units,
            &weighted,
            &lead,
            rule,
            show_frequency,
            show_reliability,
        ));
        Ok(result)
    }
}

fn weighted_table(
    units: &[Unit],
    weighted: &[Weighted],
    lead: &[Column],
    rule: QuantileRule,
    show_frequency: bool,
    show_reliability: bool,
) -> Table {
    let decimals = scale_decimals(units);
    let num = |key: &str, label| Column::num(key, label, decimals);
    let mut builder = table(
        "weighted",
        w("Statistik berbobot", "Weighted statistics"),
        lead,
    )
    .column(Column::int("cases", w("Kasus", "Cases")))
    .column(num("sum_weights", w("Jumlah bobot", "Sum of weights")))
    .column(num(
        "weighted_mean",
        w("Rata-rata berbobot", "Weighted mean"),
    ));
    if show_frequency {
        builder = builder
            .column(Column::num(
                "variance_frequency",
                w("Varians frekuensi", "Frequency variance"),
                decimals_for(weighted.iter().map(Weighted::variance_frequency)),
            ))
            .column(num(
                "sd_frequency",
                w("Simpangan baku frekuensi", "Frequency std. deviation"),
            ));
    }
    if show_reliability {
        builder = builder
            .column(Column::num(
                "variance_reliability",
                w("Varians reliabilitas", "Reliability variance"),
                decimals_for(weighted.iter().map(Weighted::variance_reliability)),
            ))
            .column(num(
                "sd_reliability",
                w("Simpangan baku reliabilitas", "Reliability std. deviation"),
            ));
    }
    builder = builder
        .column(num(
            "effective_n",
            w("Sampel efektif", "Effective sample size"),
        ))
        .column(num("p25", Words::same("P25")))
        .column(num("p50", Words::same("P50")))
        .column(num("p75", Words::same("P75")));
    builder.note(w(
        "Pembagi varians frekuensi adalah jumlah bobot dikurangi 1; pembagi varians \
         reliabilitas adalah jumlah bobot dikurangi jumlah bobot kuadrat dibagi jumlah bobot.",
        "The frequency variance divides by the sum of weights minus 1; the reliability \
         variance by the sum of weights minus the sum of squared weights divided by the sum of \
         weights.",
    ));
    builder.note(rule_note(rule));
    for (unit, weighted) in units.iter().zip(weighted) {
        let empty = no_values();
        let two = unit.reason("two", "dua");
        let spread = |variance: f64| {
            if variance >= 0.0 {
                variance.sqrt()
            } else {
                f64::NAN
            }
        };
        let mut row = unit.lead.clone();
        row.push(Cell::Number(weighted.cases as f64));
        row.push(Cell::or(weighted.sum_weights, &empty));
        row.push(Cell::or(weighted.mean, &empty));
        if show_frequency {
            let variance = weighted.variance_frequency();
            row.push(Cell::or(variance, &two));
            row.push(Cell::or(spread(variance), &two));
        }
        if show_reliability {
            let variance = weighted.variance_reliability();
            row.push(Cell::or(variance, &two));
            row.push(Cell::or(spread(variance), &two));
        }
        row.extend([
            Cell::or(weighted.effective(), &empty),
            Cell::or(weighted.p25, &empty),
            Cell::or(weighted.p50, &empty),
            Cell::or(weighted.p75, &empty),
        ]);
        builder.row(row);
    }
    builder.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stat_contract::Profile;

    #[test]
    fn the_quartile_rule_differs_by_profile() {
        let descriptor = WeightedStatistics.descriptor();
        let option = descriptor
            .options
            .iter()
            .find(|option| option.key == "quantile_rule")
            .expect("an option");
        assert_eq!(option.default_for(Profile::Neutral), "type_8");
        assert_eq!(option.default_for(Profile::Spss), "type_6");
        assert_eq!(option.default_for(Profile::Stata), "type_2");
    }
}
