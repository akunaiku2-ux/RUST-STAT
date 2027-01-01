//! `general.ttest.hotelling_t2`: one-sample Hotelling T^2 test of a mean vector.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_linalg::Cholesky;
use stat_math::distribution::{Continuous, FisherF};
use stat_report::{Cell, Column, Words};

use super::PROFILES;
use crate::assumptions::mahalanobis_outliers::validate_variables;
use crate::frame::{groups, numeric_slot, result_of, split_cells, split_columns, unknown, w};
use crate::reliability::covariance;

const SLOT: &str = "variables";

pub(crate) struct HotellingT2;

/// T^2, F and p of the mean vector of `rows` against the scalar `mu0` on every variable.
/// `None` with at most as many cases as variables or a singular covariance.
fn hotelling(rows: &[Vec<f64>], mu0: f64) -> Option<(f64, f64, f64)> {
    let n = rows.len();
    let p = rows.first().map_or(0, Vec::len);
    if p == 0 || n <= p {
        return None;
    }
    let columns: Vec<Vec<f64>> = (0..p)
        .map(|j| rows.iter().map(|row| row[j]).collect())
        .collect();
    let cov = covariance(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>());
    let chol = Cholesky::new(&cov).ok()?;
    let nf = n as f64;
    let diff: Vec<f64> = columns
        .iter()
        .map(|column| column.iter().sum::<f64>() / nf - mu0)
        .collect();
    let sol = chol.solve(&diff).ok()?;
    let t2 = nf * diff.iter().zip(&sol).map(|(d, s)| d * s).sum::<f64>();
    if t2.partial_cmp(&0.0) == Some(std::cmp::Ordering::Less) {
        return None;
    }
    let pf = p as f64;
    let f = (nf - pf) / (pf * (nf - 1.0)) * t2;
    let p_value = FisherF::new(pf, nf - pf).ok()?.sf(f);
    Some((t2, f, p_value))
}

fn reason(cases: usize, variables: usize) -> Words {
    if cases <= variables {
        w(
            "diperlukan lebih banyak kasus daripada variabel",
            "more cases than variables are needed",
        )
    } else {
        w(
            "matriks kovariansnya singular",
            "the covariance matrix is singular",
        )
    }
}

fn reason_weighted() -> Words {
    w(
        "uji ini memerlukan kasus tak tertimbang",
        "this test needs unweighted cases",
    )
}

impl Method for HotellingT2 {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.ttest.hotelling_t2",
            "Uji T\u{00b2} Hotelling satu sampel",
            "One-sample Hotelling's T\u{00b2} test",
        )
        .with_description(
            "Menguji apakah rata-rata tiap variabel sama dengan satu nilai yang \
             sama untuk semua variabel, dengan statistik T\u{00b2} Hotelling.",
            "Tests whether the mean vector of several variables equals one value, the same for \
             every variable, with Hotelling's T\u{00b2} statistic.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_option(OptionSpec::float(
            "test_value",
            "Nilai pembanding untuk semua variabel",
            "Test value for every variable",
            0.0,
        ))
        .with_reference(
            stat_contract::Reference::new(
                "hotelling_1931",
                "Hotelling, H. (1931). The generalization of Student's ratio. The Annals of \
                 Mathematical Statistics, 2(3), 360-378.",
                "Statistik T\u{00b2} dan distribusi F-nya.",
                "The T\u{00b2} statistic and its F distribution.",
            )
            .with_doi("10.1214/aoms/1177732979")
            .verified(),
        )
        .with_reference(
            stat_contract::Reference::new(
                "rencher_christensen_2012",
                "Rencher, A. C., & Christensen, W. F. (2012). Methods of multivariate analysis \
                 (3rd ed.). Wiley.",
                "Buku teks analisis multivariat.",
                "A textbook of multivariate analysis.",
            )
            .with_doi("10.1002/9781118391686")
            .verified(),
        )
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Python twin in stats/ of this repository (NumPy/Cholesky recomputation; the ICSNP documentation of HotellingsT2 prints no values): hand data 10 by 3, T\u{00b2} 279.624079, F 72.495131; boundary calibration 0.046 at level 0.05 (P-101)",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_variables(cx, request, 1)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names = request.role(SLOT);
        let mu0 = request.option_f64("test_value").unwrap_or(0.0);
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        let p = names.len();
        struct Row {
            lead: Vec<Cell>,
            complete: usize,
            incomplete: f64,
            weighted: bool,
            found: Option<(f64, f64, f64)>,
        }
        let mut rows: Vec<Row> = Vec::new();
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((90 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let keep = group.complete(names)?;
            let mut data_rows: Vec<Vec<f64>> = Vec::new();
            let mut incomplete = 0.0;
            let mut columns: Vec<Vec<f64>> = Vec::with_capacity(names.len());
            for name in names {
                let column = group.data.column(name).ok_or_else(|| unknown(name))?;
                columns.push(column.numeric().map_or_else(Vec::new, Vec::from));
            }
            for (row, &done) in keep.iter().enumerate() {
                let weight = group.weight(row);
                if !done {
                    incomplete += weight;
                    continue;
                }
                data_rows.push(columns.iter().map(|column| column[row]).collect());
            }
            let weighted = group.weighted();
            let found = if weighted {
                None
            } else {
                hotelling(&data_rows, mu0)
            };
            rows.push(Row {
                lead: split_cells(&group.split),
                complete: data_rows.len(),
                incomplete,
                weighted,
                found,
            });
        }
        let mut tests = crate::descriptives::table(
            "tests",
            w("Uji T\u{00b2} Hotelling", "Hotelling's T\u{00b2} test"),
            &split_columns(&cx.data),
        )
        .column(Column::int("n", w("N lengkap", "Complete N")))
        .column(Column::int("incomplete", w("Tidak lengkap", "Incomplete")))
        .column(Column::num("t2", w("T\u{00b2}", "T\u{00b2}"), 3))
        .column(Column::num("f", w("F", "F"), 3))
        .column(Column::num("df1", w("dk1", "df1"), 1))
        .column(Column::num("df2", w("dk2", "df2"), 1))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Hanya kasus lengkap untuk semua variabel yang dipakai.",
            "Only cases complete on every variable are used.",
        ));
        for row in rows {
            let mut line = row.lead;
            line.push(Cell::Number(row.complete as f64));
            line.push(row.incomplete.into());
            match row.found {
                Some((t2, f, p_value)) => {
                    line.push(t2.into());
                    line.push(f.into());
                    line.push((p as f64).into());
                    line.push(((row.complete - p) as f64).into());
                    line.push(p_value.into());
                }
                None => {
                    let why = if row.weighted {
                        reason_weighted()
                    } else {
                        reason(row.complete, p)
                    };
                    line.extend(vec![Cell::Undefined(why); 5]);
                }
            }
            tests.row(line);
        }
        result.push(tests.build());
        Ok(result)
    }
}
