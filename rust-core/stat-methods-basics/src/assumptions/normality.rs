//! `general.assumptions.shapiro_wilk` and `general.assumptions.ks_lilliefors`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, TableBuilder, Words};
use stat_resample::Streams;

use super::anderson_darling::anderson_darling;
use super::lilliefors::{FEWEST, approximate_p, distance, simulated_p};
use super::shapiro_wilk::{CASES, Ties, shapiro_wilk};
use super::{CHARTS, PROFILES};
use crate::descriptives::explore::{
    chart_name, check_factors, factor_slot, group_units, lead_columns,
};
use crate::descriptives::{Unit, chart, scale_decimals, table};
use crate::frame::{
    check_numeric, groups, listwise, missing_option, numeric_slot, result_of, variable, w,
};

const SLOT: &str = "variables";
const FACTORS: &str = "factors";

/// The most cases of a simulated sample.
const SIMULATED: f64 = 100_000.0;

pub(crate) struct ShapiroWilkTest;
pub(crate) struct LillieforsTest;
pub(crate) struct AndersonDarlingTest;

/// The variables and options that both tests share.
fn common(descriptor: MethodDescriptor) -> MethodDescriptor {
    descriptor
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_slot(factor_slot())
        .with_option(OptionSpec::boolean(
            "total",
            "Sertakan semua kasus di samping faktor",
            "Include all cases besides the factors",
            false,
        ))
        .with_option(missing_option("pairwise").with_default_for(Profile::Spss, "listwise"))
        .with_option(OptionSpec::boolean("charts", "Grafik", "Charts", true))
}

fn rochon() -> Reference {
    Reference::new(
        "rochon_2012",
        "Rochon, J., Gondan, M., & Kieser, M. (2012). To test or not to test: Preliminary \
         assessment of normality when comparing two independent samples. BMC Medical Research \
         Methodology, 12, 81.",
        "Mengapa uji normalitas tidak dipakai untuk memilih uji berikutnya.",
        "Why a test of normality is not used to choose the next test.",
    )
    .with_doi("10.1186/1471-2288-12-81")
    .verified()
}

fn validate(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(SLOT), SLOT);
    check_factors(cx, request.role(FACTORS), FACTORS, &mut report);
    report
}

/// The units, the start of their table and the Q-Q plots.
struct Prepared {
    result: MethodResult,
    units: Vec<Unit>,
    table: TableBuilder,
    charts: Vec<stat_contract::Chart>,
}

fn prepare(
    cx: &RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
) -> Result<Prepared, EngineError> {
    let names = request.role(SLOT);
    let factors = request.role(FACTORS);
    let mut result = result_of(descriptor);
    let groups = groups(cx, &mut result);
    let total = factors.is_empty() || request.option_bool("total") == Some(true);
    let mut units: Vec<Vec<Unit>> = names.iter().map(|_| Vec::new()).collect();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((40 * index / groups.len()) as u8, "groups");
        let found = group_units(cx, group, names, factors, total, listwise(request))?;
        for (units, found) in units.iter_mut().zip(found) {
            units.extend(found);
        }
    }
    let mut charts = Vec::new();
    if request.option_bool("charts") != Some(false) {
        if units.iter().map(Vec::len).sum::<usize>() > CHARTS {
            result.warn(
                "W_CHARTS_OMITTED",
                &format!("Plot Q-Q hanya dibuat untuk paling banyak {CHARTS} kelompok."),
                &format!("Q-Q plots are only made for at most {CHARTS} groups."),
            );
        } else {
            for (number, (name, units)) in names.iter().zip(&units).enumerate() {
                let label = variable(&cx.data, name);
                for (index, unit) in units.iter().enumerate() {
                    let id = format!("normal_{}_{}", number + 1, index + 1);
                    charts.extend(chart::normal_plot(&id, &chart_name(&label, unit), unit));
                }
            }
        }
    }
    let lead = lead_columns(&cx.data, !factors.is_empty());
    let table = table("tests", w("Uji normalitas", "Tests of normality"), &lead)
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    Ok(Prepared {
        result,
        units: units.into_iter().flatten().collect(),
        table,
        charts,
    })
}

