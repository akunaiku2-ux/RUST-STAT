//! `general.assumptions.levene`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use super::variances::{Cases, levene};
use super::{LEVELS, PROFILES, zimmerman};
use crate::comparison::{Comparison, explore_options, slots, validate};
use crate::frame::w;

pub(crate) struct Levene;

impl Method for Levene {
    fn descriptor(&self) -> MethodDescriptor {
        explore_options(slots(
            MethodDescriptor::new(
                "general.assumptions.levene",
                "Uji Levene untuk kesamaan varians",
                "Levene's test of equal variances",
            )
            .with_description(
                "Menguji apakah variabel numerik memiliki varians yang sama di semua kelompok, dengan \
                 jarak dari rata-rata, median, atau rata-rata terpangkas.",
                "Tests whether numeric variables have the same variance in all groups, with distances \
                 from the mean, the median or the trimmed mean.",
            )
            .with_profiles(&PROFILES),
        ))
        .with_option(
            OptionSpec::float(
                "trim_percent",
                "Pangkasan di tiap ujung (%)",
                "Trimming at each end (%)",
                5.0,
            )
            .with_range(Some(0.0), Some(45.0))
            .advanced(),
        )
        .with_reference(
            Reference::new(
                "brown_forsythe_1974",
                "Brown, M. B., & Forsythe, A. B. (1974). Robust tests for the equality of variances. \
                 Journal of the American Statistical Association, 69(346), 364-367.",
                "Uji Levene dengan median dan rata-rata terpangkas.",
                "Levene's test with the median and the trimmed mean.",
            )
            .with_doi("10.1080/01621459.1974.10482955")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "conover_1981",
                "Conover, W. J., Johnson, M. E., & Johnson, M. M. (1981). A comparative study of tests \
                 for homogeneity of variances, with applications to the outer continental shelf bidding \
                 data. Technometrics, 23(4), 351-361.",
                "Perbandingan uji varians dan anjuran memakai median.",
                "Comparison of variance tests and the recommendation of the median.",
            )
            .with_doi("10.1080/00401706.1981.10487680")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "satterthwaite_1946",
                "Satterthwaite, F. E. (1946). An approximate distribution of estimates of variance \
                 components. Biometrics Bulletin, 2(6), 110-114.",
                "Derajat bebas yang disesuaikan.",
                "The adjusted degrees of freedom.",
            )
            .with_doi("10.2307/3002019")
            .verified(),
        )
        .with_reference(zimmerman())
        .with_verification(
            VerificationLevel::Published,
            &["NIST e-Handbook 1.3.5.10, GEAR data: median version, exact value from the data; mean and median F recomputed with SciPy 1.17.1 (P-101)"],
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
        let trim = request.option_f64("trim_percent").unwrap_or(5.0);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let mut table = comparison
            .table(cx, "tests", w("Uji Levene", "Levene's test"))
            .column(Column::text("centre", w("Berdasarkan", "Based on")))
            .column(Column::num("f", w("F", "F"), 3))
            .column(Column::int("df1", w("db1", "df1")))
            .column(Column::num("df2", w("db2", "df2"), 2))
            .column(Column::p("p", w("p", "p")));
        table.note(w(
            "Median dianjurkan bila bentuk distribusinya tidak diketahui. Tentukan pilihannya sebelum \
             melihat hasil.",
            "The median is recommended if the shape of the distribution is unknown. Decide before \
             seeing the results.",
        ));
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let cases: Vec<Cases<'_>> = set
                .units
                .iter()
                .map(|unit| {
                    (
                        unit.values.values.as_slice(),
                        unit.values.weights.as_deref(),
                    )
                })
                .collect();
            let centres = |centre: &dyn Fn(&crate::descriptives::Unit) -> f64| {
                set.units.iter().map(centre).collect::<Vec<f64>>()
            };
            let mean = levene(&cases, &centres(&|unit| unit.moments.mean));
            let median = levene(&cases, &centres(&|unit| unit.sample.median()));
            let trimmed = levene(&cases, &centres(&|unit| unit.sample.trimmed(trim).mean));
            let rows = [
                (w("Rata-rata", "Mean"), mean, mean.df2),
                (w("Median", "Median"), median, median.df2),
                (
                    w(
                        "Median, derajat bebas disesuaikan",
                        "Median, adjusted degrees of freedom",
                    ),
                    median,
                    median.adjusted_df2,
                ),
                (
                    Words::new(
                        format!("Rata-rata terpangkas {trim}% di tiap ujung"),
                        format!("Mean trimmed by {trim}% at each end"),
                    ),
                    trimmed,
                    trimmed.df2,
                ),
            ];
            let few = set.units.len() < 2;
            let reason = if few {
                w(
                    "diperlukan sedikitnya dua kelompok yang berisi kasus",
                    "at least two groups with cases are needed",
                )
            } else {
                w(
                    "jarak dari pusat tidak bervariasi di dalam kelompok",
                    "the distances from the centre do not vary within the groups",
                )
            };
            for (name, test, df2) in rows {
                let mut line = set.lead.clone();
                line.push(name.into());
                if few || test.f.is_nan() {
                    line.extend(vec![Cell::Undefined(reason.clone()); 4]);
                } else {
                    line.extend([
                        Cell::Number(test.f),
                        Cell::Number(test.df1),
                        Cell::Number(df2),
                        Cell::Number(test.p(df2)),
                    ]);
                }
                table.row(line);
            }
        }
        comparison.tables.push(table.build());
        Ok(comparison.finish())
    }
}
