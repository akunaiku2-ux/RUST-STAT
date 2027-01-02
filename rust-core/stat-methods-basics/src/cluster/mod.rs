//! `general.cluster`: k-means partitioning, agglomerative hierarchical
//! clustering, Gaussian mixtures, DBSCAN, PAM medoids, and silhouette
//! validation. Specification: `docs/literature/cluster.md`.

mod coefficients;

pub use coefficients::{
    Covariance, Dbscan, Distance, Gmm, Hier, Kmeans, Linkage, Merge, Pam, Silhouette, dbscan, gmm,
    hierarchical, kmeans, kmedoids_pam, silhouette,
};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{
    Values, check_numeric, groups, level_name, numeric_slot, result_of, split_cells,
    split_columns, unknown, variable, w,
};

const VARIABLES: &str = "variables";
const CLUSTERS: &str = "clusters";
const STANDARDIZE: &str = "standardize";
const LINKAGE: &str = "linkage";
const DISTANCE: &str = "distance";
const COVARIANCE: &str = "covariance";
const EPSILON: &str = "epsilon";
const MIN_POINTS: &str = "min_points";
const PARTITION: &str = "partition";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(KmeansMethod);
    registry.register(HierarchicalMethod);
    registry.register(GmmMethod);
    registry.register(DbscanMethod);
    registry.register(KmedoidsPamMethod);
    registry.register(SilhouetteMethod);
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
        "Bentuk ward.D2 yang mengimplementasikan kriteria Ward 1963.",
        "The ward.D2 variant that implements Ward's 1963 criterion.",
    )
}

fn dempster_1977() -> Reference {
    reference(
        "dempster_1977",
        "Dempster, A. P., Laird, N. M., & Rubin, D. B. (1977). Maximum likelihood from \
         incomplete data via the EM algorithm. Journal of the Royal Statistical Society: \
         Series B (Methodological), 39, 1-22.",
        "10.1111/j.2517-6161.1977.tb01600.x",
        "Algoritma EM untuk memaksimalkan likelihood campuran Gaussian.",
        "The EM algorithm maximising the Gaussian-mixture likelihood.",
    )
}

fn ester_1996() -> Reference {
    Reference::new(
        "ester_1996",
        "Ester, M., Kriegel, H.-P., Sander, J., & Xu, X. (1996). A density-based algorithm \
         for discovering clusters in large spatial databases with noise. In Proceedings of \
         the 2nd International Conference on Knowledge Discovery and Data Mining (pp. \
         226-231). ACM.",
        "Definisi DBSCAN: titik inti, keterjangkauan densitas, dan derau.",
        "The DBSCAN definition: core points, density reachability, and noise.",
    )
    .verified()
}

fn park_jun_2009() -> Reference {
    reference(
        "park_jun_2009",
        "Park, H.-S., & Jun, C. H. (2009). A simple and fast algorithm for K-medoids \
         clustering. Expert Systems with Applications, 36, 3336-3341.",
        "10.1016/j.eswa.2008.01.039",
        "Medoid sebagai pusat klaster dan pertukaran BUILD/SWAP pada PAM.",
        "Medoids as cluster centres and the BUILD/SWAP exchanges of PAM.",
    )
}

fn rousseeuw_1987() -> Reference {
    reference(
        "rousseeuw_1987",
        "Rousseeuw, P. J. (1987). Silhouettes: A graphical aid to the interpretation and \
         validation of cluster analysis. Journal of Computational and Applied Mathematics, \
         20, 53-65.",
        "10.1016/0377-0427(87)90125-7",
        "Lebar siluet dan rata-ratanya sebagai ukuran validasi partisi.",
        "Silhouette widths and their average as a partition validation measure.",
    )
}