/// A row that starts with the name of the unit and its cases.
fn row(unit: &Unit) -> Vec<Cell> {
    let mut row = unit.lead.clone();
    row.extend([
        Cell::Number(unit.sample.n()),
        Cell::Number(unit.values.missing),
    ]);
    row
}

fn finish(prepared: Prepared) -> MethodResult {
    let Prepared {
        mut result,
        mut table,
        charts,
        ..
    } = prepared;
    table.probability_note(w(
        "Nilai p yang kecil menunjukkan penyimpangan dari distribusi normal; nilai p yang besar tidak \
         membuktikan bahwa datanya normal.",
        "A small p-value indicates a departure from the normal distribution; a large one does not \
         prove that the data are normal.",
    ));
    result.push(table.build());
    for chart in charts {
        result.push(chart);
    }
    result
}

fn whole(unit: &Unit) -> bool {
    let weights = unit.values.weights.as_deref().unwrap_or_default();
    weights.iter().all(|weight| weight.fract() == 0.0)
}

/// Each case as often as its weight says, in ascending order.
fn expanded(unit: &Unit) -> Vec<f64> {
    let distinct = unit.sample.distinct().into_iter();
    distinct
        .flat_map(|(value, weight)| std::iter::repeat_n(value, weight as usize))
        .collect()
}

