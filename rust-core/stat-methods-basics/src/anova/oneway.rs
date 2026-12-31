//! `general.anova.oneway`.

use stat_contract::{
    ChartKind, EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    Reference, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, ChartBuilder, Column, Positions, Trace, Words, decimals_for};

use super::variation::{OneWay, Proportion, one_way, welch};
use super::{CHARTS, PROFILES, no_error, steiger, variance_cells, variance_columns};
use crate::comparison::{Comparison, Set, charts_option, slots, validate};
use crate::descriptives::explore::lead_columns;
use crate::descriptives::{limit_columns, scale_decimals, t_limits, table};
use crate::frame::{alpha, level, level_option, missing_option, w};

/// The most groups.
const LEVELS: usize = 100;

pub(crate) struct OneWayAnova;

fn analyse(set: &Set) -> OneWay {
    let groups: Vec<_> = set
        .units
        .iter()
        .map(|unit| {
            (
                unit.values.values.as_slice(),
                unit.values.weights.as_deref(),
            )
        })
        .collect();
    one_way(&groups)
}

/// Why there is no F test.
fn reason(set: &Set, table: &OneWay) -> Words {
    if set.units.len() < 2 {
        w(
            "diperlukan sedikitnya dua kelompok yang berisi kasus",
            "at least two groups with cases are needed",
        )
    } else if table.df2 <= 0.0 {
        w(
            "jumlah kasus harus lebih besar daripada jumlah kelompok",
            "there must be more cases than groups",
        )
    } else {
        no_error()
    }
}

/// Group means with their limits, one row for each group.
fn means(set: &Set, level: f64) -> Vec<(f64, f64, f64)> {
    let units = set.units.iter();
    units
        .map(|unit| {
            let moments = &unit.moments;
            let (lower, upper) = if moments.variance > 0.0 {
                t_limits(moments.mean, moments.se(), moments.n - 1.0, level)
            } else {
                (f64::NAN, f64::NAN)
            };
            (moments.mean, lower, upper)
        })
        .collect()
}

