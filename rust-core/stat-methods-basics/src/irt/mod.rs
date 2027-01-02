//! `general.irt`: Rasch, two-parameter logistic, and graded response item
//! response models by marginal maximum likelihood. Specification:
//! `docs/literature/irt.md`.

mod coefficients;

pub use coefficients::{BinaryFit, GradedFit, graded_response, rasch, two_pl};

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

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(RaschMethod);
    registry.register(TwoPlMethod);
    registry.register(GradedResponseMethod);
}

fn reference(
    id: &'static str,
    citation: &'static str,
    doi: &'static str,
    why_id: &'static str,
    why_en: &'static str,
) -> Reference {
    Reference::new(id, citation, why_id, why_en)
        .with_doi(doi)
        .verified()
}

fn rasch_1960() -> Reference {
    Reference::new(
        "rasch_1960",
        "Rasch, G. (1960). Probabilistic models for some intelligence and attainment \
         tests. Copenhagen: Danish Institute for Educational Research.",
        "Model Rasch: probabilitas respons benar sebagai fungsi logistik dari \
         kemampuan dan kesulitan butir.",
        "The Rasch model: the probability of a correct response as a logistic \
         function of ability and item difficulty.",
    )
    .verified()
}

fn bock_aitkin_1981() -> Reference {
    reference(
        "bock_aitkin_1981",
        "Bock, R. D., & Aitkin, M. (1981). Marginal maximum likelihood estimation of \
         item parameters: Application of an EM algorithm. Psychometrika, 46, 443-459.",
        "10.1007/BF02293801",
        "Estimasi ML marginal dengan EM atas distribusi laten normal baku.",
        "Marginal maximum likelihood estimation by EM over a standard normal latent \
         distribution.",
    )
}

fn samejima_1969() -> Reference {
    reference(
        "samejima_1969",
        "Samejima, F. (1969). Estimation of latent ability using a response pattern of \
         graded scores. Psychometrika, 34, 1-97.",
        "10.1007/BF03372160",
        "Model respons bertingkat: kurva peluang kumulatif per kategori berurutan.",
        "The graded response model: cumulative-probability curves per ordered category.",
    )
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
    binary: bool,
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
            row.iter().all(|&value| {
                value.is_finite()
                    && value.fract() == 0.0
                    && value >= 0.0
                    && (!binary || value <= 1.0)
            })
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

fn summary_row(
    summary: &mut TableBuilder,
    data: &PersonGroup,
    items: usize,
    log_likelihood: f64,
    iterations: usize,
    converged: bool,
    blocked: &Option<Words>,
) {
    let converged_cell = match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None if converged => Cell::Words(w("Ya", "Yes")),
        None => Cell::Words(w("Tidak", "No")),
    };
    summary.row(row_of(
        data,
        vec![
            Cell::Number(data.rows.len() as f64),
            Cell::Number(items as f64),
            cell(log_likelihood, blocked),
            cell(iterations as f64, blocked),
            converged_cell,
        ],
    ));
}

fn summary_table(cx: &RunCx<'_>) -> TableBuilder {
    table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::int("persons", w("Orang", "Persons")))
        .column(Column::int("items", w("Butir", "Items")))
        .column(Column::num(
            "log_likelihood",
            w("Log-likelihood", "Log-likelihood"),
            4,
        ))
        .column(Column::int("iterations", w("Iterasi", "Iterations")))
        .column(Column::text("converged", w("Konvergen", "Converged")))
}

