//! `general.descriptives.outlier_screening`: quartiles, fences and the cases beyond them, with
//! modified z-scores.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Reference,
    Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use super::{
    PROFILES, Unit, hyndman_fan, no_values, rule, rule_note, rule_option, scale_decimals, table,
};
use crate::frame::{
    check_numeric, groups, listwise, missing_option, numeric_slot, result_of, split_cells,
    split_columns, variable, w,
};
use crate::sample::{QuantileRule, Sample};

const SLOT: &str = "variables";

pub(crate) struct OutlierScreening;

/// What lies beyond the fences of one unit.
struct Screen {
    q1: f64,
    median: f64,
    q3: f64,
    iqr: f64,
    lower: f64,
    upper: f64,
    extreme_lower: f64,
    extreme_upper: f64,
    found: Vec<Found>,
}

/// One case beyond the inner fences.
struct Found {
    case: usize,
    value: f64,
    z: Option<f64>,
    extreme: bool,
}

impl Method for OutlierScreening {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.outlier_screening",
            "Penyaringan pencilan",
            "Outlier screening",
        )
        .with_description(
            "Menandai kasus pencilan pada variabel numerik: kuartil, pagar pada kelipatan \
             rentang antarkuartil yang dipilih, dan kasus di luar pagar dengan skor-z \
             modifikasinya.",
            "Flags outlying cases of numeric variables: quartiles, fences at the chosen \
             multiples of the interquartile range, and the cases beyond them with their modified \
             z-scores.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(
            OptionSpec::float(
                "fence_multiplier",
                "Pengali pagar dalam",
                "Inner fence multiplier",
                1.5,
            )
            .with_range(Some(0.0), Some(10.0)),
        )
        .with_option(
            OptionSpec::float(
                "extreme_multiplier",
                "Pengali pagar ekstrem",
                "Extreme fence multiplier",
                3.0,
            )
            .with_range(Some(0.0), Some(20.0))
            .advanced(),
        )
        .with_option(missing_option("pairwise"))
        .with_option(rule_option())
        .with_reference(
            Reference::new(
                "frigge_1989",
                "Frigge, M., Hoaglin, D. C., & Iglewicz, B. (1989). Some implementations of the \
                 boxplot. The American Statistician, 43(1), 50-54.",
                "Perbedaan definisi kuartil dan pagar pada diagram kotak.",
                "Differences between definitions of quartiles and fences in box plots.",
            )
            .with_doi("10.1080/00031305.1989.10475612")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "iglewicz_hoaglin_1993",
                "Iglewicz, B., & Hoaglin, D. C. (1993). How to detect and label outliers. In \
                 Understanding robust and exploratory data analysis (pp. 62-87). New York: Wiley.",
                "Skor-z modifikasi 0,6745 (x - median) / MAD.",
                "The modified z-score 0.6745 (x - median) / MAD.",
            )
            .with_url("https://www.itl.nist.gov/div898/handbook/eda/section3/eda35h.htm")
            .verified(),
        )
        .with_reference(hyndman_fan())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Independent Python computation of the type 8 quartiles, fences and modified \
                 z-scores on a 13-case twin sample; the type 6 and type 2 fences recomputed the \
                 same way",
                "NIST Handbook 1.3.5.17 for the modified z-score",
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
        let inner = request.option_f64("fence_multiplier").unwrap_or(1.5);
        let extreme = request.option_f64("extreme_multiplier").unwrap_or(3.0);
        for (key, value) in [("fence_multiplier", inner), ("extreme_multiplier", extreme)] {
            if value.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || !value.is_finite() {
                return Err(EngineError::new(
                    ErrorCode::InvalidRequest,
                    format!("\"{key}\" harus bilangan positif."),
                    format!("\"{key}\" must be a positive number."),
                ));
            }
        }
        if extreme < inner {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "\"extreme_multiplier\" tidak boleh lebih kecil dari \"fence_multiplier\".",
                "\"extreme_multiplier\" must not be smaller than \"fence_multiplier\".",
            ));
        }
        let quantile = rule(request);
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
        let screens: Vec<Screen> = units
            .iter()
            .map(|unit| screen(unit, quantile, inner, extreme))
            .collect();
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        result.push(fences_table(
            &units, &screens, &lead, quantile, inner, extreme,
        ));
        result.push(cases_table(&units, &screens, &lead));
        Ok(result)
    }
}

