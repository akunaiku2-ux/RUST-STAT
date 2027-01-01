//! `general.crosstabs.mcnemar`: McNemar's test for two binary measurements on the same cases.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::distribution::{Binomial, ChiSquared, Continuous, Discrete, Normal};
use stat_report::{Cell, Column, Words};

use super::{
    Categories, Counts, PROFILES, check_categories, check_different, slot, table, whole_numbers,
};
use crate::frame::{alpha, groups, level, level_option, result_of, split_cells, variable, w};
use crate::proportion::Interval;

const FIRST: &str = "first";
const SECOND: &str = "second";

pub(crate) struct McNemar;

/// The number, "infinite", or the reason why it does not exist.
fn cell(value: f64, reason: &Words) -> Cell {
    if value.is_infinite() {
        Cell::Number(value)
    } else {
        Cell::or(value, reason)
    }
}

/// The two-sided exact p-value: twice the smaller binomial tail, capped at one.
fn exact_p(b: f64, c: f64) -> Option<f64> {
    let n = b + c;
    if n.fract() != 0.0 || n > (1u64 << 53) as f64 {
        return None;
    }
    let binom = Binomial::new(n as u64, 0.5).ok()?;
    Some((2.0 * binom.cdf(b.min(c) as u64)).min(1.0))
}