fn persons_table(
    cx: &RunCx<'_>,
    groups_data: &[PersonGroup],
    abilities: &[Option<Vec<f64>>],
    ability_sds: &[Option<Vec<f64>>],
) -> Table {
    let mut persons = table(
        "persons",
        w("Kemampuan orang", "Person abilities"),
        &scale_lead(cx),
    )
    .column(Column::int("case", w("Kasus", "Case")))
    .column(Column::num("theta", w("Theta", "Theta"), 4))
    .column(Column::num(
        "sd",
        w("Simpangan baku posterior", "Posterior standard deviation"),
        4,
    ));
    for (index, data) in groups_data.iter().enumerate() {
        let blocked = blocked_of(data, abilities[index].is_some());
        for (i, &case) in data.case_numbers.iter().enumerate() {
            let theta = abilities[index]
                .as_ref()
                .and_then(|values| values.get(i))
                .copied()
                .unwrap_or(f64::NAN);
            let sd = ability_sds[index]
                .as_ref()
                .and_then(|values| values.get(i))
                .copied()
                .unwrap_or(f64::NAN);
            persons.row(row_of(
                data,
                vec![
                    Cell::Number(case as f64),
                    cell(theta, &blocked),
                    cell(sd, &blocked),
                ],
            ));
        }
    }
    persons.build()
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
    report
}

struct RaschMethod;

impl Method for RaschMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new("general.irt.rasch", "Model Rasch", "Rasch model")
            .with_description(
                "Model respons butir Rasch pada kasus lengkap: kesulitan butir dan \
             kemampuan orang (EAP) dari likelihood maksimum marginal dengan \
             distribusi laten normal baku.",
                "Rasch item response model on complete cases: item difficulties and \
             person abilities (EAP) from marginal maximum likelihood under a \
             standard normal latent distribution.",
            )
            .with_profiles(&PROFILES)
            .with_slot(numeric_slot(ITEMS, "Butir", "Items"))
            .with_verification(
                VerificationLevel::Published,
                &[
                    "Symmetric two-item fixture (patterns 11, 00, 10, 01 with counts \
                 10, 10, 5, 5): difficulties 0 and 0, marginal log-likelihood \
                 -40.294489929952434 over 30 persons, EAP abilities 0 for the \
                 mixed patterns and +/-0.7042799213 for 11 and 00; \
                 see docs/literature/irt.md",
                ],
            )
            .with_reference(rasch_1960())
            .with_reference(bock_aitkin_1981())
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
        let groups_data = build_persons(cx, &mut result, request, true)?;
        result.push(cases_table(cx, &groups_data));
        let fits: Vec<Option<BinaryFit>> = groups_data
            .iter()
            .map(|data| {
                if data.reason.is_none() {
                    rasch(&data.rows)
                } else {
                    None
                }
            })
            .collect();
        let mut summary = summary_table(cx);
        let mut items = table("items", w("Butir", "Items"), &scale_lead(cx))
            .column(Column::text("item", w("Butir", "Item")))
            .column(Column::num("difficulty", w("Kesulitan", "Difficulty"), 4));
        for (index, data) in groups_data.iter().enumerate() {
            cx.check_cancelled()?;
            let fit = &fits[index];
            let blocked = blocked_of(data, fit.is_some());
            summary_row(
                &mut summary,
                data,
                data.names.len(),
                fit.as_ref().map_or(f64::NAN, |fit| fit.log_likelihood),
                fit.as_ref().map_or(0, |fit| fit.iterations),
                fit.as_ref().is_some_and(|fit| fit.converged),
                &blocked,
            );
            for (i, label) in data.labels.iter().enumerate() {
                let difficulty = fit
                    .as_ref()
                    .and_then(|fit| fit.difficulties.get(i))
                    .copied()
                    .unwrap_or(f64::NAN);
                items.row(row_of(
                    data,
                    vec![Cell::Words(label.clone()), cell(difficulty, &blocked)],
                ));
            }
        }
        result.push(summary.build());
        result.push(items.build());
        let abilities: Vec<Option<Vec<f64>>> = fits
            .iter()
            .map(|fit| fit.as_ref().map(|fit| fit.abilities.clone()))
            .collect();
        let ability_sds: Vec<Option<Vec<f64>>> = fits
            .iter()
            .map(|fit| fit.as_ref().map(|fit| fit.ability_sds.clone()))
            .collect();
        result.push(persons_table(cx, &groups_data, &abilities, &ability_sds));
        Ok(result)
    }
}

