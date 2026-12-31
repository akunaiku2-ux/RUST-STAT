//! `general.assumptions.bartlett`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Reference, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column};

use super::variances::bartlett;
use super::{LEVELS, PROFILES, zimmerman};
use crate::comparison::{Comparison, explore_options, slots, validate};
use crate::frame::w;

pub(crate) struct Bartlett;

impl Method for Bartlett {
    fn descriptor(&self) -> MethodDescriptor {
        explore_options(slots(
            MethodDescriptor::new(
                "general.assumptions.bartlett",
                "Uji Bartlett untuk kesamaan varians",
                "Bartlett's test of equal variances",
            )
            .with_description(
                "Menguji apakah variabel yang berdistribusi normal memiliki varians yang sama di semua \
                 kelompok.",
                "Tests whether normally distributed variables have the same variance in all groups.",
            )
            .with_profiles(&PROFILES),
        ))
        .with_reference(
            Reference::new(
                "bartlett_1937",
                "Bartlett, M. S. (1937). Properties of sufficiency and statistical tests. Proceedings \
                 of the Royal Society of London, Series A, 160(901), 268-282.",
                "Statistik uji dan faktor koreksinya.",
                "The test statistic and its correction factor.",
            )
            .with_doi("10.1098/rspa.1937.0109")
            .verified(),
        )
        .with_reference(zimmerman())
        .with_verification(
            VerificationLevel::Published,
            &["NIST e-Handbook 1.3.5.7, GEAR data: exact value from the data; recomputed with SciPy 1.17.1 (P-101) from the GEAR data"],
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
            .table(cx, "tests", w("Uji Bartlett", "Bartlett's test"))
            .column(Column::num("chi_squared", w("χ²", "χ²"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::num(
                "correction",
                w("Faktor koreksi", "Correction factor"),
                4,
            ))
            .column(Column::p("p", w("p", "p")));
        table.note(w(
            "Uji ini juga menolak bila datanya tidak normal. Pakai uji Levene bila normalitas diragukan.",
            "This test also rejects when the data are not normal. Use Levene's test if normality is in \
             doubt.",
        ));
        for set in &comparison.sets {
            let groups: Vec<(f64, f64)> = set
                .units
                .iter()
                .map(|unit| (unit.moments.n, unit.moments.variance))
                .collect();
            let mut line = set.lead.clone();
            match bartlett(&groups) {
                Some(test) => line.extend([
                    Cell::Number(test.statistic),
                    Cell::Number(test.df),
                    Cell::Number(test.correction),
                    Cell::Number(test.p),
                ]),
                None => {
                    let reason = if groups.len() < 2 {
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
            table.row(line);
        }
        comparison.tables.push(table.build());
        Ok(comparison.finish())
    }
}
