//! `general.dimred`: principal component analysis and exploratory factor
//! analysis. Specification: `docs/literature/dimred.md`.

mod coefficients;

pub use coefficients::{
    Canonical, Components, Correspondence, Factors, Scaling, canonical_correlations,
    classical_scaling, correspondence, percentile, principal_components, principal_factors,
    simulated_eigenvalues,
};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use stat_resample::{Streams, replicate};

use crate::crosstabs::{Categories, check_categories, check_different, slot};
use crate::descriptives::table;
use crate::frame::{
    Values, check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, variable, w,
};
use crate::reliability::{covariance, total};

const VARIABLES: &str = "variables";
const CORRELATION: &str = "correlation";
const COMPONENTS: &str = "components";
const FACTORS: &str = "factors";
const ROTATION: &str = "rotation";
const FIRST_SET: &str = "first_set";
const SECOND_SET: &str = "second_set";
const ROW: &str = "row";
const COLUMN: &str = "column";
const DIMENSIONS: &str = "dimensions";
const REPLICATES: &str = "replicates";
const PERCENTILE: &str = "percentile";
/// The most row or column categories of a correspondence table.
const MAX_CATEGORIES: usize = 200;
/// Simulation replicates of the parallel analysis when the option is absent.
const DEFAULT_REPLICATES: i64 = 100;
/// The most simulation replicates accepted.
const MAX_REPLICATES: i64 = 10_000;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PcaMethod);
    registry.register(EfaMethod);
    registry.register(CcaMethod);
    registry.register(CorrespondenceMethod);
    registry.register(MdsMethod);
    registry.register(ParallelAnalysisMethod);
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

fn hotelling_1936() -> Reference {
    reference(
        "hotelling_1936",
        "Hotelling, H. (1936). Relations between two sets of variates. Biometrika, 28, \
         321-377.",
        "10.2307/2333955",
        "Korelasi kanonik antara dua set variabel.",
        "Canonical correlations between two sets of variables.",
    )
}

fn hirschfeld_1935() -> Reference {
    reference(
        "hirschfeld_1935",
        "Hirschfeld, H. O. (1935). A connection between correlation and contingency. \
         Mathematical Proceedings of the Cambridge Philosophical Society, 31, 520-524.",
        "10.1017/S0305004100013517",
        "Analisis korespondensi dari residual baku tabel kontingensi.",
        "Correspondence analysis from the contingency table's standardized residuals.",
    )
}

fn torgerson_1952() -> Reference {
    reference(
        "torgerson_1952",
        "Torgerson, W. S. (1952). Multidimensional scaling: I. Theory and method. \
         Psychometrika, 17, 401-419.",
        "10.1007/BF02288916",
        "Penskalaan multidimensi klasik dengan pemusatan ganda dan dekomposisi eigen.",
        "Classical multidimensional scaling by double centring and eigendecomposition.",
    )
}

fn gower_1966() -> Reference {
    reference(
        "gower_1966",
        "Gower, J. C. (1966). Some distance properties of latent root and vector methods \
         used in multivariate analysis. Biometrika, 53, 325-338.",
        "10.2307/2333639",
        "Sifat jarak metode akar laten untuk penskalaan.",
        "Distance properties of the latent-root scaling method.",
    )
}

fn horn_1965() -> Reference {
    reference(
        "horn_1965",
        "Horn, J. L. (1965). A rationale and test for the number of factors in factor \
         analysis. Psychometrika, 30, 179-185.",
        "10.1007/BF02289447",
        "Analisis paralel: membandingkan nilai eigen sampel dengan data acak.",
        "Parallel analysis: comparing sample eigenvalues with those of random data.",
    )
}

