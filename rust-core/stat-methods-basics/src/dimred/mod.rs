//! `general.dimred`: principal component analysis and exploratory factor
//! analysis. Specification: `docs/literature/dimred.md`.

mod coefficients;

pub use coefficients::{Components, Factors, principal_components, principal_factors};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{
    Values, check_numeric, groups, numeric_slot, result_of, split_cells, split_columns,
    variable, w,
};
use crate::reliability::{covariance, total};

const VARIABLES: &str = "variables";
const CORRELATION: &str = "correlation";
const COMPONENTS: &str = "components";
const FACTORS: &str = "factors";
const ROTATION: &str = "rotation";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PcaMethod);
    registry.register(EfaMethod);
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

fn pearson_1900() -> Reference {
    reference(
        "pearson_1900",
        "Pearson, K. (1900). On the criterion that a given system of deviations from the \
         probable in the case of a correlated system of variables is such that it can be \
         reasonably supposed to have arisen from random sampling. Philosophical Magazine, \
         50, 157-175.",
        "10.1080/14786440009463897",
        "Komponen utama sebagai sumbu variansi terbesar sistem korelasi.",
        "Principal components as the axes of largest variance of a correlated system.",
    )
}

fn kaiser_1958() -> Reference {
    reference(
        "kaiser_1958",
        "Kaiser, H. F. (1958). The varimax criterion for analytic rotation in factor \
         analysis. Psychometrika, 23, 187-200.",
        "10.1007/BF02289233",
        "Kriteria varimax dan normalisasi Kaiser untuk rotasi faktor.",
        "The varimax criterion and Kaiser normalisation for orthogonal rotation.",
    )
}

fn kaiser_1974() -> Reference {
    reference(
        "kaiser_1974",
        "Kaiser, H. F. (1974). An index of factorial simplicity. Psychometrika, 39, 31-36.",
        "10.1007/BF02291575",
        "Ukuran kesederhanaan faktor hasil rotasi.",
        "An index of the factorial simplicity a rotation achieves.",
    )
}

fn bernaards_2005() -> Reference {
    reference(
        "bernaards_2005",
        "Bernaards, C. A., & Jennrich, R. I. (2005). Gradient projection algorithms and \
         software for arbitrary rotation criteria in factor analysis. Educational and \
         Psychological Measurement, 65, 676-696.",
        "10.1177/0013164404272507",
        "Rotasi kriteria varimax untuk loadings faktor.",
        "Rotation to the varimax criterion for factor loadings.",
    )
}

fn reason_weighted() -> Words {
    w(
        "kasus berbobot tidak didukung oleh metode ini",
        "weighted cases are not supported by this method",
    )
}

fn reason_few() -> Words {
    w(
        "diperlukan sedikitnya dua kasus lengkap",
        "at least two complete cases are needed",
    )
}

fn reason_constant() -> Words {
    w(
        "sebuah variabel konstan; hitungan ini tidak tersedia",
        "a variable is constant; this analysis cannot be computed",
    )
}

fn reason_singular() -> Words {
    w(
        "matriks korelasi singular atau ekstraksi faktor tidak konvergen",
        "the correlation matrix is singular or the factor extraction did not converge",
    )
}

fn reason_eigen() -> Words {
    w(
        "dekomposisi nilai eigen gagal",
        "the eigenvalue decomposition failed",
    )
}

/// The requested variables in one split group, on their complete cases.
struct VariableData {
    lead: Vec<Cell>,
    labels: Vec<Words>,
    columns: Vec<Vec<f64>>,
    n: usize,
    missing: f64,
    weighted: bool,
    constant: bool,
}

impl VariableData {
    fn refs(&self) -> Vec<&[f64]> {
        self.columns.iter().map(Vec::as_slice).collect()
    }

    fn count(&self) -> usize {
        self.labels.len()
    }

    /// Why a matrix analysis does not exist, weighted cases first.
    fn blocked(&self, undefined: Option<Words>) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.n < 2 {
            Some(reason_few())
        } else {
            undefined
        }
    }
}