fn reason_one_cluster() -> Words {
    w(
        "partisi hanya memiliki satu kelompok",
        "the partition has only one cluster",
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
    partition: Vec<usize>,
    partition_names: Vec<Words>,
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
    partition: Option<&str>,
) -> Result<Vec<CaseData>, EngineError> {
    let groups = groups(cx, result);
    let names = request.role(VARIABLES);
    let mut found = Vec::new();
    for (index, group) in groups.iter().enumerate() {
        cx.progress((70 * index / groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let mut complete = group.complete(names)?;
        let mut partition_names: Vec<Words> = Vec::new();
        let mut partition_codes: Vec<usize> = Vec::new();
        if let Some(partition_name) = partition {
            let column = group
                .data
                .column(partition_name)
                .ok_or_else(|| unknown(partition_name))?;
            let part = column.categorical();
            partition_names = part.levels.iter().map(level_name).collect();
            for (row, code) in part.codes.iter().enumerate() {
                complete[row] &= code.is_some();
            }
            for (row, code) in part.codes.iter().enumerate() {
                if group.weight(row) != 0.0 && complete[row] {
                    if let Some(code) = code {
                        partition_codes.push(*code);
                    }
                }
            }
        }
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
            partition: partition_codes,
            partition_names,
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
        let groups_data = build_cases(cx, &mut result, request, None)?;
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
        let groups_data = build_cases(cx, &mut result, request, None)?;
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

fn distance_option(request: &MethodRequest) -> Distance {
    if request.option_str(DISTANCE) == Some("manhattan") {
        Distance::Manhattan
    } else {
        Distance::Euclidean
    }
}

struct GmmMethod;

impl Method for GmmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.cluster.gmm",
            "Campuran Gaussian",
            "Gaussian mixture",
        )
        .with_description(
            "Model campuran Gaussian pada kasus lengkap yang dipasang dengan EM: \
             bobot, mean, log-likelihood, BIC, dan penugasan probabilistik.",
            "Gaussian mixture model on complete cases fitted by EM: weights, means, \
             log-likelihood, BIC, and probabilistic assignments.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::integer(CLUSTERS, "Jumlah komponen", "Number of components", 2)
                .with_range(Some(1.0), None),
        )
        .with_option(stat_contract::OptionSpec::boolean(
            STANDARDIZE,
            "Standardisasi variabel",
            "Standardize variables",
            false,
        ))
        .with_option(stat_contract::OptionSpec::choice(
            COVARIANCE,
            "Kovarians",
            "Covariance",
            &["full", "diagonal", "spherical"],
            "full",
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Two separated four-point squares recover means (0.5, 0.5) and (10.5, 10.5) \
                 with weights 0.5; see docs/literature/cluster.md",
            ],
        )
        .with_reference(dempster_1977())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        if request.option_i64(CLUSTERS).unwrap_or(2) < 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "jumlah komponen harus sedikitnya satu",
                    "the number of components must be at least one",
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
        let groups_data = build_cases(cx, &mut result, request, None)?;
        let wanted = clusters_option(request, 2);
        let standardize = standardize_option(request);
        let kind = match request.option_str(COVARIANCE) {
            Some("diagonal") => Covariance::Diagonal,
            Some("spherical") => Covariance::Spherical,
            _ => Covariance::Full,
        };
        result.push(cases_table(cx, &groups_data));

        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("clusters", w("Komponen", "Components")))
            .column(Column::num(
                "log_likelihood",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::num("bic", w("BIC", "BIC"), 4))
            .column(Column::num("aic", w("AIC", "AIC"), 4))
            .column(Column::int("iterations", w("Iterasi", "Iterations")))
            .column(Column::text("converged", w("Konvergen", "Converged")));

        let mut components = table(
            "components",
            w("Komponen", "Components"),
            &scale_lead(cx),
        )
        .column(Column::int("cluster", w("Komponen", "Component")))
        .column(Column::num("weight", w("Bobot", "Weight"), 4))
        .column(Column::int("size", w("Ukuran", "Size")));

        let mut means = table("means", w("Mean komponen", "Component means"), &scale_lead(cx))
            .column(Column::int("cluster", w("Komponen", "Component")));
        if let Some(first) = groups_data.first() {
            for (name, label) in first.names.iter().zip(&first.labels) {
                means = means.column(Column::num(name, label.clone(), 4));
            }
        }

        let mut assignments = table(
            "assignments",
            w("Penugasan", "Assignments"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::int("cluster", w("Komponen", "Component")))
        .column(Column::num(
            "probability",
            w("Probabilitas", "Probability"),
            4,
        ));

        for data in &groups_data {
            cx.check_cancelled()?;
            let found = if data.n >= 1 {
                gmm(&data.refs(), wanted, standardize, kind)
            } else {
                Gmm::empty()
            };
            let available = !found.means.is_empty();
            let blocked = data.blocked(if available {
                None
            } else if standardize && data.constant && data.n >= 2 {
                Some(reason_constant())
            } else if wanted > data.n {
                Some(reason_clusters())
            } else {
                Some(reason_no_solution())
            });
            let converged = match &blocked {
                Some(reason) => Cell::Undefined(reason.clone()),
                None if found.converged => Cell::Words(w("Ya", "Yes")),
                None => Cell::Words(w("Tidak", "No")),
            };
            summary.row(row_of(
                data,
                vec![
                    Cell::Number(wanted as f64),
                    cell(found.log_likelihood, &blocked),
                    cell(found.bic, &blocked),
                    cell(found.aic, &blocked),
                    cell(found.iterations as f64, &blocked),
                    converged,
                ],
            ));
            let rows = if available {
                found.means.len()
            } else {
                wanted
            };
            let mut sizes = vec![0usize; rows];
            for &assignment in &found.assignments {
                if assignment < rows {
                    sizes[assignment] += 1;
                }
            }
            for j in 0..rows {
                components.row(row_of(
                    data,
                    vec![
                        Cell::Number((j + 1) as f64),
                        cell(
                            found.weights.get(j).copied().unwrap_or(f64::NAN),
                            &blocked,
                        ),
                        cell(sizes.get(j).copied().unwrap_or(0) as f64, &blocked),
                    ],
                ));
                let mut mean_row = data.lead.clone();
                mean_row.push(Cell::Number((j + 1) as f64));
                for v in 0..data.count() {
                    mean_row.push(cell(
                        found
                            .means
                            .get(j)
                            .and_then(|mean| mean.get(v))
                            .copied()
                            .unwrap_or(f64::NAN),
                        &blocked,
                    ));
                }
                means.row(mean_row);
            }
            for case in 0..data.n {
                let cluster = found
                    .assignments
                    .get(case)
                    .map_or(f64::NAN, |&c| (c + 1) as f64);
                let probability = found.probabilities.get(case).copied().unwrap_or(f64::NAN);
                assignments.row(row_of(
                    data,
                    vec![
                        Cell::Number((case + 1) as f64),
                        cell(cluster, &blocked),
                        cell(probability, &blocked),
                    ],
                ));
            }
        }
        result.push(summary.build());
        result.push(components.build());
        result.push(means.build());
        result.push(assignments.build());
        Ok(result)
    }
}

struct DbscanMethod;

impl Method for DbscanMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.cluster.dbscan",
            "Klaster DBSCAN",
            "DBSCAN clustering",
        )
        .with_description(
            "Klaster berbasis densitas DBSCAN pada kasus lengkap: titik inti, \
             klaster, dan derau untuk radius dan minimum titik yang dipilih.",
            "Density-based DBSCAN clustering on complete cases: core points, clusters, \
             and noise for a chosen radius and minimum point count.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::float(EPSILON, "Radius (epsilon)", "Radius (epsilon)", 1.0)
                .with_range(Some(0.0), None),
        )
        .with_option(
            stat_contract::OptionSpec::integer(
                MIN_POINTS,
                "Minimum titik",
                "Minimum points",
                5,
            )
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
                "Six-point fixture plus a far outlier at eps = 2.6, min_points = 2: \
                 clusters {1,2,3} and {4,5,6}, case 7 noise, matching scikit-learn DBSCAN; \
                 see docs/literature/cluster.md",
            ],
        )
        .with_reference(ester_1996())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        if let Some(epsilon) = request.option_f64(EPSILON) {
            if !epsilon.is_finite() || epsilon <= 0.0 {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        "radius epsilon harus positif",
                        "the radius epsilon must be positive",
                    )
                    .with_slot(EPSILON),
                );
            }
        }
        if request.option_i64(MIN_POINTS).unwrap_or(5) < 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "minimum titik harus sedikitnya satu",
                    "the minimum number of points must be at least one",
                )
                .with_slot(MIN_POINTS),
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
        let groups_data = build_cases(cx, &mut result, request, None)?;
        let epsilon = request.option_f64(EPSILON).unwrap_or(1.0);
        let min_points = request.option_i64(MIN_POINTS).unwrap_or(5).max(0) as usize;
        let standardize = standardize_option(request);
        result.push(cases_table(cx, &groups_data));

        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("clusters", w("Klaster", "Clusters")))
            .column(Column::int("noise", w("Derau", "Noise")))
            .column(Column::int("core", w("Titik inti", "Core points")));

        let mut assignments = table(
            "assignments",
            w("Penugasan", "Assignments"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::int("cluster", w("Klaster", "Cluster")))
        .column(Column::text("kind", w("Jenis", "Kind")));

        for data in &groups_data {
            cx.check_cancelled()?;
            let found = if data.n >= 1 {
                dbscan(&data.refs(), epsilon, min_points, standardize)
            } else {
                Dbscan::empty()
            };
            let available = !found.assignments.is_empty();
            let blocked = data.blocked(if available {
                None
            } else if standardize && data.constant && data.n >= 2 {
                Some(reason_constant())
            } else {
                Some(reason_no_solution())
            });
            summary.row(row_of(
                data,
                vec![
                    cell(found.clusters as f64, &blocked),
                    cell(found.noise as f64, &blocked),
                    cell(found.core_count as f64, &blocked),
                ],
            ));
            for case in 0..data.n {
                let label = found.assignments.get(case).copied().unwrap_or(-1);
                let cluster = cell((label + 1) as f64, &blocked);
                let kind_cell = match &blocked {
                    Some(reason) => Cell::Undefined(reason.clone()),
                    None if found.core.get(case).copied().unwrap_or(false) => {
                        Cell::Words(w("Inti", "Core"))
                    }
                    None if label < 0 => Cell::Words(w("Derau", "Noise")),
                    None => Cell::Words(w("Pinggiran", "Border")),
                };
                assignments.row(row_of(
                    data,
                    vec![
                        Cell::Number((case + 1) as f64),
                        cluster,
                        kind_cell,
                    ],
                ));
            }
        }
        result.push(summary.build());
        result.push(assignments.build());
        Ok(result)
    }
}

