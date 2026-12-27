//! Parameter-stability tests: Chow, Quandt-Andrews, Bai-Perron, CUSUM.
//! Specification: `docs/literature/econ-diag.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Slot,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::econ_ts::{ols, validate_unweighted};
use crate::frame::{check_numeric, groups, numeric_slot, split_cells, split_columns, w};
use crate::reg::reference;

use super::tables::{QA_CRIT, QA_SURV, QA_TRIMS};
use super::{RESPONSE, RegFrame, VARIABLES, err_invalid, err_short, f_sf, full_fit, reg_frame};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

fn response_slot() -> Slot {
    numeric_slot(RESPONSE, "Variabel terikat", "Response").with_count(1, Some(1))
}

fn variables_slot(min: u32) -> Slot {
    numeric_slot(VARIABLES, "Regresor", "Regressors").with_count(min, Some(32))
}

fn validate_diag(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
    report
}

fn chow_1960() -> stat_contract::Reference {
    reference(
        "chow_1960",
        "Chow, G. C. (1960). Tests of equality between sets of coefficients in two linear regressions. Econometrica, 28, 591.",
        "10.2307/1910133",
        "Uji F dua rezim pada titik patah yang diketahui.",
        "The two-regime F test at a known break point.",
    )
}

fn andrews_1993() -> stat_contract::Reference {
    reference(
        "andrews_1993",
        "Andrews, D. W. K. (1993). Tests for parameter instability and structural change with unknown change point. Econometrica, 61, 821.",
        "10.2307/2951764",
        "Statistik supF/supWald dan distribusi batas jembatan Brownian-nya.",
        "The supF/supWald statistics and their limiting Brownian-bridge distributions.",
    )
}

fn hansen_1997() -> stat_contract::Reference {
    reference(
        "hansen_1997",
        "Hansen, B. E. (1997). Approximate asymptotic p values for structural-change tests. Journal of Business & Economic Statistics, 15, 60-67.",
        "10.1080/07350015.1997.10524687",
        "Program tabel nilai kritis asimtotik yang diikuti di sini.",
        "The tabulated asymptotic critical values programme followed here.",
    )
}

fn bai_perron_1998() -> stat_contract::Reference {
    reference(
        "bai_perron_1998",
        "Bai, J., & Perron, P. (1998). Estimating and testing linear models with multiple structural changes. Econometrica, 66, 47.",
        "10.2307/2998540",
        "Penduga kuadrat terkecil global dan pemilihan jumlah patahan dengan kriteria informasi.",
        "The global least-squares estimator and information-criterion selection of the number of breaks.",
    )
}

fn bai_perron_2002() -> stat_contract::Reference {
    reference(
        "bai_perron_2002",
        "Bai, J., & Perron, P. (2002). Computation and analysis of multiple structural change models. Journal of Applied Econometrics, 18, 1-22.",
        "10.1002/jae.659",
        "Komputasi program dinamis dari optimum global.",
        "The dynamic-programming computation of the global optimum.",
    )
}

fn brown_durbin_evans_1975() -> stat_contract::Reference {
    reference(
        "brown_durbin_evans_1975",
        "Brown, R. L., Durbin, J., & Evans, J. M. (1975). Techniques for testing the constancy of regression relationships over time. Journal of the Royal Statistical Society B, 37, 149-163.",
        "10.1111/j.2517-6161.1975.tb01532.x",
        "Proses CUSUM residual rekursif dan batas signifikansinya.",
        "The recursive-residual CUSUM process and its significance boundaries.",
    )
}

/// RSS of the segment `rows[a..b]` of the frame; infinite when the
/// segment cannot carry the design.
fn segment_rss(frame: &RegFrame, a: usize, b: usize) -> f64 {
    if b - a <= frame.k {
        return f64::INFINITY;
    }
    let data = super::frame_design(frame, a, b);
    match ols(&data, &frame.y[a..b]) {
        Ok(fit) => fit.rss,
        Err(_) => f64::INFINITY,
    }
}

