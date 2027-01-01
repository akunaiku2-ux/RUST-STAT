//! `general.crosstabs.mantel_haenszel`: the Mantel-Haenszel common odds ratio over strata and
//! the Cochran-Mantel-Haenszel test.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous, Normal};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use super::{Categories, PROFILES, check_categories, check_different, slot, table};
use crate::frame::{alpha, groups, level, level_option, result_of, split_cells, variable, w};

const GROUP: &str = "group";
const OUTCOME: &str = "outcome";
const STRATUM: &str = "stratum";

/// The most strata whose tables are listed.
const STRATA: usize = 200;

pub(crate) struct MantelHaenszel;

fn category_option(key: &str, id: &str, en: &str) -> OptionSpec {
    OptionSpec::choice(key, id, en, &["last", "first"], "last")
        .with_default_for(Profile::Spss, "first")
}

/// The number, "infinite", or the reason why it does not exist.
fn cell(value: f64, reason: &Words) -> Cell {
    if value.is_infinite() {
        Cell::Number(value)
    } else {
        Cell::or(value, reason)
    }
}

impl Method for MantelHaenszel {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.crosstabs.mantel_haenszel",
            "Uji Mantel–Haenszel",
            "The Mantel–Haenszel test",
        )
        .with_description(
            "Menghitung rasio odds bersama dari beberapa tabel 2 x 2 menurut strata, dengan uji \
             Cochran–Mantel–Haenszel dan interval kepercayaan Robins–Breslow–Greenland.",
            "Computes the common odds ratio of several 2 x 2 tables formed within strata, with \
             the Cochran–Mantel–Haenszel test and the Robins–Breslow–Greenland confidence \
             interval.",
        )
        .with_profiles(&PROFILES)
        .with_slot(slot(GROUP, "Kelompok (dua kategori)", "Group (two categories)"))
        .with_slot(slot(OUTCOME, "Hasil (dua kategori)", "Outcome (two categories)"))
        .with_slot(slot(STRATUM, "Strata", "Stratum"))
        .with_option(category_option(
            "exposed",
            "Kategori kelompok yang dibandingkan (terpapar)",
            "Category of the group to compare (exposed)",
        ))
        .with_option(category_option(
            "event",
            "Kategori hasil yang dihitung sebagai kejadian",
            "Category of the outcome that counts as the event",
        ))
        .with_option(OptionSpec::boolean(
            "correction",
            "Koreksi kontinuitas",
            "Continuity correction",
            false,
        ))
        .with_option(level_option())
        .with_reference(
            Reference::new(
                "cochran_1954",
                "Cochran, W. G. (1954). Some methods for strengthening the common χ² tests. \
                 Biometrics, 10(4), 417-451.",
                "Perluasan uji khi-kuadrat ke banyak strata.",
                "The extension of the chi-squared test to many strata.",
            )
            .with_doi("10.2307/3001616")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "mantel_haenszel_1959",
                "Mantel, N., & Haenszel, W. (1959). Statistical aspects of the analysis of data \
                 from retrospective studies of disease. Journal of the National Cancer \
                 Institute, 22(4), 719-748.",
                "Uji dan taksiran bersama untuk data berstrata.",
                "The test and the common estimate for stratified data.",
            )
            .with_doi("10.1093/jnci/22.4.719")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "robins_breslow_greenland_1986",
                "Robins, J., Breslow, N., & Greenland, S. (1986). Estimators of the \
                 Mantel–Haenszel variance consistent in both sparse data and large-strata \
                 limiting models. Biometrics, 42(2), 311-323.",
                "Varians rasio odds gabungan.",
                "The variance of the pooled odds ratio.",
            )
            .with_doi("10.2307/2531052")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "R package DescTools, mantelhaen.test: pooled odds ratio 3.5912, continuity-corrected statistic 11.8852, p 0.0005658",
                "R mantelhaen.test example: pooled odds ratio 7, corrected statistic 3.9286, p 0.04747",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for key in [GROUP, OUTCOME] {
            for name in request.role(key) {
                check_categories(&cx.data, key, name, 2, &mut report);
            }
        }
        for name in request.role(STRATUM) {
            check_categories(&cx.data, STRATUM, name, STRATA, &mut report);
        }
        check_different(
            OUTCOME,
            request.role(GROUP),
            request.role(OUTCOME),
            &mut report,
        );
        check_different(
            STRATUM,
            request.role(GROUP),
            request.role(STRATUM),
            &mut report,
        );
        check_different(
            STRATUM,
            request.role(OUTCOME),
            request.role(STRATUM),
            &mut report,
        );
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let (group_name, outcome_name, stratum_name) = (
            &request.role(GROUP)[0],
            &request.role(OUTCOME)[0],
            &request.role(STRATUM)[0],
        );
        let arms = Categories::new(&cx.data, group_name)?;
        let outcomes = Categories::new(&cx.data, outcome_name)?;
        let strata = Categories::new(&cx.data, stratum_name)?;
        let position = |key: &str| usize::from(request.option_str(key) != Some("first"));
        let (exposed, event) = (position("exposed"), position("event"));
        let (other, no_event) = (1 - exposed, 1 - event);
        let correction = request.option_bool("correction") == Some(true);
        let confidence = level(request);
        let outside = alpha(confidence);

        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let cell_column = |key: &str, arm: usize, outcome: usize| {
            let label = Words::new(
                format!("{} = {}", arms.names[arm].id, outcomes.names[outcome].id),
                format!("{} = {}", arms.names[arm].en, outcomes.names[outcome].en),
            );
            Column::int(key, label)
        };
        let stratum_words = variable(&cx.data, stratum_name);
        let mut strata_table = table(
            cx,
            "strata",
            Words::new(
                format!("Menurut {}", stratum_words.id),
                format!("By {}", stratum_words.en),
            ),
            vec![Column::text("stratum", stratum_words.clone())],
        )
        .column(cell_column("exposed_events", exposed, event))
        .column(cell_column("exposed_nonevents", exposed, no_event))
        .column(cell_column("unexposed_events", other, event))
        .column(cell_column("unexposed_nonevents", other, no_event))
        .column(Column::int("cases", w("Kasus", "Cases")))
        .column(Column::num("odds_ratio", w("Rasio odds", "Odds ratio"), 3));
        let lead = vec![Column::text("test", w("Uji", "Test"))];
        let mut tests = table(
            cx,
            "tests",
            w("Uji Cochran–Mantel–Haenszel", "Cochran–Mantel–Haenszel test"),
            lead,
        )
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
        let (first, second) = (&arms.names[exposed], &arms.names[other]);
        let mut effects = table(
            cx,
            "effects",
            Words::new(
                format!("Perbandingan {} dengan {}", first.id, second.id),
                format!("Comparison of {} with {}", first.en, second.en),
            ),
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
            let arm_codes = arms.codes(group, group_name)?;
            let outcome_codes = outcomes.codes(group, outcome_name)?;
            let stratum_codes = strata.codes(group, stratum_name)?;
            let mut weights: Vec<Vec<Vec<Vec<f64>>>> =
                vec![vec![vec![Vec::new(); 2]; 2]; strata.names.len()];
            let mut incomplete = Vec::new();
            for case in 0..group.data.n_rows() {
                let weight = group.weight(case);
                if weight == 0.0 {
                    continue;
                }
                match (arm_codes[case], outcome_codes[case], stratum_codes[case]) {
                    (Some(arm), Some(outcome), Some(s)) => {
                        weights[s][arm][outcome].push(weight)
                    }
                    _ => incomplete.push(weight),
                }
            }
            missing.push(sum(&incomplete));
            let mut strata_cells: Vec<[[f64; 2]; 2]> = Vec::with_capacity(strata.names.len());
            for by_arm in &weights {
                let mut cells = [[0.0; 2]; 2];
                for arm in 0..2 {
                    for outcome in 0..2 {
                        cells[arm][outcome] = sum(&by_arm[arm][outcome]);
                    }
                }
                strata_cells.push(cells);
            }

            let mut diffs = Vec::new();
            let mut vars = Vec::new();
            let mut rs = Vec::new();
            let mut ss = Vec::new();
            let mut prs = Vec::new();
            let mut pss_qrs = Vec::new();
            let mut qss = Vec::new();
            let empty = w("salah satu sel kosong", "one cell is empty");
            let no_cases = w("strata tidak memiliki kasus", "the stratum has no cases");
            for (s, cells) in strata_cells.iter().enumerate() {
                let (a, b) = (cells[exposed][event], cells[exposed][no_event]);
                let (c, d) = (cells[other][event], cells[other][no_event]);
                let n = a + b + c + d;
                let mut row = split_cells(&group.split);
                row.extend([
                    strata.names[s].clone().into(),
                    a.into(),
                    b.into(),
                    c.into(),
                    d.into(),
                    n.into(),
                    cell(
                        a * d / (b * c),
                        if n == 0.0 { &no_cases } else { &empty },
                    ),
                ]);
                strata_table.row(row);
                if n == 0.0 {
                    continue;
                }
                let (n1, m1) = (a + b, a + c);
                diffs.push(a - n1 * m1 / n);
                if n > 1.0 {
                    vars.push(n1 * (n - n1) * m1 * (n - m1) / (n * n * (n - 1.0)));
                }
                let (r, t) = (a * d / n, b * c / n);
                rs.push(r);
                ss.push(t);
                let (p, q) = ((a + d) / n, (b + c) / n);
                prs.push(p * r);
                pss_qrs.push(p * t + q * r);
                qss.push(q * t);
            }
            let sum_diff = sum(&diffs);
            let sum_var = sum(&vars);
            let sum_r = sum(&rs);
            let sum_s = sum(&ss);

            let no_variation = w(
                "tidak ada strata yang bervariasi pada kedua variabel",
                "no stratum varies in both variables",
            );
            let test_name = if correction {
                w(
                    "Cochran–Mantel–Haenszel, koreksi kontinuitas",
                    "Cochran–Mantel–Haenszel, continuity correction",
                )
            } else {
                w("Cochran–Mantel–Haenszel", "Cochran–Mantel–Haenszel")
            };
            let mut line = split_cells(&group.split);
            line.push(test_name.into());
            if sum_var > 0.0 {
                let gap = if correction {
                    sum_diff.abs() - 0.5
                } else {
                    sum_diff
                };
                let statistic = gap * gap / sum_var;
                let p = ChiSquared::new(1.0).map_or(f64::NAN, |d| d.sf(statistic));
                line.extend([statistic, 1.0, p].map(Cell::Number));
            } else {
                line.extend([(); 3].map(|()| Cell::Undefined(no_variation.clone())));
            }
            tests.row(line);

            let pooled = sum_r / sum_s;
            let no_information = w(
                "tidak ada strata yang informatif untuk rasio odds",
                "there is no stratum informative about the odds ratio",
            );
            let (low, high) = if sum_r > 0.0 && sum_s > 0.0 {
                let variance = sum(&prs) / (2.0 * sum_r * sum_r)
                    + sum(&pss_qrs) / (2.0 * sum_r * sum_s)
                    + sum(&qss) / (2.0 * sum_s * sum_s);
                let z = Normal::standard().upper_quantile(outside / 2.0);
                let centre = libm::log(pooled);
                let reach = z * variance.sqrt();
                (libm::exp(centre - reach), libm::exp(centre + reach))
            } else {
                (f64::NAN, f64::NAN)
            };
            let ci_reason = if sum_r == 0.0 && sum_s == 0.0 {
                no_information.clone()
            } else {
                w(
                    "salah satu arah kosong di semua strata",
                    "one direction is empty in every stratum",
                )
            };
            let mut row = split_cells(&group.split);
            row.extend([
                w("Rasio odds gabungan", "Pooled odds ratio").into(),
                cell(pooled, &no_information),
                w("Robins–Breslow–Greenland", "Robins–Breslow–Greenland").into(),
                cell(low, &ci_reason),
                cell(high, &ci_reason),
            ]);
            effects.row(row);
        }
        let missing = sum(&missing);
        if missing > 0.0 {
            strata_table.note(Words::new(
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
        result.push(strata_table.build());
        result.push(tests.build());
        result.push(effects.build());
        Ok(result)
    }
}