fn buja_1992() -> Reference {
    reference(
        "buja_1992",
        "Buja, A., & Eyuboglu, N. (1992). Remarks on parallel analysis. Multivariate \
         Behavioral Research, 27, 509-540.",
        "10.1207/s15327906mbr2704_2",
        "Distribusi referensi dan batas persentil analisis paralel.",
        "The reference distribution and percentile limits of parallel analysis.",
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

fn reason_table() -> Words {
    w(
        "tabel memerlukan sedikitnya dua baris dan dua kolom tak kosong",
        "the table needs at least two non-empty rows and columns",
    )
}

fn reason_no_distance() -> Words {
    w(
        "semua kasus sama; tidak ada jarak untuk diskalakan",
        "all cases are identical; there is no distance to scale",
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
            (0..cov.rows())
                .any(|i| cov[(i, i)].partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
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
        .with_option(stat_contract::OptionSpec::boolean(
            CORRELATION,
            "Berdasarkan matriks korelasi",
            "Based on the correlation matrix",
            true,
        ))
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
                 0.59713, 0.41645 and proportions 0.62006, 0.24744, 0.08914, 0.04336; recomputed with numpy 2.4.6 (P-102)",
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
        .column(Column::num("proportion", w("Proporsi", "Proportion"), 4).bounded())
        .column(Column::num("cumulative", w("Kumulatif", "Cumulative"), 4).bounded());

        let retained_hint = groups_data.first().map_or(0, |data| {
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
            stat_contract::OptionSpec::integer(FACTORS, "Jumlah faktor", "Number of factors", 1)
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

        let mut factors_table = table("factors", w("Faktor", "Factors"), &scale_lead(cx))
            .column(Column::int("factor", w("Faktor", "Factor")))
            .column(Column::num(
                "ss_loadings",
                w("Jumlah kuadrat loadings", "Sum of squared loadings"),
                4,
            ))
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
                    let value = found
                        .loadings
                        .get(i)
                        .and_then(|row| row.get(j))
                        .copied()
                        .unwrap_or(f64::NAN);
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

/// The two variable sets of one split group, on their complete cases.
struct SetData {
    lead: Vec<Cell>,
    labels_first: Vec<Words>,
    labels_second: Vec<Words>,
    columns_first: Vec<Vec<f64>>,
    columns_second: Vec<Vec<f64>>,
    n: usize,
    missing: f64,
    weighted: bool,
    constant: bool,
}

impl SetData {
    fn refs_first(&self) -> Vec<&[f64]> {
        self.columns_first.iter().map(Vec::as_slice).collect()
    }

    fn refs_second(&self) -> Vec<&[f64]> {
        self.columns_second.iter().map(Vec::as_slice).collect()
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

fn build_sets(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<SetData>, EngineError> {
    let groups = groups(cx, result);
    let first_names = request.role(FIRST_SET);
    let second_names = request.role(SECOND_SET);
    let split_at = first_names.len();
    let all: Vec<String> = first_names
        .iter()
        .chain(second_names.iter())
        .cloned()
        .collect();
    let mut found = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((70 * index / groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let complete = group.complete(&all)?;
        let complete_count = complete.iter().filter(|&&row| row).count();
        let mut labels_first = Vec::new();
        let mut columns_first = Vec::new();
        let mut labels_second = Vec::new();
        let mut columns_second = Vec::new();
        let mut weighted = false;
        for (position, name) in all.iter().enumerate() {
            let values: Values = group.values(name, |_| true, |row| complete[row])?;
            if let Some(weights) = &values.weights
                && weights.iter().any(|&weight| weight != 1.0)
            {
                weighted = true;
            }
            let label = variable(&cx.data, name);
            if position < split_at {
                labels_first.push(label);
                columns_first.push(values.values);
            } else {
                labels_second.push(label);
                columns_second.push(values.values);
            }
        }
        let constant = if complete_count >= 2 {
            let refs: Vec<&[f64]> = columns_first
                .iter()
                .chain(columns_second.iter())
                .map(Vec::as_slice)
                .collect();
            let cov = covariance(&refs);
            (0..cov.rows())
                .any(|i| cov[(i, i)].partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
        } else {
            false
        };
        found.push(SetData {
            lead: split_cells(&group.split),
            labels_first,
            labels_second,
            columns_first,
            columns_second,
            n: complete_count,
            missing: (complete.len() - complete_count) as f64,
            weighted,
            constant,
        });
    }
    Ok(found)
}

fn validate_sets(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(FIRST_SET), FIRST_SET);
    let second_report = check_numeric(cx, request.role(SECOND_SET), SECOND_SET);
    for issue in second_report.issues {
        report.push(issue);
    }
    for (key, names) in [
        (FIRST_SET, request.role(FIRST_SET)),
        (SECOND_SET, request.role(SECOND_SET)),
    ] {
        if names.is_empty() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "set memerlukan sedikitnya satu variabel",
                    "a set needs at least one variable",
                )
                .with_slot(key),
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
                    .with_slot(key)
                    .with_column(name),
                );
            }
        }
    }
    let firsts = request.role(FIRST_SET);
    for name in request.role(SECOND_SET) {
        if firsts.contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" muncul di kedua set."),
                    format!("Variable \"{name}\" appears in both sets."),
                )
                .with_slot(SECOND_SET)
                .with_column(name),
            );
        }
    }
    report
}

struct CcaMethod;

impl Method for CcaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.dimred.cca",
            "Korelasi kanonik",
            "Canonical correlation analysis",
        )
        .with_description(
            "Korelasi kanonik antara dua set variabel numerik pada kasus lengkap, \
             dengan bobot dan loadings kanonik untuk tiap set.",
            "Canonical correlations between two sets of numeric variables on complete \
             cases, with canonical weights and loadings for each set.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(
            FIRST_SET,
            "Set pertama",
            "First set",
        ))
        .with_slot(numeric_slot(
            SECOND_SET,
            "Set kedua",
            "Second set",
        ))
        .with_verification(
            VerificationLevel::Published,
            &["USArrests canonical correlations recomputed with NumPy 2.4.6 (eigenvalue route) from the raw cases"],
        )
        .with_reference(hotelling_1936())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sets(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let sets = build_sets(cx, &mut result, request)?;
        let roots_hint = sets.first().map_or(0, |data| {
            data.labels_first.len().min(data.labels_second.len())
        });

        let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")));
        for data in &sets {
            let mut row = data.lead.clone();
            row.push(Cell::Number(data.n as f64));
            row.push(Cell::Number(data.missing));
            cases.row(row);
        }
        result.push(cases.build());

        let mut canonical = table(
            "canonical",
            w("Korelasi kanonik", "Canonical correlations"),
            &scale_lead(cx),
        )
        .column(Column::int("root", w("Akar", "Root")))
        .column(Column::num("correlation", w("Korelasi", "Correlation"), 4).bounded())
        .column(Column::num("squared", w("Kuadrat", "Squared"), 4).bounded());
        let mut loadings = canonical_table(cx, roots_hint, false);
        let mut weights = canonical_table(cx, roots_hint, true);
        for data in &sets {
            cx.check_cancelled()?;
            let found = canonical_correlations(&data.refs_first(), &data.refs_second());
            let blocked = data.blocked(if found.correlations.is_empty() {
                Some(if data.constant {
                    reason_constant()
                } else {
                    reason_eigen()
                })
            } else {
                None
            });
            for t in 0..roots_hint {
                let value = found.correlations.get(t).copied().unwrap_or(f64::NAN);
                canonical.row(row_of_set(
                    data,
                    vec![
                        Cell::Number((t + 1) as f64),
                        cell(value, &blocked),
                        cell(value * value, &blocked),
                    ],
                ));
            }
            for (is_first, labels, load, weight) in [
                (
                    true,
                    &data.labels_first,
                    &found.loadings_first,
                    &found.weights_first,
                ),
                (
                    false,
                    &data.labels_second,
                    &found.loadings_second,
                    &found.weights_second,
                ),
            ] {
                let set_word = if is_first {
                    w("Pertama", "First")
                } else {
                    w("Kedua", "Second")
                };
                for (i, label) in labels.iter().enumerate() {
                    let mut base = data.lead.clone();
                    base.push(label.clone().into());
                    base.push(set_word.clone().into());
                    let mut load_row = base.clone();
                    let mut weight_row = base;
                    for t in 0..roots_hint {
                        let lv = load
                            .get(i)
                            .and_then(|r| r.get(t))
                            .copied()
                            .unwrap_or(f64::NAN);
                        let wv = weight
                            .get(i)
                            .and_then(|r| r.get(t))
                            .copied()
                            .unwrap_or(f64::NAN);
                        load_row.push(cell(lv, &blocked));
                        weight_row.push(cell(wv, &blocked));
                    }
                    loadings.row(load_row);
                    weights.row(weight_row);
                }
            }
        }
        result.push(canonical.build());
        result.push(loadings.build());
        result.push(weights.build());
        Ok(result)
    }
}