fn build_variables(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<VariableData>, EngineError> {
    let groups = groups(cx, result);
    let names = request.role(VARIABLES);
    let mut found = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((70 * index / groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let complete = group.complete(names)?;
        let complete_count = complete.iter().filter(|&&row| row).count();
        let mut labels = Vec::new();
        let mut columns = Vec::new();
        let mut weighted = false;
        for name in names {
            let values: Values = group.values(name, |_| true, |row| complete[row])?;
            if let Some(weights) = &values.weights
                && weights.iter().any(|&weight| weight != 1.0)
            {
                weighted = true;
            }
            labels.push(variable(&cx.data, name));
            columns.push(values.values);
        }
        let constant = if complete_count >= 2 {
            let cov = covariance(&columns.iter().map(Vec::as_slice).collect::<Vec<_>>());
            (0..cov.rows()).any(|i| cov[(i, i)].partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
        } else {
            false
        };
        found.push(VariableData {
            lead: split_cells(&group.split),
            labels,
            columns,
            n: complete_count,
            missing: (complete.len() - complete_count) as f64,
            weighted,
            constant,
        });
    }
    Ok(found)
}

fn scale_lead(cx: &RunCx<'_>) -> Vec<Column> {
    split_columns(&cx.data)
}

fn variables_lead(cx: &RunCx<'_>) -> Vec<Column> {
    let mut lead = split_columns(&cx.data);
    lead.push(Column::text("variable", w("Variabel", "Variable")));
    lead
}

fn row_of(data: &VariableData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

/// A cell holding the number unless the analysis is blocked.
fn cell(value: f64, blocked: &Option<Words>) -> Cell {
    match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None => Cell::Number(value),
    }
}

fn cases_table(cx: &RunCx<'_>, groups_data: &[VariableData]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(row_of(
            data,
            vec![Cell::Number(data.n as f64), Cell::Number(data.missing)],
        ));
    }
    cases.build()
}

fn validate_variables(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(VARIABLES), VARIABLES);
    let names = request.role(VARIABLES);
    if names.len() < 2 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya dua variabel",
                "at least two variables are needed",
            )
            .with_slot(VARIABLES),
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
                .with_slot(VARIABLES)
                .with_column(name),
            );
        }
    }
    report
}

struct PcaMethod;

impl Method for PcaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.dimred.pca",
            "Komponen utama",
            "Principal component analysis",
        )
        .with_description(
            "Komponen utama matriks kovarians (atau korelasi) sejumlah variabel: \
             nilai eigen, proporsi variansi, dan loadings pada kasus lengkap.",
            "Principal components of the covariance (or correlation) matrix of several \
             variables: eigenvalues, variance proportions, and loadings on complete cases.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::boolean(
                CORRELATION,
                "Berdasarkan matriks korelasi",
                "Based on the correlation matrix",
                true,
            ),
        )
        .with_option(
            stat_contract::OptionSpec::integer(
                COMPONENTS,
                "Jumlah komponen ditampilkan (0 = semua)",
                "Number of components shown (0 = all)",
                0,
            )
            .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "R prcomp(USArrests, scale = TRUE): standard deviations 1.5749, 0.9949, \
                 0.59713, 0.41645 and proportions 0.62006, 0.24744, 0.08914, 0.04336",
                "R prcomp(USArrests): standard deviations 83.732, 14.2124, 6.4894, 2.48279",
            ],
        )
        .with_reference(pearson_1900())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        let count = request.role(VARIABLES).len();
        let shown = request.option_i64(COMPONENTS).unwrap_or(0);
        if shown < 0 || shown as usize > count {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah komponen melebihi jumlah variabel",
                    "the number of components exceeds the number of variables",
                )
                .with_slot(COMPONENTS),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_variables(cx, &mut result, request)?;
        let correlation = request.option_bool(CORRELATION).unwrap_or(true);
        let shown_option = request.option_i64(COMPONENTS).unwrap_or(0);
        result.push(cases_table(cx, &groups_data));

        let mut eigenvalues = table(
            "eigenvalues",
            w("Nilai eigen", "Eigenvalues"),
            &scale_lead(cx),
        )
        .column(Column::int("component", w("Komponen", "Component")))
        .column(Column::num("eigenvalue", w("Nilai eigen", "Eigenvalue"), 4))
        .column(
            Column::num("proportion", w("Proporsi", "Proportion"), 4).bounded(),
        )
        .column(
            Column::num("cumulative", w("Kumulatif", "Cumulative"), 4).bounded(),
        );

        let retained_hint = groups_data
            .first()
            .map_or(0, |data| {
                if shown_option <= 0 || shown_option as usize > data.count() {
                    data.count()
                } else {
                    shown_option as usize
                }
            });
        let mut loadings = table(
            "loadings",
            w("Loadings komponen", "Component loadings"),
            &groups_data_lead(cx),
        );
        for j in 0..retained_hint {
            loadings = loadings.column(Column::num(
                &format!("component{}", j + 1),
                w("Komponen", "Component"),
                4,
            ));
        }

        for data in &groups_data {
            cx.check_cancelled()?;
            let found = if data.n >= 2 {
                principal_components(&data.refs(), correlation)
            } else {
                Components {
                    eigenvalues: Vec::new(),
                    loadings: Vec::new(),
                }
            };
            let available = !found.eigenvalues.is_empty();
            let blocked = data.blocked(if !available {
                Some(if correlation && data.constant {
                    reason_constant()
                } else {
                    reason_eigen()
                })
            } else {
                None
            });
            let trace = total(found.eigenvalues.iter().copied());
            let mut cumulative = 0.0;
            for (j, &value) in found.eigenvalues.iter().enumerate() {
                let proportion = if trace > 0.0 { value / trace } else { f64::NAN };
                cumulative += proportion;
                eigenvalues.row(row_of(
                    data,
                    vec![
                        Cell::Number((j + 1) as f64),
                        cell(value, &blocked),
                        cell(proportion, &blocked),
                        cell(cumulative, &blocked),
                    ],
                ));
            }
            if found.eigenvalues.is_empty() {
                for j in 0..data.count() {
                    eigenvalues.row(row_of(
                        data,
                        vec![
                            Cell::Number((j + 1) as f64),
                            cell(f64::NAN, &blocked),
                            cell(f64::NAN, &blocked),
                            cell(f64::NAN, &blocked),
                        ],
                    ));
                }
            }
            let retained = if shown_option <= 0 || shown_option as usize > data.count() {
                data.count()
            } else {
                shown_option as usize
            };
            for (i, label) in data.labels.iter().enumerate() {
                let mut row = data.lead.clone();
                row.push(label.clone().into());
                for j in 0..retained {
                    let value = found
                        .loadings
                        .get(i)
                        .and_then(|row| row.get(j))
                        .copied()
                        .unwrap_or(f64::NAN);
                    row.push(cell(value, &blocked));
                }
                loadings.row(row);
            }
        }
        result.push(eigenvalues.build());
        result.push(loadings.build());
        Ok(result)
    }
}

