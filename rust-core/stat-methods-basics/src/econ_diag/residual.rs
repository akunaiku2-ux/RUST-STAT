//! Residual diagnostics: autocorrelation, heteroskedasticity, normality.
//! Specification: `docs/literature/econ-diag.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Slot,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::econ_ts::{design, ols, validate_unweighted};
use crate::frame::{check_numeric, groups, numeric_slot, split_cells, split_columns, w};
use crate::reg::reference;

use super::{
    RESPONSE, VARIABLES, aux_lm_test, chi2_sf, err_invalid, f_sf, full_fit, lag_count, reg_frame,
};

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

fn breusch_1978() -> stat_contract::Reference {
    reference(
        "breusch_1978",
        "Breusch, T. S. (1978). Testing for autocorrelation in dynamic linear models. Australian Economic Papers, 17, 334-355.",
        "10.1111/j.1467-8454.1978.tb00635.x",
        "Uji LM korelasi serial, juga dengan variabel terikat tertunda.",
        "The LM test for serial correlation, including with lagged dependent variables.",
    )
}

fn godfrey_1978() -> stat_contract::Reference {
    reference(
        "godfrey_1978",
        "Godfrey, L. G. (1978). Testing against general autoregressive and moving average error models when the regressors include lagged dependent variables. Econometrica, 46, 1293.",
        "10.2307/1913829",
        "Bentuk regresi pembantu dari uji korelasi serial.",
        "The auxiliary-regression form of the serial-correlation test.",
    )
}

fn engle_1982() -> stat_contract::Reference {
    reference(
        "engle_1982",
        "Engle, R. F. (1982). Autoregressive conditional heteroscedasticity with estimates of the variance of United Kingdom inflation. Econometrica, 50, 987.",
        "10.2307/1912773",
        "Uji LM ARCH pada residual kuadrat.",
        "The ARCH Lagrange-multiplier test on squared residuals.",
    )
}

fn breusch_pagan_1979() -> stat_contract::Reference {
    reference(
        "breusch_pagan_1979",
        "Breusch, T. S., & Pagan, A. R. (1979). A simple test for heteroskedasticity and random coefficient variation. Econometrica, 47, 1287.",
        "10.2307/1911963",
        "Uji LM heteroskedastisitas dari residual kuadrat.",
        "The heteroskedasticity LM test from squared residuals.",
    )
}

fn koenker_1981() -> stat_contract::Reference {
    reference(
        "koenker_1981",
        "Koenker, R. (1981). A note on studentizing a test for heteroscedasticity. Journal of Econometrics, 17, 107-112.",
        "10.1016/0304-4076(81)90062-2",
        "Bentuk terstudentisasi (robust) dari statistik.",
        "The studentized (robust) form of the statistic.",
    )
}

fn jarque_bera_1980() -> stat_contract::Reference {
    reference(
        "jarque_bera_1980",
        "Jarque, C. M., & Bera, A. K. (1980). Efficient tests for normality, homoscedasticity and serial independence of regression residuals. Economics Letters, 6, 255-259.",
        "10.1016/0165-1765(80)90024-5",
        "Statistik normalitas kecondongan-kurtosis pada residual.",
        "The skewness-kurtosis normality statistic on residuals.",
    )
}

fn jarque_bera_1987() -> stat_contract::Reference {
    reference(
        "jarque_bera_1987",
        "Jarque, C. M., & Bera, A. K. (1987). A test for normality of observations and regression residuals. International Statistical Review, 55, 163.",
        "10.2307/1403192",
        "Kalibrasi khi-kuadrat(2) asimtotik.",
        "The asymptotic chi-square(2) calibration.",
    )
}

fn durbin_watson_1950() -> stat_contract::Reference {
    reference(
        "durbin_watson_1950",
        "Durbin, J., & Watson, G. S. (1950). Testing for serial correlation in least squares regression. I. Biometrika, 37, 409-428.",
        "10.1093/biomet/37.3-4.409",
        "Statistik Durbin-Watson dan tafsirannya.",
        "The Durbin-Watson statistic and its interpretation.",
    )
}

fn ljung_box_1978() -> stat_contract::Reference {
    reference(
        "ljung_box_1978",
        "Ljung, G. M., & Box, G. E. P. (1978). On a measure of lack of fit in time series models. Biometrika, 65, 297-303.",
        "10.1093/biomet/65.2.297",
        "Statistik portmanteau Ljung-Box berbobot.",
        "The weighted Ljung-Box portmanteau statistic.",
    )
}

struct BreuschGodfreyMethod;

