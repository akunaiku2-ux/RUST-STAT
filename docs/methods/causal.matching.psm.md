# Propensity-score matching (ATT)

Method ID: `causal.matching.psm`. Profiles: `neutral`, `spss`, `stata`.

One-to-one nearest-neighbour propensity-score matching with replacement for the ATT.

## When to use it

Use it to estimate the average treatment effect on the treated by matching each treated unit to its nearest control on the estimated propensity score (logit-linear in the covariates), with replacement.

## Assumptions

- Unconfoundedness given the covariates and overlap are assumed; the propensity model is logit-linear. The `distance` option switches between the logit and probability scales; the `caliper` option (in treated-distance standard deviations, 0 = off) drops treated units without a close enough control.
- The treatment column must contain only 0 and 1, in complete cases. The standard error is the naive paired-difference standard error treating matches as fixed; it does not account for match or propensity estimation uncertainty (no Abadie–Imbens correction).

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Treatment | `treatment` | 1 | any | number, whole number, true or false |
| Covariates | `covariates` | 1 to 16 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Distance | `distance` | `logit`, `propensity` | `logit` |
| Caliper | `caliper` | number | `0.0` |

## Output

The `effect` table reports the ATT with standard error, z and p-value. The `summary` table reports observations, treated units, matched treated units, controls, and unique controls used.

## References

- Rosenbaum, P. R., & Rubin, D. B. (1983). The central role of the propensity score in observational studies for causal effects. Biometrika, 70, 41. <https://doi.org/10.1093/biomet/70.1.41> Used for: The propensity score and adjustment for it.
- Abadie, A., & Imbens, G. W. (2006). Large sample properties of matching estimators for average treatment effects. Econometrica, 74, 235. <https://doi.org/10.1111/j.1468-0262.2006.00655.x> Used for: Large-sample properties of matching estimators.

## Verification

T2, compared with published values.

- statsmodels Logit + direct NN matching on synthetic cross-section (n=300): ATT 2.01532212 (SE 0.17158178), 122 treated matched; see docs/literature/causal-matching.md
