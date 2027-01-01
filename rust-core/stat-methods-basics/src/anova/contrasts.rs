//! `general.anova.planned_contrasts` and `general.anova.polynomial_trend_contrasts`:
//! focused tests of one-way group means against the pooled error.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, StudentT};
use stat_report::{Cell, Column, Words, decimals_for};

use super::PROFILES;
use super::variation::{
    Contrast, OneWay, contrast, contrast_coefficients, gram_polynomials, one_way,
};
use crate::comparison::{Comparison, Set, charts_option, slots, validate};
use crate::descriptives::{limit_columns, scale_decimals};
use crate::frame::{alpha, level, level_option, missing_option, w};

const LEVELS: usize = 100;

pub(crate) struct PlannedContrasts;
pub(crate) struct PolynomialTrend;

fn abelson_reference() -> Reference {
    Reference::new(
        "abelson_tukey_1963",
        "Abelson, R. P., & Tukey, J. W. (1963). Efficient utilization of non-numerical information in quantitative analysis: General theory and the case of simple order. Annals of Mathematical Statistics, 34(4), 1347-1367.",
        "Kontras terencana dan uji terarah.",
        "Planned contrasts and directional tests.",
    )
    .with_doi("10.1214/aoms/1177703869")
    .verified()
}

fn rosenthal_reference() -> Reference {
    Reference::new(
        "rosenthal_rosnow_1987",
        "Rosenthal, R., & Rosnow, R. L. (1987). Contrast analysis: Focused comparisons in the analysis of variance. Journal of the American Statistical Association, 82(399), 967-968.",
        "Analisis kontras dan arahnya.",
        "Contrast analysis and its direction.",
    )
    .with_doi("10.2307/2289419")
    .verified()
}

fn analyse(set: &Set) -> (OneWay, Vec<(f64, f64)>) {
    let values: Vec<_> = set
        .units
        .iter()
        .map(|unit| {
            (
                unit.values.values.as_slice(),
                unit.values.weights.as_deref(),
            )
        })
        .collect();
    let table = one_way(&values);
    let groups = set
        .units
        .iter()
        .map(|unit| (unit.moments.n, unit.moments.mean))
        .collect();
    (table, groups)
}

fn no_contrast_reason(set: &Set) -> Words {
    if set.units.len() < 2 {
        w(
            "diperlukan sedikitnya dua kelompok yang berisi kasus",
            "at least two groups with cases are needed",
        )
    } else {
        w(
            "koefisien harus cocok dengan kelompok dan berjumlah nol",
            "the coefficients must match the groups and sum to zero",
        )
    }
}

fn kind_label(kind: &str, index: usize) -> Words {
    match kind {
        "helmert" => Words::new(
            format!("Helmert {}", index + 1),
            format!("Helmert {}", index + 1),
        ),
        "deviation" => Words::new(
            format!("Deviasi {}", index + 1),
            format!("Deviation {}", index + 1),
        ),
        "simple" => Words::new(
            format!("Sederhana {}", index + 2),
            format!("Simple {}", index + 2),
        ),
        "difference" => Words::new(
            format!("Selisih {}", index + 2),
            format!("Difference {}", index + 2),
        ),
        "repeated" => Words::new(
            format!("Berurutan {}", index + 2),
            format!("Repeated {}", index + 2),
        ),
        _ => w("Kontras kustom", "Custom contrast"),
    }
}

fn degree_label(degree: usize) -> Words {
    match degree {
        1 => w("Linear", "Linear"),
        2 => w("Kuadratik", "Quadratic"),
        3 => w("Kubik", "Cubic"),
        4 => w("Kuartik", "Quartic"),
        _ => Words::new(format!("Derajat {degree}"), format!("Degree {degree}")),
    }
}

