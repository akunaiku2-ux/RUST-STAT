//! `general.cluster`: k-means partitioning and agglomerative hierarchical
//! clustering. Specification: `docs/literature/cluster.md`.

mod coefficients;

pub use coefficients::{Distance, Hier, Kmeans, Linkage, Merge, hierarchical, kmeans};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{
    Values, check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, variable, w,
};

const VARIABLES: &str = "variables";
const CLUSTERS: &str = "clusters";
const STANDARDIZE: &str = "standardize";
const LINKAGE: &str = "linkage";
const DISTANCE: &str = "distance";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(KmeansMethod);
    registry.register(HierarchicalMethod);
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

fn hartigan_wong_1979() -> Reference {
    reference(
        "hartigan_wong_1979",
        "Hartigan, J. A., & Wong, M. A. (1979). Algorithm AS 136: A k-means clustering \
         algorithm. Applied Statistics, 28, 100-108.",
        "10.2307/2346830",
        "Tujuan jumlah kuadrat dalam klaster k-means dan algoritma alternatifnya.",
        "The within-cluster sum-of-squares objective of k-means and its algorithm.",
    )
}

fn lloyd_1982() -> Reference {
    reference(
        "lloyd_1982",
        "Lloyd, S. P. (1982). Least squares quantization in PCM. IEEE Transactions on \
         Information Theory, 28, 129-137.",
        "10.1109/TIT.1982.1056489",
        "Iterasi penugasan-terpusat yang dipakai hitungan ini.",
        "The assignment-centre iteration this computation runs.",
    )
}

fn ward_1963() -> Reference {
    reference(
        "ward_1963",
        "Ward, J. H. (1963). Hierarchical grouping to optimize an objective function. \
         Journal of the American Statistical Association, 58, 236-244.",
        "10.1080/01621459.1963.10500845",
        "Kriteria variansi minimum untuk penggabungan hierarkis.",
        "The minimum-variance criterion for hierarchical merging.",
    )
}

fn lance_williams_1967() -> Reference {
    reference(
        "lance_williams_1967",
        "Lance, G. N., & Williams, W. T. (1967). A general theory of classificatory \
         sorting strategies: II. Clustering systems. The Computer Journal, 10, 271-277.",
        "10.1093/comjnl/10.3.271",
        "Rumus pembaruan dissimilaritas Lance-Williams.",
        "The Lance-Williams dissimilarity update formula.",
    )
}