impl Method for ShapiroWilkTest {
    fn descriptor(&self) -> MethodDescriptor {
        common(
            MethodDescriptor::new(
                "general.assumptions.shapiro_wilk",
                "Uji normalitas Shapiro-Wilk",
                "Shapiro-Wilk test of normality",
            )
            .with_description(
                "Menguji apakah data berasal dari distribusi normal, untuk semua kasus atau dalam \
                 kelompok, dengan plot Q-Q.",
                "Tests whether data come from a normal distribution, for all cases or within groups, \
                 with Q-Q plots.",
            ),
        )
        .with_option(
            OptionSpec::choice(
                "ties",
                "Nilai yang sama",
                "Equal values",
                &["ignored", "averaged"],
                "ignored",
            )
            .with_default_for(Profile::Stata, "averaged")
            .advanced(),
        )
        .with_reference(
            Reference::new(
                "shapiro_wilk_1965",
                "Shapiro, S. S., & Wilk, M. B. (1965). An analysis of variance test for normality \
                 (complete samples). Biometrika, 52(3-4), 591-611.",
                "Definisi statistik W.",
                "Definition of the statistic W.",
            )
            .with_doi("10.1093/biomet/52.3-4.591")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "royston_1995",
                "Royston, P. (1995). Remark AS R94: A remark on algorithm AS 181: The W-test for \
                 normality. Applied Statistics, 44(4), 547-551.",
                "Bobot dan nilai p untuk 3 sampai 5.000 kasus.",
                "Weights and p-value for 3 to 5,000 cases.",
            )
            .with_doi("10.2307/2986146")
            .verified(),
        )
        .with_reference(rochon())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Example of Shapiro and Wilk (1965) and values of R, from the tests of SciPy; recomputed with SciPy 1.17.1 (P-101)",
                "Stata swilk output for the auto data (Cox 2007): W, V, z and p with ties",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let averaged = request.option_str("ties") == Some("averaged");
        let ties = if averaged {
            Ties::Averaged
        } else {
            Ties::Ignored
        };
        let mut prepared = prepare(cx, request, self.descriptor())?;
        let mut table = prepared
            .table
            .column(Column::num("w", w("W", "W"), 5).bounded())
            .column(Column::num("v", w("V", "V"), 3))
            .column(Column::num("z", w("z", "z"), 3))
            .column(Column::p("p", w("p", "p")));
        table.note(w(
            "V adalah 1 - W dibagi mediannya untuk data normal; nilai jauh di atas 1 menunjukkan \
             penyimpangan.",
            "V is 1 - W divided by its median for normal data; values far above 1 indicate a departure.",
        ));
        if averaged {
            table.note(w(
                "Nilai yang sama mendapat skor dari peringkat rata-ratanya, seperti di Stata. Hasilnya \
                 dapat berubah bila tanda semua nilai dibalik.",
                "Equal values share the score of their mean rank, as in Stata. The result can change \
                 when all values change their sign.",
            ));
        }
        let mut large = false;
        for (index, unit) in prepared.units.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((50 + 50 * index / prepared.units.len()) as u8, "tests");
            let n = unit.sample.n();
            let too_large = n > *CASES.end() as f64;
            large |= too_large;
            let found = if too_large || !whole(unit) {
                None
            } else {
                shapiro_wilk(&expanded(unit), ties)
            };
            let reason = if too_large {
                w(
                    "berlaku untuk paling banyak 5.000 kasus",
                    "valid for at most 5,000 cases",
                )
            } else if !whole(unit) {
                w(
                    "memerlukan bobot kasus yang bulat",
                    "whole case weights are needed",
                )
            } else if unit.sample.is_constant() || n < *CASES.start() as f64 {
                unit.reason("three", "tiga")
            } else {
                w(
                    "terlalu banyak nilai yang sama untuk peringkat rata-rata",
                    "too many equal values for averaged ranks",
                )
            };
            let mut line = row(unit);
            match found {
                Some(test) => {
                    let exact = w(
                        "nilai p untuk tiga kasus eksak",
                        "the p-value for three cases is exact",
                    );
                    line.extend([
                        Cell::Number(test.w),
                        Cell::or(test.v, &exact),
                        Cell::or(test.z, &exact),
                        Cell::Number(test.p),
                    ]);
                }
                None => line.extend(vec![Cell::Undefined(reason); 4]),
            }
            table.row(line);
        }
        if large {
            prepared.result.warn(
                "W_SAMPLE_TOO_LARGE",
                "Uji Shapiro-Wilk hanya berlaku sampai 5.000 kasus. Pada sampel sebesar ini penyimpangan \
                 yang tidak penting pun menjadi nyata; lihat plot Q-Q.",
                "The Shapiro-Wilk test is only valid up to 5,000 cases. In samples of this size even \
                 unimportant departures become significant; see the Q-Q plot.",
            );
        }
        prepared.table = table;
        Ok(finish(prepared))
    }
}

