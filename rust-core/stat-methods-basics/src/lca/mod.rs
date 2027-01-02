//! `general.lca`: latent class analysis of categorical item responses by
//! EM. Specification: `docs/literature/lca.md`.

mod coefficients;

pub use coefficients::{LatentClassFit, latent_class};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::descriptives::table;
use crate::frame::{
    check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, variable, w,
};

const ITEMS: &str = "items";
const CLASSES: &str = "classes";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(LatentClassMethod);
}

fn lazarsfeld_henry_1968() -> Reference {
    Reference::new(
        "lazarsfeld_henry_1968",
        "Lazarsfeld, P. F., & Henry, N. W. (1968). Latent structure analysis. \
         Boston: Houghton Mifflin.",
        "Model kelas laten: respons butir saling bebas bersyarat pada kelas.",
        "The latent class model: item responses are conditionally independent \
         given the class.",
    )
    .verified()
}

fn goodman_1974() -> Reference {
    Reference::new(
        "goodman_1974",
        "Goodman, L. A. (1974). Exploratory latent structure analysis using both \
         identifiable and unidentifiable models. Biometrika, 61, 215-231.",
        "Model kelas laten yang teridentifikasi dan estimasinya.",
        "Identifiable latent class models and their estimation.",
    )
    .with_doi("10.1093/biomet/61.2.215")
    .verified()
}

fn dempster_1977() -> Reference {
    Reference::new(
        "dempster_1977",
        "Dempster, A. P., Laird, N. M., & Rubin, D. B. (1977). Maximum likelihood from \
         incomplete data via the EM algorithm. Journal of the Royal Statistical Society: \
         Series B (Methodological), 39, 1-22.",
        "Algoritma EM untuk memaksimalkan likelihood kelas laten.",
        "The EM algorithm maximising the latent class likelihood.",
    )
    .with_doi("10.1111/j.2517-6161.1977.tb01600.x")
    .verified()
}

fn reason_weighted() -> Words {
    w(
        "kasus berbobot tidak didukung oleh metode ini",
        "weighted cases are not supported by this method",
    )
}

fn reason_no_cases() -> Words {
    w("tidak ada kasus lengkap", "there are no complete cases")
}

fn reason_value() -> Words {
    w(
        "respons butir harus berupa kode kategori mulai dari 0",
        "item responses must be category codes starting at 0",
    )
}

fn reason_constant_item() -> Words {
    w(
        "sebuah butir hanya memiliki satu respons berbeda",
        "an item has only one distinct response",
    )
}

fn reason_fit() -> Words {
    w(
        "model tidak dapat dipasang pada data ini",
        "the model cannot be fitted to these data",
    )
}

/// The requested items in one split group, on their complete cases.
struct PersonGroup {
    lead: Vec<Cell>,
    labels: Vec<Words>,
    names: Vec<String>,
    rows: Vec<Vec<f64>>,
    case_numbers: Vec<usize>,
    n_total: usize,
    reason: Option<Words>,
}

