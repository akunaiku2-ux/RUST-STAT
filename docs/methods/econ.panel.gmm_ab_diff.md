# Arellano-Bond difference GMM

Method ID: `econ.panel.gmm_ab_diff`. Profiles: `neutral`, `spss`, `stata`.

Two-step difference GMM: differenced equations instrumented with lagged levels, with Hansen J and AR tests on the differenced residuals.

## When to use it

Use it for dynamic panels with a lagged dependent variable and fixed effects: the first-differenced equation is instrumented with lagged levels (Arellano-Bond). The first `variables` column must be the lagged response; the remaining columns are exogenous regressors instrumented by their current and lagged values.

## Assumptions

- Every entity needs at least three rows; equations start at the third row within each entity.
- Instruments are the full (uncollapsed) lagged-level blocks, one column group per equation period.
- Two-step standard errors are the robust sandwich without the Windmeijer finite-sample correction.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 to 32 | any | number, whole number, true or false |
| Entity | `entity` | 1 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `coefficients` table reports the two-step estimate and robust standard error (plus z and p-value) beside the one-step estimate and standard error for each parameter, the lagged-response coefficient first. The `summary` counts entities, equations, instruments and periods used, and reports the Hansen J statistic, its degrees of freedom and p-value. The `ar_tests` table reports the Arellano-Bond AR(1) and AR(2) tests on the differenced two-step residuals.

## References

- Arellano, M., & Bond, S. (1991). Some tests of specification for panel data: Monte Carlo evidence and an application to employment equations. Review of Economic Studies, 58, 277. <https://doi.org/10.2307/2297968> Used for: Difference GMM for dynamic panels with lagged instruments.
- Windmeijer, F. (2005). A finite sample correction for the variance of linear efficient two-step GMM estimators. Journal of Econometrics, 126, 25-51. <https://doi.org/10.1016/j.jeconom.2004.02.005> Used for: Finite-sample correction for two-step GMM covariance (not applied here).

## Verification

T2, compared with published values.

- Direct Arellano-Bond formula computation on dynamic anchor (40x6): one-step rho 0.36833521 (SE 0.05480384), beta 1.34385569 (SE 0.06810999); two-step rho 0.39513545 (SE 0.03895250), beta 1.40500803 (SE 0.05440775), J 0.12204749 df 16; AR1 z -4.96952680, AR2 z -0.72101137; see docs/literature/econ-panel.md