impl Method for BreuschGodfreyMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.breusch_godfrey",
            "Uji LM korelasi serial Breusch-Godfrey",
            "Breusch-Godfrey serial-correlation LM test",
        )
        .with_description(
            "Uji Lagrange-multiplier untuk autokorelasi residual sampai orde jeda pilihan, dari regresi pembantu residual pada desain dan jedanya sendiri.",
            "Lagrange-multiplier test for residual autocorrelation up to a chosen lag order, from the auxiliary regression of the residuals on the design and their own lags.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(0))
        .with_option(
            OptionSpec::integer("nlags", "Jumlah jeda", "Number of lags", 0)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels acorr_breusch_godfrey on diff-log macrodata residuals: nlags 4 LM 8.1936716144 p 0.0847359024, F 2.0610343044 p 0.0874276756; nlags 2 LM 0.7462358641; see docs/literature/econ-diag.md"],
        )
        .with_reference(breusch_1978())
        .with_reference(godfrey_1978())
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
            .column(Column::num("lm", w("LM", "LM"), 10))
            .column(Column::num("lm_p_value", w("nilai-p LM", "LM p-value"), 10))
            .column(Column::num(
                "f_statistic",
                w("statistik F", "F statistic"),
                10,
            ))
            .column(Column::num("f_p_value", w("nilai-p F", "F p-value"), 10))
            .column(Column::int("nlags", w("jumlah jeda", "lag count")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            let nlags = lag_count(request, frame.n)?;
            // Reference convention: all n rows enter, with zero-padded
            // lags in the first nlags rows.
            let aux = aux_lm_test(&fit.resid, Some(&frame.x_cols), nlags, 0, true)?;
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(aux.lm));
            row.push(Cell::Number(aux.lm_p));
            row.push(Cell::Number(aux.f_stat));
            row.push(Cell::Number(aux.f_p));
            row.push(Cell::Number(nlags as f64));
            row.push(Cell::Number(aux.nobs as f64));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

struct ArchLmMethod;

impl Method for ArchLmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.arch_lm",
            "Uji LM ARCH Engle",
            "Engle ARCH LM test",
        )
        .with_description(
            "Uji Lagrange-multiplier untuk heteroskedastisitas kondisional autoregresif, dari regresi pembantu residual kuadrat pada jedanya.",
            "Lagrange-multiplier test for autoregressive conditional heteroskedasticity, from the auxiliary regression of squared residuals on their lags.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(0))
        .with_option(
            OptionSpec::integer("nlags", "Jumlah jeda", "Number of lags", 0)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("ddof", "Koreksi derajat bebas", "Degrees-of-freedom correction", 0)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels het_arch on diff-log macrodata residuals: nlags 4 ddof 0 LM 8.3919086549 p 0.0782321947, F 2.1355079824 p 0.0779318859; ddof 3 LM 8.2647585238; see docs/literature/econ-diag.md"],
        )
        .with_reference(engle_1982())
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
            .column(Column::num("lm", w("LM", "LM"), 10))
            .column(Column::num("lm_p_value", w("nilai-p LM", "LM p-value"), 10))
            .column(Column::num(
                "f_statistic",
                w("statistik F", "F statistic"),
                10,
            ))
            .column(Column::num("f_p_value", w("nilai-p F", "F p-value"), 10))
            .column(Column::int("nlags", w("jumlah jeda", "lag count")))
            .column(Column::int("ddof", w("ddof", "ddof")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let ddof = request.option_i64("ddof").unwrap_or(0);
        if ddof < 0 {
            return Err(err_invalid(
                "Nilai ddof harus non-negatif.",
                "The ddof value must be non-negative.",
            ));
        }
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            let nlags = lag_count(request, frame.n)?;
            let sq: Vec<f64> = fit.resid.iter().map(|e| e * e).collect();
            let aux = aux_lm_test(&sq, None, nlags, ddof as usize, false)?;
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(aux.lm));
            row.push(Cell::Number(aux.lm_p));
            row.push(Cell::Number(aux.f_stat));
            row.push(Cell::Number(aux.f_p));
            row.push(Cell::Number(nlags as f64));
            row.push(Cell::Number(ddof as f64));
            row.push(Cell::Number(aux.nobs as f64));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

struct BreuschPaganMethod;

impl Method for BreuschPaganMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.breusch_pagan",
            "Uji heteroskedastisitas Breusch-Pagan",
            "Breusch-Pagan heteroskedasticity test",
        )
        .with_description(
            "Uji Lagrange-multiplier untuk heteroskedastisitas dari regresi pembantu residual kuadrat pada regresor; robust memakai studentisasi Koenker.",
            "Lagrange-multiplier test for heteroskedasticity from the auxiliary regression of squared residuals on the regressors; robust uses Koenker's studentization.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(1))
        .with_option(OptionSpec::boolean(
            "robust",
            "Versi robust Koenker",
            "Koenker robust version",
            true,
        ))
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels het_breuschpagan on diff-log macrodata: robust LM 2.6936473382 p 0.2600650026, F 1.3447534741 p 0.2629615950; non-robust LM 5.4726022434 p 0.0648096270; see docs/literature/econ-diag.md"],
        )
        .with_reference(breusch_pagan_1979())
        .with_reference(koenker_1981())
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
            .column(Column::num("lm", w("LM", "LM"), 10))
            .column(Column::num("lm_p_value", w("nilai-p LM", "LM p-value"), 10))
            .column(Column::num(
                "f_statistic",
                w("statistik F", "F statistic"),
                10,
            ))
            .column(Column::num("f_p_value", w("nilai-p F", "F p-value"), 10))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let robust = request.option_bool("robust").unwrap_or(true);
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            let (n, k) = (frame.n, frame.k);
            let sq: Vec<f64> = fit.resid.iter().map(|e| e * e).collect();
            let mean_sq = sq.iter().sum::<f64>() / n as f64;
            let y: Vec<f64> = if robust {
                sq.clone()
            } else {
                sq.iter().map(|v| v / mean_sq).collect()
            };
            let aux_fit = ols(&design(&frame.x_cols, n), &y)?;
            let mean_y = y.iter().sum::<f64>() / n as f64;
            let tss: f64 = y.iter().map(|v| (v - mean_y) * (v - mean_y)).sum();
            let r2 = 1.0 - aux_fit.rss / tss;
            let lm = if robust {
                n as f64 * r2
            } else {
                (tss - aux_fit.rss) / 2.0
            };
            let df1 = (k - 1) as f64;
            let df2 = (n - k) as f64;
            let f_stat = (r2 / df1) / ((1.0 - r2) / df2);
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(lm));
            row.push(Cell::Number(chi2_sf(lm, df1)));
            row.push(Cell::Number(f_stat));
            row.push(Cell::Number(f_sf(f_stat, df1, df2)));
            row.push(Cell::Number(n as f64));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

struct JarqueBeraMethod;

impl Method for JarqueBeraMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.jarque_bera",
            "Uji normalitas Jarque-Bera",
            "Jarque-Bera normality test",
        )
        .with_description(
            "Menguji normalitas residual regresi dari kecondongan dan kurtosisnya terhadap nilai normal.",
            "Tests normality of the regression residuals by their skewness and kurtosis against the normal values.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(0))
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels jarque_bera on diff-log macrodata residuals: JB 43.3512726043 p 3.8582535303e-10, skewness 0.4725661442, kurtosis 5.0633398187; see docs/literature/econ-diag.md"],
        )
        .with_reference(jarque_bera_1980())
        .with_reference(jarque_bera_1987())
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
            .column(Column::num("skewness", w("kecondongan", "skewness"), 10))
            .column(Column::num("kurtosis", w("kurtosis", "kurtosis"), 10))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            if frame.n < 3 {
                return Err(super::err_short(
                    "Pengamatan kurang untuk uji Jarque-Bera.",
                    "Not enough observations for the Jarque-Bera test.",
                ));
            }
            // With no variables the design is the constant alone, so the
            // residuals are the demeaned response.
            let fit = full_fit(&frame)?;
            let resid = &fit.resid;
            let n = resid.len() as f64;
            let mean = resid.iter().sum::<f64>() / n;
            let m2 = resid.iter().map(|e| (e - mean) * (e - mean)).sum::<f64>() / n;
            let m3 = resid.iter().map(|e| (e - mean).powi(3)).sum::<f64>() / n;
            let m4 = resid.iter().map(|e| (e - mean).powi(4)).sum::<f64>() / n;
            if m2 <= 0.0 {
                return Err(err_invalid(
                    "Residual konstan untuk uji Jarque-Bera.",
                    "The residuals are constant for the Jarque-Bera test.",
                ));
            }
            let skew = m3 / libm::pow(m2, 1.5);
            let kurt = m4 / (m2 * m2);
            let jb = n / 6.0 * (skew * skew + (kurt - 3.0) * (kurt - 3.0) / 4.0);
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(jb));
            row.push(Cell::Number(chi2_sf(jb, 2.0)));
            row.push(Cell::Number(skew));
            row.push(Cell::Number(kurt));
            row.push(Cell::Number(n));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

