//! Counts of a success category and the z tests for one and two proportions.
//! The counting follows `general.descriptives.proportion_confidence_intervals`.

use stat_contract::{EngineError, ErrorCode, MethodRequest, OptionSpec};
use stat_data::{Categorical, ColumnView, Scalar};
use stat_math::distribution::{Binomial, Continuous, Discrete, Normal};

use super::means::Alternative;
use crate::descriptives::proportion::Interval;
use crate::frame::{Group, unknown};

/// Weighted success, total and missing counts of one variable in one group.
pub(crate) struct Tally {
    pub success: f64,
    pub n: f64,
    pub missing: f64,
    pub weighted: bool,
}

/// The level of a whole variable that counts as success, by the `success` option:
/// the last level, the first, or the level named by `success_value`.
pub(crate) fn success_level(
    column: &ColumnView<'_>,
    categories: &Categorical,
    request: &MethodRequest,
) -> Result<Option<usize>, EngineError> {
    let levels = &categories.levels;
    if levels.is_empty() {
        return Ok(None);
    }
    Ok(match request.option_str("success") {
        Some("first") => Some(0),
        Some("value") => {
            let wanted = request
                .option_str("success_value")
                .unwrap_or_default()
                .trim();
            let number = wanted.parse::<f64>().ok();
            let same = |value: &Scalar, label: Option<&str>| {
                let equal = match value {
                    Scalar::Number(x) => number == Some(*x),
                    Scalar::Text(text) => text.trim() == wanted,
                };
                equal || label == Some(wanted)
            };
            match levels
                .iter()
                .position(|level| same(&level.value, level.label.as_deref()))
            {
                Some(index) => Some(index),
                None => {
                    let name = column.name();
                    let first: Vec<String> = levels
                        .iter()
                        .take(5)
                        .map(|level| crate::frame::scalar(&level.value))
                        .collect();
                    let first = first.join(", ");
                    return Err(EngineError::new(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{name}\" tidak memiliki nilai \"{wanted}\". Contoh nilai: {first}."
                        ),
                        format!(
                            "\"{name}\" has no value \"{wanted}\". Some of its values: {first}."
                        ),
                    ));
                }
            }
        }
        _ => Some(levels.len() - 1),
    })
}

/// Counts the success level `success` among the rows selected by `keep`
/// (aligned with the rows of `group`); `None` keeps every row.
pub(crate) fn tally_filtered(
    group: &Group,
    name: &str,
    success: &Scalar,
    keep: Option<&[bool]>,
) -> Result<Tally, EngineError> {
    let column = group.data.column(name).ok_or_else(|| unknown(name))?;
    let part = column.categorical();
    let at = part
        .levels
        .iter()
        .position(|level| &level.value == success);
    let (mut found, mut coded, mut missing, mut weighted) = (0.0, 0.0, 0.0, false);
    for (row, code) in part.codes.iter().enumerate() {
        if keep.is_some_and(|keep| !keep[row]) {
            continue;
        }
        let weight = group.weight(row);
        match code {
            Some(code) => {
                coded += weight;
                if weight != 1.0 {
                    weighted = true;
                }
                if Some(*code) == at {
                    found += weight;
                }
            }
            None => missing += weight,
        }
    }
    Ok(Tally {
        success: found,
        n: coded,
        missing,
        weighted,
    })
}

/// Counts the success level `success` (a value of the whole variable) in a group.
pub(crate) fn tally(
    group: &Group,
    name: &str,
    success: &Scalar,
) -> Result<Tally, EngineError> {
    let column = group.data.column(name).ok_or_else(|| unknown(name))?;
    let part = column.categorical();
    let at = part
        .levels
        .iter()
        .position(|level| &level.value == success);
    let (mut found, mut coded, mut missing, mut weighted) = (0.0, 0.0, 0.0, false);
    for (row, code) in part.codes.iter().enumerate() {
        let weight = group.weight(row);
        match code {
            Some(code) => {
                coded += weight;
                if weight != 1.0 {
                    weighted = true;
                }
                if Some(*code) == at {
                    found += weight;
                }
            }
            None => missing += weight,
        }
    }
    Ok(Tally {
        success: found,
        n: coded,
        missing,
        weighted,
    })
}

