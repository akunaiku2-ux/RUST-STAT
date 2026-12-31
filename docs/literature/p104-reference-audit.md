# P-104 audit: evidence tiers for C-119 to C-124

Audit of the 50 `econ.*` P1 method IDs completed in C-119 to
C-124 (econ.ts 21, econ.diag 11, econ.panel 9, econ.micro 4,
econ.post 5), performed 2026-12-31. All 50 claim T2
`published`; their catalog source strings state the actual
basis per ID, which falls into two groups:

- Direct statsmodels/linearmodels computations on documented
  anchor data (the majority: unit-root, cointegration, VAR,
  ARIMA/SARIMAX, residual diagnostics, panel estimators,
  margins, quantile regression, post-estimation tests). The
  library and version family are named in each source string
  and the family specs.
- Direct formulas computed by hand on documented anchors
  (Chow, Quandt-Andrews, Bai-Perron, CUSUM/CUSUMSQ, GMM
  one-step estimators, Tobit BFGS), with the anchor values
  printed in the specs and asserted in the crate tests.

## Independent recomputation (statsmodels 0.15.0)

Six IDs were recomputed from the data embedded in the crate
tests; their catalog source strings now record the
cross-check:

- `econ.ts.unitroot_adf` — `adfuller` (AIC) on macrodata
  unemployment: statistic -2.5364584673, p 0.1068536646, 9
  lags, 193 observations and all three MacKinnon critical
  values reproduced exactly.
- `econ.ts.acf_pacf` — `acf`/`pacf` on unemployment, lags
  0..10: values agree to the printed 8 decimals (max diff
  4.5e-9).
- `econ.diag.durbin_watson` and `econ.diag.ljung_box` — on
  residuals of the diff-log macrodata regression
  (realgdp ~ realcons + realinv): DW 1.9346813624, LB lags
  1/4/20 and p-values reproduced exactly.
- `econ.micro.quantile_regression` — statsmodels QuantReg
  at q = 0.5: coefficients and nid standard errors agree to
  1e-8.
- `econ.post.wald_test` — statsmodels OLS Wald test of
  a = b = 0 on the anchor (cnt ~ a + b + d): F(2,396) =
  37.27400804 reproduced exactly.

No failure arose, so no `reference-failure` issue was filed.
The remaining IDs rest on their documented twin computations
in the crate tests. Harness-run reference data
(qa/reference-data) still awaits G3 (P-011/P-012);
METHODS-READINESS keeps `belum` for all 50 IDs accordingly,
noting the cross-checks where performed.