impl Method for OneWayAnova {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.anova.oneway",
                "ANOVA satu arah",
                "One-way analysis of variance",
            )
            .with_description(
                "Menguji apakah rata-rata dua kelompok atau lebih sama, dengan uji F dan uji Welch, \
                 beserta ukuran efek dan intervalnya.",
                "Tests whether two or more groups have the same mean, with the F test and the test of \
                 Welch, and gives effect sizes with intervals.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(
            OptionSpec::boolean(
                "welch",
                "Uji Welch (varians tidak sama)",
                "Welch's test (unequal variances)",
                true,
            )
            .with_default_for(Profile::Spss, false)
            .with_default_for(Profile::Stata, false),
        )
        .with_option(level_option())
        .with_option(
            OptionSpec::choice(
                "effect_limits",
                "Interval epsilon dan omega kuadrat",
                "Intervals of epsilon and omega squared",
                &["population", "adjusted"],
                "population",
            )
            .advanced()
            .with_default_for(Profile::Spss, "adjusted"),
        )
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_reference(
            Reference::new(
                "welch_1951",
                "Welch, B. L. (1951). On the comparison of several mean values: An alternative \
                 approach. Biometrika, 38(3-4), 330-336.",
                "Uji rata-rata untuk varians yang tidak sama.",
                "The test of means for unequal variances.",
            )
            .with_doi("10.1093/biomet/38.3-4.330")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "delacre_2019",
                "Delacre, M., Leys, C., Mora, Y. L., & Lakens, D. (2019). Taking parametric assumptions \
                 seriously: Arguments for the use of Welch's F-test instead of the classical F-test in \
                 one-way ANOVA. International Review of Social Psychology, 32(1), 13.",
                "Mengapa uji Welch menjadi pilihan awal.",
                "Why the test of Welch is shown by default.",
            )
            .with_doi("10.5334/irsp.198")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "okada_2013",
                "Okada, K. (2013). Is omega squared less biased? A comparison of three major effect \
                 size indices in one-way ANOVA. Behaviormetrika, 40(2), 129-147.",
                "Bias eta, epsilon, dan omega kuadrat.",
                "Bias of eta, epsilon and omega squared.",
            )
            .with_doi("10.2333/bhmk.40.129")
            .verified(),
        )
        .with_reference(steiger())
        .with_verification(
            VerificationLevel::Certified,
            &[
                "NIST StRD analysis of variance: SiRstv, AtmWtAg, SmLs01 and SmLs07; SiRstv F recomputed with SciPy 1.17.1 (P-101) from the certified data",
                "Printed SPSS output (Newsom, course handout): F, Welch, effect sizes and intervals",
                "Stata esizei: eta squared with its interval, epsilon and omega squared",
            ],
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
        let level = level(request);
        let adjusted = request.option_str("effect_limits") == Some("adjusted");
        let with_welch = request.option_bool("welch") != Some(false);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let analyses: Vec<OneWay> = comparison.sets.iter().map(analyse).collect();
        let errors = analyses.iter().map(|a| a.within / a.df2);
        let mut variance = variance_columns(
            comparison
                .table(cx, "anova", w("Tabel ANOVA", "ANOVA table"))
                .column(Column::text("source", w("Sumber", "Source"))),
            decimals_for(errors),
        );
        variance.note(w(
            "Uji F menganggap varians semua kelompok sama.",
            "The F test assumes equal variances in all groups.",
        ));
        let mut unequal = comparison
            .table(
                cx,
                "welch",
                w("Uji Welch untuk rata-rata", "Welch's test of means"),
            )
            .column(Column::num("f", w("F Welch", "Welch's F"), 3))
            .column(Column::num("df1", w("db 1", "df 1"), 0))
            .column(Column::num("df2", w("db 2", "df 2"), 2))
            .column(Column::p("p", w("p", "p")));
        unequal.note(w(
            "Uji ini tidak menganggap varians semua kelompok sama.",
            "This test does not assume equal variances.",
        ));
        let [lower, upper] = limit_columns(level, 3);
        let mut effects = comparison
            .table(cx, "effects", w("Ukuran efek", "Effect sizes"))
            .column(Column::text("measure", w("Ukuran", "Measure")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 3).bounded())
            .column(lower.bounded())
            .column(upper.bounded());
        effects.note(if adjusted {
            w(
                "Interval epsilon dan omega kuadrat adalah batas eta kuadrat yang dikoreksi seperti \
                 taksirannya, sehingga dapat negatif.",
                "The intervals of epsilon and omega squared are the limits of eta squared, corrected like \
                 the estimates. They can be negative.",
            )
        } else {
            w(
                "Ketiganya menaksir proporsi varians yang sama di populasi, sehingga intervalnya sama. \
                 Taksiran epsilon dan omega kuadrat dapat negatif bila efeknya kecil.",
                "All three estimate the same proportion of variance in the population and share its \
                 interval. Epsilon and omega squared can be negative for small effects.",
            )
        });
        let decimals = comparison.sets.iter().map(|set| scale_decimals(&set.units));
        let decimals = decimals.max().unwrap_or(2);
        let [lower, upper] = limit_columns(level, decimals);
        let mut intervals = table(
            "means",
            w("Interval rata-rata", "Intervals of the means"),
            &lead_columns(&cx.data, true),
        )
        .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
        .column(lower)
        .column(upper);
        intervals.note(w(
            "Setiap interval memakai simpangan baku kelompoknya sendiri.",
            "Each interval uses the standard deviation of its own group.",
        ));

        let drawn = !comparison.charts.is_empty() && comparison.sets.len() <= CHARTS;
        let mut plots = Vec::new();
        for (index, (set, analysis)) in comparison.sets.iter().zip(&analyses).enumerate() {
            cx.check_cancelled()?;
            let test = analysis.test();
            let reason = reason(set, analysis);
            let mut add = |name: Words, cells: [Cell; 5]| {
                let mut line = set.lead.clone();
                line.push(name.into());
                line.extend(cells);
                variance.row(line);
            };
            if set.units.len() < 2 {
                let cell = || Cell::Undefined(reason.clone());
                add(
                    w("Antarkelompok", "Between groups"),
                    [cell(), cell(), cell(), cell(), cell()],
                );
            } else {
                add(
                    w("Antarkelompok", "Between groups"),
                    variance_cells(analysis.between, analysis.df1, Some((&test, &reason))),
                );
                if analysis.df2 > 0.0 {
                    add(
                        w("Di dalam kelompok", "Within groups"),
                        variance_cells(analysis.within, analysis.df2, None),
                    );
                }
                let mut total = variance_cells(
                    analysis.between + analysis.within,
                    analysis.df1 + analysis.df2,
                    None,
                );
                total[2] = Cell::Blank;
                add(w("Total", "Total"), total);
            }

            if with_welch {
                let groups: Vec<(f64, f64, f64)> = set
                    .units
                    .iter()
                    .map(|unit| (unit.moments.n, unit.moments.mean, unit.moments.variance))
                    .collect();
                let mut line = set.lead.clone();
                match welch(&groups).filter(|_| analysis.within > 0.0) {
                    Some(test) => line.extend([test.f, test.df1, test.df2, test.p].map(Cell::from)),
                    None => {
                        let reason = if set.units.len() < 2 {
                            reason.clone()
                        } else {
                            w(
                                "setiap kelompok harus memiliki sedikitnya dua kasus dan nilai yang \
                                 bervariasi",
                                "each group needs at least two cases and values that vary",
                            )
                        };
                        line.extend(vec![Cell::Undefined(reason); 4]);
                    }
                }
                unequal.row(line);
            }

            let size = Proportion::new(test, analysis.n);
            let limits = size.limits(alpha(level));
            // The limits of epsilon and omega squared; the ones of eta squared never change.
            let limits_of = |convert: fn(&Proportion, f64) -> f64| {
                if adjusted {
                    [limits.0, limits.1].map(|x| convert(&size, x))
                } else {
                    [limits.0, limits.1]
                }
            };
            for (name, value, [lower, upper]) in [
                (
                    w("Eta kuadrat", "Eta squared"),
                    size.eta(),
                    [limits.0, limits.1],
                ),
                (
                    w("Epsilon kuadrat", "Epsilon squared"),
                    size.epsilon(),
                    limits_of(Proportion::epsilon_of),
                ),
                (
                    w("Omega kuadrat", "Omega squared"),
                    size.omega(),
                    limits_of(Proportion::omega_of),
                ),
            ] {
                let mut line = set.lead.clone();
                line.push(name.into());
                line.extend([value, lower, upper].map(|x| Cell::or(x, &reason)));
                effects.row(line);
            }

            let rows = means(set, level);
            for (unit, (mean, lower, upper)) in set.units.iter().zip(&rows) {
                let two = unit.reason("two", "dua");
                let mut line = unit.lead.clone();
                line.extend([
                    Cell::Number(*mean),
                    Cell::or(*lower, &two),
                    Cell::or(*upper, &two),
                ]);
                intervals.row(line);
            }
            if drawn && set.units.len() > 1 {
                let names: Vec<Words> = set.units.iter().map(|unit| unit.name.clone()).collect();
                let part = |pick: fn(&(f64, f64, f64)) -> f64| -> Vec<f64> {
                    rows.iter().map(pick).collect()
                };
                let mut plot = ChartBuilder::new(
                    &format!("means_{}", index + 1),
                    ChartKind::Generic,
                    Words::new(
                        format!("Rata-rata: {}", set.title.id),
                        format!("Means: {}", set.title.en),
                    ),
                    w("Kelompok", "Group"),
                    set.title.clone(),
                );
                let name = Words::new(
                    format!("Rata-rata dan IK {level}%"),
                    format!("Mean and {level}% CI"),
                );
                plot.series(
                    Trace::points(name, Positions::Names(&names), &part(|row| row.0))
                        .with_interval(&part(|row| row.1), &part(|row| row.2)),
                );
                plots.push(plot.build());
            }
        }
        comparison.tables.push(variance.build());
        if with_welch {
            comparison.tables.push(unequal.build());
        }
        comparison.tables.push(effects.build());
        comparison.tables.push(intervals.build());
        comparison.charts.splice(0..0, plots);
        Ok(comparison.finish())
    }
}