fn row_of_set(data: &SetData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

/// One of the two per-variable tables of the CCA: canonical loadings or canonical
/// weights, one row per variable of both sets with a set column.
fn canonical_table(cx: &RunCx<'_>, roots: usize, weights: bool) -> stat_report::TableBuilder {
    let (id, title) = if weights {
        ("weights", w("Bobot kanonik", "Canonical weights"))
    } else {
        ("loadings", w("Loadings kanonik", "Canonical loadings"))
    };
    let mut built =
        table(id, title, &variables_lead(cx)).column(Column::text("set", w("Set", "Set")));
    for t in 0..roots {
        built = built.column(Column::num(
            &format!("canonical{}", t + 1),
            w("Kanonik", "Canonical"),
            4,
        ));
    }
    built
}

/// One contingency table in one split group, unweighted counts on complete cases.
struct TableData {
    lead: Vec<Cell>,
    row_labels: Vec<Words>,
    col_labels: Vec<Words>,
    counts: Vec<Vec<f64>>,
    n: f64,
    missing: f64,
    weighted: bool,
}

impl TableData {
    /// Why the analysis does not exist, weighted cases first.
    fn blocked(&self, undefined: Option<Words>) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.n < 2.0 {
            Some(reason_few())
        } else {
            undefined
        }
    }

    /// Whether at least two rows and two columns have a positive total.
    fn shaped(&self) -> bool {
        let rows = self
            .counts
            .iter()
            .filter(|row| total(row.iter().copied()) > 0.0)
            .count();
        let width = self.counts.first().map_or(0, Vec::len);
        let cols = (0..width)
            .filter(|&j| total(self.counts.iter().map(|row| row[j])) > 0.0)
            .count();
        rows >= 2 && cols >= 2
    }
}

