//! `sem.eval`: PLS model-evaluation measures on top of the
//! `sem.pls` engine — HTMT, the Fornell-Larcker criterion,
//! blindfolding Q2, indicator cross-loadings, composite
//! reliability, AVE and Cohen's f-squared. The model (constructs,
//! indicators, paths) comes from `MethodRequest::model`.
//! Specification: `docs/literature/sem-eval.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Reference,
    ValidationReport,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::Column;

use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{groups, result_of, split_cells, split_columns, w};
use crate::sem_pls::engine::{self, OuterMode, corr, mean_sd, ols_beta, subset_blocks};
use crate::sem_pls::{
    descriptor, err_model, num_cell, parse_spec, preds_of, read_blocks, txt_cell, validate_sem,
};

fn ref_henseler_2015(why_id: &'static str, why_en: &'static str) -> Reference {
    crate::reg::reference(
        "henseler_ringle_sarstedt_2015",
        "Henseler, J., Ringle, C. M., & Sarstedt, M. (2015). A new criterion for assessing discriminant validity in variance-based structural equation modeling. Journal of the Academy of Marketing Science, 43, 115.",
        "10.1007/s11747-014-0403-8",
        why_id,
        why_en,
    )
}

fn ref_fornell_larcker(why_id: &'static str, why_en: &'static str) -> Reference {
    crate::reg::reference(
        "fornell_larcker_1981",
        "Fornell, C., & Larcker, D. F. (1981). Evaluating structural equation models with unobservable variables and measurement error. Journal of Marketing Research, 18, 39.",
        "10.1177/002224378101800104",
        why_id,
        why_en,
    )
}

fn ref_stone_1974() -> Reference {
    crate::reg::reference(
        "stone_1974",
        "Stone, M. (1974). Cross-validatory choice and assessment of statistical predictions. Journal of the Royal Statistical Society B, 36, 111.",
        "10.1111/j.2517-6161.1974.tb00994.x",
        "Kriteria validasi silang Q2 Stone-Geisser.",
        "Stone-Geisser Q2 cross-validatory criterion.",
    )
}

fn ref_geisser_1974() -> Reference {
    crate::reg::reference(
        "geisser_1974",
        "Geisser, S. (1974). A predictive approach to the random effect model. Biometrika, 61, 101.",
        "10.1093/biomet/61.1.101",
        "Prediksi validasi silang dengan pemakaian ulang sampel.",
        "Predictive cross-validation by sample reuse.",
    )
}

fn ref_cohen_1988() -> Reference {
    crate::reg::reference(
        "cohen_1988",
        "Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Lawrence Erlbaum.",
        "10.4324/9780203771587",
        "Ukuran efek f2 untuk regresi.",
        "f-square effect size for regression.",
    )
}

/// Reflective construct indices in model order.
fn reflective(spec: &crate::sem_pls::SemSpec) -> Vec<usize> {
    spec.modes
        .iter()
        .enumerate()
        .filter(|&(_, m)| *m == OuterMode::A)
        .map(|(j, _)| j)
        .collect()
}

// ---------------------------------------------------------------------
// HTMT
// ---------------------------------------------------------------------

struct HtmtMethod;