fn chow_f(frame: &RegFrame, pooled: f64, split: usize) -> f64 {
    let (n, k) = (frame.n, frame.k);
    let rss1 = segment_rss(frame, 0, split);
    let rss2 = segment_rss(frame, split, n);
    let num = (pooled - rss1 - rss2) / k as f64;
    let den = (rss1 + rss2) / (n - 2 * k) as f64;
    if den > 0.0 { num / den } else { f64::NAN }
}

/// supF scan shared by Quandt-Andrews and the Bai-Perron first-break test.
/// Returns (supF, first-segment length at the maximum, h).
fn sup_f_scan(frame: &RegFrame, pooled: f64, trim: f64) -> (f64, usize, usize) {
    let n = frame.n;
    let h = (trim * n as f64).ceil() as usize;
    let mut best = f64::NEG_INFINITY;
    let mut best_tau = h;
    for tau in h..=(n - h) {
        let f = chow_f(frame, pooled, tau);
        if f > best {
            best = f;
            best_tau = tau;
        }
    }
    (best, best_tau, h)
}

fn trim_option(request: &MethodRequest) -> Result<f64, EngineError> {
    let trim = request.option_f64("trim").unwrap_or(0.15);
    if !(trim > 0.0 && trim < 0.5) {
        return Err(err_invalid(
            "Trimming harus di antara 0 dan 0.5.",
            "The trimming must lie between 0 and 0.5.",
        ));
    }
    Ok(trim)
}

fn qa_trim_index(trim: f64) -> Option<usize> {
    QA_TRIMS.iter().position(|t| (t - trim).abs() < 1e-9)
}

/// Interpolated Quandt-Andrews p-value and the 1/5/10% critical values,
/// or None when the table does not cover (trim, k).
fn qa_table(trim: f64, k: usize, stat: f64) -> Option<(f64, [f64; 3])> {
    let ti = qa_trim_index(trim)?;
    if k == 0 || k > 8 {
        return None;
    }
    let row = &QA_CRIT[ti][k - 1];
    let crits = [row[9], row[7], row[5]];
    if !stat.is_finite() || stat <= 0.0 {
        return Some((f64::NAN, crits));
    }
    let logp = |i: usize| libm::log(QA_SURV[i]);
    let seg = |i: usize| -> f64 {
        let (x0, x1) = (row[i], row[i + 1]);
        logp(i)
            + (libm::log(stat) - libm::log(x0)) * (logp(i + 1) - logp(i))
                / (libm::log(x1) - libm::log(x0))
    };
    let lp = if stat < row[0] {
        seg(0)
    } else if stat > row[11] {
        seg(10)
    } else {
        let mut i = 0;
        while i < 11 && stat >= row[i + 1] {
            i += 1;
        }
        seg(i)
    };
    let p = libm::exp(lp).clamp(1e-12, 1.0 - 1e-12);
    Some((p, crits))
}

fn qa_reason() -> Words {
    w(
        "trimming atau jumlah parameter di luar tabel nilai kritis",
        "trimming or parameter count outside the critical-value table",
    )
}

/// Tail cells of a supF test row (after the split-group lead cells):
/// statistic, p-value, optional sup-Wald, break index, critical values, n.
fn supf_cells(
    stat: f64,
    table: Option<(f64, [f64; 3])>,
    break_1based: usize,
    sup_wald: Option<f64>,
    nobs: usize,
) -> Vec<Cell> {
    let mut cells = vec![Cell::Number(stat)];
    match table {
        Some((p, _)) => cells.push(Cell::Number(p)),
        None => cells.push(Cell::Undefined(qa_reason())),
    }
    if let Some(wald) = sup_wald {
        cells.push(Cell::Number(wald));
    }
    cells.push(Cell::Number(break_1based as f64));
    for idx in 0..3 {
        match table {
            Some((_, c)) => cells.push(Cell::Number(c[idx])),
            None => cells.push(Cell::Undefined(qa_reason())),
        }
    }
    cells.push(Cell::Number(nobs as f64));
    cells
}