fn build_persons(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<PersonGroup>, EngineError> {
    let client_groups = groups(cx, result);
    let names = request.role(ITEMS).to_vec();
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((70 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let complete = group.complete(&names)?;
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| complete[row] && group.weight(row) != 0.0)
            .collect();
        let kept_mask: Vec<bool> = {
            let mut mask = vec![false; complete.len()];
            for &row in &kept {
                mask[row] = true;
            }
            mask
        };
        let labels: Vec<Words> = names.iter().map(|name| variable(&cx.data, name)).collect();
        let mut columns: Vec<Vec<f64>> = Vec::new();
        let mut case_numbers = Vec::new();
        let mut weighted = false;
        for (position, name) in names.iter().enumerate() {
            let values = group.values(name, |_| true, |row| kept_mask[row])?;
            if position == 0 {
                case_numbers = values.cases;
            }
            if let Some(weights) = &values.weights
                && weights.iter().any(|&weight| weight != 1.0)
            {
                weighted = true;
            }
            columns.push(values.values);
        }
        let rows: Vec<Vec<f64>> = (0..kept.len())
            .map(|i| columns.iter().map(|column| column[i]).collect())
            .collect();
        let values_ok = rows.iter().all(|row| {
            row.iter()
                .all(|&value| value.is_finite() && value.fract() == 0.0 && value >= 0.0)
        });
        let constant_item = !names.is_empty()
            && names.iter().enumerate().any(|(i, _)| {
                let mut seen: Vec<f64> = rows.iter().map(|row| row[i]).collect();
                seen.sort_by(f64::total_cmp);
                seen.dedup();
                seen.len() < 2
            });
        let reason = if weighted {
            Some(reason_weighted())
        } else if rows.is_empty() {
            Some(reason_no_cases())
        } else if !values_ok {
            Some(reason_value())
        } else if constant_item {
            Some(reason_constant_item())
        } else {
            None
        };
        found.push(PersonGroup {
            lead: split_cells(&group.split),
            labels,
            names: names.clone(),
            rows,
            case_numbers,
            n_total: complete.len(),
            reason,
        });
    }
    Ok(found)
}

fn scale_lead(cx: &RunCx<'_>) -> Vec<Column> {
    split_columns(&cx.data)
}

fn row_of(data: &PersonGroup, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

fn cell(value: f64, blocked: &Option<Words>) -> Cell {
    match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None => Cell::Number(value),
    }
}

fn blocked_of(data: &PersonGroup, available: bool) -> Option<Words> {
    if available {
        None
    } else {
        Some(data.reason.clone().unwrap_or_else(reason_fit))
    }
}

fn cases_table(cx: &RunCx<'_>, groups_data: &[PersonGroup]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(row_of(
            data,
            vec![
                Cell::Number(data.rows.len() as f64),
                Cell::Number((data.n_total - data.rows.len()) as f64),
            ],
        ));
    }
    cases.build()
}

/// Distinct response codes of one item in the (kept) rows, ascending.
fn item_codes(data: &PersonGroup, item: usize) -> Vec<usize> {
    let mut seen: Vec<usize> = data
        .rows
        .iter()
        .filter_map(|row| row.get(item))
        .filter(|value| value.is_finite() && value.fract() == 0.0 && **value >= 0.0)
        .map(|value| *value as usize)
        .collect();
    seen.sort_unstable();
    seen.dedup();
    seen
}

fn validate_items(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(ITEMS), ITEMS);
    let names = request.role(ITEMS);
    if names.is_empty() {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya satu butir",
                "at least one item is needed",
            )
            .with_slot(ITEMS),
        );
    }
    for (position, name) in names.iter().enumerate() {
        if names[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" muncul lebih dari satu kali."),
                    format!("Variable \"{name}\" appears more than once."),
                )
                .with_slot(ITEMS)
                .with_column(name),
            );
        }
    }
    if request.option_i64(CLASSES).unwrap_or(2) < 1 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "jumlah kelas harus sedikitnya satu",
                "the number of classes must be at least one",
            )
            .with_slot(CLASSES),
        );
    }
    report
}

struct LatentClassMethod;