struct KmedoidsPamMethod;

impl Method for KmedoidsPamMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.cluster.kmedoids_pam",
            "Medoid-k PAM",
            "PAM k-medoids",
        )
        .with_description(
            "Klaster medoid-k PAM pada kasus lengkap: medoid, ukuran, \
             dissimilaritas total, dan penugasan dengan jarak yang dipilih.",
            "PAM k-medoids clustering on complete cases: medoids, sizes, total \
             dissimilarity, and assignments under a chosen distance.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_option(
            stat_contract::OptionSpec::integer(CLUSTERS, "Jumlah klaster", "Number of clusters", 2)
                .with_range(Some(1.0), None),
        )
        .with_option(stat_contract::OptionSpec::choice(
            DISTANCE,
            "Jarak",
            "Distance",
            &["euclidean", "manhattan"],
            "euclidean",
        ))
        .with_option(stat_contract::OptionSpec::boolean(
            STANDARDIZE,
            "Standardisasi variabel",
            "Standardize variables",
            false,
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "One-dimensional fixture 1, 2, 3, 10, 11, 12 with k = 2: medoids at cases 2 \
                 and 5 with total dissimilarity 4; see docs/literature/cluster.md",
            ],
        )
        .with_reference(park_jun_2009())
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
        let groups_data = build_cases(cx, &mut result, request, None)?;
        let wanted = clusters_option(request, 2);
        let distance = distance_option(request);
        let standardize = standardize_option(request);
        result.push(cases_table(cx, &groups_data));

        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("clusters", w("Klaster", "Clusters")))
            .column(Column::num(
                "total",
                w("Dissimilaritas total", "Total dissimilarity"),
                4,
            ))
            .column(Column::int("swaps", w("Pertukaran", "Swaps")));

        let mut medoids = table("medoids", w("Medoid", "Medoids"), &scale_lead(cx))
            .column(Column::int("cluster", w("Klaster", "Cluster")))
            .column(Column::int("case", w("Kasus", "Case")))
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
            let found = if data.n >= 1 {
                kmedoids_pam(&data.refs(), wanted, distance, standardize)
            } else {
                Pam::empty()
            };
            let available = !found.medoids.is_empty();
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
                    cell(found.total, &blocked),
                    cell(found.swaps as f64, &blocked),
                ],
            ));
            let rows = if available {
                found.medoids.len()
            } else {
                wanted
            };
            for j in 0..rows {
                medoids.row(row_of(
                    data,
                    vec![
                        Cell::Number((j + 1) as f64),
                        cell(
                            found
                                .medoids
                                .get(j)
                                .map_or(f64::NAN, |&case| (case + 1) as f64),
                            &blocked,
                        ),
                        cell(
                            found.sizes.get(j).copied().unwrap_or(0) as f64,
                            &blocked,
                        ),
                    ],
                ));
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
        result.push(medoids.build());
        result.push(assignments.build());
        Ok(result)
    }
}