impl Method for LillieforsTest {
    fn descriptor(&self) -> MethodDescriptor {
        common(
            MethodDescriptor::new(
                "general.assumptions.ks_lilliefors",
                "Uji normalitas Kolmogorov-Smirnov dengan koreksi Lilliefors",
                "Kolmogorov-Smirnov test of normality with Lilliefors correction",
            )
            .with_description(
                "Membandingkan distribusi data dengan distribusi normal yang rata-rata dan simpangan \
                 bakunya ditaksir dari data yang sama, dengan plot Q-Q.",
                "Compares the distribution of the data with a normal distribution whose mean and \
                 standard deviation are estimated from the same data, with Q-Q plots.",
            ),
        )
        .with_option(
            OptionSpec::integer(
                "simulations",
                "Simulasi Monte Carlo (0 = tidak)",
                "Monte Carlo simulations (0 = none)",
                0,
            )
            .with_range(Some(0.0), Some(1e6))
            .advanced(),
        )
        .with_reference(
            Reference::new(
                "lilliefors_1967",
                "Lilliefors, H. W. (1967). On the Kolmogorov-Smirnov test for normality with mean and \
                 variance unknown. Journal of the American Statistical Association, 62(318), 399-402.",
                "Definisi uji dengan parameter yang ditaksir.",
                "Definition of the test with estimated parameters.",
            )
            .with_doi("10.1080/01621459.1967.10482916")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "dallal_wilkinson_1986",
                "Dallal, G. E., & Wilkinson, L. (1986). An analytic approximation to the distribution \
                 of Lilliefors's test statistic for normality. The American Statistician, 40(4), \
                 294-296.",
                "Nilai p sampai 0,10.",
                "P-values up to .10.",
            )
            .with_doi("10.1080/00031305.1986.10475419")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "abdi_molin_2007",
                "Abdi, H., & Molin, P. (2007). Lilliefors/Van Soest's test of normality. In N. Salkind \
                 (Ed.), Encyclopedia of measurement and statistics. Sage.",
                "Nilai p di antara 0,10 dan 0,90.",
                "P-values between .10 and .90.",
            )
            .with_url("https://personal.utdallas.edu/~herve/Abdi-Lillie2007-pretty.pdf"),
        )
        .with_reference(rochon())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Abdi and Molin (2007): table of critical values",
                "Values of the R package nortest, from the tests of statsmodels",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let draws = request.option_i64("simulations").unwrap_or(0);
        let draws = usize::try_from(draws).unwrap_or(0).min(1_000_000);
        let mut prepared = prepare(cx, request, self.descriptor())?;
        let decimals = scale_decimals(&prepared.units);
        let mut table = prepared
            .table
            .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
            .column(Column::num(
                "sd",
                w("Simpangan baku", "Std. deviation"),
                decimals,
            ))
            .column(Column::num("d", w("D", "D"), 4).bounded())
            .column(Column::p("p", w("p", "p")));
        if draws > 0 {
            table = table
                .column(Column::p(
                    "monte_carlo_p",
                    w("p Monte Carlo", "Monte Carlo p"),
                ))
                .column(Column::num(
                    "standard_error",
                    w("Galat baku p Monte Carlo", "Std. error of Monte Carlo p"),
                    4,
                ));
            table.note(Words::new(
                format!("p Monte Carlo dari {draws} sampel normal acak dengan ukuran yang sama."),
                format!("Monte Carlo p from {draws} random normal samples of the same size."),
            ));
        }
        table.probability_note(w(
            "p adalah hampiran: Dallal dan Wilkinson sampai 0,10, Abdi dan Molin (sekitar dua desimal) \
             di atasnya.",
            "p is an approximation: Dallal and Wilkinson up to .10, Abdi and Molin (about two decimals) \
             above it.",
        ));
        for (index, unit) in prepared.units.iter().enumerate() {
            cx.check_cancelled()?;
            let (n, moments) = (unit.sample.n(), &unit.moments);
            let two = unit.reason("two", "dua");
            let d = if moments.sd > 0.0 {
                distance(&unit.sample, moments.mean, moments.sd)
            } else {
                f64::NAN
            };
            let reason = if d.is_nan() {
                two.clone()
            } else if n < FEWEST {
                unit.reason("five", "lima")
            } else {
                w("lebih besar dari 0,90", "greater than .90")
            };
            let mut line = row(unit);
            line.extend([
                Cell::or(moments.mean, &two),
                Cell::or(moments.sd, &two),
                Cell::or(d, &two),
                Cell::or(approximate_p(d, n), &reason),
            ]);
            if draws > 0 {
                let possible = whole(unit) && (3.0..=SIMULATED).contains(&n);
                let p = if possible && d.is_finite() {
                    let streams = Streams::new(cx.rng_seed).for_step(index as u64);
                    simulated_p(d, n as usize, draws, &streams, cx.monitor())?
                } else {
                    f64::NAN
                };
                let reason = if d.is_nan() {
                    two
                } else {
                    w(
                        "simulasi memerlukan 3 sampai 100.000 kasus dan bobot yang bulat",
                        "the simulation needs 3 to 100,000 cases and whole weights",
                    )
                };
                let error = (p * (1.0 - p) / draws as f64).sqrt();
                line.extend([Cell::or(p, &reason), Cell::or(error, &reason)]);
            }
            table.row(line);
        }
        prepared.table = table;
        Ok(finish(prepared))
    }
}