fn build_tables(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<TableData>, EngineError> {
    let row_name = request.role(ROW)[0].clone();
    let column_name = request.role(COLUMN)[0].clone();
    let rows = Categories::new(&cx.data, &row_name)?;
    let columns = Categories::new(&cx.data, &column_name)?;
    let groups = groups(cx, result);
    let mut found = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((70 * index / groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let row_codes = rows.codes(group, &row_name)?;
        let column_codes = columns.codes(group, &column_name)?;
        let mut counts = vec![vec![0.0; columns.names.len()]; rows.names.len()];
        let mut n = 0.0;
        let mut missing = 0.0;
        let mut weighted = false;
        for case in 0..row_codes.len() {
            let weight = group.weight(case);
            if weight == 0.0 {
                continue;
            }
            if weight != 1.0 {
                weighted = true;
            }
            match (row_codes[case], column_codes[case]) {
                (Some(i), Some(j)) => {
                    counts[i][j] += 1.0;
                    n += 1.0;
                }
                _ => missing += 1.0,
            }
        }
        found.push(TableData {
            lead: split_cells(&group.split),
            row_labels: rows.names.clone(),
            col_labels: columns.names.clone(),
            counts,
            n,
            missing,
            weighted,
        });
    }
    Ok(found)
}

fn row_of_table(data: &TableData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

struct CorrespondenceMethod;

impl Method for CorrespondenceMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.dimred.correspondence",
            "Analisis korespondensi",
            "Correspondence analysis",
        )
        .with_description(
            "Analisis korespondensi tabel kontingensi dua arah: nilai singular, \
             proporsi inertia, dan koordinat utama kategori baris dan kolom.",
            "Correspondence analysis of a two-way contingency table: singular values, \
             inertia proportions, and principal coordinates of the row and column \
             categories.",
        )
        .with_profiles(&PROFILES)
        .with_slot(slot(ROW, "Baris", "Rows"))
        .with_slot(slot(COLUMN, "Kolom", "Columns"))
        .with_option(
            stat_contract::OptionSpec::integer(
                DIMENSIONS,
                "Jumlah dimensi ditampilkan (0 = semua)",
                "Number of dimensions shown (0 = all)",
                0,
            )
            .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["Singular values and principal coordinates of a 3 x 3 table recomputed with NumPy 2.4.6; total inertia equals Pearson chi-squared over n"],
        )
        .with_reference(hirschfeld_1935())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for key in [ROW, COLUMN] {
            for name in request.role(key) {
                check_categories(&cx.data, key, name, MAX_CATEGORIES, &mut report);
            }
        }
        check_different(COLUMN, request.role(ROW), request.role(COLUMN), &mut report);
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let tables = build_tables(cx, &mut result, request)?;
        let wanted = request.option_i64(DIMENSIONS).unwrap_or(0);
        let founds: Vec<Correspondence> = tables
            .iter()
            .map(|data| correspondence(&data.counts))
            .collect();
        let shown_hint = |found: &Correspondence| -> usize {
            let available = found.singular_values.len();
            if wanted <= 0 || wanted as usize > available {
                available
            } else {
                wanted as usize
            }
        };
        let dims_hint = founds.first().map_or(0, &shown_hint);

        let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")));
        for data in &tables {
            cases.row(row_of_table(
                data,
                vec![Cell::Number(data.n), Cell::Number(data.missing)],
            ));
        }
        result.push(cases.build());

        let mut inertia = table("inertia", w("Inertia", "Inertia"), &scale_lead(cx))
            .column(Column::int("dimension", w("Dimensi", "Dimension")))
            .column(Column::num(
                "singular_value",
                w("Nilai singular", "Singular value"),
                4,
            ))
            .column(Column::num("inertia", w("Inertia", "Inertia"), 4))
            .column(Column::num("proportion", w("Proporsi", "Proportion"), 4).bounded())
            .column(Column::num("cumulative", w("Kumulatif", "Cumulative"), 4).bounded());
        let mut rows_table = table(
            "rows",
            w("Koordinat baris", "Row coordinates"),
            &scale_lead(cx),
        )
        .column(Column::text("category", w("Kategori", "Category")))
        .column(Column::num("mass", w("Massa", "Mass"), 4).bounded());
        let mut cols_table = table(
            "columns",
            w("Koordinat kolom", "Column coordinates"),
            &scale_lead(cx),
        )
        .column(Column::text("category", w("Kategori", "Category")))
        .column(Column::num("mass", w("Massa", "Mass"), 4).bounded());
        for t in 0..dims_hint {
            let label = format!("dimension{}", t + 1);
            rows_table = rows_table.column(Column::num(&label, w("Dimensi", "Dimension"), 4));
            cols_table = cols_table.column(Column::num(&label, w("Dimensi", "Dimension"), 4));
        }

        for (data, found) in tables.iter().zip(&founds) {
            cx.check_cancelled()?;
            let shown = shown_hint(found);
            let blocked = data.blocked(if found.singular_values.is_empty() {
                Some(if data.shaped() {
                    reason_eigen()
                } else {
                    reason_table()
                })
            } else {
                None
            });
            let total_inertia = total(found.inertia.iter().copied());
            let mut cumulative = 0.0;
            for t in 0..dims_hint {
                let singular = found.singular_values.get(t).copied().unwrap_or(0.0);
                let inert = found.inertia.get(t).copied().unwrap_or(0.0);
                let proportion = if total_inertia > 0.0 {
                    inert / total_inertia
                } else {
                    f64::NAN
                };
                if t < shown {
                    cumulative += proportion;
                }
                let shown_value = if t < shown { proportion } else { f64::NAN };
                let shown_cumulative = if t < shown { cumulative } else { f64::NAN };
                inertia.row(row_of_table(
                    data,
                    vec![
                        Cell::Number((t + 1) as f64),
                        cell(singular, &blocked),
                        cell(inert, &blocked),
                        cell(shown_value, &blocked),
                        cell(shown_cumulative, &blocked),
                    ],
                ));
            }
            let kept_rows: Vec<usize> = if found.rows.is_empty() {
                (0..data.row_labels.len()).collect()
            } else {
                found.rows.clone()
            };
            for &idx in &kept_rows {
                let mut row = row_of_table(data, vec![data.row_labels[idx].clone().into()]);
                let mass = found
                    .rows
                    .iter()
                    .position(|&r| r == idx)
                    .map(|p| found.row_masses[p])
                    .unwrap_or(f64::NAN);
                row.push(cell(mass, &blocked));
                for t in 0..dims_hint {
                    let value = found
                        .rows
                        .iter()
                        .position(|&r| r == idx)
                        .and_then(|p| found.row_coordinates.get(p))
                        .and_then(|r| r.get(t))
                        .copied()
                        .unwrap_or(0.0);
                    row.push(cell(value, &blocked));
                }
                rows_table.row(row);
            }
            let kept_cols: Vec<usize> = if found.columns.is_empty() {
                (0..data.col_labels.len()).collect()
            } else {
                found.columns.clone()
            };
            for &idx in &kept_cols {
                let mut row = row_of_table(data, vec![data.col_labels[idx].clone().into()]);
                let mass = found
                    .columns
                    .iter()
                    .position(|&c| c == idx)
                    .map(|p| found.col_masses[p])
                    .unwrap_or(f64::NAN);
                row.push(cell(mass, &blocked));
                for t in 0..dims_hint {
                    let value = found
                        .columns
                        .iter()
                        .position(|&c| c == idx)
                        .and_then(|p| found.col_coordinates.get(p))
                        .and_then(|r| r.get(t))
                        .copied()
                        .unwrap_or(0.0);
                    row.push(cell(value, &blocked));
                }
                cols_table.row(row);
            }
        }
        result.push(inertia.build());
        result.push(rows_table.build());
        result.push(cols_table.build());
        Ok(result)
    }
}