/// The z test of one proportion against `pi0`, with the Wilson interval.
/// `None` unless `0 < pi0 < 1` and `0 <= count <= n` with `n > 0`.
pub(crate) fn one_proportion_z(
    count: f64,
    n: f64,
    pi0: f64,
    alternative: Alternative,
    alpha: f64,
) -> Option<(f64, f64, f64, f64)> {
    if n.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || !(0.0 < pi0 && pi0 < 1.0)
        || count < 0.0
        || count > n
    {
        return None;
    }
    let phat = count / n;
    let se0 = (pi0 * (1.0 - pi0) / n).sqrt();
    let z = (phat - pi0) / se0;
    let law = Normal::standard();
    let p = match alternative {
        Alternative::TwoSided => (2.0 * law.sf(z.abs())).min(1.0),
        Alternative::Less => law.cdf(z),
        Alternative::Greater => law.sf(z),
    };
    let (lo, hi) = Interval::Wilson.limits(count, n, alpha);
    Some((z, p, lo, hi))
}

/// The pooled z test of two independent proportions, with the unpooled Wald
/// interval for the difference. `None` for invalid counts or a pooled
/// proportion of 0 or 1.
#[allow(clippy::too_many_arguments)]
pub(crate) fn two_proportions_z(
    x1: f64,
    n1: f64,
    x2: f64,
    n2: f64,
    alternative: Alternative,
    alpha: f64,
) -> Option<(f64, f64, f64, f64, f64)> {
    if n1.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || n2.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || x1 < 0.0
        || x1 > n1
        || x2 < 0.0
        || x2 > n2
    {
        return None;
    }
    let (p1, p2) = (x1 / n1, x2 / n2);
    let pooled = (x1 + x2) / (n1 + n2);
    let se_pool = (pooled * (1.0 - pooled) * (1.0 / n1 + 1.0 / n2)).sqrt();
    if se_pool.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let diff = p1 - p2;
    let z = diff / se_pool;
    let law = Normal::standard();
    let p = match alternative {
        Alternative::TwoSided => (2.0 * law.sf(z.abs())).min(1.0),
        Alternative::Less => law.cdf(z),
        Alternative::Greater => law.sf(z),
    };
    let se = (p1 * (1.0 - p1) / n1 + p2 * (1.0 - p2) / n2).sqrt();
    let reach = law.upper_quantile(alpha / 2.0) * se;
    Some((diff, se, z, p, reach))
}

/// The category to count, as in `general.descriptives.proportion_confidence_intervals`.
pub(crate) fn success_option() -> OptionSpec {
    OptionSpec::choice(
        "success",
        "Kategori yang dihitung",
        "Category to count",
        &["last", "first", "value"],
        "last",
    )
}

/// The value of the category, for the choice `value` of `success`.
pub(crate) fn success_value_option() -> OptionSpec {
    OptionSpec::text(
        "success_value",
        "Nilai kategori (untuk pilihan \"value\")",
        "Value of the category (for the choice \"value\")",
        "",
    )
}

/// The exact binomial test of `count` successes in `n` trials against `pi0`
/// (R `binom.test` semantics), with the Clopper-Pearson interval; one-sided
/// limits for the one-sided alternatives. `None` for invalid inputs.
pub(crate) fn exact_binomial(
    count: f64,
    n: f64,
    pi0: f64,
    alternative: Alternative,
    alpha: f64,
) -> Option<(f64, f64, f64)> {
    if n.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        || !(0.0 < pi0 && pi0 < 1.0)
        || count < 0.0
        || count > n
        || count.fract() != 0.0
        || n.fract() != 0.0
    {
        return None;
    }
    let (x, trials) = (count as u64, n as u64);
    let law = Binomial::new(trials, pi0).ok()?;
    let p = match alternative {
        Alternative::Less => law.cdf(x),
        Alternative::Greater => {
            if x == 0 {
                1.0
            } else {
                law.sf(x - 1)
            }
        }
        Alternative::TwoSided => {
            let px = law.pmf(x);
            let limit = px * (1.0 + 1e-7);
            let mut total = 0.0;
            for k in 0..=trials {
                let pk = law.pmf(k);
                if pk <= limit {
                    total += pk;
                }
            }
            total.min(1.0)
        }
    };
    let (lo, hi) = match alternative {
        Alternative::TwoSided => Interval::ClopperPearson.limits(count, n, alpha),
        Alternative::Less => (0.0, Interval::ClopperPearson.limits(count, n, 2.0 * alpha).1),
        Alternative::Greater => {
            (Interval::ClopperPearson.limits(count, n, 2.0 * alpha).0, 1.0)
        }
    };
    Some((p, lo, hi))
}