struct TwoPlMethod;

impl Method for TwoPlMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.irt.two_pl",
            "Model dua parameter",
            "Two-parameter logistic model",
        )
        .with_description(
            "Model logistik dua parameter pada kasus lengkap: diskriminasi dan \
             kesulitan butir, serta kemampuan orang (EAP), dari likelihood \
             maksimum marginal.",
            "Two-parameter logistic item response model on complete cases: item \
             discriminations and difficulties, and person abilities (EAP), from \
             marginal maximum likelihood.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(ITEMS, "Butir", "Items"))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Same symmetric two-item fixture as the Rasch model: common \
                 discrimination 1.6868213177195972 with difficulties 0 \
                 (marginal log-likelihood -39.88984046780112), matching a \
                 direct marginal-likelihood optimisation; \
                 see docs/literature/irt.md",
            ],
        )
        .with_reference(bock_aitkin_1981())
        .with_reference(rasch_1960())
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
        let groups_data = build_persons(cx, &mut result, request, true)?;
        result.push(cases_table(cx, &groups_data));
        let fits: Vec<Option<BinaryFit>> = groups_data
            .iter()
            .map(|data| {
                if data.reason.is_none() {
                    two_pl(&data.rows)
                } else {
                    None
                }
            })
            .collect();
        let mut summary = summary_table(cx);
        let mut items = table("items", w("Butir", "Items"), &scale_lead(cx))
            .column(Column::text("item", w("Butir", "Item")))
            .column(Column::num(
                "discrimination",
                w("Diskriminasi", "Discrimination"),
                4,
            ))
            .column(Column::num("difficulty", w("Kesulitan", "Difficulty"), 4));
        for (index, data) in groups_data.iter().enumerate() {
            cx.check_cancelled()?;
            let fit = &fits[index];
            let blocked = blocked_of(data, fit.is_some());
            summary_row(
                &mut summary,
                data,
                data.names.len(),
                fit.as_ref().map_or(f64::NAN, |fit| fit.log_likelihood),
                fit.as_ref().map_or(0, |fit| fit.iterations),
                fit.as_ref().is_some_and(|fit| fit.converged),
                &blocked,
            );
            for (i, label) in data.labels.iter().enumerate() {
                let discrimination = fit
                    .as_ref()
                    .and_then(|fit| fit.discriminations.get(i))
                    .copied()
                    .unwrap_or(f64::NAN);
                let difficulty = fit
                    .as_ref()
                    .and_then(|fit| fit.difficulties.get(i))
                    .copied()
                    .unwrap_or(f64::NAN);
                items.row(row_of(
                    data,
                    vec![
                        Cell::Words(label.clone()),
                        cell(discrimination, &blocked),
                        cell(difficulty, &blocked),
                    ],
                ));
            }
        }
        result.push(summary.build());
        result.push(items.build());
        let abilities: Vec<Option<Vec<f64>>> = fits
            .iter()
            .map(|fit| fit.as_ref().map(|fit| fit.abilities.clone()))
            .collect();
        let ability_sds: Vec<Option<Vec<f64>>> = fits
            .iter()
            .map(|fit| fit.as_ref().map(|fit| fit.ability_sds.clone()))
            .collect();
        result.push(persons_table(cx, &groups_data, &abilities, &ability_sds));
        Ok(result)
    }
}

struct GradedResponseMethod;