fn murtagh_legendre_2014() -> Reference {
    reference(
        "murtagh_legendre_2014",
        "Murtagh, F., & Legendre, P. (2014). Ward's hierarchical agglomerative clustering \
         method: Which algorithms implement Ward's criterion? Journal of Classification, \
         31, 274-295.",
        "10.1007/s00357-014-9161-z",
        "Varian ward.D2 yang mengimplementasikan kriteria Ward 1963.",
        "The ward.D2 variant that implements Ward's 1963 criterion.",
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

fn reason_no_cases() -> Words {
    w("tidak ada kasus lengkap", "there are no complete cases")
}

fn reason_constant() -> Words {
    w(
        "sebuah variabel konstan; standardisasi tidak dapat dihitung",
        "a variable is constant; it cannot be standardized",
    )
}

fn reason_clusters() -> Words {
    w(
        "jumlah klaster melebihi jumlah kasus lengkap",
        "the number of clusters exceeds the number of complete cases",
    )
}

fn reason_no_solution() -> Words {
    w(
        "solusi klaster tidak tersedia",
        "no clustering solution is available",
    )
}

/// The requested variables in one split group, on their complete cases.
struct CaseData {
    lead: Vec<Cell>,
    labels: Vec<Words>,
    names: Vec<String>,
    columns: Vec<Vec<f64>>,
    n: usize,
    missing: f64,
    weighted: bool,
    constant: bool,
}

impl CaseData {
    fn refs(&self) -> Vec<&[f64]> {
        self.columns.iter().map(Vec::as_slice).collect()
    }

    fn count(&self) -> usize {
        self.labels.len()
    }

    /// Why a clustering does not exist, weighted cases first.
    fn blocked(&self, undefined: Option<Words>) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.n == 0 {
            Some(reason_no_cases())
        } else {
            undefined
        }
    }
}

fn build_cases(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<CaseData>, EngineError> {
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
        let constant = is_constant(&columns);
        found.push(CaseData {
            lead: split_cells(&group.split),
            labels,
            names: names.to_vec(),
            columns,
            n: complete_count,
            missing: (complete.len() - complete_count) as f64,
            weighted,
            constant,
        });
    }
    Ok(found)
}

/// Whether any column has a zero sample variance (needs at least two cases).
fn is_constant(columns: &[Vec<f64>]) -> bool {
    columns.iter().any(|column| {
        let n = column.len();
        if n < 2 {
            return false;
        }
        let mean: f64 = column.iter().sum::<f64>() / n as f64;
        column.iter().all(|&value| value == mean)
    })
}

fn scale_lead(cx: &RunCx<'_>) -> Vec<Column> {
    split_columns(&cx.data)
}

fn row_of(data: &CaseData, cells: Vec<Cell>) -> Vec<Cell> {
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

fn cases_table(cx: &RunCx<'_>, groups_data: &[CaseData]) -> Table {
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
    if names.is_empty() {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya satu variabel",
                "at least one variable is needed",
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

fn clusters_option(request: &MethodRequest, default: i64) -> usize {
    request.option_i64(CLUSTERS).unwrap_or(default).max(0) as usize
}

fn standardize_option(request: &MethodRequest) -> bool {
    request.option_bool(STANDARDIZE).unwrap_or(false)
}

struct KmeansMethod;

impl Method for KmeansMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.cluster.kmeans",
            "Klaster k-means",
            "K-means clustering",
        )
        .with_description(
            "Partisi k-means sejumlah kasus ke dalam klaster dengan jumlah yang \
             ditentukan: pusat, ukuran, jumlah kuadrat dalam klaster, dan penugasan \
             pada kasus lengkap.",
            "K-means partition of cases into a chosen number of clusters: centres, \
             sizes, within-cluster sums of squares, and assignments on complete cases.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::integer(CLUSTERS, "Jumlah klaster", "Number of clusters", 2)
                .with_range(Some(1.0), None),
        )
        .with_option(stat_contract::OptionSpec::boolean(
            STANDARDIZE,
            "Standardisasi variabel",
            "Standardize variables",
            false,
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "R kmeans(scale(USArrests), centers = 4, nstart = 25) with seed 123 as \
                 printed by Datanovia: sizes 16, 13, 8, 13 and the printed centres in \
                 docs/literature/cluster.md",
            ],
        )
        .with_reference(hartigan_wong_1979())
        .with_reference(lloyd_1982())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        if request.option_i64(CLUSTERS).unwrap_or(2) < 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah klaster harus sedikitnya satu",
                    "the number of clusters must be at least one",
                )
                .with_slot(CLUSTERS),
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
        let groups_data = build_cases(cx, &mut result, request)?;
        let wanted = clusters_option(request, 2);
        let standardize = standardize_option(request);
        result.push(cases_table(cx, &groups_data));

        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("clusters", w("Klaster", "Clusters")))
            .column(Column::num(
                "totss",
                w("Jumlah kuadrat total", "Total sum of squares"),
                4,
            ))
            .column(Column::num(
                "tot_withinss",
                w(
                    "Jumlah kuadrat dalam klaster",
                    "Within-cluster sum of squares",
                ),
                4,
            ))
            .column(Column::num(
                "between_ss",
                w(
                    "Jumlah kuadrat antar klaster",
                    "Between-cluster sum of squares",
                ),
                4,
            ))
            .column(Column::int("iterations", w("Iterasi", "Iterations")));

        let mut centers = table(
            "centers",
            w("Pusat klaster", "Cluster centres"),
            &scale_lead(cx),
        )
        .column(Column::int("cluster", w("Klaster", "Cluster")))
        .column(Column::int("size", w("Ukuran", "Size")))
        .column(Column::num(
            "withinss",
            w("Jumlah kuadrat dalam", "Within sum of squares"),
            4,
        ));
        if let Some(first) = groups_data.first() {
            for (name, label) in first.names.iter().zip(&first.labels) {
                centers = centers.column(Column::num(name, label.clone(), 4));
            }
        }

        let mut assignments = table(
            "assignments",
            w("Penugasan", "Assignments"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::int("cluster", w("Klaster", "Cluster")));

        for data in &groups_data {
            cx.check_cancelled()?;
            let found = if data.n >= 1 {
                kmeans(&data.refs(), wanted, standardize)
            } else {
                Kmeans {
                    centers: Vec::new(),
                    assignments: Vec::new(),
                    sizes: Vec::new(),
                    withinss: Vec::new(),
                    tot_withinss: f64::NAN,
                    totss: f64::NAN,
                    iterations: 0,
                }
            };
            let available = !found.centers.is_empty();
            let blocked = data.blocked(if available {
                None
            } else if standardize && data.constant && data.n >= 2 {
                Some(reason_constant())
            } else if wanted > data.n {
                Some(reason_clusters())
            } else {
                Some(reason_no_solution())
            });
            summary.row(row_of(
                data,
                vec![
                    Cell::Number(wanted as f64),
                    cell(found.totss, &blocked),
                    cell(found.tot_withinss, &blocked),
                    cell(found.totss - found.tot_withinss, &blocked),
                    cell(found.iterations as f64, &blocked),
                ],
            ));
            let rows = if available {
                found.centers.len()
            } else {
                wanted
            };
            for j in 0..rows {
                let mut row = data.lead.clone();
                row.push(Cell::Number((j + 1) as f64));
                row.push(cell(
                    found.sizes.get(j).copied().unwrap_or(0) as f64,
                    &blocked,
                ));
                row.push(cell(
                    found.withinss.get(j).copied().unwrap_or(f64::NAN),
                    &blocked,
                ));
                for v in 0..data.count() {
                    row.push(cell(
                        found
                            .centers
                            .get(j)
                            .and_then(|centre| centre.get(v))
                            .copied()
                            .unwrap_or(f64::NAN),
                        &blocked,
                    ));
                }
                centers.row(row);
            }
            for case in 0..data.n {
                let value = found
                    .assignments
                    .get(case)
                    .map_or(f64::NAN, |&c| (c + 1) as f64);
                assignments.row(row_of(
                    data,
                    vec![Cell::Number((case + 1) as f64), cell(value, &blocked)],
                ));
            }
        }
        result.push(summary.build());
        result.push(centers.build());
        result.push(assignments.build());
        Ok(result)
    }
}