/// The quartiles, fences and outlying cases of one unit. Quartiles follow the quantile rule;
/// the median and the MAD behind the modified z-score use the averaged rule.
fn screen(unit: &Unit, rule: QuantileRule, inner: f64, extreme: f64) -> Screen {
    let sample = &unit.sample;
    let q1 = sample.percentile(25.0, rule);
    let q3 = sample.percentile(75.0, rule);
    let median = sample.median();
    let iqr = q3 - q1;
    let (lower, upper) = (q1 - inner * iqr, q3 + inner * iqr);
    let (extreme_lower, extreme_upper) = (q1 - extreme * iqr, q3 + extreme * iqr);
    let mad = mad(unit, median);
    let mut found: Vec<Found> = unit
        .values
        .values
        .iter()
        .zip(&unit.values.cases)
        .filter(|&(&value, _)| value < lower || value > upper)
        .map(|(&value, &case)| Found {
            case,
            value,
            z: (mad > 0.0).then(|| 0.6745 * (value - median) / mad),
            extreme: value < extreme_lower || value > extreme_upper,
        })
        .collect();
    found.sort_by(|a, b| a.value.total_cmp(&b.value).then(a.case.cmp(&b.case)));
    Screen {
        q1,
        median,
        q3,
        iqr,
        lower,
        upper,
        extreme_lower,
        extreme_upper,
        found,
    }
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

fn fences_table(
    units: &[Unit],
    screens: &[Screen],
    lead: &[Column],
    rule: QuantileRule,
    inner: f64,
    extreme: f64,
) -> Table {
    let decimals = scale_decimals(units);
    let num = |key: &str, label| Column::num(key, label, decimals);
    let mut builder = table("fences", w("Pagar pencilan", "Outlier fences"), lead)
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(num("q1", Words::same("Q1")))
        .column(num("median", w("Median", "Median")))
        .column(num("q3", Words::same("Q3")))
        .column(num("iqr", w("Rentang antarkuartil", "Interquartile range")))
        .column(num("lower_fence", w("Pagar bawah", "Lower fence")))
        .column(num("upper_fence", w("Pagar atas", "Upper fence")))
        .column(num(
            "lower_extreme",
            w("Pagar ekstrem bawah", "Extreme lower fence"),
        ))
        .column(num(
            "upper_extreme",
            w("Pagar ekstrem atas", "Extreme upper fence"),
        ))
        .column(Column::int("outliers", w("Pencilan", "Outliers")))
        .column(Column::int(
            "extreme_cases",
            w("Pencilan ekstrem", "Extreme outliers"),
        ));
    builder.note(Words::new(
        format!(
            "Pagar dalam pada {inner} kali rentang antarkuartil; pagar ekstrem pada {extreme} \
             kali."
        ),
        format!(
            "Inner fences at {inner} times the interquartile range; extreme fences at {extreme} \
             times."
        ),
    ));
    builder.note(rule_note(rule));
    for (unit, screen) in units.iter().zip(screens) {
        let empty = no_values();
        let extremes = screen.found.iter().filter(|f| f.extreme).count();
        let mut row = unit.lead.clone();
        row.extend([
            Cell::Number(unit.moments.n),
            Cell::Number(unit.values.missing),
            Cell::or(screen.q1, &empty),
            Cell::or(screen.median, &empty),
            Cell::or(screen.q3, &empty),
            Cell::or(screen.iqr, &empty),
            Cell::or(screen.lower, &empty),
            Cell::or(screen.upper, &empty),
            Cell::or(screen.extreme_lower, &empty),
            Cell::or(screen.extreme_upper, &empty),
            Cell::Number(screen.found.len() as f64),
            Cell::Number(extremes as f64),
        ]);
        builder.row(row);
    }
    builder.build()
}

fn cases_table(units: &[Unit], screens: &[Screen], lead: &[Column]) -> Table {
    let decimals = scale_decimals(units);
    let mut builder = table("cases", w("Kasus pencilan", "Outlying cases"), lead)
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::num("value", w("Nilai", "Value"), decimals))
        .column(Column::num(
            "modified_z",
            w("Skor-z modifikasi", "Modified z-score"),
            decimals,
        ))
        .column(Column::text("kind", w("Jenis", "Kind")));
    builder.note(Words::new(
        "Skor-z modifikasi adalah 0,6745 (x - median) / MAD menurut Iglewicz dan Hoaglin; MAD \
         yang nol membuat skor tidak terdefinisi.",
        "The modified z-score is 0.6745 (x - median) / MAD of Iglewicz and Hoaglin; a zero MAD \
         leaves the score undefined.",
    ));
    let zero_mad = w("MAD adalah nol", "the MAD is zero");
    for (unit, screen) in units.iter().zip(screens) {
        for found in &screen.found {
            let kind = if found.extreme {
                w("ekstrem", "extreme")
            } else {
                w("ringan", "mild")
            };
            let mut row = unit.lead.clone();
            row.extend([
                Cell::Number(found.case as f64),
                Cell::Number(found.value),
                match found.z {
                    Some(z) => Cell::or(z, &zero_mad),
                    None => Cell::Undefined(zero_mad.clone()),
                },
                Cell::Words(kind),
            ]);
            builder.row(row);
        }
    }
    builder.build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use stat_contract::Profile;

    #[test]
    fn the_quartile_rule_differs_by_profile() {
        let descriptor = OutlierScreening.descriptor();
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
