//! `general.crosstabs.risk_odds_ratio`: risks of two groups, their difference, their ratio and the
//! odds ratio.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use super::effects::{DIFFERENCES, ODDS, RATIOS, TwoGroups};
use super::{Categories, Counts, PROFILES, check_categories, check_different, slot, table};
use crate::frame::{alpha, groups, level, level_option, result_of, split_cells, variable, w};
use crate::proportion::Interval;

const GROUP: &str = "group";
const OUTCOME: &str = "outcome";

pub(crate) struct RiskOddsRatio;

fn category_option(key: &str, id: &str, en: &str) -> OptionSpec {
    OptionSpec::choice(key, id, en, &["last", "first"], "last")
        .with_default_for(Profile::Spss, "first")
}

/// These choices and "all".
fn choices(keys: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    keys.chain(["all"]).collect()
}

/// The number, "infinite", or the reason why it does not exist.
fn cell(value: f64, reason: &Words) -> Cell {
    if value.is_infinite() {
        Cell::Number(value)
    } else {
        Cell::or(value, reason)
    }
}

/// Why an estimate does not exist, and why an interval does not.
fn reasons(two: TwoGroups, whole: bool) -> (Words, Words) {
    let events = two.events1 + two.events2;
    let both = |reason: Words| (reason.clone(), reason);
    if two.cases1 == 0.0 || two.cases2 == 0.0 {
        both(w(
            "salah satu kelompok kosong",
            "one of the groups is empty",
        ))
    } else if events == 0.0 || events == two.cases1 + two.cases2 {
        both(w(
            "semua kasus memiliki hasil yang sama",
            "all cases have the same outcome",
        ))
    } else if whole {
        both(w(
            "tidak ada bila sebuah sel kosong, atau tabelnya terlalu besar",
            "it does not exist with an empty cell, or the table is too large",
        ))
    } else {
        both(w(
            "tidak ada bila sebuah sel kosong atau frekuensinya pecahan",
            "it does not exist with an empty cell or fractional counts",
        ))
    }
}