fn groups_data_lead(cx: &RunCx<'_>) -> Vec<Column> {
    variables_lead(cx)
}

struct EfaMethod;

impl Method for EfaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.dimred.efa",
            "Faktor eksploratori",
            "Exploratory factor analysis",
        )
        .with_description(
            "Faktorisasi poros utama matriks korelasi dengan jumlah faktor tertentu, \
             opsional rotasi varimax: loadings, komunalitas, dan keunikan pada kasus lengkap.",
            "Principal-axis factoring of the correlation matrix with a chosen number of \
             factors and optional varimax rotation: loadings, communalities, and \
             uniquenesses on complete cases.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::integer(
                FACTORS,
                "Jumlah faktor",
                "Number of factors",
                1,
            )
            .with_range(Some(1.0), None),
        )
        .with_option(stat_contract::OptionSpec::choice(
            ROTATION,
            "Rotasi",
            "Rotation",
            &["none", "varimax"],
            "varimax",
        ))
        .with_verification(
            VerificationLevel::PropertyOnly,
            &[
                "Rotation invariance of communalities and simple-structure recovery \
                 properties; algorithm-replication fixtures in docs/literature/dimred.md",
            ],
        )
        .with_reference(kaiser_1958())
        .with_reference(kaiser_1974())
        .with_reference(bernaards_2005())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        let count = request.role(VARIABLES).len();
        let factors = request.option_i64(FACTORS).unwrap_or(1);
        if factors < 1 || factors as usize >= count {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah faktor harus antara 1 dan jumlah variabel dikurangi satu",
                    "the number of factors must be between 1 and one less than the \
                     number of variables",
                )
                .with_slot(FACTORS),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_variables(cx, &mut result, request)?;
        let factors_wanted = request.option_i64(FACTORS).unwrap_or(1).max(0) as usize;
        let rotate = request.option_str(ROTATION) != Some("none");
        result.push(cases_table(cx, &groups_data));

        let mut eigenvalues = table(
            "eigenvalues",
            w("Nilai eigen korelasi", "Correlation eigenvalues"),
            &scale_lead(cx),
        )
        .column(Column::int("factor", w("Faktor", "Factor")))
        .column(Column::num("eigenvalue", w("Nilai eigen", "Eigenvalue"), 4))
        .column(Column::num("proportion", w("Proporsi", "Proportion"), 4).bounded())
        .column(Column::num("cumulative", w("Kumulatif", "Cumulative"), 4).bounded());

        let mut factors_table = table(
            "factors",
            w("Faktor", "Factors"),
            &scale_lead(cx),
        )
        .column(Column::int("factor", w("Faktor", "Factor")))
        .column(Column::num("ss_loadings", w("Jumlah kuadrat loadings", "Sum of squared loadings"), 4))
        .column(Column::num("proportion", w("Proporsi", "Proportion"), 4).bounded())
        .column(Column::num("cumulative", w("Kumulatif", "Cumulative"), 4).bounded());

        let factor_hint = groups_data.first().map_or(0, |data| {
            if factors_wanted == 0 || factors_wanted >= data.count() {
                data.count().saturating_sub(1)
            } else {
                factors_wanted
            }
        });
        let mut loadings = table(
            "loadings",
            w("Loadings faktor", "Factor loadings"),
            &variables_lead(cx),
        );
        for j in 0..factor_hint {
            loadings = loadings.column(Column::num(
                &format!("factor{}", j + 1),
                w("Faktor", "Factor"),
                4,
            ));
        }
        loadings = loadings
            .column(Column::num("communality", w("Komunalitas", "Communality"), 4).bounded())
            .column(Column::num("uniqueness", w("Keunikan", "Uniqueness"), 4).bounded());

        for data in &groups_data {
            cx.check_cancelled()?;
            let k = data.count();
            let found = if data.n >= 2 && factors_wanted >= 1 && factors_wanted < k {
                principal_factors(&data.refs(), factors_wanted, rotate)
            } else {
                Factors {
                    correlation_eigenvalues: Vec::new(),
                    loadings: Vec::new(),
                    communalities: Vec::new(),
                    ss_loadings: Vec::new(),
                }
            };
            let available = !found.loadings.is_empty();
            let blocked = data.blocked(if available {
                None
            } else if data.constant {
                Some(reason_constant())
            } else {
                Some(reason_singular())
            });
            // Correlation eigenvalues (context for choosing the factor count).
            let mut cumulative = 0.0;
            if found.correlation_eigenvalues.is_empty() {
                for j in 0..k {
                    eigenvalues.row(row_of(
                        data,
                        vec![
                            Cell::Number((j + 1) as f64),
                            cell(f64::NAN, &blocked),
                            cell(f64::NAN, &blocked),
                            cell(f64::NAN, &blocked),
                        ],
                    ));
                }
            } else {
                for (j, &value) in found.correlation_eigenvalues.iter().enumerate() {
                    let proportion = value / k as f64;
                    cumulative += proportion;
                    eigenvalues.row(row_of(
                        data,
                        vec![
                            Cell::Number((j + 1) as f64),
                            cell(value, &blocked),
                            cell(proportion, &blocked),
                            cell(cumulative, &blocked),
                        ],
                    ));
                }
            }
            let shown = if available {
                factors_wanted
            } else if factors_wanted == 0 || factors_wanted >= k {
                k.saturating_sub(1)
            } else {
                factors_wanted
            };
            let mut cumulative = 0.0;
            for j in 0..shown {
                let ss = found.ss_loadings.get(j).copied().unwrap_or(f64::NAN);
                let proportion = ss / k as f64;
                cumulative += proportion;
                factors_table.row(row_of(
                    data,
                    vec![
                        Cell::Number((j + 1) as f64),
                        cell(ss, &blocked),
                        cell(proportion, &blocked),
                        cell(cumulative, &blocked),
                    ],
                ));
            }
            for (i, label) in data.labels.iter().enumerate() {
                let mut row = data.lead.clone();
                row.push(label.clone().into());
                for j in 0..shown {
                    let value = found.loadings.get(i).and_then(|row| row.get(j)).copied().unwrap_or(f64::NAN);
                    row.push(cell(value, &blocked));
                }
                let communality = found.communalities.get(i).copied().unwrap_or(f64::NAN);
                row.push(cell(communality, &blocked));
                row.push(cell(1.0 - communality, &blocked));
                loadings.row(row);
            }
        }
        result.push(eigenvalues.build());
        result.push(factors_table.build());
        result.push(loadings.build());
        Ok(result)
    }
}