impl Method for GradedResponseMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.irt.graded_response",
            "Model respons bertingkat",
            "Graded response model",
        )
        .with_description(
            "Model respons bertingkat Samejima pada kasus lengkap: diskriminasi \
             dan ambang kategori berurutan tiap butir, serta kemampuan orang \
             (EAP), dari likelihood maksimum marginal.",
            "Samejima's graded response model on complete cases: per-item \
             discriminations and ordered category thresholds, and person \
             abilities (EAP), from marginal maximum likelihood.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(ITEMS, "Butir", "Items"))
        .with_verification(
            VerificationLevel::Published,
            &["Simulated 120-person three-item fixture (seed 42): \
                 discriminations 0.9274406231322153, 1.9263023225230524, \
                 0.3157581435847618 with ordered thresholds and marginal \
                 log-likelihood -372.75866816690746; see docs/literature/irt.md"],
        )
        .with_reference(samejima_1969())
        .with_reference(bock_aitkin_1981())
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
        let groups_data = build_persons(cx, &mut result, request, false)?;
        result.push(cases_table(cx, &groups_data));
        let fits: Vec<Option<GradedFit>> = groups_data
            .iter()
            .map(|data| {
                if data.reason.is_none() {
                    graded_response(&data.rows)
                } else {
                    None
                }
            })
            .collect();
        let mut summary = summary_table(cx);
        let mut items = table("items", w("Butir", "Items"), &scale_lead(cx))
            .column(Column::text("item", w("Butir", "Item")))
            .column(Column::num(
                "discrimination",
                w("Diskriminasi", "Discrimination"),
                4,
            ))
            .column(Column::int("categories", w("Kategori", "Categories")));
        let mut thresholds = table(
            "thresholds",
            w("Ambang kategori", "Category thresholds"),
            &scale_lead(cx),
        )
        .column(Column::text("item", w("Butir", "Item")))
        .column(Column::int("threshold", w("Ambang", "Threshold")))
        .column(Column::num("value", w("Nilai", "Value"), 4));
        for (index, data) in groups_data.iter().enumerate() {
            cx.check_cancelled()?;
            let fit = &fits[index];
            let blocked = blocked_of(data, fit.is_some());
            summary_row(
                &mut summary,
                data,
                data.names.len(),
                fit.as_ref().map_or(f64::NAN, |fit| fit.log_likelihood),
                fit.as_ref().map_or(0, |fit| fit.iterations),
                fit.as_ref().is_some_and(|fit| fit.converged),
                &blocked,
            );
            for (i, label) in data.labels.iter().enumerate() {
                let discrimination = fit
                    .as_ref()
                    .and_then(|fit| fit.discriminations.get(i))
                    .copied()
                    .unwrap_or(f64::NAN);
                let categories = fit.as_ref().map_or_else(
                    || {
                        let mut seen: Vec<f64> = data.rows.iter().map(|row| row[i]).collect();
                        seen.sort_by(f64::total_cmp);
                        seen.dedup();
                        seen.len()
                    },
                    |fit| fit.thresholds.get(i).map_or(0, |v: &Vec<f64>| v.len()) + 1,
                );
                items.row(row_of(
                    data,
                    vec![
                        Cell::Words(label.clone()),
                        cell(discrimination, &blocked),
                        Cell::Number(categories as f64),
                    ],
                ));
                let count = categories.saturating_sub(1);
                for k in 0..count {
                    let value = fit
                        .as_ref()
                        .and_then(|fit| fit.thresholds.get(i))
                        .and_then(|item_thresholds| item_thresholds.get(k))
                        .copied()
                        .unwrap_or(f64::NAN);
                    thresholds.row(row_of(
                        data,
                        vec![
                            Cell::Words(label.clone()),
                            Cell::Number((k + 1) as f64),
                            cell(value, &blocked),
                        ],
                    ));
                }
            }
        }
        result.push(summary.build());
        result.push(items.build());
        result.push(thresholds.build());
        let abilities: Vec<Option<Vec<f64>>> = fits
            .iter()
            .map(|fit| fit.as_ref().map(|fit| fit.abilities.clone()))
            .collect();
        let ability_sds: Vec<Option<Vec<f64>>> = fits
            .iter()
            .map(|fit| fit.as_ref().map(|fit| fit.ability_sds.clone()))
            .collect();
        result.push(persons_table(cx, &groups_data, &abilities, &ability_sds));
        Ok(result)
    }
}
