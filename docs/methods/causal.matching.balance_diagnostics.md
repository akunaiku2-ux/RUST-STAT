# Matching balance diagnostics

Method ID: `causal.matching.balance_diagnostics`. Profiles: `neutral`, `spss`, `stata`.

Standardised mean differences and variance ratios before and after nearest-neighbour propensity matching.

## When to use it

Use it to check covariate balance before trusting a propensity-matched comparison: standardised mean differences and variance ratios for every covariate, computed on the raw sample and after the internal one-to-one nearest-neighbour propensity match.

## Assumptions

- The after-matching statistics weight each control by how often it serves as a match; treated units are unweighted (the internal match has no caliper, so every treated unit is matched).
- The treatment column must contain only 0 and 1, in complete cases. Weighted variances are frequency-weighted population variances; a zero pooled variance makes the SMD undefined.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Treatment | `treatment` | 1 | any | number, whole number, true or false |
| Covariates | `covariates` | 1 to 16 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `balance` table reports, per covariate, the standardised mean difference and variance ratio before and after matching. The `summary` table reports the largest absolute SMD before and after matching.

## References

- Rosenbaum, P. R., & Rubin, D. B. (1983). The central role of the propensity score in observational studies for causal effects. Biometrika, 70, 41. <https://doi.org/10.1093/biomet/70.1.41> Used for: The propensity score and adjustment for it.

## Verification

T2, compared with published values.

- Direct numpy implementation on synthetic cross-section (n=300): x1 SMD 0.65852966 before, -0.06582475 after; see docs/literature/causal-matching.md
