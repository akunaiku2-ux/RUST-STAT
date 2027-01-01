//! `general.assumptions.brown_forsythe`: Levene's test with distances from the group medians.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Reference, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column};

use super::variances::{Cases, levene};
use super::{LEVELS, PROFILES, zimmerman};
use crate::comparison::{Comparison, explore_options, slots, validate};
use crate::frame::w;

pub(crate) struct BrownForsythe;

impl Method for BrownForsythe {
    fn descriptor(&self) -> MethodDescriptor {
        explore_options(slots(
            MethodDescriptor::new(
                "general.assumptions.brown_forsythe",
                "Uji Brown-Forsythe untuk kesamaan varians",
                "Brown-Forsythe test of equal variances",
            )
            .with_description(
                "Menguji apakah variabel numerik memiliki varians yang sama di semua kelompok, \
                 dengan jarak dari median tiap kelompok; bentuk moderat dari uji Levene untuk \
                 distribusi yang tidak normal.",
                "Tests whether numeric variables have the same variance in all groups, with \
                 distances from the median of each group; the moderate form of Levene's test for \
                 non-normal distributions.",
            )
            .with_profiles(&PROFILES),
        ))
        .with_reference(
            Reference::new(
                "brown_forsythe_1974",
                "Brown, M. B., & Forsythe, A. B. (1974). Robust tests for the equality of variances. \
                 Journal of the American Statistical Association, 69(346), 364-367.",
                "Uji Levene dengan median; lebih tahan terhadap penyimpangan dari normalitas.",
                "Levene's test with the median; more robust against departures from normality.",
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
        .with_reference(zimmerman())
        .with_verification(
            VerificationLevel::Published,
            &["NIST e-Handbook 1.3.5.10, GEAR data: median version F = 1.705918, exact from the data; recomputed with SciPy 1.17.1 levene (center 'median') (P-101)"],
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
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let mut table = comparison
            .table(cx, "tests", w("Uji Brown-Forsythe", "Brown-Forsythe test"))
            .column(Column::text("centre", w("Berdasarkan", "Based on")))
            .column(Column::num("f", w("F", "F"), 3))
            .column(Column::int("df1", w("db1", "df1")))
            .column(Column::num("df2", w("db2", "df2"), 2))
            .column(Column::p("p", w("p", "p")));
        table.note(w(
            "Ini adalah baris median dari Uji Levene: analisis varians dari |x - median|. Pada \
             sampel kecil nilai p-nya cenderung konservatif.",
            "This is the median row of Levene's test: an analysis of variance of |x - median|. In \
             small samples its p-value tends to be conservative.",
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
            let medians: Vec<f64> = set.units.iter().map(|unit| unit.sample.median()).collect();
            let test = levene(&cases, &medians);
            let few = set.units.len() < 2;
            let reason = if few {
                w(
                    "diperlukan sedikitnya dua kelompok yang berisi kasus",
                    "at least two groups with cases are needed",
                )
            } else {
                w(
                    "jarak dari median tidak bervariasi di dalam kelompok",
                    "the distances from the medians do not vary within the groups",
                )
            };
            let mut line = set.lead.clone();
            line.push(w("Median", "Median").into());
            if few || test.f.is_nan() {
                line.extend(vec![Cell::Undefined(reason); 4]);
            } else {
                line.extend([
                    Cell::Number(test.f),
                    Cell::Number(test.df1),
                    Cell::Number(test.df2),
                    Cell::Number(test.p(test.df2)),
                ]);
            }
            table.row(line);
        }
        comparison.tables.push(table.build());
        Ok(comparison.finish())
    }
}
