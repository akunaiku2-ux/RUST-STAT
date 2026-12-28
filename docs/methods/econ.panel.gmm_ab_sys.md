# Blundell-Bond system GMM

Method ID: `econ.panel.gmm_ab_sys`. Profiles: `neutral`, `spss`, `stata`.

System GMM: difference equations with lagged instruments plus level equations with lagged-difference instruments; two-step with robust sandwich covariance.

## When to use it

Use it when the lagged response is persistent and the difference instruments are weak: the system adds level equations instrumented with lagged differences (Blundell-Bond), reporting a constant alongside the lagged-response coefficient and the exogenous slopes.

## Assumptions

- Every entity needs at least three rows; equations start at the third row within each entity.
- Level equations are instrumented with lagged differences of the lagged response, current x values, and a constant.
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

The `coefficients` table reports the two-step estimate and robust standard error (plus z and p-value) beside the one-step estimate and standard error, with the constant last. The `summary` counts entities, stacked equations, instruments and differenced periods used, and reports the Hansen J statistic, its degrees of freedom and p-value. The `ar_tests` table reports AR(1) and AR(2) on the differenced-equation two-step residuals.

## References

- Blundell, R., & Bond, S. (1998). Initial conditions and moment restrictions in dynamic panel data models. Journal of Econometrics, 87, 115-143. <https://doi.org/10.1016/S0304-4076(98)00009-8> Used for: System GMM combining difference and level equations.
- Arellano, M., & Bond, S. (1991). Some tests of specification for panel data: Monte Carlo evidence and an application to employment equations. Review of Economic Studies, 58, 277. <https://doi.org/10.2307/2297968> Used for: Difference GMM for dynamic panels with lagged instruments.
- Windmeijer, F. (2005). A finite sample correction for the variance of linear efficient two-step GMM estimators. Journal of Econometrics, 126, 25-51. <https://doi.org/10.1016/j.jeconom.2004.02.005> Used for: Finite-sample correction for two-step GMM covariance (not applied here).

## Verification

T2, compared with published values.

- Direct Arellano-Bond/Blundell-Bond formula computation on dynamic anchor (40x6): system one-step rho 0.50019225, beta 1.48423107; two-step rho 0.50570215 (SE 0.02940602), beta 1.53126296 (SE 0.03896710), const -0.10698133, J 0.11183612 df 30; see docs/literature/econ-panel.md