struct DurbinWatsonMethod;

impl Method for DurbinWatsonMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.durbin_watson",
            "Statistik Durbin-Watson",
            "Durbin-Watson statistic",
        )
        .with_description(
            "Rasio Durbin-Watson dari selisih berurutan residual kuadrat terhadap residual kuadrat, dekat 2 tanpa autokorelasi orde pertama.",
            "The Durbin-Watson ratio of squared successive residual differences to squared residuals, near 2 without first-order autocorrelation.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(0))
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels durbin_watson on diff-log macrodata residuals: 1.9346813624; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-diag.md"],
        )
        .with_reference(durbin_watson_1950())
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
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            if fit.rss <= 0.0 {
                return Err(err_invalid(
                    "Residual konstan untuk statistik Durbin-Watson.",
                    "The residuals are constant for the Durbin-Watson statistic.",
                ));
            }
            let num: f64 = fit
                .resid
                .windows(2)
                .map(|win| (win[1] - win[0]) * (win[1] - win[0]))
                .sum();
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(num / fit.rss));
            row.push(Cell::Number(frame.n as f64));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

struct LjungBoxMethod;

impl Method for LjungBoxMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.diag.ljung_box",
            "Uji portmanteau Ljung-Box dan Box-Pierce",
            "Ljung-Box and Box-Pierce portmanteau tests",
        )
        .with_description(
            "Uji portmanteau autokorelasi residual pada setiap jeda sampai maksimum pilihan, dengan derajat bebas model dikurangkan.",
            "Portmanteau tests of residual autocorrelation at every lag up to the chosen maximum, with the model degrees of freedom deducted.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(variables_slot(0))
        .with_option(
            OptionSpec::integer("nlags", "Jeda maksimum", "Maximum lag", 0)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("model_df", "Derajat bebas model", "Model degrees of freedom", 0)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels acorr_ljungbox on diff-log macrodata residuals: h=20 LB 26.851740 p 0.139487, BP 25.368059; h=4 LB 8.331701 p 0.080156; model_df 2 h=10 p 0.072326; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-diag.md"],
        )
        .with_reference(ljung_box_1978())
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
            .column(Column::int("lag", w("jeda", "lag")))
            .column(Column::num(
                "lb_statistic",
                w("statistik LB", "LB statistic"),
                10,
            ))
            .column(Column::num("lb_p_value", w("nilai-p LB", "LB p-value"), 10))
            .column(Column::num(
                "bp_statistic",
                w("statistik BP", "BP statistic"),
                10,
            ))
            .column(Column::num("bp_p_value", w("nilai-p BP", "BP p-value"), 10))
            .column(Column::int("df", w("derajat bebas", "degrees of freedom")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")));
        let model_df = request.option_i64("model_df").unwrap_or(0);
        if model_df < 0 {
            return Err(err_invalid(
                "Nilai model_df harus non-negatif.",
                "The model_df value must be non-negative.",
            ));
        }
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = reg_frame(group, request)?;
            let fit = full_fit(&frame)?;
            let n = frame.n;
            let lags = lag_count(request, n)?;
            let mean = fit.resid.iter().sum::<f64>() / n as f64;
            let dev: Vec<f64> = fit.resid.iter().map(|e| e - mean).collect();
            let c0: f64 = dev.iter().map(|e| e * e).sum();
            if c0 <= 0.0 {
                return Err(err_invalid(
                    "Residual konstan untuk uji Ljung-Box.",
                    "The residuals are constant for the Ljung-Box test.",
                ));
            }
            let mut lb_stat = 0.0_f64;
            let mut bp_stat = 0.0_f64;
            let lead_cells = split_cells(&group.split);
            for h in 1..=lags {
                let cj: f64 = dev[..n - h].iter().zip(&dev[h..]).map(|(a, b)| a * b).sum();
                let rho = cj / c0;
                lb_stat += n as f64 * (n as f64 + 2.0) / (n - h) as f64 * rho * rho;
                bp_stat += n as f64 * rho * rho;
                let df = h as isize - model_df as isize;
                let mut row = lead_cells.clone();
                row.push(Cell::Number(h as f64));
                row.push(Cell::Number(lb_stat));
                if df > 0 {
                    row.push(Cell::Number(chi2_sf(lb_stat, df as f64)));
                } else {
                    row.push(Cell::Undefined(w(
                        "jeda tidak melebihi model_df",
                        "lag does not exceed model_df",
                    )));
                }
                row.push(Cell::Number(bp_stat));
                if df > 0 {
                    row.push(Cell::Number(bp_p_value(bp_stat, df)));
                } else {
                    row.push(Cell::Undefined(w(
                        "jeda tidak melebihi model_df",
                        "lag does not exceed model_df",
                    )));
                }
                if df > 0 {
                    row.push(Cell::Number(df as f64));
                } else {
                    row.push(Cell::Undefined(w(
                        "jeda tidak melebihi model_df",
                        "lag does not exceed model_df",
                    )));
                }
                row.push(Cell::Number(n as f64));
                test.row(row);
            }
        }
        result.push(test.build());
        Ok(result)
    }
}

fn bp_p_value(stat: f64, df: isize) -> f64 {
    chi2_sf(stat, df as f64)
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(BreuschGodfreyMethod);
    registry.register(ArchLmMethod);
    registry.register(BreuschPaganMethod);
    registry.register(JarqueBeraMethod);
    registry.register(DurbinWatsonMethod);
    registry.register(LjungBoxMethod);
}