struct ChowMethod;

impl Method for ChowMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.chow",
            "Uji patahan Chow",
            "Chow break test",
        )
        .with_description(
            "Uji F kesetaraan koefisien antara dua rezim yang dipisah pada fraksi patahan pilihan.",
            "F test of coefficient equality between the two regimes split at a given break fraction.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(1))
        .with_option(OptionSpec::float(
            "break_fraction",
            "Fraksi titik patah",
            "Break fraction",
            0.5,
        ))
        .with_verification(
            VerificationLevel::Published,
            &["Direct computation on diff-log macrodata (break_fraction 0.5): F 1.4053175160 p 0.242485, pooled RSS 0.00201975; see docs/literature/econ-diag.md"],
        )
        .with_reference(chow_1960())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji", "Test"), &lead)
            .column(Column::num("statistic", w("statistik", "statistic"), 10))
            .column(Column::num("p_value", w("nilai-p", "p-value"), 10))
            .column(Column::int(
                "break_index",
                w("indeks patahan", "break index"),
            ))
            .column(Column::int("df_num", w("db pembilang", "numerator df")))
            .column(Column::int("df_resid", w("db residual", "residual df")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let frac = request.option_f64("break_fraction").unwrap_or(0.5);
        if !(frac > 0.0 && frac < 1.0) {
            return Err(err_invalid(
                "break_fraction harus di antara 0 dan 1.",
                "The break fraction must lie between 0 and 1.",
            ));
        }
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            let (n, k) = (frame.n, frame.k);
            let b = (frac * n as f64).floor() as usize;
            if b <= k || n - b <= k {
                return Err(err_short(
                    "Bagian terlalu pendek untuk uji Chow.",
                    "A Chow segment is too short.",
                ));
            }
            let stat = chow_f(&frame, fit.rss, b);
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(stat));
            row.push(Cell::Number(f_sf(stat, k as f64, (n - 2 * k) as f64)));
            row.push(Cell::Number((b + 1) as f64));
            row.push(Cell::Number(k as f64));
            row.push(Cell::Number((n - 2 * k) as f64));
            row.push(Cell::Number(n as f64));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

struct QuandtAndrewsMethod;

impl Method for QuandtAndrewsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.quandt_andrews",
            "Uji supF Quandt-Andrews",
            "Quandt-Andrews supF test",
        )
        .with_description(
            "Uji supF/supWald untuk satu patahan struktural dengan waktu yang tidak diketahui, dengan nilai kritis asimtotik Andrews pada sampel tertrim.",
            "Supremum Wald/F test for a single structural break of unknown timing, with Andrews asymptotic critical values over the trimmed sample.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(1))
        .with_option(OptionSpec::float(
            "trim",
            "Porsi trim",
            "Trimming fraction",
            0.15,
        ))
        .with_verification(
            VerificationLevel::Published,
            &["Direct computation on diff-log macrodata (trim 0.15): supF 3.24195497 at break_index 33; simulated 5% critical value for k=3 is 4.692284; see docs/literature/econ-diag.md"],
        )
        .with_reference(andrews_1993())
        .with_reference(hansen_1997())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji", "Test"), &lead)
            .column(Column::num("statistic", w("supF", "supF"), 10))
            .column(Column::num("p_value", w("nilai-p", "p-value"), 10))
            .column(Column::num("sup_wald", w("supWald", "supWald"), 10))
            .column(Column::int(
                "break_index",
                w("indeks patahan", "break index"),
            ))
            .column(Column::num("crit_01", w("kritis 1%", "1% critical"), 10))
            .column(Column::num("crit_05", w("kritis 5%", "5% critical"), 10))
            .column(Column::num("crit_10", w("kritis 10%", "10% critical"), 10))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let trim = trim_option(request)?;
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            let (n, k) = (frame.n, frame.k);
            if 2 * k >= n {
                return Err(err_short(
                    "Pengamatan kurang untuk uji Quandt-Andrews.",
                    "Not enough observations for the Quandt-Andrews test.",
                ));
            }
            let h = (trim * n as f64).ceil() as usize;
            if n < 2 * h || h <= k {
                return Err(err_short(
                    "Bagian terlalu pendek untuk uji Quandt-Andrews.",
                    "A Quandt-Andrews segment is too short.",
                ));
            }
            let (supf, tau, _) = sup_f_scan(&frame, fit.rss, trim);
            let table = qa_table(trim, k, supf);
            let mut row = split_cells(&group.split);
            row.extend(supf_cells(supf, table, tau + 1, Some(supf * k as f64), n));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

/// Prefix Gram data for fast segment RSS in the Bai-Perron search.
struct Prefix {
    gram: Vec<Matrix>,
    gy: Vec<Vec<f64>>,
    yy: Vec<f64>,
    k: usize,
}

impl Prefix {
    fn build(frame: &RegFrame) -> Prefix {
        let (n, k) = (frame.n, frame.k);
        let mut gram = vec![Matrix::zeros(k, k); n + 1];
        let mut gy = vec![vec![0.0; k]; n + 1];
        let mut yy = vec![0.0; n + 1];
        for t in 0..n {
            let mut g = gram[t].clone();
            for i in 0..k {
                gy[t + 1][i] = gy[t][i] + frame.x_cols[i][t] * frame.y[t];
                for j in 0..k {
                    g[(i, j)] = gram[t][(i, j)] + frame.x_cols[i][t] * frame.x_cols[j][t];
                }
            }
            gram[t + 1] = g;
            yy[t + 1] = yy[t] + frame.y[t] * frame.y[t];
        }
        Prefix { gram, gy, yy, k }
    }

    fn rss(&self, a: usize, b: usize) -> f64 {
        let k = self.k;
        let ga = &self.gram[a];
        let gb = &self.gram[b];
        let g = Matrix::from_fn(k, k, |i, j| gb[(i, j)] - ga[(i, j)]);
        let rhs: Vec<f64> = (0..k).map(|i| self.gy[b][i] - self.gy[a][i]).collect();
        match super::solve_spd(&g, &rhs) {
            Some(beta) => {
                let explained: f64 = beta.iter().zip(&rhs).map(|(bv, r)| bv * r).sum();
                let yy = self.yy[b] - self.yy[a];
                let v = yy - explained;
                if v < 0.0 && v > -1e-9 * (1.0 + yy) {
                    0.0
                } else {
                    v
                }
            }
            None => f64::INFINITY,
        }
    }
}

fn backtrack(parent: &[Vec<usize>], segments: usize, n: usize) -> Vec<usize> {
    let mut breaks = Vec::new();
    let mut t = n;
    let mut j = segments;
    while j > 1 {
        let s = parent[j][t];
        breaks.push(s);
        t = s;
        j -= 1;
    }
    breaks.sort_unstable();
    breaks
}

struct BaiPerronMethod;

impl Method for BaiPerronMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.bai_perron",
            "Patahan ganda Bai-Perron",
            "Bai-Perron multiple breaks",
        )
        .with_description(
            "Pencarian kuadrat terkecil global atas jumlah dan waktu patahan struktural dengan program dinamis, dengan pemilihan BIC dan uji supF patahan pertama.",
            "Global least-squares search over the number and timing of structural breaks by dynamic programming, with BIC selection and a first-break supF test.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(1))
        .with_option(OptionSpec::float(
            "trim",
            "Porsi trim",
            "Trimming fraction",
            0.15,
        ))
        .with_option(
            OptionSpec::integer("max_breaks", "Patahan maksimum", "Maximum number of breaks", 5)
                .with_range(Some(0.0), Some(20.0)),
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct computation on diff-log macrodata (trim 0.15): m=0 SSR 0.0020197544 BIC -2309.710703 (selected); m=1 break at 33; m=2 breaks 33, 64; synthetic level shifts at 71 and 141 recovered; see docs/literature/econ-diag.md"],
        )
        .with_reference(bai_perron_1998())
        .with_reference(bai_perron_2002())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let mut models = table("models", w("Model", "Models"), &lead)
            .column(Column::text("breaks", w("patahan", "breaks")))
            .column(Column::num("ssr", w("SSR", "SSR"), 10))
            .column(Column::num("bic", w("BIC", "BIC"), 10))
            .column(Column::int("selected", w("terpilih", "selected")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let mut breaks_table = table("breaks", w("Patahan", "Breaks"), &lead)
            .column(Column::text("breaks", w("patahan", "breaks")))
            .column(Column::int(
                "break_number",
                w("jumlah patahan", "break count"),
            ))
            .column(Column::int(
                "break_index",
                w("indeks patahan pertama", "first break index"),
            ));
        let mut test = table("test", w("Uji", "Test"), &lead)
            .column(Column::num("statistic", w("supF", "supF"), 10))
            .column(Column::num("p_value", w("nilai-p", "p-value"), 10))
            .column(Column::int(
                "break_index",
                w("indeks patahan", "break index"),
            ))
            .column(Column::num("crit_01", w("kritis 1%", "1% critical"), 10))
            .column(Column::num("crit_05", w("kritis 5%", "5% critical"), 10))
            .column(Column::num("crit_10", w("kritis 10%", "10% critical"), 10))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let trim = trim_option(request)?;
        let max_breaks_req = request.option_i64("max_breaks").unwrap_or(5);
        if max_breaks_req < 0 {
            return Err(err_invalid(
                "max_breaks harus non-negatif.",
                "The maximum number of breaks must be non-negative.",
            ));
        }
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let _ = full_fit(&frame)?;
            let (n, k) = (frame.n, frame.k);
            let h = (trim * n as f64).ceil() as usize;
            if h <= k {
                return Err(err_short(
                    "Trimming terlalu kecil; bagian tidak melewati jumlah parameter.",
                    "The trimming is too small; segments must exceed the parameter count.",
                ));
            }
            let feasible = n / h;
            let max_breaks = (max_breaks_req as usize).min(feasible.saturating_sub(1));
            let prefix = Prefix::build(&frame);
            let max_segments = max_breaks + 1;
            let mut dp = vec![vec![f64::INFINITY; n + 1]; max_segments + 1];
            let mut parent = vec![vec![0usize; n + 1]; max_segments + 1];
            for (t, cell) in dp[1].iter_mut().enumerate().skip(h) {
                *cell = prefix.rss(0, t);
            }
            for j in 2..=max_segments {
                let (prev_rows, cur_rows) = dp.split_at_mut(j);
                let prev = &prev_rows[j - 1];
                let cur = &mut cur_rows[0];
                for (t, cell) in cur.iter_mut().enumerate().skip(j * h) {
                    let mut best = f64::INFINITY;
                    let mut bs = (j - 1) * h;
                    for (s, pv) in prev
                        .iter()
                        .enumerate()
                        .skip((j - 1) * h)
                        .take(t - h + 1 - (j - 1) * h)
                    {
                        let v = pv + prefix.rss(s, t);
                        if v < best {
                            best = v;
                            bs = s;
                        }
                    }
                    *cell = best;
                    parent[j][t] = bs;
                }
            }
            let logn = libm::log(n as f64);
            let mut bics: Vec<f64> = Vec::new();
            let mut break_lists: Vec<Vec<usize>> = Vec::new();
            for m in 0..=max_breaks {
                let ssr = dp[m + 1][n];
                if !ssr.is_finite() {
                    break;
                }
                let bic = n as f64 * libm::log(ssr / n as f64) + ((m + 1) * k + m) as f64 * logn;
                bics.push(bic);
                break_lists.push(backtrack(&parent, m + 1, n));
            }
            let best_bic = bics.iter().copied().fold(f64::INFINITY, f64::min);
            let lead_cells = split_cells(&group.split);
            for (m, (bic, breaks)) in bics.iter().zip(&break_lists).enumerate() {
                let bd = breaks
                    .iter()
                    .map(|b| (b + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                let mut row = lead_cells.clone();
                row.push(Cell::Words(Words::same(&bd)));
                row.push(Cell::Number(dp[m + 1][n]));
                row.push(Cell::Number(*bic));
                row.push(Cell::Number(if *bic <= best_bic + 1e-12 {
                    1.0
                } else {
                    0.0
                }));
                row.push(Cell::Number(n as f64));
                models.row(row);
                let mut brow = lead_cells.clone();
                brow.push(Cell::Words(Words::same(&bd)));
                brow.push(Cell::Number(m as f64));
                match breaks.first() {
                    Some(b0) => brow.push(Cell::Number((b0 + 1) as f64)),
                    None => brow.push(Cell::Undefined(w("tidak ada patahan", "no break"))),
                }
                breaks_table.row(brow);
            }
            // First-break supF test at the same trimming.
            let pooled = dp[1][n];
            let (supf, tau, _) = sup_f_scan(&frame, pooled, trim);
            let qtable = qa_table(trim, k, supf);
            let mut row = lead_cells.clone();
            row.extend(supf_cells(supf, qtable, tau + 1, None, n));
            test.row(row);
        }
        result.push(models.build());
        result.push(breaks_table.build());
        result.push(test.build());
        Ok(result)
    }
}

/// Recursive (one-step-ahead) residuals w_t for observations k+1..n (1-based).
fn recursive_residuals(frame: &RegFrame) -> Result<Vec<f64>, EngineError> {
    let (n, k) = (frame.n, frame.k);
    if n <= k {
        return Err(err_short(
            "Pengamatan kurang untuk residual rekursif.",
            "Not enough observations for recursive residuals.",
        ));
    }
    let row = |t: usize| -> Vec<f64> { frame.x_cols.iter().map(|c| c[t]).collect() };
    let gram0 = Matrix::from_fn(k, k, |i, j| {
        (0..k)
            .map(|t| frame.x_cols[i][t] * frame.x_cols[j][t])
            .sum::<f64>()
    });
    let rhs0: Vec<f64> = (0..k)
        .map(|i| (0..k).map(|t| frame.x_cols[i][t] * frame.y[t]).sum())
        .collect();
    let mut beta = super::solve_spd(&gram0, &rhs0).ok_or_else(|| {
        err_invalid(
            "Matriks desain awal singular.",
            "The initial design matrix is singular.",
        )
    })?;
    let mut inv: Vec<Vec<f64>> = vec![vec![0.0; k]; k];
    for j in 0..k {
        let e: Vec<f64> = (0..k).map(|i| if i == j { 1.0 } else { 0.0 }).collect();
        let col = super::solve_spd(&gram0, &e).ok_or_else(|| {
            err_invalid(
                "Matriks desain awal singular.",
                "The initial design matrix is singular.",
            )
        })?;
        for (i, inv_row) in inv.iter_mut().enumerate() {
            inv_row[j] = col[i];
        }
    }
    let rows: Vec<Vec<f64>> = (k..n).map(&row).collect();
    let mut w = Vec::with_capacity(n - k);
    for (xt, yi) in rows.into_iter().zip(&frame.y[k..]) {
        let mut tmp = vec![0.0; k];
        for i in 0..k {
            tmp[i] = inv[i].iter().zip(&xt).map(|(a, b)| a * b).sum::<f64>();
        }
        let quad: f64 = xt.iter().zip(&tmp).map(|(a, b)| a * b).sum();
        let ft = 1.0 + quad;
        if ft.is_nan() || ft <= 0.0 {
            return Err(err_invalid(
                "Pembagi residual rekursif tidak positif.",
                "The recursive-residual divisor is not positive.",
            ));
        }
        let pred: f64 = xt.iter().zip(&beta).map(|(a, b)| a * b).sum();
        let resid = yi - pred;
        w.push(resid / libm::sqrt(ft));
        for i in 0..k {
            for j in 0..k {
                inv[i][j] -= tmp[i] * tmp[j] / ft;
            }
        }
        for i in 0..k {
            beta[i] += tmp[i] * resid / ft;
        }
    }
    Ok(w)
}

struct CusumMethod;

impl Method for CusumMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.cusum",
            "CUSUM residual rekursif",
            "Recursive-residual CUSUM",
        )
        .with_description(
            "Jumlah kumulatif Brown-Durbin-Evans dari residual rekursif terhadap batas konstansinya pada taraf 5%.",
            "Brown-Durbin-Evans cumulative sum of recursive residuals against its 5% constancy boundaries.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(1))
        .with_verification(
            VerificationLevel::Published,
            &["Direct computation on diff-log macrodata (m=199): sigma 0.00319387, first process value 0.06897356, last -19.49076007, maximum ratio 0.70692133 (no crossing); see docs/literature/econ-diag.md"],
        )
        .with_reference(brown_durbin_evans_1975())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let mut series = table("cusum", w("CUSUM", "CUSUM"), &lead)
            .column(Column::int("index", w("indeks", "index")))
            .column(Column::num("cusum", w("CUSUM", "CUSUM"), 10))
            .column(Column::num("lower", w("batas bawah", "lower bound"), 10))
            .column(Column::num("upper", w("batas atas", "upper bound"), 10));
        let mut test = table("test", w("Uji", "Test"), &lead)
            .column(Column::num(
                "max_ratio",
                w("rasio maksimum", "maximum ratio"),
                10,
            ))
            .column(Column::int("crosses", w("persilangan", "crosses")))
            .column(Column::int(
                "first_crossing",
                w("persilangan pertama", "first crossing"),
            ))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let wres = recursive_residuals(&frame)?;
            let m = wres.len();
            if m < 2 {
                return Err(err_short(
                    "Pengamatan kurang untuk uji CUSUM.",
                    "Not enough observations for the CUSUM test.",
                ));
            }
            let sigma2 = wres.iter().map(|v| v * v).sum::<f64>() / (m - 1) as f64;
            let sigma = libm::sqrt(sigma2);
            let a = 0.948;
            let sqrtm = libm::sqrt(m as f64);
            let mut run = 0.0;
            let mut max_ratio = 0.0f64;
            let mut crosses = false;
            let mut first_crossing: Option<usize> = None;
            let lead_cells = split_cells(&group.split);
            for (jj, wj) in wres.iter().enumerate() {
                let j = jj + 1;
                run += wj;
                let process = run / sigma;
                let bound = a * (sqrtm + 2.0 * (j - 1) as f64 / sqrtm);
                let ratio = process.abs() / bound;
                if ratio > max_ratio {
                    max_ratio = ratio;
                }
                if process.abs() > bound {
                    crosses = true;
                    if first_crossing.is_none() {
                        first_crossing = Some(frame.k + j);
                    }
                }
                let mut row = lead_cells.clone();
                row.push(Cell::Number((frame.k + j) as f64));
                row.push(Cell::Number(process));
                row.push(Cell::Number(-bound));
                row.push(Cell::Number(bound));
                series.row(row);
            }
            let mut row = lead_cells.clone();
            row.push(Cell::Number(max_ratio));
            row.push(Cell::Number(if crosses { 1.0 } else { 0.0 }));
            match first_crossing {
                Some(idx) => row.push(Cell::Number(idx as f64)),
                None => row.push(Cell::Undefined(w("tidak ada persilangan", "no crossing"))),
            }
            row.push(Cell::Number(frame.n as f64));
            test.row(row);
        }
        result.push(series.build());
        result.push(test.build());
        Ok(result)
    }
}