impl Method for HtmtMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.htmt",
            "Validitas diskriminan HTMT",
            "HTMT discriminant validity",
            "Rasio heterotrait-monotrait antar-konstruk reflektif dari korelasi indikator.",
            "Heterotrait-monotrait ratio of correlations between reflective constructs from indicator correlations.",
            "Direct numpy HTMT on a synthetic model (n=300): A-C 0.78095305, C-D 0.77173036; see docs/literature/sem-eval.md",
            vec![ref_henseler_2015(
                "Rasio heterotrait-monotrait (HTMT).",
                "Heterotrait-monotrait ratio (HTMT).",
            )],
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
        let mut tbl = table("htmt", w("HTMT", "HTMT"), &lead)
            .column(Column::text("construct_a", w("Konstruk A", "Construct A")))
            .column(Column::text("construct_b", w("Konstruk B", "Construct B")))
            .column(Column::num("htmt", w("HTMT", "HTMT"), 10))
            .column(Column::num("hetero", w("Heterotrait", "Heterotrait"), 10))
            .column(Column::num("mono_a", w("Monotrait A", "Monotrait A"), 10))
            .column(Column::num("mono_b", w("Monotrait B", "Monotrait B"), 10));
        let reason = reason_absorbed();
        let refl = reflective(&spec);
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            for (ii, &a) in refl.iter().enumerate() {
                for &b in refl.iter().skip(ii + 1) {
                    let mono = |j: usize| -> Option<f64> {
                        let blk = &blocks[j];
                        let mut vals: Vec<f64> = Vec::new();
                        for x in 0..blk.len() {
                            for y in (x + 1)..blk.len() {
                                vals.push(corr(&blk[x], &blk[y]));
                            }
                        }
                        if vals.is_empty() {
                            None
                        } else {
                            Some(vals.iter().sum::<f64>() / vals.len() as f64)
                        }
                    };
                    let mono_a = mono(a);
                    let mono_b = mono(b);
                    let mut hetero_vals: Vec<f64> = Vec::new();
                    for ca in &blocks[a] {
                        for cb in &blocks[b] {
                            hetero_vals.push(corr(ca, cb));
                        }
                    }
                    let hetero = if hetero_vals.is_empty() {
                        None
                    } else {
                        Some(hetero_vals.iter().sum::<f64>() / hetero_vals.len() as f64)
                    };
                    let htmt = match (hetero, mono_a, mono_b) {
                        (Some(h), Some(ma), Some(mb)) if ma > 0.0 && mb > 0.0 => {
                            Some(h / (ma * mb).sqrt())
                        }
                        _ => None,
                    };
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[a]));
                    row.push(txt_cell(&spec.names[b]));
                    row.push(num_cell(htmt, &reason));
                    row.push(num_cell(hetero, &reason));
                    row.push(num_cell(mono_a, &reason));
                    row.push(num_cell(mono_b, &reason));
                    tbl.row(row);
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Fornell-Larcker criterion
// ---------------------------------------------------------------------

struct FornellLarckerMethod;

