//! `general.anova.welch_oneway`: Welch's F test for several means with unequal variances.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Reference, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use super::PROFILES;
use super::variation::welch;
use crate::comparison::{Comparison, charts_option, slots, validate};
use crate::frame::{missing_option, w};

const LEVELS: usize = 100;

pub(crate) struct WelchOneWay;

fn welch_reference() -> Reference {
    Reference::new(
        "welch_1951",
        "Welch, B. L. (1951). On the comparison of several mean values: An alternative approach. Biometrika, 38(3-4), 330-336.",
        "Uji rata-rata untuk varians yang tidak sama.",
        "The test of means for unequal variances.",
    )
    .with_doi("10.1093/biomet/38.3-4.330")
    .verified()
}

fn delacre_reference() -> Reference {
    Reference::new(
        "delacre_2019",
        "Delacre, M., Leys, C., Mora, Y. L., & Lakens, D. (2019). Taking parametric assumptions seriously: Arguments for the use of Welch's F-test instead of the classical F-test in one-way ANOVA. International Review of Social Psychology, 32(1), 13.",
        "Mengapa uji Welch menjadi pilihan awal.",
        "Why the test of Welch is shown by default.",
    )
    .with_doi("10.5334/irsp.198")
    .verified()
}

impl Method for WelchOneWay {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.anova.welch_oneway",
                "ANOVA satu arah Welch",
                "Welch's one-way analysis of variance",
            )
            .with_description(
                "Menguji apakah rata-rata dua kelompok atau lebih sama tanpa menganggap variansnya sama, dengan uji F Welch.",
                "Tests whether two or more groups have the same mean without assuming equal variances, with Welch's F test.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_reference(welch_reference())
        .with_reference(delacre_reference())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &["Python twin in stats/ of this repository, independent NumPy recomputation of the Welch (1951) formula: hand data, F 38.350875, df2 8.960838; calibration 600 replicates at level 0.05 (P-101)"],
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
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let groups: Vec<(f64, f64, f64)> = set
                .units
                .iter()
                .map(|unit| (unit.moments.n, unit.moments.mean, unit.moments.variance))
                .collect();
            let mut line = set.lead.clone();
            match welch(&groups) {
                Some(test) => line.extend([test.f, test.df1, test.df2, test.p].map(Cell::from)),
                None => {
                    let reason: Words = if set.units.len() < 2 {
                        w(
                            "diperlukan sedikitnya dua kelompok yang berisi kasus",
                            "at least two groups with cases are needed",
                        )
                    } else {
                        w(
                            "setiap kelompok harus memiliki sedikitnya dua kasus dan nilai yang bervariasi",
                            "each group needs at least two cases and values that vary",
                        )
                    };
                    line.extend(vec![Cell::Undefined(reason); 4]);
                }
            }
            unequal.row(line);
        }
        comparison.tables.push(unequal.build());
        Ok(comparison.finish())
    }
}
