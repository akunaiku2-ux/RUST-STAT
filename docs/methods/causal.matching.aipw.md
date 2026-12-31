# Augmented inverse-probability weighting (ATE)

Method ID: `causal.matching.aipw`. Profiles: `neutral`, `spss`, `stata`.

Doubly robust ATE from logit propensity scores and arm-specific linear outcome regressions.

## When to use it

Use it for a doubly robust average treatment effect: augment inverse-probability weighting with arm-specific linear outcome regressions so the estimate stays consistent if either the propensity or the outcome model is right.

## Assumptions

- The propensity model is logit-linear and the outcome models are linear in the covariates (each with an intercept unless the `intercept` option is off). Fitted propensities are clipped to [1e-10, 1 - 1e-10] for numerical safety; there is no trimming or cross-fitting.
- The treatment column must contain only 0 and 1, in complete cases. The standard error is the influence-function standard error of the pseudo-outcome mean, treating both nuisance models as fixed.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Treatment | `treatment` | 1 | any | number, whole number, true or false |
| Covariates | `covariates` | 1 to 16 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Intercept | `intercept` | `true` or `false` | `true` |

## Output

The `effect` table reports the ATE with standard error, z and p-value. The `summary` table reports observations, treated units, and controls.

## References

- Rosenbaum, P. R., & Rubin, D. B. (1983). The central role of the propensity score in observational studies for causal effects. Biometrika, 70, 41. <https://doi.org/10.1093/biomet/70.1.41> Used for: The propensity score and adjustment for it.
- Bang, H., & Robins, J. M. (2005). Doubly robust estimation in missing data and causal inference models. Biometrics, 61, 962. <https://doi.org/10.1111/j.1541-0420.2005.00377.x> Used for: Doubly robust augmented IPW estimation.

## Verification

T2, compared with published values.

- statsmodels Logit/OLS pseudo-outcomes on synthetic cross-section (n=300): ATE 1.97062441 (SE 0.12351341); recomputed with statsmodels 0.15.0 (P-105); see docs/literature/causal-matching.md