impl Method for FornellLarckerMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.fornell_larcker",
            "Kriteria Fornell-Larcker",
            "Fornell-Larcker criterion",
            "Korelasi skor antar-konstruk reflektif dibandingkan dengan akar AVE masing-masing.",
            "Correlations between reflective construct scores compared with each construct's square-root AVE.",
            "Direct numpy implementation on a synthetic model (n=300): A-C correlation 0.69644314 below sqrt-AVE 0.88500983 (A) and 0.92862223 (C); see docs/literature/sem-eval.md",
            vec![ref_fornell_larcker(
                "Kriteria Fornell-Larcker berbasis AVE.",
                "The AVE-based Fornell-Larcker criterion.",
            )],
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
        let mut tbl = table(
            "fornell_larcker",
            w("Fornell-Larcker", "Fornell-Larcker"),
            &lead,
        )
        .column(Column::text("construct_a", w("Konstruk A", "Construct A")))
        .column(Column::text("construct_b", w("Konstruk B", "Construct B")))
        .column(Column::num(
            "corr",
            w("Korelasi skor", "Score correlation"),
            10,
        ))
        .column(Column::num("sqrt_ave_a", w("Akar AVE A", "Sqrt AVE A"), 10))
        .column(Column::num("sqrt_ave_b", w("Akar AVE B", "Sqrt AVE B"), 10))
        .column(Column::num("ok", w("Memenuhi", "Criterion met"), 10));
        let reason = reason_absorbed();
        let refl = reflective(&spec);
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let rel = engine::reliability(&fit, &spec.modes);
            for (ii, &a) in refl.iter().enumerate() {
                for &b in refl.iter().skip(ii + 1) {
                    let (Some(ave_a), Some(ave_b)) = (rel[a].ave, rel[b].ave) else {
                        continue;
                    };
                    let c = corr(&fit.scores[a], &fit.scores[b]);
                    let sa = ave_a.sqrt();
                    let sb = ave_b.sqrt();
                    let ok = f64::from(sa > c.abs() && sb > c.abs());
                    let mut row = split_cells(&group.split);
                    row.push(txt_cell(&spec.names[a]));
                    row.push(txt_cell(&spec.names[b]));
                    row.push(num_cell(Some(c), &reason));
                    row.push(num_cell(Some(sa), &reason));
                    row.push(num_cell(Some(sb), &reason));
                    row.push(num_cell(Some(ok), &reason));
                    tbl.row(row);
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Blindfolding Q2 (cross-validated redundancy, row-wise omission)
// ---------------------------------------------------------------------

struct BlindfoldingMethod;

impl Method for BlindfoldingMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.blindfolding_q2",
            "Blindfolding Q2",
            "Blindfolding Q2",
            "Q2 Stone-Geisser melalui blindfolding redundansi lintas-validasi atas konstruk endogen.",
            "Stone-Geisser Q2 by cross-validated redundancy blindfolding of endogenous constructs.",
            "Direct numpy row-wise omission blindfolding (D=7) on a synthetic model (n=300): Q2 of A 0.10094912, B 0.22019046, C 0.09240614; see docs/literature/sem-eval.md",
            vec![ref_stone_1974(), ref_geisser_1974()],
            vec![OptionSpec::integer(
                "distance",
                "Jarak penghilangan",
                "Omission distance",
                7,
            )],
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
        let distance = request.option_i64("distance").unwrap_or(7);
        if distance < 2 {
            return Err(err_model(
                "Jarak penghilangan blindfolding harus sekurang-kurangnya 2.",
                "The blindfolding omission distance must be at least 2.",
            ));
        }
        let distance = distance as usize;
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut tbl = table("blindfolding", w("Blindfolding", "Blindfolding"), &lead)
            .column(Column::text("construct", w("Konstruk", "Construct")))
            .column(Column::num("q2", w("Q2", "Q2"), 10))
            .column(Column::num("sse", w("SSE", "SSE"), 10))
            .column(Column::num("sso", w("SSO", "SSO"), 10));
        let mut ind_tbl = table(
            "indicators",
            w("Indikator blindfolding", "Blindfolding indicators"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::num("q2", w("Q2", "Q2"), 10))
        .column(Column::num("sse", w("SSE", "SSE"), 10))
        .column(Column::num("sso", w("SSO", "SSO"), 10));
        let reason = reason_absorbed();
        let preds = preds_of(&spec.paths, spec.ids.len());
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let n = blocks.first().and_then(|b| b.first()).map_or(0, Vec::len);
            let mut sso: Vec<Vec<f64>> = Vec::with_capacity(blocks.len());
            for blk in &blocks {
                let mut col_ss = Vec::with_capacity(blk.len());
                for col in blk {
                    let m = col.iter().sum::<f64>() / col.len() as f64;
                    col_ss.push(col.iter().map(|x| (x - m) * (x - m)).sum());
                }
                sso.push(col_ss);
            }
            let mut sse: Vec<Vec<f64>> = sso.iter().map(|row| vec![0.0; row.len()]).collect();
            for r in 0..distance {
                cx.check_cancelled()?;
                let omit: Vec<usize> = (0..n).filter(|&i| i % distance == r).collect();
                if omit.is_empty() || omit.len() >= n {
                    continue;
                }
                let keep: Vec<usize> = (0..n).filter(|&i| i % distance != r).collect();
                let train_fit =
                    engine::pls_fit(&subset_blocks(&blocks, &keep), &spec.modes, &spec.paths);
                let test_blocks = subset_blocks(&blocks, &omit);
                let (pred_scores, _) = engine::predict_scores(&train_fit, &test_blocks);
                let pred_ind = engine::predict_indicators(&train_fit, &pred_scores);
                for (j, blk) in blocks.iter().enumerate() {
                    for (k, _col) in blk.iter().enumerate() {
                        for (ii, &i) in omit.iter().enumerate() {
                            let e = blocks[j][k][i] - pred_ind[j][k][ii];
                            sse[j][k] += e * e;
                        }
                    }
                }
            }
            for j in 0..spec.ids.len() {
                if preds[j].is_empty() {
                    continue;
                }
                let sse_j: f64 = sse[j].iter().sum();
                let sso_j: f64 = sso[j].iter().sum();
                let q2 = if sso_j > 0.0 {
                    Some(1.0 - sse_j / sso_j)
                } else {
                    None
                };
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(q2, &reason));
                row.push(num_cell(Some(sse_j), &reason));
                row.push(num_cell(Some(sso_j), &reason));
                tbl.row(row);
                for (k, ind) in spec.ind_names[j].iter().enumerate() {
                    let q2k = if sso[j][k] > 0.0 {
                        Some(1.0 - sse[j][k] / sso[j][k])
                    } else {
                        None
                    };
                    let mut irow = split_cells(&group.split);
                    irow.push(txt_cell(&spec.names[j]));
                    irow.push(txt_cell(ind));
                    irow.push(num_cell(q2k, &reason));
                    irow.push(num_cell(Some(sse[j][k]), &reason));
                    irow.push(num_cell(Some(sso[j][k]), &reason));
                    ind_tbl.row(irow);
                }
            }
        }
        result.push(tbl.build());
        result.push(ind_tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Cross-loadings
// ---------------------------------------------------------------------

struct CrossLoadingsMethod;

impl Method for CrossLoadingsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.cross_loadings",
            "Cross-loading indikator",
            "Indicator cross-loadings",
            "Korelasi setiap indikator dengan semua skor konstruk dibandingkan dengan loading konstruknya sendiri.",
            "Correlation of every indicator with all construct scores compared with its loading on its own construct.",
            "Direct numpy implementation on a synthetic model (n=300): A.a1 loading on A 0.89673415 vs next highest on C 0.63269012; see docs/literature/sem-eval.md",
            vec![ref_henseler_2015(
                "Kriteria cross-loading validitas diskriminan.",
                "Cross-loading discriminant-validity criterion.",
            )],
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
        let mut tbl = table(
            "cross_loadings",
            w("Cross-loading", "Cross-loadings"),
            &lead,
        )
        .column(Column::text("indicator", w("Indikator", "Indicator")))
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::num("loading", w("Loading", "Loading"), 10))
        .column(Column::num(
            "own",
            w("Konstruk sendiri", "Own construct"),
            10,
        ));
        let reason = reason_absorbed();
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            for (j, blk) in fit.std_blocks.iter().enumerate() {
                for (k, col) in blk.iter().enumerate() {
                    for m in 0..spec.ids.len() {
                        let loading = corr(col, &fit.scores[m]);
                        let mut row = split_cells(&group.split);
                        row.push(txt_cell(&spec.ind_names[j][k]));
                        row.push(txt_cell(&spec.names[m]));
                        row.push(num_cell(Some(loading), &reason));
                        row.push(num_cell(Some(f64::from(m == j)), &reason));
                        tbl.row(row);
                    }
                }
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Composite reliability
// ---------------------------------------------------------------------

struct CompositeReliabilityMethod;

impl Method for CompositeReliabilityMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.composite_reliability",
            "Reliabilitas komposit",
            "Composite reliability",
            "Reliabilitas komposit rho_c konstruk reflektif dari loading PLS.",
            "Composite reliability rho_c of reflective constructs from PLS loadings.",
            "Direct numpy implementation on a synthetic model (n=300): rho_c of A 0.91548585, C 0.94945616; see docs/literature/sem-eval.md",
            vec![ref_fornell_larcker(
                "Reliabilitas komposit rho_c.",
                "Composite reliability rho_c.",
            )],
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
        let mut tbl = table(
            "composite_reliability",
            w("Reliabilitas komposit", "Composite reliability"),
            &lead,
        )
        .column(Column::text("construct", w("Konstruk", "Construct")))
        .column(Column::num("rho_c", w("rho_c", "rho_c"), 10));
        let reason = reason_absorbed();
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let rel = engine::reliability(&fit, &spec.modes);
            for j in reflective(&spec) {
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(rel[j].rho_c, &reason));
                tbl.row(row);
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Average variance extracted
// ---------------------------------------------------------------------

struct AveMethod;

impl Method for AveMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.ave",
            "Varians ekstraksi rata-rata",
            "Average variance extracted",
            "AVE konstruk reflektif dari loading PLS beserta akarnya.",
            "AVE of reflective constructs from PLS loadings and its square root.",
            "Direct numpy implementation on a synthetic model (n=300): AVE of A 0.78324241 (sqrt 0.88500983), C 0.86233925; see docs/literature/sem-eval.md",
            vec![ref_fornell_larcker(
                "Varians ekstraksi rata-rata (AVE).",
                "Average variance extracted (AVE).",
            )],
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
        let mut tbl = table("ave", w("AVE", "AVE"), &lead)
            .column(Column::text("construct", w("Konstruk", "Construct")))
            .column(Column::num("ave", w("AVE", "AVE"), 10))
            .column(Column::num("sqrt_ave", w("Akar AVE", "Sqrt AVE"), 10));
        let reason = reason_absorbed();
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            let rel = engine::reliability(&fit, &spec.modes);
            for j in reflective(&spec) {
                let ave = rel[j].ave;
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[j]));
                row.push(num_cell(ave, &reason));
                row.push(num_cell(ave.map(|v| v.sqrt()), &reason));
                tbl.row(row);
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// Cohen's f-squared
// ---------------------------------------------------------------------

fn r2_of(scores: &[Vec<f64>], pred_list: &[usize], t: usize) -> Option<f64> {
    if pred_list.is_empty() {
        return Some(0.0);
    }
    let y = &scores[t];
    let cols: Vec<Vec<f64>> = pred_list.iter().map(|&k| scores[k].clone()).collect();
    let b = ols_beta(&cols, y)?;
    let (mj, _) = mean_sd(y);
    let mut ss_res = 0.0;
    let mut ss_tot = 0.0;
    for i in 0..y.len() {
        let fit_i: f64 = pred_list
            .iter()
            .enumerate()
            .map(|(ii, &k)| b[ii] * scores[k][i])
            .sum();
        let e = y[i] - fit_i;
        ss_res += e * e;
        let d = y[i] - mj;
        ss_tot += d * d;
    }
    if ss_tot > 0.0 {
        Some(1.0 - ss_res / ss_tot)
    } else {
        None
    }
}

struct FSquaredMethod;

impl Method for FSquaredMethod {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor(
            "sem.eval.f_squared",
            "Ukuran efek f2",
            "f-squared effect size",
            "Ukuran efek f2 Cohen setiap prediktor terhadap konstruk endogen dari perubahan R2 struktural.",
            "Cohen's f-squared effect size of every predictor on each endogenous construct from structural R2 changes.",
            "Direct numpy implementation on a synthetic model (n=300): A->C f2 0.66497114 (R2 0.54289946 falls to 0.23894080 without A); see docs/literature/sem-eval.md",
            vec![ref_cohen_1988()],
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
        let mut tbl = table(
            "f_squared",
            w("Ukuran efek f2", "f-squared effect sizes"),
            &lead,
        )
        .column(Column::text("from", w("Dari", "From")))
        .column(Column::text("to", w("Ke", "To")))
        .column(Column::num("f_squared", w("f2", "f2"), 10))
        .column(Column::num("r2_incl", w("R2 dengan", "R2 with"), 10))
        .column(Column::num("r2_excl", w("R2 tanpa", "R2 without"), 10));
        let reason = reason_absorbed();
        let preds = preds_of(&spec.paths, spec.ids.len());
        for group in &client_groups {
            cx.check_cancelled()?;
            let blocks = read_blocks(group, &spec)?;
            let fit = engine::pls_fit(&blocks, &spec.modes, &spec.paths);
            for &(f, t) in &spec.paths {
                let r2_incl = r2_of(&fit.scores, &preds[t], t);
                let excl: Vec<usize> = preds[t].iter().copied().filter(|&k| k != f).collect();
                let r2_excl = r2_of(&fit.scores, &excl, t);
                let f2 = match (r2_incl, r2_excl) {
                    (Some(ri), Some(re)) if ri < 1.0 => Some((ri - re) / (1.0 - ri)),
                    _ => None,
                };
                let mut row = split_cells(&group.split);
                row.push(txt_cell(&spec.names[f]));
                row.push(txt_cell(&spec.names[t]));
                row.push(num_cell(f2, &reason));
                row.push(num_cell(r2_incl, &reason));
                row.push(num_cell(r2_excl, &reason));
                tbl.row(row);
            }
        }
        result.push(tbl.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(HtmtMethod);
    registry.register(FornellLarckerMethod);
    registry.register(BlindfoldingMethod);
    registry.register(CrossLoadingsMethod);
    registry.register(CompositeReliabilityMethod);
    registry.register(AveMethod);
    registry.register(FSquaredMethod);
}