/// Distinct partition labels present among the complete cases, ascending.
fn present_labels(data: &CaseData) -> Vec<usize> {
    let mut labels = data.partition.clone();
    labels.sort_unstable();
    labels.dedup();
    labels
}

struct SilhouetteMethod;

impl Method for SilhouetteMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.cluster.silhouette_validation",
            "Validasi siluet",
            "Silhouette validation",
        )
        .with_description(
            "Lebar siluet partisi yang diberikan pada kasus lengkap: rata-rata \
             per kelompok, rata-rata keseluruhan, dan nilai tiap kasus.",
            "Silhouette widths of a given partition on complete cases: per-cluster \
             means, the overall mean, and per-case values.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_slot(crate::crosstabs::slot(
            PARTITION,
            "Partisi",
            "Partition",
        ))
        .with_option(stat_contract::OptionSpec::choice(
            DISTANCE,
            "Jarak",
            "Distance",
            &["euclidean", "manhattan"],
            "euclidean",
        ))
        .with_option(stat_contract::OptionSpec::boolean(
            STANDARDIZE,
            "Standardisasi variabel",
            "Standardize variables",
            false,
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Two symmetric pairs (0,0), (0,2) against (10,0), (10,2): every silhouette \
                 equals (3 + sqrt(26)) / (5 + sqrt(26)) = 0.8019609728144304; \
                 see docs/literature/cluster.md",
            ],
        )
        .with_reference(rousseeuw_1987())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        let parts = request.role(PARTITION);
        if parts.is_empty() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel partisi",
                    "one partition variable is needed",
                )
                .with_slot(PARTITION),
            );
        }
        if let Some(first) = parts.first() {
            if request.role(VARIABLES).iter().any(|name| name == first) {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        "variabel partisi harus berbeda dari variabel analisis",
                        "the partition variable must differ from the analysis variables",
                    )
                    .with_slot(PARTITION)
                    .with_column(first),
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
        let mut result = result_of(self.descriptor());
        let partition_name = request.role(PARTITION).first().cloned();
        let groups_data = build_cases(
            cx,
            &mut result,
            request,
            partition_name.as_deref(),
        )?;
        let distance = distance_option(request);
        let standardize = standardize_option(request);
        result.push(cases_table(cx, &groups_data));

        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("clusters", w("Klaster", "Clusters")))
            .column(Column::num(
                "overall",
                w("Siluet rata-rata", "Average silhouette"),
                4,
            ));

        let mut clusters = table("clusters", w("Kelompok", "Clusters"), &scale_lead(cx))
            .column(Column::text("partition", w("Kelompok", "Cluster")))
            .column(Column::int("size", w("Ukuran", "Size")))
            .column(Column::num("mean", w("Siluet rata-rata", "Mean silhouette"), 4));

        let mut assignments = table(
            "assignments",
            w("Penugasan", "Assignments"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::text("partition", w("Kelompok", "Cluster")))
        .column(Column::num(
            "silhouette",
            w("Siluet", "Silhouette"),
            4,
        ));

        for data in &groups_data {
            cx.check_cancelled()?;
            let found = if data.n >= 2 {
                silhouette(
                    &data.refs(),
                    &data.partition,
                    distance,
                    standardize,
                )
            } else {
                Silhouette::empty()
            };
            let available = !found.values.is_empty();
            let present = present_labels(data);
            let blocked = data.blocked(if available {
                None
            } else if data.n < 2 {
                Some(reason_few())
            } else if standardize && data.constant {
                Some(reason_constant())
            } else if present.len() < 2 {
                Some(reason_one_cluster())
            } else {
                Some(reason_no_solution())
            });
            summary.row(row_of(
                data,
                vec![
                    Cell::Number(present.len() as f64),
                    cell(found.overall, &blocked),
                ],
            ));
            let shown: &[usize] = if available {
                &found.labels
            } else {
                &present
            };
            for (position, &label) in shown.iter().enumerate() {
                let name = data
                    .partition_names
                    .get(label)
                    .cloned()
                    .unwrap_or_else(|| w("?", "?"));
                let size = if available {
                    found.sizes.get(position).copied().unwrap_or(0)
                } else {
                    data.partition.iter().filter(|&&code| code == label).count()
                };
                let mean = found.means.get(position).copied().unwrap_or(f64::NAN);
                clusters.row(row_of(
                    data,
                    vec![
                        Cell::Words(name),
                        cell(size as f64, &blocked),
                        cell(mean, &blocked),
                    ],
                ));
            }
            for case in 0..data.n {
                let name = data
                    .partition
                    .get(case)
                    .and_then(|code| data.partition_names.get(*code))
                    .cloned()
                    .unwrap_or_else(|| w("?", "?"));
                let value = found.values.get(case).copied().unwrap_or(f64::NAN);
                assignments.row(row_of(
                    data,
                    vec![
                        Cell::Number((case + 1) as f64),
                        Cell::Words(name),
                        cell(value, &blocked),
                    ],
                ));
            }
        }
        result.push(summary.build());
        result.push(clusters.build());
        result.push(assignments.build());
        Ok(result)
    }
}