struct HierarchicalMethod;

impl Method for HierarchicalMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.cluster.hierarchical",
            "Klaster hierarkis",
            "Hierarchical clustering",
        )
        .with_description(
            "Penggabungan hierarkis aglomeratif kasus lengkap dengan tautan dan \
             jarak yang dipilih: urutan gabungan, tinggi, dan potongan dendrogram \
             menjadi sejumlah klaster.",
            "Agglomerative hierarchical merging of complete cases under a chosen \
             linkage and distance: merge sequence, heights, and a dendrogram cut \
             into a chosen number of clusters.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(stat_contract::OptionSpec::choice(
            LINKAGE,
            "Tautan",
            "Linkage",
            &["ward", "complete", "single", "average"],
            "ward",
        ))
        .with_option(stat_contract::OptionSpec::choice(
            DISTANCE,
            "Jarak",
            "Distance",
            &["euclidean", "manhattan"],
            "euclidean",
        ))
        .with_option(
            stat_contract::OptionSpec::integer(CLUSTERS, "Jumlah klaster", "Number of clusters", 2)
                .with_range(Some(1.0), None),
        )
        .with_option(stat_contract::OptionSpec::boolean(
            STANDARDIZE,
            "Standardisasi variabel",
            "Standardize variables",
            false,
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Six-point Ward example computed by hand: merge heights 1, 1, \
                 2.3804761428476167, 2.3804761428476167, 11.547005383792516; see \
                 docs/literature/cluster.md",
            ],
        )
        .with_reference(ward_1963())
        .with_reference(lance_williams_1967())
        .with_reference(murtagh_legendre_2014())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        if request.option_i64(CLUSTERS).unwrap_or(2) < 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah klaster harus sedikitnya satu",
                    "the number of clusters must be at least one",
                )
                .with_slot(CLUSTERS),
            );
        }
        if request.option_str(LINKAGE) == Some("ward")
            && request.option_str(DISTANCE) == Some("manhattan")
        {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "tautan Ward memerlukan jarak Euclidean",
                    "Ward linkage requires Euclidean distance",
                )
                .with_slot(LINKAGE),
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
        let groups_data = build_cases(cx, &mut result, request)?;
        let linkage = match request.option_str(LINKAGE) {
            Some("complete") => Linkage::Complete,
            Some("single") => Linkage::Single,
            Some("average") => Linkage::Average,
            _ => Linkage::Ward,
        };
        let distance = if request.option_str(DISTANCE) == Some("manhattan") {
            Distance::Manhattan
        } else {
            Distance::Euclidean
        };
        let wanted = clusters_option(request, 2);
        let standardize = standardize_option(request);
        result.push(cases_table(cx, &groups_data));

        let mut merges = table("merges", w("Gabungan", "Merges"), &scale_lead(cx))
            .column(Column::int("step", w("Langkah", "Step")))
            .column(Column::int("left", w("Kiri", "Left")))
            .column(Column::int("right", w("Kanan", "Right")))
            .column(Column::num("height", w("Tinggi", "Height"), 4))
            .column(Column::int("size", w("Ukuran", "Size")));

        let mut assignments = table(
            "assignments",
            w("Penugasan", "Assignments"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::int("cluster", w("Klaster", "Cluster")));

        for data in &groups_data {
            cx.check_cancelled()?;
            let found = if data.n >= 2 {
                hierarchical(&data.refs(), linkage, distance, standardize, wanted)
            } else {
                Hier {
                    merges: Vec::new(),
                    assignments: Vec::new(),
                }
            };
            let merges_available = !found.merges.is_empty();
            let blocked_merges = data.blocked(if merges_available {
                None
            } else if data.n < 2 {
                Some(reason_few())
            } else if standardize && data.constant {
                Some(reason_constant())
            } else {
                Some(reason_no_solution())
            });
            let step_count = data.n.saturating_sub(1);
            for step in 0..step_count {
                let merge = found.merges.get(step);
                merges.row(row_of(
                    data,
                    vec![
                        Cell::Number((step + 1) as f64),
                        cell(merge.map_or(f64::NAN, |m| m.left as f64), &blocked_merges),
                        cell(merge.map_or(f64::NAN, |m| m.right as f64), &blocked_merges),
                        cell(merge.map_or(f64::NAN, |m| m.height), &blocked_merges),
                        cell(merge.map_or(f64::NAN, |m| m.size as f64), &blocked_merges),
                    ],
                ));
            }
            let blocked_assignments = data.blocked(if !found.assignments.is_empty() {
                None
            } else if data.n < 2 {
                Some(reason_few())
            } else if wanted > data.n {
                Some(reason_clusters())
            } else if standardize && data.constant {
                Some(reason_constant())
            } else {
                Some(reason_no_solution())
            });
            for case in 0..data.n {
                let value = found
                    .assignments
                    .get(case)
                    .map_or(f64::NAN, |&c| (c + 1) as f64);
                assignments.row(row_of(
                    data,
                    vec![
                        Cell::Number((case + 1) as f64),
                        cell(value, &blocked_assignments),
                    ],
                ));
            }
        }
        result.push(merges.build());
        result.push(assignments.build());
        Ok(result)
    }
}
