//! `sem.pls`: partial least squares path modelling — the PLS
//! algorithm, PLSc, bootstrap, mediation, moderation, quadratic
//! and higher-order effects, multi-group analysis, MICOM,
//! FIMIX-PLS, Gaussian copula correction, PLSpredict, CVPAT and
//! IPMA. The model (constructs, indicators, paths, moderations)
//! comes from `MethodRequest::model`. Specification:
//! `docs/literature/sem-pls.md`.

pub mod engine;

use std::collections::HashSet;

use stat_contract::{
    ConstructMode, EngineError, ErrorCode, HigherOrderApproach, MethodDescriptor, MethodRequest,
    MethodResult, ModerationApproach, OptionSpec, Profile, Reference, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::causal_did::z_p;
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{check_numeric, groups, result_of, split_cells, split_columns, w};
use engine::{
    OuterMode, Rng, copula_term, corr, corrected_correlations, make_folds, mean_sd, ols_beta,
    plsc_betas, predict_indicators, predict_scores, quantile, reliability, rho_used, subset_blocks,
    total_effects, wls_beta,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// Bootstrap replicate path coefficients, stacked.
type BetaStack = Vec<Vec<Vec<Option<f64>>>>;

/// Bootstrap summary of one estimate: (SE, z, p, CI lower, CI upper).
type BootstrapStat = (
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
    Option<f64>,
);

pub(crate) fn err_model(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

/// A parsed structural model with resolved construct indices.
pub(crate) struct SemSpec {
    pub(crate) ids: Vec<String>,
    pub(crate) names: Vec<String>,
    pub(crate) modes: Vec<OuterMode>,
    pub(crate) ind_names: Vec<Vec<String>>,
    pub(crate) paths: Vec<(usize, usize)>,
    pub(crate) moderations: Vec<(usize, usize, usize, ModerationApproach)>,
    pub(crate) higher_order: Vec<Option<(Vec<usize>, HigherOrderApproach)>>,
}

fn mode_of(m: &ConstructMode) -> OuterMode {
    match m {
        ConstructMode::Reflective => OuterMode::A,
        _ => OuterMode::B,
    }
}

pub(crate) fn parse_spec(request: &MethodRequest) -> Result<SemSpec, EngineError> {
    let model = request.model.clone().ok_or_else(|| {
        err_model(
            "Model struktural diperlukan untuk metode ini.",
            "A structural model is required for this method.",
        )
    })?;
    if model.constructs.is_empty() {
        return Err(err_model(
            "Model tidak memiliki konstruk.",
            "The model has no constructs.",
        ));
    }
    let mut ids: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for c in &model.constructs {
        if !seen.insert(c.id.clone()) {
            return Err(err_model(
                &format!("ID konstruk \"{}\" muncul dua kali.", c.id),
                &format!("Construct id \"{}\" appears twice.", c.id),
            ));
        }
        ids.push(c.id.clone());
    }
    let index_of = |id: &str| -> Option<usize> { ids.iter().position(|x| x == id) };
    let mut names = Vec::with_capacity(ids.len());
    let mut modes = Vec::with_capacity(ids.len());
    let mut ind_names: Vec<Vec<String>> = Vec::with_capacity(ids.len());
    let mut higher_order: Vec<Option<(Vec<usize>, HigherOrderApproach)>> = Vec::new();
    for c in &model.constructs {
        names.push(c.name.clone());
        modes.push(mode_of(&c.mode));
        ind_names.push(c.indicators.clone());
        match &c.higher_order {
            None => higher_order.push(None),
            Some(ho) => {
                let mut lower = Vec::new();
                for lid in &ho.lower {
                    match index_of(lid) {
                        Some(i) => lower.push(i),
                        None => {
                            return Err(err_model(
                                &format!("Konstruk tingkat bawah \"{lid}\" tidak dikenal."),
                                &format!("Unknown lower-order construct \"{lid}\"."),
                            ));
                        }
                    }
                }
                higher_order.push(Some((lower, ho.approach)));
            }
        }
    }
    let mut paths: Vec<(usize, usize)> = Vec::new();
    let mut seen_paths: HashSet<(usize, usize)> = HashSet::new();
    for p in &model.paths {
        let (Some(f), Some(t)) = (index_of(&p.from), index_of(&p.to)) else {
            return Err(err_model(
                &format!(
                    "Jalur \"{} -> {}\" merujuk konstruk tak dikenal.",
                    p.from, p.to
                ),
                &format!(
                    "Path \"{} -> {}\" references an unknown construct.",
                    p.from, p.to
                ),
            ));
        };
        if f == t {
            return Err(err_model(
                "Jalur dari konstruk ke dirinya sendiri tidak diperbolehkan.",
                "A path from a construct to itself is not allowed.",
            ));
        }
        if seen_paths.insert((f, t)) {
            paths.push((f, t));
        }
    }
    let mut moderations = Vec::new();
    for m in &model.moderations {
        let (Some(mo), Some(f), Some(t)) = (
            index_of(&m.moderator),
            index_of(&m.path_from),
            index_of(&m.path_to),
        ) else {
            return Err(err_model(
                "Moderasi merujuk konstruk tak dikenal.",
                "A moderation references an unknown construct.",
            ));
        };
        moderations.push((mo, f, t, m.approach));
    }
    Ok(SemSpec {
        ids,
        names,
        modes,
        ind_names,
        paths,
        moderations,
        higher_order,
    })
}

/// Read the complete-case values of the named numeric columns.
fn read_columns(
    group: &crate::frame::Group<'_>,
    names: &[String],
) -> Result<Vec<Vec<f64>>, EngineError> {
    if group.weighted() {
        return Err(err_model(
            "Metode PLS ini tidak mendukung bobot kasus.",
            "This PLS method does not support case weights.",
        ));
    }
    let complete = group.complete(names)?;
    let mut columns: Vec<Vec<f64>> = vec![Vec::new(); names.len()];
    for (index, name) in names.iter().enumerate() {
        let column = group.data.column(name).ok_or_else(|| {
            err_model(
                &format!("Kolom \"{name}\" tidak ada dalam data."),
                &format!("Column \"{name}\" is not in the data."),
            )
        })?;
        let numbers = column.numeric().ok_or_else(|| {
            EngineError::new(
                ErrorCode::TypeMismatch,
                format!("Variabel \"{name}\" tidak berisi angka."),
                format!("Variable \"{name}\" does not contain numbers."),
            )
        })?;
        for (row, keep) in complete.iter().enumerate() {
            if *keep {
                columns[index].push(numbers[row]);
            }
        }
    }
    Ok(columns)
}

/// Raw indicator blocks (per construct) from the data group.
/// Higher-order constructs without method-specific handling are
/// rejected; `sem.pls.higher_order` builds its own blocks.
pub(crate) fn read_blocks(
    group: &crate::frame::Group<'_>,
    spec: &SemSpec,
) -> Result<Vec<Vec<Vec<f64>>>, EngineError> {
    for (j, ho) in spec.higher_order.iter().enumerate() {
        if ho.is_some() {
            return Err(err_model(
                "Model mengandung konstruk tingkat tinggi; gunakan sem.pls.higher_order.",
                "The model contains a higher-order construct; use sem.pls.higher_order.",
            ));
        }
        if spec.ind_names[j].is_empty() {
            return Err(err_model(
                &format!("Konstruk \"{}\" tidak memiliki indikator.", spec.ids[j]),
                &format!("Construct \"{}\" has no indicators.", spec.ids[j]),
            ));
        }
    }
    read_blocks_for(group, spec, &spec.ind_names)
}

/// Read blocks for an explicit per-construct indicator-name layout.
fn read_blocks_for(
    group: &crate::frame::Group<'_>,
    _spec: &SemSpec,
    layout: &[Vec<String>],
) -> Result<Vec<Vec<Vec<f64>>>, EngineError> {
    let mut all_names: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for cols in layout {
        for c in cols {
            if seen.insert(c.clone()) {
                all_names.push(c.clone());
            }
        }
    }
    let data = read_columns(group, &all_names)?;
    let pos = |name: &str| all_names.iter().position(|x| x == name).unwrap_or(0);
    let mut blocks: Vec<Vec<Vec<f64>>> = Vec::with_capacity(layout.len());
    for cols in layout {
        blocks.push(cols.iter().map(|c| data[pos(c)].clone()).collect());
    }
    let n = blocks.first().and_then(|b| b.first()).map_or(0, Vec::len);
    if n < 2 {
        return Err(err_model(
            "Metode PLS memerlukan sekurang-kurangnya dua kasus lengkap.",
            "The PLS methods require at least two complete cases.",
        ));
    }
    Ok(blocks)
}

pub(crate) fn validate_sem(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    if let Ok(spec) = parse_spec(request) {
        for (j, cols) in spec.ind_names.iter().enumerate() {
            if !cols.is_empty() {
                report.merge(check_numeric(cx, cols, &spec.ids[j]));
            }
        }
    }
    report
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn descriptor(
    mid: &str,
    title_id: &str,
    title_en: &str,
    desc_id: &str,
    desc_en: &str,
    verification: &str,
    refs: Vec<Reference>,
    options: Vec<OptionSpec>,
) -> MethodDescriptor {
    let mut d = MethodDescriptor::new(mid, title_id, title_en)
        .with_profiles(&PROFILES)
        .with_description(desc_id, desc_en)
        .with_verification(VerificationLevel::Published, &[verification]);
    for r in refs {
        d = d.with_reference(r);
    }
    for o in options {
        d = d.with_option(o);
    }
    d
}

fn ref_htmt() -> Reference {
    crate::reg::reference(
        "henseler_ringle_sarstedt_2015",
        "Henseler, J., Ringle, C. M., & Sarstedt, M. (2015). A new criterion for assessing discriminant validity in variance-based structural equation modeling. Journal of the Academy of Marketing Science, 43, 115.",
        "10.1007/s11747-014-0403-8",
        "Pemodelan persamaan struktural berbasis PLS.",
        "Variance-based structural equation modeling with PLS.",
    )
}

fn ref_plsc() -> Reference {
    crate::reg::reference(
        "dijkstra_henseler_2015",
        "Dijkstra, T. K., & Henseler, J. (2015). Consistent partial least squares path modeling. MIS Quarterly, 39, 297.",
        "10.25300/MISQ/2015/39.2.02",
        "PLS konsisten dan keandalan rho_A.",
        "Consistent PLS and the rho_A reliability coefficient.",
    )
}

fn ref_mediation() -> Reference {
    crate::reg::reference(
        "zhao_lynch_chen_2010",
        "Zhao, X., Lynch, J. G., & Chen, Q. (2010). Reconsidering Baron and Kenny: Lessons for the reporting of mediation. Journal of Consumer Research, 37, 197.",
        "10.1086/651257",
        "Efek langsung, tidak langsung, dan total dalam mediasi.",
        "Direct, indirect and total effects in mediation.",
    )
}

fn ref_moderation() -> Reference {
    crate::reg::reference(
        "henseler_chin_2010",
        "Henseler, J., & Chin, W. W. (2010). A comparison of approaches for the estimation of interaction effects between latent variables using partial least squares path modeling. Structural Equation Modeling, 17, 82.",
        "10.1080/10705510903439003",
        "Pendekatan produk-indikator dan dua tahap untuk interaksi.",
        "Product-indicator and two-stage approaches to interactions.",
    )
}

fn ref_higher_order() -> Reference {
    crate::reg::reference(
        "sarstedt_et_al_2019_hoc",
        "Sarstedt, M., Hair, J. F., Cheah, J.-H., Becker, J.-M., & Ringle, C. M. (2019). How to specify, estimate, and validate higher-order constructs in PLS-SEM. Australasian Marketing Journal, 27, 197.",
        "10.1016/j.ausmj.2019.05.003",
        "Konstruk tingkat tinggi: indikator berulang dan dua tahap.",
        "Higher-order constructs: repeated indicators and two-stage approaches.",
    )
}

fn ref_mga() -> Reference {
    crate::reg::reference(
        "henseler_ringle_sinkovics_2009",
        "Henseler, J., Ringle, C. M., & Sinkovics, R. R. (2009). The use of partial least squares path modeling in international marketing. Advances in International Marketing, 20, 277.",
        "10.1108/S1474-7979(2009)0000020014",
        "Analisis multi-kelompok PLS.",
        "Multi-group analysis in PLS path modeling.",
    )
}

fn ref_micom() -> Reference {
    crate::reg::reference(
        "henseler_ringle_sarstedt_2016",
        "Henseler, J., Ringle, C. M., & Sarstedt, M. (2016). Testing measurement invariance of composites using partial least squares. International Marketing Review, 33, 405.",
        "10.1108/IMR-09-2014-0304",
        "Prosedur MICOM untuk invariansi pengukuran komposit.",
        "The MICOM procedure for measurement invariance of composites.",
    )
}

fn ref_fimix() -> Reference {
    crate::reg::reference(
        "hahn_et_al_2002",
        "Hahn, C., Johnson, M. D., Herrmann, A., & Huber, F. (2002). Capturing customer heterogeneity using a finite mixture PLS approach. Schmalenbach Business Review, 54, 243.",
        "10.1007/BF03396655",
        "Segmentasi campuran hingga FIMIX-PLS.",
        "Finite-mixture FIMIX-PLS segmentation.",
    )
}

fn ref_copula() -> Reference {
    crate::reg::reference(
        "park_gupta_2012",
        "Park, S., & Gupta, S. (2012). Handling endogenous regressors by joint estimation using copulas. Marketing Science, 31, 567.",
        "10.1287/mksc.1120.0718",
        "Koreksi endogenitas kopula Gaussian.",
        "Gaussian copula correction for endogeneity.",
    )
}

fn ref_dul_2016() -> Reference {
    crate::reg::reference(
        "dul_2016",
        "Dul, J. (2016). Necessary condition analysis (NCA): Logic and methodology of 'necessary but not sufficient' causality. Organizational Research Methods, 19(1), 10-52.",
        "10.1177/1094428115584005",
        "Ukuran efek kondisi perlu dan garis plafon CE-FDH/CR-FDH.",
        "Necessity effect size and the CE-FDH/CR-FDH ceiling lines.",
    )
}

fn ref_dul_2020() -> Reference {
    crate::reg::reference(
        "dul_van_der_laan_kuik_2020",
        "Dul, J., van der Laan, E., & Kuik, R. (2020). A statistical significance test for necessary condition analysis. Organizational Research Methods, 23(2), 385-395.",
        "10.1177/1094428118795272",
        "Uji signifikansi permutasi untuk efek NCA.",
        "Permutation significance test for NCA effects.",
    )
}

fn ref_plspredict() -> Reference {
    crate::reg::reference(
        "shmueli_et_al_2019",
        "Shmueli, G., Sarstedt, M., Hair, J. F., Cheah, J.-H., Ting, H., Vaithilingam, S., & Ringle, C. M. (2019). Predictive model assessment in PLS-SEM: Guidelines for using PLSpredict. European Journal of Marketing, 53, 2322.",
        "10.1108/EJM-02-2019-0189",
        "Penilaian prediktif luar-sampel PLSpredict.",
        "Out-of-sample predictive assessment with PLSpredict.",
    )
}

fn ref_cvpat() -> Reference {
    crate::reg::reference(
        "liengaard_et_al_2021",
        "Liengaard, B. D., Sharma, P. N., Hult, G. T. M., Jensen, M. B., Sarstedt, M., Hair, J. F., & Ringle, C. M. (2021). Prediction: Coveted, yet forsaken? Introducing a cross-validated predictive ability test in partial least squares path modeling. Decision Sciences, 52, 362.",
        "10.1111/deci.12445",
        "Uji kemampuan prediktif lintas-validasi (CVPAT).",
        "The cross-validated predictive ability test (CVPAT).",
    )
}

fn ref_ipma() -> Reference {
    crate::reg::reference(
        "ringle_sarstedt_2016",
        "Ringle, C. M., & Sarstedt, M. (2016). Gain more insight from your PLS-SEM results: The importance-performance map analysis. Industrial Management & Data Systems, 116, 1865.",
        "10.1108/IMDS-10-2015-0449",
        "Analisis peta kepentingan-kinerja (IPMA).",
        "Importance-performance map analysis (IPMA).",
    )
}

pub(crate) fn num_cell(v: Option<f64>, reason: &Words) -> Cell {
    match v {
        Some(x) if x.is_finite() => Cell::Number(x),
        _ => Cell::Undefined(reason.clone()),
    }
}

pub(crate) fn txt_cell(s: &str) -> Cell {
    Cell::Words(Words::same(s))
}

fn paths_table(lead: &[Column], with_se: bool) -> stat_report::TableBuilder {
    let mut t = table("paths", w("Jalur", "Paths"), lead)
        .column(Column::text("from", w("Dari", "From")))
        .column(Column::text("to", w("Ke", "To")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10));
    if with_se {
        t = t
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("z", w("z", "z"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")))
            .column(Column::num("ci_lo", w("IK bawah", "CI lower"), 10))
            .column(Column::num("ci_hi", w("IK atas", "CI upper"), 10));
    }
    t
}

fn sample_sd(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let (m, sd) = mean_sd(values);
    let _ = m;
    if sd.is_finite() { Some(sd) } else { None }
}

pub(crate) fn preds_of(paths: &[(usize, usize)], j_count: usize) -> Vec<Vec<usize>> {
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); j_count];
    for &(f, t) in paths {
        preds[t].push(f);
    }
    preds
}

// ---------------------------------------------------------------------
// pls_sem
// ---------------------------------------------------------------------

struct PlsSemMethod;

impl Method for PlsSemMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.pls_sem",
            "Pemodelan jalur PLS",
            "PLS path modeling",
            "Estimasi PLS berbobot jalur atas skor komposit, loading, bobot, dan koefisien jalur.",
            "Path-weighted PLS estimation of composite scores, loadings, weights and path coefficients.",
            "Direct numpy implementation of the path-weighted PLS algorithm on a synthetic model (n=300): path A->C 0.61449106, R2 of C 0.54289946; see docs/literature/sem-pls.md",
            vec![ref_htmt()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut paths_tbl = paths_table(&lead, false);
        let mut load_tbl = table(
            "loadings",
            w("Loading dan bobot luar", "Outer loadings and weights"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("loading", w("Loading", "Loading"), 10))
        .column(Column::num("weight", w("Bobot", "Weight"), 10));
        let mut rel_tbl = table(
            "reliability",
            w("Kualitas pengukuran dan R2", "Measurement quality and R2"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::num(
            "alpha",
            w("Alpha Cronbach", "Cronbach alpha"),
            10,
        ))
        .column(Column::num("rho_c", w("rho_c", "rho_c"), 10))
        .column(Column::num("ave", w("AVE", "AVE"), 10))
        .column(Column::num("rho_a", w("rho_A", "rho_A"), 10))
        .column(Column::num("r2", w("R2", "R2"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let reason = reason_absorbed();
            for &(f, t) in &spec.paths {
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(num_cell(fit.beta[t][f], &reason));
                paths_tbl.row(row);
            }
            let rel = reliability(&fit, &spec.modes);
            for j in 0..spec.ids.len() {
                for (k, ind) in spec.ind_names[j].iter().enumerate() {
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[j]));
                    row.push(txt_cell(ind));
                    row.push(num_cell(Some(fit.loadings[j][k]), &reason));
                    row.push(num_cell(Some(fit.weights[j][k]), &reason));
                    load_tbl.row(row);
                }
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(rel[j].alpha, &reason));
                row.push(num_cell(rel[j].rho_c, &reason));
                row.push(num_cell(rel[j].ave, &reason));
                row.push(num_cell(rel[j].rho_a, &reason));
                row.push(num_cell(fit.r2[j], &reason));
                rel_tbl.row(row);
            }
        }
        result.push(paths_tbl.build());
        result.push(load_tbl.build());
        result.push(rel_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// plsc
// ---------------------------------------------------------------------

struct PlscMethod;

impl Method for PlscMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.plsc",
            "PLS konsisten (PLSc)",
            "Consistent PLS (PLSc)",
            "PLS konsisten: korelasi antarkonstruk, koefisien jalur, dan loading terkoreksi atenuasi via rho_A.",
            "Consistent PLS: attenuation-corrected construct correlations, path coefficients and loadings via rho_A.",
            "Direct numpy PLSc implementation on a synthetic model (n=300): corrected path A->C 0.69519665 vs PLS 0.61449106, rho_A(A) 0.86491126; see docs/literature/sem-pls.md",
            vec![ref_plsc()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut paths_tbl = paths_table(&lead, false);
        let mut load_tbl = table(
            "loadings",
            w("Loading terkoreksi", "Corrected loadings"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("loading", w("Loading", "Loading"), 10));
        let mut rel_tbl = table("reliability", w("Keandalan", "Reliability"), &lead)
            .column(Column::text("construct", w("Konstruk", "Construct")))
            .column(Column::num(
                "alpha",
                w("Alpha Cronbach", "Cronbach alpha"),
                10,
            ))
            .column(Column::num("rho_c", w("rho_c", "rho_c"), 10))
            .column(Column::num("ave", w("AVE", "AVE"), 10))
            .column(Column::num("rho_a", w("rho_A", "rho_A"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let rel = reliability(&fit, &spec.modes);
            let rho = rho_used(&spec.modes, &rel);
            let rc = corrected_correlations(&fit, &rho);
            let beta_c = plsc_betas(&rc, &spec.paths, spec.ids.len());
            let reason = reason_absorbed();
            for &(f, t) in &spec.paths {
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(num_cell(beta_c[t][f], &reason));
                paths_tbl.row(row);
            }
            for j in 0..spec.ids.len() {
                let corr_load: Option<f64> = if spec.modes[j] == OuterMode::A {
                    Some(rho[j])
                } else {
                    None
                };
                for (k, ind) in spec.ind_names[j].iter().enumerate() {
                    let v = match corr_load {
                        Some(r) if r > 0.0 => Some(fit.loadings[j][k] / r.sqrt()),
                        _ => Some(fit.loadings[j][k]),
                    };
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[j]));
                    row.push(txt_cell(ind));
                    row.push(num_cell(v, &reason));
                    load_tbl.row(row);
                }
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(rel[j].alpha, &reason));
                row.push(num_cell(rel[j].rho_c, &reason));
                row.push(num_cell(rel[j].ave, &reason));
                row.push(num_cell(rel[j].rho_a, &reason));
                rel_tbl.row(row);
            }
        }
        result.push(paths_tbl.build());
        result.push(load_tbl.build());
        result.push(rel_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// bootstrap
// ---------------------------------------------------------------------

fn boot_options() -> (i64, i64) {
    (1000, 12345)
}

fn read_reps_seed(request: &MethodRequest) -> Result<(usize, i64), EngineError> {
    let (def_reps, def_seed) = boot_options();
    let reps = request.option_i64("reps").unwrap_or(def_reps);
    let seed = request.option_i64("seed").unwrap_or(def_seed);
    if reps < 2 {
        return Err(err_model(
            "Jumlah ulangan bootstrap harus sekurang-kurangnya 2.",
            "The number of bootstrap reps must be at least 2.",
        ));
    }
    Ok((reps as usize, seed))
}

fn reps_seed_options() -> Vec<OptionSpec> {
    vec![
        OptionSpec::integer("reps", "Ulangan", "Reps", 1000),
        OptionSpec::integer("seed", "Seed", "Seed", 12345),
    ]
}

struct BootstrapMethod;

impl Method for BootstrapMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.bootstrap",
            "Bootstrap PLS",
            "Bootstrap PLS",
            "Galat baku bootstrap nonparametrik, nilai-t, nilai-p, dan interval persentil untuk taksiran PLS.",
            "Nonparametric bootstrap standard errors, t-values, p-values and percentile intervals for PLS estimates.",
            "Direct numpy bootstrap (200 reps, seed 42) on a synthetic model (n=300): A->C 0.61449106 (SE 0.08184760); see docs/literature/sem-pls.md",
            vec![ref_htmt()],
            reps_seed_options(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let (reps, seed) = read_reps_seed(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut paths_tbl = paths_table(&lead, true);
        let mut load_tbl = table(
            "loadings",
            w("Bootstrap loading", "Bootstrap loadings"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
        .column(Column::num("ci_lo", w("IK bawah", "CI lower"), 10))
        .column(Column::num("ci_hi", w("IK atas", "CI upper"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let n = fit.n;
            let mut rng = Rng::new(seed);
            let j_count = spec.ids.len();
            let mut boot_beta: BetaStack = Vec::new();
            let mut boot_load: Vec<Vec<Vec<f64>>> = Vec::new();
            for _ in 0..reps {
                cx.check_cancelled()?;
                let idx = rng.resample_idx(n);
                let bb = subset_blocks(&blocks, &idx);
                let bf = engine::pls_fit(&bb, &spec.modes, &spec.paths);
                if !bf.converged {
                    continue;
                }
                boot_beta.push(bf.beta);
                boot_load.push(bf.loadings);
            }
            let reason = reason_absorbed();
            let stat_of = |est: Option<f64>, boots: Vec<f64>| -> BootstrapStat {
                let vals: Vec<f64> = boots.into_iter().filter(|v| v.is_finite()).collect();
                let se = sample_sd(&vals);
                let (z, p) = z_p(est, se);
                let mut sorted = vals.clone();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
                let (lo, hi) = if sorted.len() >= 2 {
                    (
                        Some(quantile(&sorted, 0.025)),
                        Some(quantile(&sorted, 0.975)),
                    )
                } else {
                    (None, None)
                };
                (se, z, p, lo, hi)
            };
            for &(f, t) in &spec.paths {
                let boots: Vec<f64> = boot_beta.iter().filter_map(|b| b[t][f]).collect();
                let (se, z, p, lo, hi) = stat_of(fit.beta[t][f], boots);
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(num_cell(fit.beta[t][f], &reason));
                row.push(num_cell(se, &reason));
                row.push(num_cell(z, &reason));
                row.push(num_cell(p, &reason));
                row.push(num_cell(lo, &reason));
                row.push(num_cell(hi, &reason));
                paths_tbl.row(row);
            }
            for j in 0..j_count {
                for (k, ind) in spec.ind_names[j].iter().enumerate() {
                    let boots: Vec<f64> = boot_load.iter().map(|l| l[j][k]).collect();
                    let est = Some(fit.loadings[j][k]);
                    let (se, z, p, lo, hi) = stat_of(est, boots);
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[j]));
                    row.push(txt_cell(ind));
                    row.push(num_cell(est, &reason));
                    row.push(num_cell(se, &reason));
                    row.push(num_cell(z, &reason));
                    row.push(num_cell(p, &reason));
                    row.push(num_cell(lo, &reason));
                    row.push(num_cell(hi, &reason));
                    load_tbl.row(row);
                }
            }
        }
        result.push(paths_tbl.build());
        result.push(load_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// mediation
// ---------------------------------------------------------------------

struct MediationMethod;

impl Method for MediationMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.mediation",
            "Mediasi PLS-SEM",
            "Mediation in PLS-SEM",
            "Efek langsung, tidak langsung spesifik, dan total sepanjang setiap jalur terarah model struktural.",
            "Direct, specific indirect and total effects along every directed path of the structural model.",
            "Direct numpy path enumeration on a synthetic model (n=300): indirect A->C->D 0.35128321, total A->D 0.54553257; see docs/literature/sem-pls.md",
            vec![ref_mediation()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("effects", w("Efek mediasi", "Mediation effects"), &lead)
            .column(Column::text("from", w("Dari", "From")))
            .column(Column::text("to", w("Ke", "To")))
            .column(Column::text("kind", w("Jenis", "Kind")))
            .column(Column::text("path", w("Jalur", "Path")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num(
                "share",
                w("Bagian dari total", "Share of total"),
                10,
            ));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let reason = reason_absorbed();
            let j_count = spec.ids.len();
            for s in 0..j_count {
                for t in 0..j_count {
                    if s == t {
                        continue;
                    }
                    let paths = engine::all_paths(&fit.beta, s, t);
                    if paths.is_empty() {
                        continue;
                    }
                    let total: f64 = paths.iter().map(|p| p.1).sum();
                    let name_path = |nodes: &[usize]| -> String {
                        nodes
                            .iter()
                            .map(|&x| spec.names[x].clone())
                            .collect::<Vec<_>>()
                            .join(" -> ")
                    };
                    for (nodes, prod) in &paths {
                        let kind = if nodes.len() == 2 {
                            "direct"
                        } else {
                            "indirect"
                        };
                        let share = if total != 0.0 {
                            Some(prod / total)
                        } else {
                            None
                        };
                        let mut row = split_cells(&group.split);
                        row.push(txt_cell(&spec.names[s]));
                        row.push(txt_cell(&spec.names[t]));
                        row.push(txt_cell(kind));
                        row.push(txt_cell(&name_path(nodes)));
                        row.push(num_cell(Some(*prod), &reason));
                        row.push(num_cell(share, &reason));
                        tbl.row(row);
                    }
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[s]));
                    row.push(txt_cell(&spec.names[t]));
                    row.push(txt_cell("total"));
                    row.push(txt_cell(&name_path(&[s, t])));
                    row.push(num_cell(Some(total), &reason));
                    row.push(num_cell(Some(1.0), &reason));
                    tbl.row(row);
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// moderation
// ---------------------------------------------------------------------

struct ModerationMethod;

impl Method for ModerationMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.moderation",
            "Moderasi PLS-SEM",
            "Moderation in PLS-SEM",
            "Efek interaksi moderator pada jalur struktural (dua tahap atau produk-indikator).",
            "Interaction effects of a moderator on a structural path (two-stage or product-indicator).",
            "Direct numpy implementations on a synthetic model (n=300): two-stage interaction A x M -> C 0.04112192, product-indicator -0.10262081; see docs/literature/sem-pls.md",
            vec![ref_moderation()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        if spec.moderations.is_empty() {
            return Err(err_model(
                "Model tidak memiliki moderasi.",
                "The model has no moderations.",
            ));
        }
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("moderation", w("Moderasi", "Moderation"), &lead)
            .column(Column::text("moderator", w("Moderator", "Moderator")))
            .column(Column::text("from", w("Dari", "From")))
            .column(Column::text("to", w("Ke", "To")))
            .column(Column::text("approach", w("Pendekatan", "Approach")))
            .column(Column::num(
                "interaction",
                w("Interaksi", "Interaction"),
                10,
            ))
            .column(Column::num("main_from", w("Utama dari", "Main from"), 10))
            .column(Column::num(
                "main_moderator",
                w("Utama moderator", "Main moderator"),
                10,
            ));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let base = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let reason = reason_absorbed();
            let j_count = spec.ids.len();
            for &(mo, f, t, approach) in &spec.moderations {
                let (inter_col, approach_txt): (Vec<Vec<f64>>, &str) = match approach {
                    ModerationApproach::Product => {
                        let (zf, _, _) = engine::standardize_cols(&blocks[f]);
                        let (zm, _, _) = engine::standardize_cols(&blocks[mo]);
                        let mut cols = Vec::new();
                        for a in &zf {
                            for b in &zm {
                                cols.push(
                                    a.iter()
                                        .zip(b.iter())
                                        .map(|(x, y)| x * y)
                                        .collect::<Vec<f64>>(),
                                );
                            }
                        }
                        (cols, "product_indicator")
                    }
                    _ => {
                        let prod: Vec<f64> = base.scores[f]
                            .iter()
                            .zip(base.scores[mo].iter())
                            .map(|(a, b)| a * b)
                            .collect();
                        (vec![prod], "two_stage")
                    }
                };
                let mut new_blocks = blocks.clone();
                new_blocks.push(inter_col);
                let mut new_modes = spec.modes.clone();
                new_modes.push(OuterMode::A);
                let mut new_paths = spec.paths.clone();
                new_paths.push((j_count, t));
                let fit2 = engine::pls_fit(&new_blocks, &new_modes, &new_paths);
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[mo]));
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(txt_cell(approach_txt));
                row.push(num_cell(fit2.beta[t][j_count], &reason));
                row.push(num_cell(fit2.beta[t][f], &reason));
                row.push(num_cell(fit2.beta[t][mo], &reason));
                tbl.row(row);
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// quadratic
// ---------------------------------------------------------------------

struct QuadraticMethod;

impl Method for QuadraticMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.quadratic",
            "Efek kuadratik PLS-SEM",
            "Quadratic effects in PLS-SEM",
            "Efek kuadratik (skor kuadrat) setiap prediktor pada konstruk endogennya (dua tahap).",
            "Quadratic (squared-score) effects of each predictor on its endogenous constructs (two-stage).",
            "Direct numpy two-stage implementation on a synthetic model (n=300): A^2->C 0.36092448, C^2->D 0.14819888; see docs/literature/sem-pls.md",
            vec![ref_moderation()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("quadratic", w("Efek kuadratik", "Quadratic effects"), &lead)
            .column(Column::text("predictor", w("Prediktor", "Predictor")))
            .column(Column::text("endogenous", w("Endogen", "Endogenous")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let base = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let j_count = spec.ids.len();
            let preds = preds_of(&spec.paths, j_count);
            let reason = reason_absorbed();
            for j in 0..j_count {
                if preds[j].is_empty() {
                    continue;
                }
                let mut new_blocks = blocks.clone();
                let mut new_modes = spec.modes.clone();
                let mut new_paths = spec.paths.clone();
                let mut qmap: Vec<(usize, usize)> = Vec::new();
                for &f in &preds[j] {
                    let sq: Vec<f64> = base.scores[f].iter().map(|v| v * v).collect();
                    new_blocks.push(vec![sq]);
                    new_modes.push(OuterMode::A);
                    let qidx = new_blocks.len() - 1;
                    new_paths.push((qidx, j));
                    qmap.push((f, qidx));
                }
                let fit2 = engine::pls_fit(&new_blocks, &new_modes, &new_paths);
                for &(f, qidx) in &qmap {
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[f]));
                    row.push(txt_cell(&spec.names[j]));
                    row.push(num_cell(fit2.beta[j][qidx], &reason));
                    tbl.row(row);
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// higher_order
// ---------------------------------------------------------------------

struct HigherOrderMethod;

impl Method for HigherOrderMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.higher_order",
            "Konstruk tingkat tinggi PLS-SEM",
            "Higher-order constructs in PLS-SEM",
            "Konstruk tingkat tinggi dengan pendekatan indikator berulang atau dua tahap.",
            "Higher-order constructs with the repeated-indicators or two-stage approach.",
            "Direct numpy implementations on a synthetic model (n=250): repeated-indicators H->D 0.43460486; two-stage H->D 0.43422241; see docs/literature/sem-pls.md",
            vec![ref_higher_order()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let ho_pos: Vec<usize> = (0..spec.ids.len())
            .filter(|&j| spec.higher_order[j].is_some())
            .collect();
        if ho_pos.is_empty() {
            return Err(err_model(
                "Model tidak memiliki konstruk tingkat tinggi.",
                "The model has no higher-order construct.",
            ));
        }
        let approach = spec.higher_order[ho_pos[0]]
            .as_ref()
            .map(|ho| ho.1)
            .unwrap_or(HigherOrderApproach::TwoStage);
        if ho_pos
            .iter()
            .any(|&j| spec.higher_order[j].as_ref().map(|ho| ho.1) != Some(approach))
        {
            return Err(err_model(
                "Pendekatan konstruk tingkat tinggi yang berbeda dalam satu model tidak didukung.",
                "Mixed higher-order approaches in one model are not supported.",
            ));
        }
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut paths_tbl = paths_table(&lead, false);
        let mut ho_tbl = table(
            "higher_order",
            w("Konstruk tingkat tinggi", "Higher-order constructs"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("component", w("Komponen", "Component")))
        .column(Column::num("loading", w("Loading", "Loading"), 10))
        .column(Column::num("weight", w("Bobot", "Weight"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let reason = reason_absorbed();
            match approach {
                HigherOrderApproach::RepeatedIndicators => {
                    let mut layout = spec.ind_names.clone();
                    for &h in &ho_pos {
                        let (lower, _) = spec.higher_order[h].as_ref().unwrap();
                        let mut cols: Vec<String> = Vec::new();
                        for &l in lower {
                            cols.extend(spec.ind_names[l].iter().cloned());
                        }
                        layout[h] = cols;
                    }
                    let blocks = read_blocks_for(group, &spec, &layout)?;
                    let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
                    for &(f, t) in &spec.paths {
                        let mut row = split_cells(&group.split);
                        row.push(txt_cell(&spec.names[f]));
                        row.push(txt_cell(&spec.names[t]));
                        row.push(num_cell(fit.beta[t][f], &reason));
                        paths_tbl.row(row);
                    }
                    for &h in &ho_pos {
                        for (k, comp) in layout[h].iter().enumerate() {
                            let mut row = split_cells(&group.split);
                            row.push(txt_cell(&spec.names[h]));
                            row.push(txt_cell(comp));
                            row.push(num_cell(Some(fit.loadings[h][k]), &reason));
                            row.push(num_cell(Some(fit.weights[h][k]), &reason));
                            ho_tbl.row(row);
                        }
                    }
                }
                _ => {
                    let j_count = spec.ids.len();
                    let is_ho = |j: usize| spec.higher_order[j].is_some();
                    // stage 1: non-HO constructs, HO paths expanded to lowers
                    let keep1: Vec<usize> = (0..j_count).filter(|&j| !is_ho(j)).collect();
                    let remap1 = |old: usize| keep1.iter().position(|&x| x == old);
                    let expand = |j: usize| -> Vec<usize> {
                        match &spec.higher_order[j] {
                            Some((lower, _)) => lower.clone(),
                            None => vec![j],
                        }
                    };
                    let mut paths1: Vec<(usize, usize)> = Vec::new();
                    let mut seen1: HashSet<(usize, usize)> = HashSet::new();
                    for &(f, t) in &spec.paths {
                        for a in expand(f) {
                            for b in expand(t) {
                                if a == b {
                                    continue;
                                }
                                if let (Some(na), Some(nb)) = (remap1(a), remap1(b))
                                    && seen1.insert((na, nb))
                                {
                                    paths1.push((na, nb));
                                }
                            }
                        }
                    }
                    let layout1: Vec<Vec<String>> =
                        keep1.iter().map(|&j| spec.ind_names[j].clone()).collect();
                    let modes1: Vec<OuterMode> = keep1.iter().map(|&j| spec.modes[j]).collect();
                    let blocks1 = read_blocks_for(group, &spec, &layout1)?;
                    let fit1 = engine::pls_fit(&blocks1, &modes1, &paths1);
                    // stage 2: drop lower-order constructs of any HO
                    let mut loc_set: HashSet<usize> = HashSet::new();
                    for &h in &ho_pos {
                        if let Some((lower, _)) = &spec.higher_order[h] {
                            loc_set.extend(lower.iter().cloned());
                        }
                    }
                    let keep2: Vec<usize> =
                        (0..j_count).filter(|&j| !loc_set.contains(&j)).collect();
                    let remap2 = |old: usize| keep2.iter().position(|&x| x == old);
                    let mut paths2: Vec<(usize, usize)> = Vec::new();
                    for &(f, t) in &spec.paths {
                        match (remap2(f), remap2(t)) {
                            (Some(nf), Some(nt)) => paths2.push((nf, nt)),
                            _ => {
                                return Err(err_model(
                                    "Tahap dua tidak dapat menempatkan jalur langsung pada konstruk tingkat bawah.",
                                    "Stage two cannot place paths directly on lower-order constructs.",
                                ));
                            }
                        }
                    }
                    let layout2: Vec<Vec<String>> = keep2
                        .iter()
                        .map(|&j| {
                            if spec.higher_order[j].is_some() {
                                Vec::new()
                            } else {
                                spec.ind_names[j].clone()
                            }
                        })
                        .collect();
                    let modes2: Vec<OuterMode> = keep2.iter().map(|&j| spec.modes[j]).collect();
                    let raw2 = read_blocks_for(group, &spec, &layout2)?;
                    let mut blocks2: Vec<Vec<Vec<f64>>> = Vec::with_capacity(keep2.len());
                    for (pos, &j) in keep2.iter().enumerate() {
                        match &spec.higher_order[j] {
                            Some((lower, _)) => {
                                let cols: Vec<Vec<f64>> = lower
                                    .iter()
                                    .map(|&l| fit1.scores[remap1(l).unwrap_or(0)].clone())
                                    .collect();
                                blocks2.push(cols);
                            }
                            None => blocks2.push(raw2[pos].clone()),
                        }
                    }
                    let fit2 = engine::pls_fit(&blocks2, &modes2, &paths2);
                    for &(f, t) in &paths2 {
                        let mut row = split_cells(&group.split);
                        row.push(txt_cell(&spec.names[keep2[f]]));
                        row.push(txt_cell(&spec.names[keep2[t]]));
                        row.push(num_cell(fit2.beta[t][f], &reason));
                        paths_tbl.row(row);
                    }
                    for &h in &ho_pos {
                        let pos2 = remap2(h).unwrap_or(0);
                        let (lower, _) = spec.higher_order[h].as_ref().unwrap();
                        for (k, &l) in lower.iter().enumerate() {
                            let mut row = split_cells(&group.split);
                            row.push(txt_cell(&spec.names[h]));
                            row.push(txt_cell(&spec.names[l]));
                            row.push(num_cell(Some(fit2.loadings[pos2][k]), &reason));
                            row.push(num_cell(Some(fit2.weights[pos2][k]), &reason));
                            ho_tbl.row(row);
                        }
                    }
                }
            }
        }
        result.push(paths_tbl.build());
        result.push(ho_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// mga
// ---------------------------------------------------------------------

struct MgaMethod;

impl Method for MgaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.mga",
            "Analisis multi-kelompok PLS",
            "Multi-group analysis (PLS)",
            "Koefisien jalur PLS per kelompok (variabel pisah data) dengan uji perbedaan permutasi.",
            "Per-group PLS path coefficients with permutation tests of group differences.",
            "Direct numpy permutation test (200 reps, seed 7) on a synthetic model (n=300): A->C difference -0.08701151 (p 0.7200); see docs/literature/sem-pls.md",
            vec![ref_mga()],
            reps_seed_options(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let (reps, seed) = read_reps_seed(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        if client_groups.len() < 2 {
            return Err(err_model(
                "Analisis multi-kelompok memerlukan sekurang-kurangnya dua kelompok pisah.",
                "Multi-group analysis requires at least two split groups.",
            ));
        }
        let mut group_blocks: Vec<Vec<Vec<Vec<f64>>>> = Vec::new();
        let mut group_splits: Vec<Vec<Words>> = Vec::new();
        for group in &client_groups {
            group_blocks.push(read_blocks(group, &spec)?);
            group_splits.push(group.split.clone());
        }
        let mut paths_tbl = paths_table(&lead, false);
        let mut diff_tbl = table("difference", w("Perbedaan jalur", "Path differences"), &[])
            .column(Column::text("from", w("Dari", "From")))
            .column(Column::text("to", w("Ke", "To")))
            .column(Column::text("group", w("Kelompok", "Group")))
            .column(Column::num("diff", w("Selisih", "Difference"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let reason = reason_absorbed();
        let mut group_fits: Vec<engine::Fit> = Vec::new();
        group_fits.push(engine::pls_fit(&group_blocks[0], &spec.modes, &spec.paths));
        for gi in 0..group_blocks.len() {
            let fit = if gi == 0 {
                &group_fits[0]
            } else {
                let f = engine::pls_fit(&group_blocks[gi], &spec.modes, &spec.paths);
                group_fits.push(f);
                &group_fits[gi]
            };
            for &(f, t) in &spec.paths {
                let mut row = split_cells(&group_splits[gi]);
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(num_cell(fit.beta[t][f], &reason));
                paths_tbl.row(row);
            }
        }
        // permutation comparisons of each group against the first
        let n0 = group_fits[0].n;
        let mut rng = Rng::new(seed);
        for gi in 1..group_blocks.len() {
            cx.check_cancelled()?;
            let pooled = concat_blocks(&group_blocks[0], &group_blocks[gi]);
            let n1 = group_fits[gi].n;
            let total = n0 + n1;
            let diff_obs: Vec<f64> = spec
                .paths
                .iter()
                .map(|&(f, t)| {
                    group_fits[gi].beta[t][f].unwrap_or(0.0)
                        - group_fits[0].beta[t][f].unwrap_or(0.0)
                })
                .collect();
            let mut perm_counts = vec![0usize; spec.paths.len()];
            for _ in 0..reps {
                cx.check_cancelled()?;
                let mut idx: Vec<usize> = (0..total).collect();
                rng.shuffle(&mut idx);
                let rows0 = &idx[..n0];
                let rows1 = &idx[n0..];
                let pf0 = engine::pls_fit(&subset_blocks(&pooled, rows0), &spec.modes, &spec.paths);
                let pf1 = engine::pls_fit(&subset_blocks(&pooled, rows1), &spec.modes, &spec.paths);
                for (pi, &(f, t)) in spec.paths.iter().enumerate() {
                    let d = pf1.beta[t][f].unwrap_or(0.0) - pf0.beta[t][f].unwrap_or(0.0);
                    if d.abs() >= diff_obs[pi].abs() {
                        perm_counts[pi] += 1;
                    }
                }
            }
            let glabel = format!("G{}", gi + 1);
            for (pi, &(f, t)) in spec.paths.iter().enumerate() {
                let p = perm_counts[pi] as f64 / reps as f64;
                let row = vec![
                    txt_cell(&spec.names[f]),
                    txt_cell(&spec.names[t]),
                    txt_cell(&glabel),
                    num_cell(Some(diff_obs[pi]), &reason),
                    num_cell(Some(p), &reason),
                ];
                diff_tbl.row(row);
            }
        }
        result.push(paths_tbl.build());
        result.push(diff_tbl.build());
        Ok(result)
    }
}

fn concat_blocks(a: &[Vec<Vec<f64>>], b: &[Vec<Vec<f64>>]) -> Vec<Vec<Vec<f64>>> {
    a.iter()
        .enumerate()
        .map(|(j, blk)| {
            blk.iter()
                .enumerate()
                .map(|(k, col)| {
                    let mut v = col.clone();
                    v.extend(b[j][k].iter().cloned());
                    v
                })
                .collect()
        })
        .collect()
}

// ---------------------------------------------------------------------
// micom
// ---------------------------------------------------------------------

fn micom_standardize(s: &[f64]) -> Vec<f64> {
    let (m, sd) = mean_sd(s);
    if sd > 0.0 {
        s.iter().map(|x| (x - m) / sd).collect()
    } else {
        s.iter().map(|x| x - m).collect()
    }
}

struct MicomMethod;

impl Method for MicomMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.micom",
            "Invariansi pengukuran MICOM",
            "MICOM measurement invariance",
            "Langkah 2-3 MICOM: invariansi komposisional serta kesetaraan rerata dan varians komposit antarkelompok.",
            "MICOM steps 2-3: compositional invariance and equal composite means and variances across groups.",
            "Direct numpy MICOM permutation test (200 reps, seed 11) on a synthetic model (n=300): compositional c(A) 0.99985268 (p 0.3800); see docs/literature/sem-pls.md",
            vec![ref_micom()],
            reps_seed_options(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let (reps, seed) = read_reps_seed(request)?;
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        if client_groups.len() != 2 {
            return Err(err_model(
                "MICOM memerlukan tepat dua kelompok pisah.",
                "MICOM requires exactly two split groups.",
            ));
        }
        let blocks0 = read_blocks(&client_groups[0], &spec)?;
        let blocks1 = read_blocks(&client_groups[1], &spec)?;
        let pooled = concat_blocks(&blocks0, &blocks1);
        let n0 = blocks0.first().and_then(|b| b.first()).map_or(0, Vec::len);
        let n = pooled.first().and_then(|b| b.first()).map_or(0, Vec::len);
        let j_count = spec.ids.len();
        let pooled_fit = engine::pls_fit(&pooled, &spec.modes, &spec.paths);
        // labels: 0 for the first n0 pooled rows, 1 for the rest
        let compute = |labels: &[usize]| -> (Vec<Option<f64>>, Vec<f64>, Vec<Option<f64>>) {
            let mut cs: Vec<Option<f64>> = Vec::with_capacity(j_count);
            for j in 0..j_count {
                let mut cmin: Option<f64> = None;
                for g in 0..2usize {
                    let rows: Vec<usize> = (0..n).filter(|&i| labels[i] == g).collect();
                    if rows.len() < 3 {
                        cmin = None;
                        break;
                    }
                    let gblocks = subset_blocks(&pooled, &rows);
                    let gfit = engine::pls_fit(&gblocks, &spec.modes, &spec.paths);
                    let (zcols, _, _) = engine::standardize_cols(&gblocks[j]);
                    let mut s_pool = vec![0.0; rows.len()];
                    for (k, col) in zcols.iter().enumerate() {
                        let w = pooled_fit.weights[j][k];
                        for (i, v) in col.iter().enumerate() {
                            s_pool[i] += w * v;
                        }
                    }
                    let s_pool = micom_standardize(&s_pool);
                    let c = corr(&s_pool, &gfit.scores[j]);
                    cmin = Some(match cmin {
                        None => c,
                        Some(prev) => prev.min(c),
                    });
                }
                cs.push(cmin);
            }
            let mut mean_diffs = Vec::with_capacity(j_count);
            let mut lnvars: Vec<Option<f64>> = Vec::with_capacity(j_count);
            for s in &pooled_fit.scores {
                let s0: Vec<f64> = (0..n).filter(|&i| labels[i] == 0).map(|i| s[i]).collect();
                let s1: Vec<f64> = (0..n).filter(|&i| labels[i] == 1).map(|i| s[i]).collect();
                let m0 = s0.iter().sum::<f64>() / s0.len() as f64;
                let m1 = s1.iter().sum::<f64>() / s1.len() as f64;
                mean_diffs.push(m1 - m0);
                let (_, sd0) = mean_sd(&s0);
                let (_, sd1) = mean_sd(&s1);
                let (v0, v1) = (sd0 * sd0, sd1 * sd1);
                lnvars.push(if v0 > 0.0 && v1 > 0.0 {
                    Some(libm::log(v1 / v0))
                } else {
                    None
                });
            }
            (cs, mean_diffs, lnvars)
        };
        let labels_obs: Vec<usize> = (0..n).map(|i| usize::from(i >= n0)).collect();
        let (cs_obs, md_obs, lv_obs) = compute(&labels_obs);
        let mut rng = Rng::new(seed);
        let mut perm_cs: Vec<Vec<Option<f64>>> = vec![Vec::new(); j_count];
        let mut perm_md: Vec<Vec<f64>> = vec![Vec::new(); j_count];
        let mut perm_lv: Vec<Vec<Option<f64>>> = vec![Vec::new(); j_count];
        for _ in 0..reps {
            cx.check_cancelled()?;
            let mut idx: Vec<usize> = (0..n).collect();
            rng.shuffle(&mut idx);
            let mut lab = vec![1usize; n];
            for (pos, &row) in idx.iter().enumerate() {
                lab[row] = usize::from(pos >= n0);
            }
            let (cs, md, lv) = compute(&lab);
            for j in 0..j_count {
                perm_cs[j].push(cs[j]);
                perm_md[j].push(md[j]);
                perm_lv[j].push(lv[j]);
            }
        }
        let reason = reason_absorbed();
        let mut tbl = table("micom", w("MICOM", "MICOM"), &[])
            .column(Column::text("construct", w("Konstruk", "Construct")))
            .column(Column::num(
                "c",
                w("Korelasi komposisional c", "Compositional correlation c"),
                10,
            ))
            .column(Column::num("p_c", w("nilai-p c", "p-value c"), 10))
            .column(Column::num(
                "mean_diff",
                w("Selisih rerata", "Mean difference"),
                10,
            ))
            .column(Column::num(
                "p_mean",
                w("nilai-p rerata", "p-value mean"),
                10,
            ))
            .column(Column::num(
                "ln_var_ratio",
                w("Ln rasio varians", "Ln variance ratio"),
                10,
            ))
            .column(Column::num(
                "p_var",
                w("nilai-p varians", "p-value variance"),
                10,
            ));
        for j in 0..j_count {
            let p_le = |obs: Option<f64>, perm: &[Option<f64>]| -> Option<f64> {
                let obs = obs?;
                let vals: Vec<f64> = perm.iter().filter_map(|v| *v).collect();
                if vals.is_empty() {
                    return None;
                }
                let cnt = vals.iter().filter(|&&v| v <= obs).count();
                Some(cnt as f64 / vals.len() as f64)
            };
            let p_two = |obs: f64, perm: &[f64]| -> Option<f64> {
                if perm.is_empty() {
                    return None;
                }
                let cnt = perm.iter().filter(|&&v| v.abs() >= obs.abs()).count();
                Some(cnt as f64 / perm.len() as f64)
            };
            let p_lv = match lv_obs[j] {
                Some(o) => {
                    let vals: Vec<f64> = perm_lv[j].iter().filter_map(|v| *v).collect();
                    p_two(o, &vals)
                }
                None => None,
            };
            let row = vec![
                txt_cell(&spec.names[j]),
                num_cell(cs_obs[j], &reason),
                num_cell(p_le(cs_obs[j], &perm_cs[j]), &reason),
                num_cell(Some(md_obs[j]), &reason),
                num_cell(p_two(md_obs[j], &perm_md[j]), &reason),
                num_cell(lv_obs[j], &reason),
                num_cell(p_lv, &reason),
            ];
            tbl.row(row);
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// fimix
// ---------------------------------------------------------------------

struct FimixMethod;

impl Method for FimixMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.fimix",
            "Segmentasi FIMIX-PLS",
            "FIMIX-PLS segmentation",
            "Segmentasi campuran hingga (EM) atas koefisien jalur struktural ke dalam segmen laten.",
            "Finite-mixture (EM) segmentation of the structural path coefficients into latent segments.",
            "Direct numpy EM implementation (2 segments, seed 3) on a synthetic model (n=300): segment sizes 281/19, A->C 0.31409774 vs 0.84075400; see docs/literature/sem-pls.md",
            vec![ref_fimix()],
            vec![
                OptionSpec::integer("segments", "Segmen", "Segments", 2),
                OptionSpec::integer("seed", "Seed", "Seed", 12345),
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let segments_i = request.option_i64("segments").unwrap_or(2);
        let seed = request.option_i64("seed").unwrap_or(12345);
        if segments_i < 2 {
            return Err(err_model(
                "Jumlah segmen harus sekurang-kurangnya 2.",
                "The number of segments must be at least 2.",
            ));
        }
        let segments = segments_i as usize;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut seg_tbl = table("segments", w("Segmen", "Segments"), &lead)
            .column(Column::text("segment", w("Segmen", "Segment")))
            .column(Column::num("share", w("Proporsi", "Share"), 10))
            .column(Column::num("n", w("n", "n"), 10));
        let mut paths_tbl = table("paths", w("Jalur per segmen", "Paths per segment"), &lead)
            .column(Column::text("segment", w("Segmen", "Segment")))
            .column(Column::text("from", w("Dari", "From")))
            .column(Column::text("to", w("Ke", "To")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let j_count = spec.ids.len();
            let n = fit.n;
            let preds = preds_of(&spec.paths, j_count);
            let endogenous: Vec<usize> = (0..j_count).filter(|&j| !preds[j].is_empty()).collect();
            if endogenous.is_empty() {
                return Err(err_model(
                    "FIMIX memerlukan sekurang-kurangnya satu konstruk endogen.",
                    "FIMIX requires at least one endogenous construct.",
                ));
            }
            let mut rng = Rng::new(seed);
            let mut idx: Vec<usize> = (0..n).collect();
            rng.shuffle(&mut idx);
            // resp[i][k]
            let mut resp = vec![vec![0.0; segments]; n];
            {
                let base_sz = n / segments;
                let rem = n % segments;
                let mut start = 0;
                let sizes: Vec<usize> = (0..segments)
                    .map(|k| base_sz + usize::from(k < rem))
                    .collect();
                for (k, &sz) in sizes.iter().enumerate() {
                    for &i in &idx[start..start + sz] {
                        resp[i][k] = 1.0;
                    }
                    start += sz;
                }
            }
            let mut pi = vec![0.0; segments];
            let mut seg_beta: Vec<Vec<Vec<Option<f64>>>> =
                vec![vec![vec![None; j_count]; j_count]; segments];
            let mut prev_ll: Option<f64> = None;
            for _iter in 0..500 {
                cx.check_cancelled()?;
                for k in 0..segments {
                    pi[k] = resp.iter().map(|r| r[k]).sum::<f64>() / n as f64;
                }
                let mut dens = vec![vec![0.0; segments]; n];
                for k in 0..segments {
                    let w: Vec<f64> = resp.iter().map(|r| r[k]).collect();
                    let wsum: f64 = w.iter().sum();
                    let mut dens_k = vec![1.0; n];
                    for &j in &endogenous {
                        let pcols: Vec<Vec<f64>> =
                            preds[j].iter().map(|&t| fit.scores[t].clone()).collect();
                        let b = wls_beta(&pcols, &fit.scores[j], &w)
                            .unwrap_or_else(|| vec![0.0; preds[j].len()]);
                        for (ii, &t) in preds[j].iter().enumerate() {
                            seg_beta[k][j][t] = Some(b[ii]);
                        }
                        let mut s2 = 0.0;
                        for i in 0..n {
                            let pred: f64 = preds[j]
                                .iter()
                                .enumerate()
                                .map(|(ii, &t)| b[ii] * fit.scores[t][i])
                                .sum();
                            let e = fit.scores[j][i] - pred;
                            s2 += w[i] * e * e;
                        }
                        let sigma2 = (s2 / wsum.max(1e-12)).max(1e-12);
                        let norm_c = 1.0 / (2.0 * core::f64::consts::PI * sigma2).sqrt();
                        for i in 0..n {
                            let pred: f64 = preds[j]
                                .iter()
                                .enumerate()
                                .map(|(ii, &t)| b[ii] * fit.scores[t][i])
                                .sum();
                            let e = fit.scores[j][i] - pred;
                            dens_k[i] *= norm_c * libm::exp(-0.5 * e * e / sigma2);
                        }
                    }
                    for (row, &src) in dens.iter_mut().zip(dens_k.iter()) {
                        row[k] = src;
                    }
                }
                let mut ll = 0.0;
                for row in &dens {
                    let mix: f64 = (0..segments).map(|k| row[k] * pi[k]).sum();
                    ll += libm::log(mix.max(1e-300));
                }
                for i in 0..n {
                    let mut rs = 0.0;
                    for k in 0..segments {
                        resp[i][k] = dens[i][k] * pi[k];
                        rs += resp[i][k];
                    }
                    if rs == 0.0 {
                        rs = 1.0;
                    }
                    for value in &mut resp[i] {
                        *value /= rs;
                    }
                }
                let done = match prev_ll {
                    Some(p) => (ll - p).abs() < 1e-9,
                    None => false,
                };
                prev_ll = Some(ll);
                if done {
                    break;
                }
            }
            let mut hard = vec![0usize; n];
            for i in 0..n {
                let mut best = 0;
                for (k, &value) in resp[i].iter().enumerate().skip(1) {
                    if value > resp[i][best] {
                        best = k;
                    }
                }
                hard[i] = best;
            }
            let reason = reason_absorbed();
            for k in 0..segments {
                let cnt = hard.iter().filter(|&&h| h == k).count();
                let label = format!("S{}", k + 1);
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&label));
                row.push(num_cell(Some(pi[k]), &reason));
                row.push(num_cell(Some(cnt as f64), &reason));
                seg_tbl.row(row);
                for &(f, t) in &spec.paths {
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&label));
                    row.push(txt_cell(&spec.names[f]));
                    row.push(txt_cell(&spec.names[t]));
                    row.push(num_cell(seg_beta[k][t][f], &reason));
                    paths_tbl.row(row);
                }
            }
        }
        result.push(seg_tbl.build());
        result.push(paths_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// copula_endogeneity
// ---------------------------------------------------------------------

struct CopulaMethod;

impl Method for CopulaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.copula_endogeneity",
            "Koreksi endogenitas kopula",
            "Copula endogeneity correction",
            "Koreksi fungsi kontrol kopula Gaussian untuk koefisien jalur dengan prediktor endogen.",
            "Gaussian copula control-function correction of path coefficients with endogenous regressors.",
            "Direct numpy copula correction on a synthetic model (n=300): corrected A->C 1.23174483 (copula coefficient -0.71371857); see docs/literature/sem-pls.md",
            vec![ref_copula()],
            vec![],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("copula", w("Koreksi kopula", "Copula correction"), &lead)
            .column(Column::text("from", w("Dari", "From")))
            .column(Column::text("to", w("Ke", "To")))
            .column(Column::num("original", w("Asli", "Original"), 10))
            .column(Column::num("corrected", w("Terkoreksi", "Corrected"), 10))
            .column(Column::num(
                "copula",
                w("Koefisien kopula", "Copula coefficient"),
                10,
            ));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let j_count = spec.ids.len();
            let preds = preds_of(&spec.paths, j_count);
            let reason = reason_absorbed();
            for j in 0..j_count {
                if preds[j].is_empty() {
                    continue;
                }
                let mut cols: Vec<Vec<f64>> =
                    preds[j].iter().map(|&f| fit.scores[f].clone()).collect();
                let mut cop_pos: Vec<(usize, usize)> = Vec::new();
                for (ii, &f) in preds[j].iter().enumerate() {
                    if !preds[f].is_empty() {
                        cols.push(copula_term(&fit.scores[f]));
                        cop_pos.push((ii, f));
                    }
                }
                let b = ols_beta(&cols, &fit.scores[j]);
                for (ii, &f) in preds[j].iter().enumerate() {
                    let cop_coef = match b.as_ref() {
                        Some(bv) => cop_pos
                            .iter()
                            .position(|&(_, cf)| cf == f)
                            .map(|cp| bv[preds[j].len() + cp]),
                        None => None,
                    };
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[f]));
                    row.push(txt_cell(&spec.names[j]));
                    row.push(num_cell(fit.beta[j][f], &reason));
                    row.push(num_cell(b.as_ref().map(|bv| bv[ii]), &reason));
                    row.push(num_cell(cop_coef, &reason));
                    tbl.row(row);
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// plspredict
// ---------------------------------------------------------------------

fn folds_seed_options() -> Vec<OptionSpec> {
    vec![
        OptionSpec::integer("folds", "Lipatan", "Folds", 10),
        OptionSpec::integer("seed", "Seed", "Seed", 12345),
    ]
}

fn read_folds_seed(request: &MethodRequest) -> Result<(usize, i64), EngineError> {
    let folds = request.option_i64("folds").unwrap_or(10);
    let seed = request.option_i64("seed").unwrap_or(12345);
    if folds < 2 {
        return Err(err_model(
            "Jumlah lipatan harus sekurang-kurangnya 2.",
            "The number of folds must be at least 2.",
        ));
    }
    Ok((folds as usize, seed))
}

struct PlsPredictMethod;

impl Method for PlsPredictMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.plspredict",
            "Penilaian prediktif PLSpredict",
            "PLSpredict predictive assessment",
            "Penilaian prediktif luar-sampel k-lipatan atas indikator endogen (RMSE, MAE, Q2predict).",
            "K-fold out-of-sample predictive assessment of endogenous indicators (RMSE, MAE, Q2predict).",
            "Direct numpy PLSpredict (5 folds, seed 5) on a synthetic model (n=300): indicator C.1 RMSE 1.25212331, Q2predict 0.08953038; see docs/literature/sem-pls.md",
            vec![ref_plspredict()],
            folds_seed_options(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let (k_folds, seed) = read_folds_seed(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table(
            "predictions",
            w("Prediksi PLSpredict", "PLSpredict predictions"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("rmse", w("RMSE", "RMSE"), 10))
        .column(Column::num("mae", w("MAE", "MAE"), 10))
        .column(Column::num("rmse_naive", w("RMSE naif", "Naive RMSE"), 10))
        .column(Column::num("q2_predict", w("Q2predict", "Q2predict"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let j_count = spec.ids.len();
            let n = blocks.first().and_then(|b| b.first()).map_or(0, Vec::len);
            if k_folds > n {
                return Err(err_model(
                    "Jumlah lipatan melebihi jumlah baris.",
                    "The number of folds exceeds the number of rows.",
                ));
            }
            let preds = preds_of(&spec.paths, j_count);
            let endogenous: Vec<usize> = (0..j_count).filter(|&j| !preds[j].is_empty()).collect();
            let folds = make_folds(n, k_folds, seed);
            // acc[(j,k)] = (preds, actuals, naives)
            let mut acc_pred: Vec<Vec<Vec<f64>>> = endogenous
                .iter()
                .map(|&j| vec![Vec::new(); spec.ind_names[j].len()])
                .collect();
            let mut acc_act: Vec<Vec<Vec<f64>>> = endogenous
                .iter()
                .map(|&j| vec![Vec::new(); spec.ind_names[j].len()])
                .collect();
            let mut acc_nai: Vec<Vec<Vec<f64>>> = endogenous
                .iter()
                .map(|&j| vec![Vec::new(); spec.ind_names[j].len()])
                .collect();
            for fold in &folds {
                cx.check_cancelled()?;
                let test_set: HashSet<usize> = fold.iter().cloned().collect();
                let train_idx: Vec<usize> = (0..n).filter(|i| !test_set.contains(i)).collect();
                let train_blocks = subset_blocks(&blocks, &train_idx);
                let test_blocks = subset_blocks(&blocks, fold);
                let fit = engine::pls_fit(&train_blocks, &spec.modes, &spec.paths);
                let (pred_scores, _) = predict_scores(&fit, &test_blocks);
                let pred_ind = predict_indicators(&fit, &pred_scores);
                for (ei, &j) in endogenous.iter().enumerate() {
                    for k in 0..spec.ind_names[j].len() {
                        let naive_mean = train_blocks[j][k].iter().sum::<f64>()
                            / train_blocks[j][k].len() as f64;
                        acc_pred[ei][k].extend(pred_ind[j][k].iter().cloned());
                        acc_act[ei][k].extend(test_blocks[j][k].iter().cloned());
                        acc_nai[ei][k].extend(vec![naive_mean; fold.len()]);
                    }
                }
            }
            let reason = reason_absorbed();
            for (ei, &j) in endogenous.iter().enumerate() {
                for k in 0..spec.ind_names[j].len() {
                    let (mut se_sum, mut ae_sum, mut se_n) = (0.0, 0.0, 0.0);
                    let m = acc_act[ei][k].len();
                    for i in 0..m {
                        let e = acc_pred[ei][k][i] - acc_act[ei][k][i];
                        se_sum += e * e;
                        ae_sum += e.abs();
                        let en = acc_nai[ei][k][i] - acc_act[ei][k][i];
                        se_n += en * en;
                    }
                    let (rmse, mae, rmse_n, q2) = if m > 0 {
                        let mse = se_sum / m as f64;
                        let mse_n = se_n / m as f64;
                        (
                            Some(mse.sqrt()),
                            Some(ae_sum / m as f64),
                            Some(mse_n.sqrt()),
                            if mse_n > 0.0 {
                                Some(1.0 - mse / mse_n)
                            } else {
                                None
                            },
                        )
                    } else {
                        (None, None, None, None)
                    };
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[j]));
                    row.push(txt_cell(&spec.ind_names[j][k]));
                    row.push(num_cell(rmse, &reason));
                    row.push(num_cell(mae, &reason));
                    row.push(num_cell(rmse_n, &reason));
                    row.push(num_cell(q2, &reason));
                    tbl.row(row);
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// cvpat
// ---------------------------------------------------------------------

struct CvpatMethod;

impl Method for CvpatMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.cvpat",
            "Perbandingan prediktif CVPAT",
            "CVPAT predictive comparison",
            "Perbandingan k-lipatan prediksi PLS terhadap tolok ukur naif dan regresi linear (CVPAT).",
            "K-fold CVPAT comparison of PLS predictions against naive and linear benchmarks.",
            "Direct numpy CVPAT (5 folds, seed 5) on a synthetic model (n=300): overall ALD vs naive 0.14323924; see docs/literature/sem-pls.md",
            vec![ref_cvpat()],
            folds_seed_options(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let (k_folds, seed) = read_folds_seed(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("cvpat", w("CVPAT", "CVPAT"), &lead)
            .column(Column::text("scope", w("Ruang lingkup", "Scope")))
            .column(Column::text("benchmark", w("Tolok ukur", "Benchmark")))
            .column(Column::num("ald", w("ALD", "ALD"), 10))
            .column(Column::num("t", w("t", "t"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let j_count = spec.ids.len();
            let n = blocks.first().and_then(|b| b.first()).map_or(0, Vec::len);
            if k_folds > n {
                return Err(err_model(
                    "Jumlah lipatan melebihi jumlah baris.",
                    "The number of folds exceeds the number of rows.",
                ));
            }
            let preds = preds_of(&spec.paths, j_count);
            let endogenous: Vec<usize> = (0..j_count).filter(|&j| !preds[j].is_empty()).collect();
            // strict ancestors per construct
            let mut ancestors: Vec<Vec<usize>> = vec![Vec::new(); j_count];
            for j in 0..j_count {
                let mut seen: HashSet<usize> = HashSet::new();
                let mut stack: Vec<usize> = preds[j].clone();
                while let Some(x) = stack.pop() {
                    if seen.insert(x) {
                        stack.extend(preds[x].iter().cloned());
                    }
                }
                let mut v: Vec<usize> = seen.into_iter().collect();
                v.sort_unstable();
                ancestors[j] = v;
            }
            let folds = make_folds(n, k_folds, seed);
            let mut diffs_naive: Vec<Vec<f64>> = vec![Vec::new(); j_count];
            let mut diffs_lm: Vec<Vec<f64>> = vec![Vec::new(); j_count];
            for fold in &folds {
                cx.check_cancelled()?;
                let test_set: HashSet<usize> = fold.iter().cloned().collect();
                let train_idx: Vec<usize> = (0..n).filter(|i| !test_set.contains(i)).collect();
                let train_blocks = subset_blocks(&blocks, &train_idx);
                let test_blocks = subset_blocks(&blocks, fold);
                let fit = engine::pls_fit(&train_blocks, &spec.modes, &spec.paths);
                let (pred_scores, _) = predict_scores(&fit, &test_blocks);
                let pred_ind = predict_indicators(&fit, &pred_scores);
                for &j in &endogenous {
                    let mut x_train: Vec<Vec<f64>> = Vec::new();
                    let mut x_test: Vec<Vec<f64>> = Vec::new();
                    for &a in &ancestors[j] {
                        for k in 0..train_blocks[a].len() {
                            x_train.push(train_blocks[a][k].clone());
                            x_test.push(test_blocks[a][k].clone());
                        }
                    }
                    for k in 0..spec.ind_names[j].len() {
                        let y_train = &train_blocks[j][k];
                        let y_test = &test_blocks[j][k];
                        let naive_mean = y_train.iter().sum::<f64>() / y_train.len() as f64;
                        // linear benchmark with intercept
                        let lm_pred: Vec<f64> = if x_train.is_empty() {
                            vec![naive_mean; fold.len()]
                        } else {
                            let mut cols_tr: Vec<Vec<f64>> = vec![vec![1.0; train_idx.len()]];
                            cols_tr.extend(x_train.iter().cloned());
                            match ols_beta(&cols_tr, y_train) {
                                Some(beta) => {
                                    let mut out = vec![beta[0]; fold.len()];
                                    for (ci, col) in x_test.iter().enumerate() {
                                        for (i, v) in col.iter().enumerate() {
                                            out[i] += beta[ci + 1] * v;
                                        }
                                    }
                                    out
                                }
                                None => vec![naive_mean; fold.len()],
                            }
                        };
                        for i in 0..fold.len() {
                            let loss_pls =
                                (pred_ind[j][k][i] - y_test[i]) * (pred_ind[j][k][i] - y_test[i]);
                            let loss_naive = (naive_mean - y_test[i]) * (naive_mean - y_test[i]);
                            let loss_lm = (lm_pred[i] - y_test[i]) * (lm_pred[i] - y_test[i]);
                            diffs_naive[j].push(loss_naive - loss_pls);
                            diffs_lm[j].push(loss_lm - loss_pls);
                        }
                    }
                }
            }
            let reason = reason_absorbed();
            let summarize = |vals: &[f64]| -> (Option<f64>, Option<f64>, Option<f64>) {
                if vals.len() < 2 {
                    return (None, None, None);
                }
                let ald = vals.iter().sum::<f64>() / vals.len() as f64;
                let sd = sample_sd(vals);
                let se = sd.map(|s| s / (vals.len() as f64).sqrt());
                let (t, p) = z_p(Some(ald), se);
                (Some(ald), t, p)
            };
            let push_row = |tbl: &mut stat_report::TableBuilder,
                            split: &[Words],
                            scope: &str,
                            bench: &str,
                            vals: &[f64]| {
                let (ald, t, p) = summarize(vals);
                let mut row = split_cells(split);
                row.push(txt_cell(scope));
                row.push(txt_cell(bench));
                row.push(num_cell(ald, &reason));
                row.push(num_cell(t, &reason));
                row.push(num_cell(p, &reason));
                tbl.row(row);
            };
            let mut all_naive: Vec<f64> = Vec::new();
            let mut all_lm: Vec<f64> = Vec::new();
            for &j in &endogenous {
                push_row(
                    &mut tbl,
                    &group.split,
                    &spec.names[j],
                    "naive",
                    &diffs_naive[j],
                );
                push_row(
                    &mut tbl,
                    &group.split,
                    &spec.names[j],
                    "linear",
                    &diffs_lm[j],
                );
                all_naive.extend(diffs_naive[j].iter().cloned());
                all_lm.extend(diffs_lm[j].iter().cloned());
            }
            push_row(&mut tbl, &group.split, "Overall", "naive", &all_naive);
            push_row(&mut tbl, &group.split, "Overall", "linear", &all_lm);
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// ipma
// ---------------------------------------------------------------------

struct IpmaMethod;

impl Method for IpmaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.ipma",
            "Peta kepentingan-kinerja (IPMA)",
            "Importance-performance map (IPMA)",
            "Kepentingan (efek total) dan kinerja (skor terskala ulang) konstruk terhadap konstruk target.",
            "Importance (total effects) and performance (rescaled scores) of constructs for a target construct.",
            "Direct numpy IPMA on a synthetic model (n=300): target D, importance of A 0.54553257, performance 25.74644612; see docs/literature/sem-pls.md",
            vec![ref_ipma()],
            vec![OptionSpec::text("target", "Target", "Target", "")],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let target_opt = request.option_str("target").unwrap_or("").to_string();
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("ipma", w("IPMA", "IPMA"), &lead)
            .column(Column::text("construct", w("Konstruk", "Construct")))
            .column(Column::num("importance", w("Penting", "Importance"), 10))
            .column(Column::num("performance", w("Kinerja", "Performance"), 10));
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let j_count = spec.ids.len();
            let target = if target_opt.is_empty() {
                let mut succ_count = vec![0usize; j_count];
                for &(f, _) in &spec.paths {
                    succ_count[f] += 1;
                }
                match (0..j_count).find(|&j| succ_count[j] == 0) {
                    Some(t) => t,
                    None => {
                        return Err(err_model(
                            "Tidak ada konstruk sink sebagai target IPMA bawaan.",
                            "There is no sink construct as the default IPMA target.",
                        ));
                    }
                }
            } else {
                match spec.ids.iter().position(|x| x == &target_opt) {
                    Some(t) => t,
                    None => {
                        return Err(err_model(
                            &format!("Konstruk target \"{target_opt}\" tidak dikenal."),
                            &format!("Unknown target construct \"{target_opt}\"."),
                        ));
                    }
                }
            };
            let te = total_effects(&fit.beta);
            let reason = reason_absorbed();
            for j in 0..j_count {
                let n = fit.n;
                let mut raw = vec![0.0; n];
                for (k, col) in blocks[j].iter().enumerate() {
                    let w = fit.weights[j][k];
                    for (i, v) in col.iter().enumerate() {
                        raw[i] += w * v;
                    }
                }
                let mn = raw.iter().cloned().fold(f64::INFINITY, f64::min);
                let mx = raw.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let perf = if mx > mn {
                    let mean_scaled: f64 = raw
                        .iter()
                        .map(|v| (v - mn) / (mx - mn) * 100.0)
                        .sum::<f64>()
                        / n as f64;
                    Some(mean_scaled)
                } else {
                    Some(50.0)
                };
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(Some(te[j][target]), &reason));
                row.push(num_cell(perf, &reason));
                tbl.row(row);
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// necessary condition analysis
// ---------------------------------------------------------------------

struct NcaMethod;

impl Method for NcaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.pls.nca",
            "Analisis kondisi perlu",
            "Necessary condition analysis",
            "Ukuran efek kondisi perlu berdasarkan garis plafon CE-FDH dan CR-FDH atas skor PLS, dengan uji permutasi dan tabel bottleneck.",
            "Necessity effect sizes from CE-FDH and CR-FDH ceiling lines over PLS scores, with permutation tests and bottleneck tables.",
            "Direct numpy implementation of CE-FDH/CR-FDH necessity effects with 200 permutations (seed 7) on a synthetic model (n=300): A->C d 0.53893350 (p 0.0000); see docs/literature/sem-pls.md",
            vec![ref_dul_2016(), ref_dul_2020()],
            reps_seed_options(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_sem(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let spec = parse_spec(request)?;
        let (reps, seed) = read_reps_seed(request)?;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut nca_tbl = table("nca", w("Efek kondisi perlu", "Necessity effects"), &lead)
            .column(Column::text("from", w("Dari", "From")))
            .column(Column::text("to", w("Ke", "To")))
            .column(Column::num("d_ce", w("d CE-FDH", "CE-FDH d"), 10))
            .column(Column::num("d_cr", w("d CR-FDH", "CR-FDH d"), 10))
            .column(Column::p("p_ce", w("nilai-p CE", "p-value CE")))
            .column(Column::p("p_cr", w("nilai-p CR", "p-value CR")))
            .column(Column::num(
                "acc_cr",
                w("Akurasi plafon CR (%)", "CR ceiling accuracy (%)"),
                10,
            ));
        let mut bn_tbl = table("bottleneck", w("Bottleneck", "Bottleneck"), &lead)
            .column(Column::text("outcome", w("Hasil", "Outcome")))
            .column(Column::num("y_pct", w("Level Y (%)", "Y level (%)"), 10))
            .column(Column::text("predictor", w("Prediktor", "Predictor")))
            .column(Column::num(
                "needed_pct",
                w("Kebutuhan X (%)", "Required X (%)"),
                10,
            ));
        let reason = reason_absorbed();
        let mut rng = Rng::new(seed);
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let n = fit.n;
            for &(f, t) in &spec.paths {
                let xs = &fit.scores[f];
                let ys = &fit.scores[t];
                let (d_ce, points) = engine::ce_fdh_effect(xs, ys);
                let line = engine::cr_fdh_line(&points);
                let d_cr = line.map(|ln| engine::cr_fdh_effect(xs, ys, ln));
                let acc_cr = line.map(|ln| engine::cr_fdh_accuracy(xs, ys, ln));
                let mut count_ce = 0usize;
                let mut count_cr = 0usize;
                for _ in 0..reps {
                    cx.check_cancelled()?;
                    let mut idx: Vec<usize> = (0..n).collect();
                    rng.shuffle(&mut idx);
                    let yp: Vec<f64> = idx.iter().map(|&i| ys[i]).collect();
                    let (dce_p, points_p) = engine::ce_fdh_effect(xs, &yp);
                    if dce_p >= d_ce {
                        count_ce += 1;
                    }
                    if let (Some(obs), Some(ln)) = (d_cr, engine::cr_fdh_line(&points_p))
                        && engine::cr_fdh_effect(xs, &yp, ln) >= obs
                    {
                        count_cr += 1;
                    }
                }
                let p_cr = if d_cr.is_some() {
                    Some(count_cr as f64 / reps as f64)
                } else {
                    None
                };
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(num_cell(Some(d_ce), &reason));
                row.push(num_cell(d_cr, &reason));
                row.push(num_cell(Some(count_ce as f64 / reps as f64), &reason));
                row.push(num_cell(p_cr, &reason));
                row.push(num_cell(acc_cr, &reason));
                nca_tbl.row(row);
            }
            let preds = preds_of(&spec.paths, spec.ids.len());
            for t in 0..spec.ids.len() {
                if preds[t].is_empty() {
                    continue;
                }
                let ys = &fit.scores[t];
                let ymin = ys.iter().copied().fold(f64::INFINITY, f64::min);
                let ymax = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let mut pred_points: Vec<Vec<(f64, f64)>> = Vec::with_capacity(preds[t].len());
                for &f in &preds[t] {
                    pred_points.push(engine::ceiling_points(&fit.scores[f], ys));
                }
                for level in (0..=100usize).step_by(10) {
                    let y_level = ymin + level as f64 / 100.0 * (ymax - ymin);
                    for (pi, &f) in preds[t].iter().enumerate() {
                        let needed =
                            engine::bottleneck_pct(&fit.scores[f], &pred_points[pi], y_level);
                        let mut row = split_cells(&group.split);
                        row.push(txt_cell(&spec.names[t]));
                        row.push(num_cell(Some(level as f64), &reason));
                        row.push(txt_cell(&spec.names[f]));
                        row.push(num_cell(Some(needed), &reason));
                        bn_tbl.row(row);
                    }
                }
            }
        }
        result.push(nca_tbl.build());
        result.push(bn_tbl.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PlsSemMethod);
    registry.register(PlscMethod);
    registry.register(BootstrapMethod);
    registry.register(MediationMethod);
    registry.register(ModerationMethod);
    registry.register(QuadraticMethod);
    registry.register(HigherOrderMethod);
    registry.register(MgaMethod);
    registry.register(MicomMethod);
    registry.register(FimixMethod);
    registry.register(CopulaMethod);
    registry.register(PlsPredictMethod);
    registry.register(CvpatMethod);
    registry.register(IpmaMethod);
    registry.register(NcaMethod);
}