impl Method for LatentClassMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.lca.latent_class",
            "Analisis kelas laten",
            "Latent class analysis",
        )
        .with_description(
            "Analisis kelas laten pada kasus lengkap untuk butir kategorik: \
             prevalensi kelas dan probabilitas respons per kelas dari \
             likelihood maksimum dengan EM multi-start.",
            "Latent class analysis on complete cases for categorical items: \
             class prevalences and per-class response probabilities from \
             maximum likelihood by multi-start EM.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(ITEMS, "Butir", "Items"))
        .with_option(
            stat_contract::OptionSpec::integer(
                CLASSES,
                "Jumlah kelas",
                "Number of classes",
                2,
            )
            .with_range(Some(1.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "Simulated 200-person four-item fixture (seed 7): prevalences \
                 0.6136745351618265 and 0.3863254648381736 with log-likelihood \
                 -521.8439628226902, matching a direct marginal-likelihood \
                 optimisation to 3e-10 relative; see docs/literature/lca.md",
            ],
        )
        .with_reference(lazarsfeld_henry_1968())
        .with_reference(goodman_1974())
        .with_reference(dempster_1977())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_items(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_persons(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));
        let classes = usize::try_from(request.option_i64(CLASSES).unwrap_or(2)).unwrap_or(0);
        let fits: Vec<Option<LatentClassFit>> = groups_data
            .iter()
            .map(|data| {
                if data.reason.is_none() {
                    latent_class(&data.rows, classes)
                } else {
                    None
                }
            })
            .collect();
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("persons", w("Orang", "Persons")))
            .column(Column::int("items", w("Butir", "Items")))
            .column(Column::int("classes", w("Kelas", "Classes")))
            .column(Column::num("log_likelihood", w("Log-likelihood", "Log-likelihood"), 4))
            .column(Column::int("iterations", w("Iterasi", "Iterations")))
            .column(Column::text("converged", w("Konvergen", "Converged")));
        let mut prevalence = table(
            "prevalence",
            w("Prevalensi kelas", "Class prevalence"),
            &scale_lead(cx),
        )
        .column(Column::int("class", w("Kelas", "Class")))
        .column(Column::num("proportion", w("Proporsi", "Proportion"), 4));
        let mut item_probabilities = table(
            "item_probabilities",
            w("Probabilitas respons butir", "Item response probabilities"),
            &scale_lead(cx),
        )
        .column(Column::text("item", w("Butir", "Item")))
        .column(Column::int("class", w("Kelas", "Class")))
        .column(Column::int("category", w("Kategori", "Category")))
        .column(Column::num("probability", w("Probabilitas", "Probability"), 4));
        let mut persons = table(
            "persons",
            w("Kelas orang", "Person classes"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::int("class", w("Kelas", "Class")))
        .column(Column::num("posterior", w("Posterior", "Posterior"), 4));
        for (index, data) in groups_data.iter().enumerate() {
            cx.check_cancelled()?;
            let fit = &fits[index];
            let blocked = blocked_of(data, fit.is_some());
            let converged_cell = match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if fit.as_ref().is_some_and(|fit| fit.converged) => {
                    Cell::Words(w("Ya", "Yes"))
                }
                None => Cell::Words(w("Tidak", "No")),
            };
            summary.row(row_of(
                data,
                vec![
                    Cell::Number(data.rows.len() as f64),
                    Cell::Number(data.names.len() as f64),
                    Cell::Number(classes as f64),
                    cell(
                        fit.as_ref().map_or(f64::NAN, |fit| fit.log_likelihood),
                        &blocked,
                    ),
                    cell(
                        fit.as_ref().map_or(f64::NAN, |fit| fit.iterations as f64),
                        &blocked,
                    ),
                    converged_cell,
                ],
            ));
            for c in 0..classes {
                let proportion = fit
                    .as_ref()
                    .and_then(|fit| fit.prevalence.get(c))
                    .copied()
                    .unwrap_or(f64::NAN);
                prevalence.row(row_of(
                    data,
                    vec![
                        Cell::Number((c + 1) as f64),
                        cell(proportion, &blocked),
                    ],
                ));
            }
            for (i, label) in data.labels.iter().enumerate() {
                let category_count = fit.as_ref().map_or_else(
                    || item_codes(data, i).len(),
                    |fit| fit.theta.first().and_then(|theta| theta.get(i)).map_or(0, Vec::len),
                );
                for c in 0..classes {
                    for k in 0..category_count {
                        let probability = fit
                            .as_ref()
                            .and_then(|fit| fit.theta.get(c))
                            .and_then(|theta| theta.get(i))
                            .and_then(|probabilities| probabilities.get(k))
                            .copied()
                            .unwrap_or(f64::NAN);
                        item_probabilities.row(row_of(
                            data,
                            vec![
                                Cell::Words(label.clone()),
                                Cell::Number((c + 1) as f64),
                                Cell::Number(k as f64),
                                cell(probability, &blocked),
                            ],
                        ));
                    }
                }
            }
            for (row_index, &case) in data.case_numbers.iter().enumerate() {
                let posterior = fit.as_ref().and_then(|fit| fit.posteriors.get(row_index));
                let (modal, modal_probability) = match posterior {
                    Some(values) => {
                        let mut best = 0usize;
                        for (c, &value) in values.iter().enumerate() {
                            if value > values[best] {
                                best = c;
                            }
                        }
                        (best, values[best])
                    }
                    None => (0, f64::NAN),
                };
                persons.row(row_of(
                    data,
                    vec![
                        Cell::Number(case as f64),
                        cell((modal + 1) as f64, &blocked),
                        cell(modal_probability, &blocked),
                    ],
                ));
            }
        }
        result.push(summary.build());
        result.push(prevalence.build());
        result.push(item_probabilities.build());
        result.push(persons.build());
        Ok(result)
    }
}