impl Method for McNemar {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.crosstabs.mcnemar",
            "Uji McNemar pada pengukuran berpasangan",
            "McNemar's test for paired measurements",
        )
        .with_description(
            "Membandingkan dua pengukuran biner pada kasus yang sama: pasangan yang berbeda arah \
             menentukan uji McNemar dan rasio odds pasangan b/c.",
            "Compares two binary measurements on the same cases: the discordant pairs in each \
             direction determine McNemar's test and the paired odds ratio b/c.",
        )
        .with_profiles(&PROFILES)
        .with_slot(slot(
            FIRST,
            "Pengukuran pertama (dua kategori)",
            "First measurement (two categories)",
        ))
        .with_slot(slot(
            SECOND,
            "Pengukuran kedua (dua kategori)",
            "Second measurement (two categories)",
        ))
        .with_option(
            OptionSpec::choice(
                "method",
                "Metode uji McNemar",
                "McNemar test method",
                &["exact", "corrected", "uncorrected"],
                "corrected",
            )
            .with_default_for(Profile::Spss, "exact")
            .with_default_for(Profile::Stata, "exact"),
        )
        .with_option(
            OptionSpec::choice(
                "odds_interval",
                "Interval rasio odds",
                "Interval of the odds ratio",
                &["exact", "woolf"],
                "exact",
            ),
        )
        .with_option(level_option())
        .with_reference(
            Reference::new(
                "mcnemar_1947",
                "McNemar, Q. (1947). Note on the sampling error of the difference between \
                 correlated proportions or percentages. Psychometrika, 12(2), 153-157.",
                "Uji khi-kuadrat untuk proporsi berpasangan.",
                "The chi-squared test for paired proportions.",
            )
            .with_doi("10.1007/BF02295996")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "lydersen_2009",
                "Lydersen, S., Fagerland, M. W., & Laake, P. (2009). Recommended tests for \
                 association in 2 × 2 tables. Statistics in Medicine, 28(7), 1159-1175.",
                "Pemilihan uji eksak untuk tabel 2 x 2.",
                "The choice of exact tests for 2 x 2 tables.",
            )
            .with_doi("10.1002/sim.3531")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "R manual, mcnemar.test: [[101, 33], [19, 47]] gives corrected chi-squared 3.25, p 0.07142",
                "Stata manual, epitab (mcc): exact probability and exact odds ratio interval",
                "statsmodels 0.15 contingency_tables: mcnemar exact, corrected and uncorrected values",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for key in [FIRST, SECOND] {
            for name in request.role(key) {
                check_categories(&cx.data, key, name, 2, &mut report);
            }
        }
        check_different(
            SECOND,
            request.role(FIRST),
            request.role(SECOND),
            &mut report,
        );
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let (first_name, second_name) = (&request.role(FIRST)[0], &request.role(SECOND)[0]);
        let firsts = Categories::new(&cx.data, first_name)?;
        let seconds = Categories::new(&cx.data, second_name)?;
        let method = request.option_str("method").unwrap_or("corrected");
        let odds_interval = request.option_str("odds_interval").unwrap_or("exact");
        let confidence = level(request);
        let outside = alpha(confidence);

        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let mut pairs = table(
            cx,
            "pairs",
            w("Pasangan", "Pairs"),
            vec![
                Column::text("first", variable(&cx.data, first_name)),
                Column::text("second", variable(&cx.data, second_name)),
            ],
        )
        .column(Column::int("cases", w("Kasus", "Cases")));
        pairs.note(w(
            "b adalah sel baris pertama dengan kolom kedua; c adalah sel baris kedua dengan \
             kolom pertama. Rasio odds pasangan adalah b/c.",
            "b is the cell in the first row and second column; c is the cell in the second row \
             and first column. The paired odds ratio is b/c.",
        ));
        let lead = vec![Column::text("test", w("Uji", "Test"))];
        let mut tests = table(cx, "tests", w("Uji McNemar", "McNemar's test"), lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")));
        let limit = |key: &str, id: &str, en: &str| {
            let label = Words::new(
                format!("{id} {confidence}%"),
                format!("{en} {confidence}%"),
            );
            Column::num(key, label, 3)
        };
        let mut effects = table(
            cx,
            "effects",
            w("Rasio odds pasangan", "Paired odds ratio"),
            vec![Column::text("measure", w("Ukuran", "Measure"))],
        )
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 3))
        .column(Column::text("interval", w("Interval", "Interval")))
        .column(limit("ci_lower", "Batas bawah", "Lower limit"))
        .column(limit("ci_upper", "Batas atas", "Upper limit"));

        let mut missing = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((100 * index / groups.len()) as u8, "groups");
            let counts = Counts::new(group, (first_name, &firsts), (second_name, &seconds))?;
            missing.push(counts.missing);
            for i in 0..2 {
                for j in 0..2 {
                    let mut row = split_cells(&group.split);
                    row.extend([
                        firsts.names[i].clone().into(),
                        seconds.names[j].clone().into(),
                        counts.cells[i][j].into(),
                    ]);
                    pairs.row(row);
                }
            }
            let (b, c) = (counts.cells[0][1], counts.cells[1][0]);
            let discordant = b + c;
            let no_pairs = w(
                "tidak ada pasangan yang berbeda",
                "there are no discordant pairs",
            );
            let (name, cells) = match method {
                "corrected" | "uncorrected" => {
                    let corrected = method == "corrected";
                    let name = if corrected {
                        w(
                            "McNemar, koreksi kontinuitas",
                            "McNemar, continuity correction",
                        )
                    } else {
                        w("McNemar tanpa koreksi", "McNemar without correction")
                    };
                    if discordant == 0.0 {
                        (name, [(); 3].map(|()| Cell::Undefined(no_pairs.clone())))
                    } else {
                        let gap = (b - c).abs();
                        let gap = if corrected { gap - 1.0 } else { gap };
                        let statistic = gap * gap / discordant;
                        let p = ChiSquared::new(1.0).map_or(f64::NAN, |d| d.sf(statistic));
                        (name, [statistic, 1.0, p].map(Cell::Number))
                    }
                }
                _ => {
                    let p = if counts.whole() {
                        exact_p(b, c).map_or_else(
                            || {
                                Cell::Undefined(w(
                                    "jumlah pasangan terlalu besar",
                                    "too many pairs",
                                ))
                            },
                            Cell::Number,
                        )
                    } else {
                        Cell::Undefined(whole_numbers())
                    };
                    (
                        w("Uji binomial eksak", "Exact binomial test"),
                        [Cell::Blank, Cell::Blank, p],
                    )
                }
            };
            let mut line = split_cells(&group.split);
            line.push(name.into());
            line.extend(cells);
            tests.row(line);

            let odds = b / c;
            let (low, high) = if odds_interval == "woolf" {
                let z = Normal::standard().upper_quantile(outside / 2.0);
                let spread = (1.0 / b + 1.0 / c).sqrt();
                (
                    odds * libm::exp(-z * spread),
                    odds * libm::exp(z * spread),
                )
            } else {
                let (lo, hi) = Interval::ClopperPearson.limits(b, discordant, outside);
                (lo / (1.0 - lo), hi / (1.0 - hi))
            };
            let ci_reason = if discordant == 0.0 {
                no_pairs.clone()
            } else {
                w(
                    "interval Woolf tidak ada bila sebuah sel kosong",
                    "the Woolf interval does not exist with an empty cell",
                )
            };
            let interval_name = if odds_interval == "woolf" {
                w("Woolf", "Woolf")
            } else {
                w("Clopper-Pearson (eksak)", "Clopper-Pearson (exact)")
            };
            let mut row = split_cells(&group.split);
            row.extend([
                w("Rasio odds", "Odds ratio").into(),
                cell(odds, &no_pairs),
                interval_name.into(),
                cell(low, &ci_reason),
                cell(high, &ci_reason),
            ]);
            effects.row(row);
        }
        let missing = stat_math::summation::sum(&missing);
        if missing > 0.0 {
            pairs.note(Words::new(
                format!("{missing} kasus tidak dihitung karena nilainya hilang."),
                format!("{missing} cases are left out because of missing values."),
            ));
        }
        if groups.iter().any(|group| group.weighted()) {
            effects.note(w(
                "Bobot dipakai sebagai frekuensi. Untuk bobot survei, interval ini tidak berlaku.",
                "The weights are used as frequencies. For survey weights, this interval is not \
                 valid.",
            ));
        }
        result.push(pairs.build());
        result.push(tests.build());
        result.push(effects.build());
        Ok(result)
    }
}