struct MdsMethod;

impl Method for MdsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.dimred.mds",
            "Penskalaan multidimensi",
            "Multidimensional scaling",
        )
        .with_description(
            "Penskalaan multidimensi klasik (metrik) atas kasus sebagai titik dalam \
             ruang Euclidean variabel: nilai eigen jarak yang dipusatkan ganda dan \
             koordinat tiap kasus.",
            "Classical (metric) multidimensional scaling of the cases as points in \
             the variables' Euclidean space: eigenvalues of the double-centred \
             distances and the coordinates of each case.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::integer(
                DIMENSIONS,
                "Jumlah dimensi",
                "Number of dimensions",
                2,
            )
            .with_range(Some(1.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["Classical-scaling eigenvalues and coordinates of eight USArrests cases recomputed with NumPy 2.4.6"],
        )
        .with_reference(torgerson_1952())
        .with_reference(gower_1966())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        let dimensions = request.option_i64(DIMENSIONS).unwrap_or(2);
        if dimensions < 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah dimensi harus sedikitnya satu",
                    "the number of dimensions must be at least one",
                )
                .with_slot(DIMENSIONS),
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
        let wanted = request.option_i64(DIMENSIONS).unwrap_or(2).max(1) as usize;
        let founds: Vec<Scaling> = groups_data
            .iter()
            .map(|data| classical_scaling(&data.refs()))
            .collect();
        let dims_hint = founds.first().map_or(0, |found| {
            let positive = found.coordinates.first().map_or(0, Vec::len);
            wanted.min(positive)
        });
        result.push(cases_table(cx, &groups_data));

        let mut eigenvalues = table(
            "eigenvalues",
            w("Nilai eigen", "Eigenvalues"),
            &scale_lead(cx),
        )
        .column(Column::int("dimension", w("Dimensi", "Dimension")))
        .column(Column::num("eigenvalue", w("Nilai eigen", "Eigenvalue"), 4))
        .column(Column::num(
            "proportion",
            w("Proporsi positif", "Positive proportion"),
            4,
        ));
        let mut coordinates = table(
            "coordinates",
            w("Koordinat kasus", "Case coordinates"),
            &coordinate_lead(cx),
        );
        for t in 0..dims_hint {
            coordinates = coordinates.column(Column::num(
                &format!("dimension{}", t + 1),
                w("Dimensi", "Dimension"),
                4,
            ));
        }

        for (data, found) in groups_data.iter().zip(&founds) {
            cx.check_cancelled()?;
            let positive_dims = found.coordinates.first().map_or(0, Vec::len);
            let blocked = data.blocked(if found.eigenvalues.is_empty() {
                Some(reason_eigen())
            } else if positive_dims == 0 {
                Some(reason_no_distance())
            } else {
                None
            });
            let shown = wanted.min(positive_dims);
            let positive_sum = total(
                found
                    .eigenvalues
                    .iter()
                    .copied()
                    .filter(|value| *value > 0.0),
            );
            if found.eigenvalues.is_empty() {
                for t in 0..data.n.max(1) {
                    eigenvalues.row(row_of(
                        data,
                        vec![
                            Cell::Number((t + 1) as f64),
                            cell(f64::NAN, &blocked),
                            cell(f64::NAN, &blocked),
                        ],
                    ));
                }
            } else {
                for (t, &value) in found.eigenvalues.iter().enumerate() {
                    let proportion = if positive_sum > 0.0 {
                        value / positive_sum
                    } else {
                        f64::NAN
                    };
                    eigenvalues.row(row_of(
                        data,
                        vec![
                            Cell::Number((t + 1) as f64),
                            cell(value, &blocked),
                            cell(proportion, &blocked),
                        ],
                    ));
                }
            }
            for i in 0..data.n {
                let mut row = data.lead.clone();
                row.push(Cell::Number((i + 1) as f64));
                for t in 0..dims_hint {
                    let value = if t < shown {
                        found
                            .coordinates
                            .get(i)
                            .and_then(|r| r.get(t))
                            .copied()
                            .unwrap_or(f64::NAN)
                    } else {
                        0.0
                    };
                    row.push(cell(value, &blocked));
                }
                coordinates.row(row);
            }
        }
        result.push(eigenvalues.build());
        result.push(coordinates.build());
        Ok(result)
    }
}