impl Method for PlannedContrasts {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.anova.planned_contrasts",
                "Kontras terencana",
                "Planned contrasts",
            )
            .with_description(
                "Menguji kontras terencana rata-rata kelompok terhadap galat gabungan ANOVA satu arah, dengan koefisien Helmert, deviasi, sederhana, selisih, berurutan, atau koefisien kustom.",
                "Tests planned contrasts of group means against the pooled one-way error, with Helmert, deviation, simple, difference, repeated, or custom coefficients.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(
            OptionSpec::choice(
                "kind",
                "Jenis kontras",
                "Kind of contrast",
                &["helmert", "deviation", "simple", "difference", "repeated", "custom"],
                "helmert",
            ),
        )
        .with_option(
            OptionSpec::text(
                "coefficients",
                "Koefisien kustom, dipisahkan koma (untuk pilihan \"custom\")",
                "Custom coefficients, comma separated (for the choice \"custom\")",
                "",
            )
            .advanced(),
        )
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_reference(abelson_reference())
        .with_reference(rosenthal_reference())
        .with_verification(
            VerificationLevel::Published,
            &["Python twin in stats/ of this repository cross-checked against statsmodels OLS t_test: contrast (1,-1,0) on groups of 8, SS 25, F 11.931818 (P-101)"],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, LEVELS)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = request.option_str("kind").unwrap_or("helmert");
        let custom: Option<Vec<f64>> = if kind == "custom" {
            let text = request.option_str("coefficients").unwrap_or_default();
            let mut parsed = Vec::new();
            for part in text
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
            {
                match part.parse::<f64>() {
                    Ok(value) if value.is_finite() => parsed.push(value),
                    _ => {
                        return Err(EngineError::new(
                            ErrorCode::InvalidRequest,
                            format!("Koefisien \"{part}\" bukan bilangan."),
                            format!("\"{part}\" is not a number."),
                        ));
                    }
                }
            }
            Some(parsed)
        } else {
            None
        };
        let level_value = level(request);
        let alpha_value = alpha(level_value);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let units = || comparison.sets.iter().flat_map(|set| &set.units);
        let fine = decimals_for(units().map(|unit| unit.moments.se()));
        let decimals = comparison
            .sets
            .iter()
            .map(|set| scale_decimals(&set.units))
            .max()
            .unwrap_or(2);
        let [lower, upper] = limit_columns(level_value, fine);
        let mut tests = comparison
            .table(cx, "contrasts", w("Kontras terencana", "Planned contrasts"))
            .column(Column::text("contrast", w("Kontras", "Contrast")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), fine))
            .column(Column::num("se", w("Galat baku", "Std. error"), fine))
            .column(lower)
            .column(upper)
            .column(Column::num("t", w("t", "t"), 3))
            .column(Column::num("df", w("db", "df"), 1))
            .column(Column::p("p", w("p", "p")))
            .column(Column::num(
                "ss",
                w("Jumlah kuadrat", "Sum of squares"),
                decimals,
            ));
        tests.note(w(
            "Kontras diuji terhadap galat gabungan ANOVA satu arah.",
            "The contrasts are tested against the pooled one-way error.",
        ));
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let (table, groups) = analyse(set);
            let vectors = contrast_coefficients(kind, groups.len(), custom.as_deref());
            let mse = if table.df2 > 0.0 {
                table.within / table.df2
            } else {
                f64::NAN
            };
            let rows_to_report: Vec<(Words, Option<Contrast>)> = if vectors.is_empty() {
                vec![(kind_label(kind, 0), None)]
            } else {
                vectors
                    .iter()
                    .enumerate()
                    .map(|(index, vector)| {
                        (
                            kind_label(kind, index),
                            contrast(mse, table.df2, &groups, vector),
                        )
                    })
                    .collect()
            };
            for (label, found) in rows_to_report {
                let mut line = set.lead.clone();
                line.push(Cell::from(label));
                match found {
                    Some(found) => {
                        let cell = |value: f64| Cell::or(value, &no_contrast_reason(set));
                        let reach = if found.se.is_finite() && found.df > 0.0 {
                            StudentT::new(found.df)
                                .map_or(f64::NAN, |law| law.upper_quantile(alpha_value / 2.0))
                                * found.se
                        } else {
                            f64::NAN
                        };
                        line.extend([
                            cell(found.estimate),
                            cell(found.se),
                            cell(found.estimate - reach),
                            cell(found.estimate + reach),
                            cell(found.t),
                            found.df.into(),
                            cell(found.p),
                            cell(found.ss),
                        ]);
                    }
                    None => line.extend(vec![Cell::Undefined(no_contrast_reason(set)); 8]),
                }
                tests.row(line);
            }
        }
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}

impl Method for PolynomialTrend {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.anova.polynomial_trend_contrasts",
                "Kontras tren polinomial",
                "Polynomial trend contrasts",
            )
            .with_description(
                "Menguji komponen linear, kuadratik, dan polinomial yang lebih tinggi dari perbedaan rata-rata kelompok yang berjarak sama, terhadap galat gabungan ANOVA satu arah.",
                "Tests the linear, quadratic, and higher polynomial components of the differences of equally spaced group means, against the pooled one-way error.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(
            OptionSpec::integer(
                "degree",
                "Derajat tren (0 = semua)",
                "Trend degree (0 = all)",
                0,
            )
            .advanced(),
        )
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_reference(rosenthal_reference())
        .with_reference(abelson_reference())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &["Python twin in stats/ of this repository, independent NumPy recomputation: groups of 8, linear SS 169 and quadratic SS 3 add to the between-groups SS 172; calibration by SS partition (P-101)"],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, LEVELS)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let wanted = request.option_i64("degree").unwrap_or(0);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let units = || comparison.sets.iter().flat_map(|set| &set.units);
        let fine = decimals_for(units().map(|unit| unit.moments.se()));
        let mut tests = comparison
            .table(cx, "trend", w("Tren polinomial", "Polynomial trend"))
            .column(Column::text("trend", w("Tren", "Trend")))
            .column(Column::num(
                "ss",
                w("Jumlah kuadrat", "Sum of squares"),
                fine,
            ))
            .column(Column::num("f", w("F", "F"), 3))
            .column(Column::num("df", w("db", "df"), 1))
            .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Tingkat kelompok dianggap berjarak sama. Jumlah kuadrat semua derajat berjumlah sama dengan jumlah kuadrat antar kelompok.",
            "Group levels are taken as equally spaced. The sums of squares of all degrees add to the between-groups sum of squares.",
        ));
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let (table, groups) = analyse(set);
            let k = groups.len();
            let polys = gram_polynomials(k);
            let degrees: Vec<usize> = (1..k)
                .filter(|degree| wanted <= 0 || *degree as i64 == wanted)
                .collect();
            let degrees = if degrees.is_empty() && wanted > 0 {
                vec![wanted as usize]
            } else if degrees.is_empty() {
                vec![1]
            } else {
                degrees
            };
            for degree in degrees {
                let mut line = set.lead.clone();
                line.push(Cell::from(degree_label(degree)));
                let mse = if table.df2 > 0.0 {
                    table.within / table.df2
                } else {
                    f64::NAN
                };
                let found = if degree >= 1 && degree < polys.len() && k >= 2 {
                    contrast(mse, table.df2, &groups, &polys[degree])
                } else {
                    None
                };
                match found {
                    Some(found) => {
                        let cell = |value: f64| Cell::or(value, &no_contrast_reason(set));
                        line.extend([
                            cell(found.ss),
                            cell(found.f),
                            found.df.into(),
                            cell(found.p),
                        ]);
                    }
                    None => line.extend(vec![Cell::Undefined(no_contrast_reason(set)); 4]),
                }
                tests.row(line);
            }
        }
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}