/// Kolmogorov survival function P(sup|BB| > x) for a Brownian bridge.
fn kolmogorov_sf(x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x < 1.0 {
        // Reflection (theta) series, accurate for small x.
        let mut s = 0.0;
        for j in 1..=200usize {
            let odd = (2 * j - 1) as f64;
            s += libm::exp(
                -(odd * odd) * core::f64::consts::PI * core::f64::consts::PI / (8.0 * x * x),
            );
        }
        1.0 - libm::sqrt(2.0 * core::f64::consts::PI) / x * s
    } else {
        let mut s = 0.0;
        let mut sign = 1.0;
        for j in 1..=200usize {
            let term = libm::exp(-2.0 * (j as f64) * (j as f64) * x * x);
            s += sign * term;
            sign = -sign;
            if term < 1e-16 {
                break;
            }
        }
        2.0 * s
    }
}

struct CusumSqMethod;

impl Method for CusumSqMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.cusumsq",
            "CUSUMSQ residual rekursif",
            "Recursive-residual CUSUMSQ",
        )
        .with_description(
            "Jumlah kumulatif Brown-Durbin-Evans dari residual rekursif kuadrat, diuji terhadap distribusi jembatan Brownian.",
            "Brown-Durbin-Evans cumulative sum of squared recursive residuals, tested against the Brownian-bridge distribution.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(1))
        .with_verification(
            VerificationLevel::Published,
            &["Direct computation on diff-log macrodata: S_1 0.00002403, maximum deviation 0.18077667, statistic 2.55016870; see docs/literature/econ-diag.md"],
        )
        .with_reference(brown_durbin_evans_1975())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_diag(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let mut series = table("cusumsq", w("CUSUMSQ", "CUSUMSQ"), &lead)
            .column(Column::int("index", w("indeks", "index")))
            .column(Column::num("cusumsq", w("CUSUMSQ", "CUSUMSQ"), 10))
            .column(Column::num("expected", w("harapan", "expected"), 10))
            .column(Column::num("deviation", w("deviasi", "deviation"), 10));
        let mut test = table("test", w("Uji", "Test"), &lead)
            .column(Column::num("statistic", w("statistik", "statistic"), 10))
            .column(Column::num("p_value", w("nilai-p", "p-value"), 10))
            .column(Column::num("crit_01", w("kritis 1%", "1% critical"), 10))
            .column(Column::num("crit_05", w("kritis 5%", "5% critical"), 10))
            .column(Column::num("crit_10", w("kritis 10%", "10% critical"), 10))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let wres = recursive_residuals(&frame)?;
            let m = wres.len();
            if m < 2 {
                return Err(err_short(
                    "Pengamatan kurang untuk uji CUSUMSQ.",
                    "Not enough observations for the CUSUMSQ test.",
                ));
            }
            let total: f64 = wres.iter().map(|v| v * v).sum();
            if total <= 0.0 {
                return Err(err_invalid(
                    "Residual rekursif konstan untuk uji CUSUMSQ.",
                    "The recursive residuals are constant for the CUSUMSQ test.",
                ));
            }
            let mut run = 0.0;
            let mut max_dev = 0.0f64;
            let lead_cells = split_cells(&group.split);
            for (jj, wj) in wres.iter().enumerate() {
                let j = jj + 1;
                run += wj * wj;
                let s = run / total;
                let expected = j as f64 / m as f64;
                let dev = s - expected;
                if dev.abs() > max_dev {
                    max_dev = dev.abs();
                }
                let mut row = lead_cells.clone();
                row.push(Cell::Number((frame.k + j) as f64));
                row.push(Cell::Number(s));
                row.push(Cell::Number(expected));
                row.push(Cell::Number(dev));
                series.row(row);
            }
            let stat = libm::sqrt(m as f64) * max_dev;
            let mut row = lead_cells.clone();
            row.push(Cell::Number(stat));
            row.push(Cell::Number(kolmogorov_sf(stat)));
            row.push(Cell::Number(1.6276));
            row.push(Cell::Number(1.3581));
            row.push(Cell::Number(1.2238));
            row.push(Cell::Number(frame.n as f64));
            test.row(row);
        }
        result.push(series.build());
        result.push(test.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(ChowMethod);
    registry.register(QuandtAndrewsMethod);
    registry.register(BaiPerronMethod);
    registry.register(CusumMethod);
    registry.register(CusumSqMethod);
}
