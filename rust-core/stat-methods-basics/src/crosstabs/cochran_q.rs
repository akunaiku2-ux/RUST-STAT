//! `general.crosstabs.cochran_q`: Cochran's Q test for matched binary responses.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use super::{Categories, PROFILES, check_categories, check_different, table};
use crate::frame::{groups, result_of, split_cells, variable, w};

const VARIABLES: &str = "variables";

pub(crate) struct CochranQ;

impl Method for CochranQ {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.crosstabs.cochran_q",
            "Uji Q Cochran",
            "Cochran's Q test",
        )
        .with_description(
            "Membandingkan proporsi keberhasilan dari dua variabel biner atau lebih yang diukur \
             pada kasus yang sama: uji Q Cochran menguji apakah semua proporsi sama.",
            "Compares the proportions of success of two or more binary variables measured on \
             the same cases: Cochran's Q tests whether all the proportions are equal.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            Slot::new(VARIABLES, "Variabel respons biner", "Binary response variables")
                .with_count(2, None),
        )
        .with_option(
            OptionSpec::choice(
                "event",
                "Kategori yang dihitung sebagai keberhasilan",
                "Category that counts as success",
                &["last", "first"],
                "last",
            )
            .with_default_for(Profile::Spss, "first"),
        )
        .with_reference(
            Reference::new(
                "cochran_1950",
                "Cochran, W. G. (1950). The comparison of percentages in matched samples. \
                 Biometrika, 37(3-4), 256-266.",
                "Uji Q untuk sampel berpasangan.",
                "The Q test for matched samples.",
            )
            .with_doi("10.1093/biomet/37.3-4.256")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "R package DescTools, CochranQTest: Q = 4.2 (df 3) and Q = 1.2174 (df 4) on the documented tables",
                "statsmodels 0.15 contingency_tables: cochrans_q reproduces both values and reduces to McNemar when k = 2",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        let names = request.role(VARIABLES);
        for name in names {
            check_categories(&cx.data, VARIABLES, name, 2, &mut report);
        }
        for (index, name) in names.iter().enumerate() {
            for other in &names[index + 1..] {
                check_different(
                    VARIABLES,
                    std::slice::from_ref(name),
                    std::slice::from_ref(other),
                    &mut report,
                );
            }
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names: Vec<String> = request.role(VARIABLES).to_vec();
        let categories: Vec<Categories> = names
            .iter()
            .map(|name| Categories::new(&cx.data, name))
            .collect::<Result<_, _>>()?;
        let successful = request.option_str("event") != Some("first");
        let success = |j: usize| {
            if successful {
                categories[j].names.len() - 1
            } else {
                0
            }
        };
        let k = names.len();

        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let mut conditions = table(
            cx,
            "conditions",
            w("Keberhasilan menurut variabel", "Successes by variable"),
            vec![Column::text("variable", w("Variabel", "Variable"))],
        )
        .column(Column::int("successes", w("Berhasil", "Successes")))
        .column(Column::int("cases", w("Kasus", "Cases")))
        .column(Column::num("proportion", w("Proporsi", "Proportion"), 3).bounded());
        let lead = vec![Column::text("test", w("Uji", "Test"))];
        let mut tests = table(cx, "tests", w("Uji Q Cochran", "Cochran's Q test"), lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")));

        let mut missing = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            cx.check_cancelled()?;
            cx.progress((100 * index / groups.len()) as u8, "groups");
            let codes: Vec<Vec<Option<usize>>> = names
                .iter()
                .enumerate()
                .map(|(j, name)| categories[j].codes(group, name))
                .collect::<Result<_, _>>()?;
            let mut weights = Vec::new();
            let mut row_sums = Vec::new();
            let mut success_weights = vec![Vec::new(); k];
            let mut incomplete = Vec::new();
            for case in 0..group.data.n_rows() {
                let weight = group.weight(case);
                if weight == 0.0 {
                    continue;
                }
                let mut hits = vec![false; k];
                let mut complete = true;
                for (j, column) in codes.iter().enumerate() {
                    match column[case] {
                        Some(code) => hits[j] = code == success(j),
                        None => {
                            complete = false;
                            break;
                        }
                    }
                }
                if complete {
                    let mut row_sum = 0.0;
                    for &hit in &hits {
                        if hit {
                            row_sum += 1.0;
                        }
                    }
                    weights.push(weight);
                    row_sums.push(row_sum);
                    for (j, &hit) in hits.iter().enumerate() {
                        if hit {
                            success_weights[j].push(weight);
                        }
                    }
                } else {
                    incomplete.push(weight);
                }
            }
            missing.push(sum(&incomplete));
            let cases = sum(&weights);
            let totals: Vec<f64> = success_weights.iter().map(|w| sum(w)).collect();
            let sum_r = sum(
                &weights
                    .iter()
                    .zip(&row_sums)
                    .map(|(w, r)| w * r)
                    .collect::<Vec<_>>(),
            );
            let sum_r2 = sum(
                &weights
                    .iter()
                    .zip(&row_sums)
                    .map(|(w, r)| w * r * r)
                    .collect::<Vec<_>>(),
            );
            let total = sum(&totals);
            let squared = sum(&totals.iter().map(|t| t * t).collect::<Vec<_>>());
            let spread = k as f64 * squared - total * total;
            let denominator = k as f64 * sum_r - sum_r2;

            let no_cases = w(
                "tidak ada kasus yang lengkap",
                "there is no complete case",
            );
            for (j, name) in names.iter().enumerate() {
                let mut row = split_cells(&group.split);
                row.extend([
                    variable(&cx.data, name).into(),
                    totals[j].into(),
                    cases.into(),
                    Cell::or(totals[j] / cases, &no_cases),
                ]);
                conditions.row(row);
            }
            let constant = w(
                "semua kasus lengkap memiliki hasil yang sama pada semua variabel",
                "every complete case has the same result on all variables",
            );
            let cells = if cases > 0.0 && denominator > 0.0 {
                let statistic = ((k - 1) as f64 * spread / denominator).max(0.0);
                let p = ChiSquared::new((k - 1) as f64).map_or(f64::NAN, |d| d.sf(statistic));
                [statistic, (k - 1) as f64, p].map(Cell::Number)
            } else {
                let reason = if cases > 0.0 {
                    &constant
                } else {
                    &no_cases
                };
                [(); 3].map(|()| Cell::Undefined(reason.clone()))
            };
            let mut line = split_cells(&group.split);
            line.push(w("Q Cochran", "Cochran's Q").into());
            line.extend(cells);
            tests.row(line);
        }
        let missing = sum(&missing);
        if missing > 0.0 {
            conditions.note(Words::new(
                format!("{missing} kasus tidak dihitung karena ada variabel yang hilang."),
                format!("{missing} cases are left out because of a missing variable."),
            ));
        }
        if groups.iter().any(|group| group.weighted()) {
            tests.note(w(
                "Bobot dipakai sebagai frekuensi. Untuk bobot survei, uji ini tidak berlaku.",
                "The weights are used as frequencies. For survey weights, this test is not \
                 valid.",
            ));
        }
        result.push(conditions.build());
        result.push(tests.build());
        Ok(result)
    }
}