fn coordinate_lead(cx: &RunCx<'_>) -> Vec<Column> {
    let mut lead = split_columns(&cx.data);
    lead.push(Column::int("case", w("Kasus", "Case")));
    lead
}

struct ParallelAnalysisMethod;

impl Method for ParallelAnalysisMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.dimred.parallel_analysis",
            "Analisis paralel",
            "Parallel analysis",
        )
        .with_description(
            "Analisis paralel Horn untuk jumlah faktor: nilai eigen korelasi data di \
             samping rata-rata dan batas persentil nilai eigen dari data normal \
             independen hasil simulasi berukuran sama.",
            "Horn's parallel analysis for the number of factors: data correlation \
             eigenvalues beside the mean and percentile limit of eigenvalues from \
             simulated independent-normal data of the same size.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::integer(
                REPLICATES,
                "Replikasi simulasi",
                "Simulation replicates",
                DEFAULT_REPLICATES,
            )
            .with_range(Some(1.0), Some(MAX_REPLICATES as f64)),
        )
        .with_option(
            stat_contract::OptionSpec::float(
                PERCENTILE,
                "Persentil batas acak",
                "Random-limit percentile",
                95.0,
            )
            .with_range(Some(1.0), Some(99.999)),
        )
        .with_verification(
            VerificationLevel::PropertyOnly,
            &["Seeded simulation: reference eigenvalues concentrate near 1 with the Marchenko-Pastur spread; data eigenvalues match the PCA correlation eigenvalues"],
        )
        .with_reference(horn_1965())
        .with_reference(buja_1992())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        let replicates = request.option_i64(REPLICATES).unwrap_or(DEFAULT_REPLICATES);
        if !(1..=MAX_REPLICATES).contains(&replicates) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah replikasi harus antara satu dan batas maksimum",
                    "the number of replicates must be between one and the maximum",
                )
                .with_slot(REPLICATES),
            );
        }
        let percent = request.option_f64(PERCENTILE).unwrap_or(95.0);
        if percent <= 0.0 || percent >= 100.0 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "persentil harus antara nol dan seratus",
                    "the percentile must be between zero and one hundred",
                )
                .with_slot(PERCENTILE),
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
        let replicates = request
            .option_i64(REPLICATES)
            .unwrap_or(DEFAULT_REPLICATES)
            .clamp(1, MAX_REPLICATES) as usize;
        let percent = request.option_f64(PERCENTILE).unwrap_or(95.0);
        result.push(cases_table(cx, &groups_data));

        let limit_label = Words::new(
            format!("batas acak {percent}%"),
            format!("random limit {percent}%"),
        );
        let mut eigenvalues = table(
            "eigenvalues",
            w(
                "Nilai eigen dan acuan paralel",
                "Eigenvalues and parallel reference",
            ),
            &scale_lead(cx),
        )
        .column(Column::int("component", w("Komponen", "Component")))
        .column(Column::num("eigenvalue", w("Nilai eigen", "Eigenvalue"), 4))
        .column(Column::num(
            "random_mean",
            w("Rata-rata acak", "Random mean"),
            4,
        ))
        .column(Column::num("random_limit", limit_label, 4))
        .column(Column::num("difference", w("Selisih", "Difference"), 4));

        for (index, data) in groups_data.iter().enumerate() {
            cx.check_cancelled()?;
            let k = data.count();
            let found = principal_components(&data.refs(), true);
            let blocked = data.blocked(if found.eigenvalues.is_empty() {
                Some(if data.constant {
                    reason_constant()
                } else {
                    reason_eigen()
                })
            } else {
                None
            });
            let (means, limits) = if data.n >= 2 && !found.eigenvalues.is_empty() && !data.weighted
            {
                let streams = Streams::new(cx.rng_seed).for_step(index as u64);
                let observe = |finished: usize| {
                    if finished.is_multiple_of(10) {
                        cx.monitor()
                            .progress((100 * finished / replicates) as u8, "parallel analysis");
                    }
                    !cx.monitor().is_cancelled()
                };
                let simulated = replicate(replicates, &streams, &observe, |_, random| {
                    simulated_eigenvalues(data.n, k, random)
                })
                .map_err(|_| EngineError::cancelled())?;
                let mut means = Vec::new();
                let mut limits = Vec::new();
                for t in 0..k {
                    let values: Vec<f64> = simulated
                        .iter()
                        .filter_map(|rep| rep.get(t).copied().filter(|v| v.is_finite()))
                        .collect();
                    if values.is_empty() {
                        means.push(f64::NAN);
                        limits.push(f64::NAN);
                    } else {
                        means.push(total(values.iter().copied()) / values.len() as f64);
                        limits.push(percentile(&values, percent));
                    }
                }
                (means, limits)
            } else {
                (vec![f64::NAN; k], vec![f64::NAN; k])
            };
            let blocked_random = data.blocked(if found.eigenvalues.is_empty() {
                Some(if data.constant {
                    reason_constant()
                } else {
                    reason_eigen()
                })
            } else if limits.iter().all(|v| v.is_nan()) {
                Some(reason_eigen())
            } else {
                None
            });
            for t in 0..k {
                let value = found.eigenvalues.get(t).copied().unwrap_or(f64::NAN);
                let mean = means.get(t).copied().unwrap_or(f64::NAN);
                let limit = limits.get(t).copied().unwrap_or(f64::NAN);
                eigenvalues.row(row_of(
                    data,
                    vec![
                        Cell::Number((t + 1) as f64),
                        cell(value, &blocked),
                        cell(mean, &blocked_random),
                        cell(limit, &blocked_random),
                        cell(value - limit, &blocked),
                    ],
                ));
            }
        }
        result.push(eigenvalues.build());
        Ok(result)
    }
}