impl Method for RiskOddsRatio {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.crosstabs.risk_odds_ratio",
            "Risiko relatif dan rasio odds",
            "Relative risk and odds ratio",
        )
        .with_description(
            "Membandingkan risiko suatu kejadian di dua kelompok: selisih risiko, rasio risiko, dan \
             rasio odds dengan interval kepercayaan.",
            "Compares the risk of an event in two groups: risk difference, risk ratio and odds ratio \
             with confidence intervals.",
        )
        .with_profiles(&PROFILES)
        .with_slot(slot(GROUP, "Kelompok (dua kategori)", "Group (two categories)"))
        .with_slot(slot(OUTCOME, "Hasil (dua kategori)", "Outcome (two categories)"))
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
        .with_option(
            OptionSpec::choice(
                "difference_interval",
                "Interval selisih risiko",
                "Interval of the risk difference",
                &choices(DIFFERENCES.iter().map(|kind| kind.key())),
                "newcombe",
            )
            .with_default_for(Profile::Stata, "wald"),
        )
        .with_option(
            OptionSpec::choice(
                "ratio_interval",
                "Interval rasio risiko",
                "Interval of the risk ratio",
                &choices(RATIOS.iter().map(|kind| kind.key())),
                "koopman",
            )
            .with_default_for(Profile::Spss, "katz")
            .with_default_for(Profile::Stata, "katz"),
        )
        .with_option(
            OptionSpec::choice(
                "odds_interval",
                "Interval rasio odds",
                "Interval of the odds ratio",
                &choices(ODDS.iter().map(|kind| kind.key())),
                "baptista_pike_mid_p",
            )
            .with_default_for(Profile::Spss, "woolf")
            .with_default_for(Profile::Stata, "exact"),
        )
        .with_option(level_option())
        .with_reference(
            Reference::new(
                "fagerland_lydersen_laake_2015",
                "Fagerland, M. W., Lydersen, S., & Laake, P. (2015). Recommended confidence intervals \
                 for two independent binomial proportions. Statistical Methods in Medical Research, \
                 24(2), 224-254.",
                "Perbandingan dan anjuran interval.",
                "The comparison and recommendation of intervals.",
            )
            .with_doi("10.1177/0962280211415469")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "newcombe_1998",
                "Newcombe, R. G. (1998). Interval estimation for the difference between independent \
                 proportions: Comparison of eleven methods. Statistics in Medicine, 17(8), 873-890.",
                "Interval selisih risiko.",
                "Intervals of the risk difference.",
            )
            .with_doi("10.1002/(sici)1097-0258(19980430)17:8<873::aid-sim779>3.0.co;2-i")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "koopman_1984",
                "Koopman, P. A. R. (1984). Confidence intervals for the ratio of two binomial \
                 proportions. Biometrics, 40(2), 513-517.",
                "Interval skor rasio risiko.",
                "The score interval of the risk ratio.",
            )
            .with_doi("10.2307/2531405")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "fagerland_2012",
                "Fagerland, M. W. (2012). Exact and mid-p confidence intervals for the odds ratio. \
                 The Stata Journal, 12(3), 505-514.",
                "Interval Baptista-Pike untuk rasio odds.",
                "The Baptista-Pike intervals of the odds ratio.",
            )
            .with_doi("10.1177/1536867X1201200311")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "Newcombe (1998), Table II: intervals of the risk difference",
                "Stata manual, epitab: csi and cci examples",
                "SAS FREQ example, high-cholesterol diet: relative risks and odds ratio",
                "Fagerland (2012): Baptista-Pike intervals of the odds ratio",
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
        check_different(
            OUTCOME,
            request.role(GROUP),
            request.role(OUTCOME),
            &mut report,
        );
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let (group_name, outcome_name) = (&request.role(GROUP)[0], &request.role(OUTCOME)[0]);
        let arms = Categories::new(&cx.data, group_name)?;
        let outcomes = Categories::new(&cx.data, outcome_name)?;
        let position = |key: &str| usize::from(request.option_str(key) != Some("first"));
        let (exposed, event) = (position("exposed"), position("event"));
        let other = 1 - exposed;
        let level = level(request);
        let outside = alpha(level);
        let picks = |option: &str, key: &str| {
            let chosen = request.option_str(option).unwrap_or("all");
            chosen == "all" || chosen == key
        };

        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let limit = |key: &str, id: &str, en: &str| {
            let label = Words::new(format!("{id} {level}%"), format!("{en} {level}%"));
            Column::num(key, label, 3)
        };
        let lower = || limit("ci_lower", "Batas bawah", "Lower limit");
        let upper = || limit("ci_upper", "Batas atas", "Upper limit");
        let (outcome, event_name) = (variable(&cx.data, outcome_name), &outcomes.names[event]);
        let mut risks = table(
            cx,
            "risks",
            Words::new(
                format!("Risiko {} = {}", outcome.id, event_name.id),
                format!("Risk of {} = {}", outcome.en, event_name.en),
            ),
            vec![Column::text("group", variable(&cx.data, group_name))],
        )
        .column(Column::int("events", w("Kejadian", "Events")))
        .column(Column::int("cases", w("Kasus", "Cases")))
        .column(Column::num("risk", w("Risiko", "Risk"), 3).bounded())
        .column(lower().bounded())
        .column(upper().bounded());
        risks.note(w(
            "Interval risiko menurut Wilson.",
            "Wilson intervals of the risks.",
        ));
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
        .column(lower())
        .column(upper());
        effects.note(w(
            "Selisih dan rasio risiko memerlukan kelompok yang diikuti sampai hasilnya diketahui. \
             Bila sampel dipilih menurut hasil (kasus-kontrol), hanya rasio odds yang bermakna.",
            "The risk difference and ratio need groups that were followed until the outcome was \
             known. If the sample was chosen by outcome (case-control), only the odds ratio has a \
             meaning.",
        ));
        let mut missing = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((100 * index / groups.len()) as u8, "groups");
            let counts = Counts::new(group, (group_name, &arms), (outcome_name, &outcomes))?;
            missing.push(counts.missing);
            let empty = w("kelompok tidak memiliki kasus", "the group has no cases");
            for arm in [exposed, other] {
                let (events, cases) = (counts.cells[arm][event], counts.row_totals[arm]);
                let (low, high) = Interval::Wilson.limits(events, cases, outside);
                let mut row = split_cells(&group.split);
                row.extend([
                    arms.names[arm].clone().into(),
                    events.into(),
                    cases.into(),
                    Cell::or(events / cases, &empty),
                    Cell::or(low, &empty),
                    Cell::or(high, &empty),
                ]);
                risks.row(row);
            }
            let two = TwoGroups {
                events1: counts.cells[exposed][event],
                cases1: counts.row_totals[exposed],
                events2: counts.cells[other][event],
                cases2: counts.row_totals[other],
            };
            let (estimate, interval) = reasons(two, counts.whole());
            let mut add = |measure: Words, value: f64, name: Words, (low, high): (f64, f64)| {
                let mut row = split_cells(&group.split);
                row.extend([
                    measure.into(),
                    cell(value, &estimate),
                    name.into(),
                    cell(low, &interval),
                    cell(high, &interval),
                ]);
                effects.row(row);
            };
            for kind in DIFFERENCES {
                if picks("difference_interval", kind.key()) {
                    let name = w("Selisih risiko", "Risk difference");
                    let limits = kind.limits(two, outside);
                    add(name, two.difference(), kind.name(), limits);
                }
            }
            for kind in RATIOS {
                if picks("ratio_interval", kind.key()) {
                    let limits = kind.limits(two, outside);
                    let name = w("Rasio risiko", "Risk ratio");
                    add(name, two.ratio(), kind.name(), limits);
                }
            }
            for kind in ODDS {
                if picks("odds_interval", kind.key()) {
                    cx.check_cancelled()?;
                    let limits = kind.limits(two, outside);
                    let name = w("Rasio odds", "Odds ratio");
                    add(name, two.odds_ratio(), kind.name(), limits);
                }
            }
        }
        let missing = stat_math::summation::sum(&missing);
        if missing > 0.0 {
            risks.note(Words::new(
                format!("{missing} kasus tidak dihitung karena nilainya hilang."),
                format!("{missing} cases are left out because of missing values."),
            ));
        }
        if groups.iter().any(|group| group.weighted()) {
            effects.note(w(
                "Bobot dipakai sebagai frekuensi. Untuk bobot survei, interval ini tidak berlaku.",
                "The weights are used as frequencies. For survey weights, these intervals are not \
                 valid.",
            ));
        }
        result.push(risks.build());
        result.push(effects.build());
        Ok(result)
    }
}