impl Method for AndersonDarlingTest {
    fn descriptor(&self) -> MethodDescriptor {
        common(
            MethodDescriptor::new(
                "general.assumptions.anderson_darling",
                "Uji normalitas Anderson-Darling",
                "Anderson-Darling test of normality",
            )
            .with_description(
                "Menguji apakah data berasal dari distribusi normal dengan statistik Anderson-Darling \\\n                 A2 yang disesuaikan dari Stephens, untuk semua kasus atau dalam kelompok, dengan plot Q-Q.",
                "Tests whether data come from a normal distribution with Stephens's adjusted \\\n                 Anderson-Darling statistic A2, for all cases or within groups, with Q-Q plots.",
            ),
        )
        .with_reference(
            Reference::new(
                "anderson_darling_1952",
                "Anderson, T. W., & Darling, D. A. (1952). Asymptotic theory of certain 'goodness of \\\n                 fit' criteria based on stochastic processes. Annals of Mathematical Statistics, 23(2), \\\n                 193-212.",
                "Definisi statistik A2.",
                "Definition of the statistic A2.",
            )
            .with_doi("10.1214/aoms/1177729437")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "stephens_1974",
                "Stephens, M. A. (1974). EDF statistics for goodness of fit and some comparisons. \\\n                 Journal of the American Statistical Association, 69(347), 730-737.",
                "Statistik A2 yang disesuaikan dan nilai kritisnya untuk distribusi normal dengan \\\n                 parameter yang ditaksir.",
                "The adjusted A2 statistic and its critical values for the normal distribution with \\\n                 estimated parameters.",
            )
            .with_doi("10.2307/2286009")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "minitab_anderson_darling",
                "Minitab Support. Methods and formulas for the Normality Test: Anderson-Darling \
                 statistic and p-value.",
                "Hampiran nilai p Marsaglia dan Tsang per ruas untuk statistik yang disesuaikan.",
                "The piecewise Marsaglia-Tsang p-value approximation for the adjusted statistic.",
            )
            .with_url(
                "https://support.minitab.com/en-us/minitab/help-and-how-to/statistics/basic-statistics/\
                 how-to/normality-test/methods-and-formulas/",
            )
            .verified(),
        )
        .with_reference(rochon())
        .with_verification(
            VerificationLevel::Published,
            &[
                "A2 recomputed with SciPy 1.17.1 anderson for the normal distribution (P-101); rerun of the \
                 systolic sample of the SAS UNIVARIATE example",
                "Adjusted statistic checked against the critical values of Stephens (1974) and by simulation \
                 of its null distribution",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut prepared = prepare(cx, request, self.descriptor())?;
        let mut table = prepared
            .table
            .column(Column::num("a2", w("A2", "A2"), 4))
            .column(Column::num(
                "adjusted",
                w("A2 disesuaikan", "Adjusted A2"),
                4,
            ))
            .column(Column::p("p", w("p", "p")));
        table.note(w(
            "A2 makin besar bila data tidak normal; A2 yang disesuaikan mengoreksi taksiran rata-rata \
             dan simpangan baku dari data yang sama. Bobot kasus masuk sebagai frekuensi.",
            "Larger A2 means a greater departure from normality; the adjusted A2 corrects for the mean \
             and standard deviation estimated from the same data. Case weights enter as frequencies.",
        ));
        for (index, unit) in prepared.units.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((50 + 50 * index / prepared.units.len()) as u8, "tests");
            let mut line = row(unit);
            match anderson_darling(&unit.sample) {
                Some(test) => line.extend([
                    Cell::Number(test.a2),
                    Cell::Number(test.adjusted),
                    Cell::Number(test.p),
                ]),
                None => line.extend(vec![
                    Cell::Undefined(unit.reason("five", "lima"));
                    3
                ]),
            }
            table.row(line);
        }
        prepared.table = table;
        Ok(finish(prepared))
    }
}
