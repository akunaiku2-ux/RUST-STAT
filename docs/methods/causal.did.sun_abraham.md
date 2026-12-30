# Sun–Abraham interaction-weighted estimator

Method ID: `causal.did.sun_abraham`. Profiles: `neutral`, `spss`, `stata`.

Saturated cohort-by-relative-period regression aggregated with cohort-share weights.

## When to use it

Use it for dynamic treatment effects that are free of the contamination documented for TWFE lead-lag regressions: a saturated cohort-by-relative-period regression whose coefficients are cohort-average effects, aggregated with cohort-share weights.

## Assumptions

- The reference cohort is the never-treated units, or the last-treated cohort when there are no never-treated units; its cells carry no coefficients and its cohorts are excluded from the dynamic aggregation.
- Relative period -1 is omitted for every cohort. Standard errors are conventional with the two-way fixed-effects degrees-of-freedom correction.
- Covariates are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Unit | `unit` | 1 | any | number, whole number, true or false |
| Time | `time` | 1 | any | number, whole number, true or false |
| First treated | `first_treat` | 1 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `cohort_effects` table reports every cohort-by-relative-period coefficient (CATT) with estimate, standard error, t and p-value. The `dynamic` table reports the aggregated effect for each post relative period. The `summary` table reports the number of observations, units, and periods.

## References

- Sun, L., & Abraham, S. (2021). Estimating dynamic treatment effects in event studies with heterogeneous treatment effects. Journal of Econometrics, 225, 175. <https://doi.org/10.1016/j.jeconom.2020.09.006> Used for: TWFE lead-lag contamination and the interaction-weighted estimator.

## Verification

T2, compared with published values.

- Direct saturated dummy-OLS/numpy on synthetic staggered panel (48x6): CATT(4,0) 1.40687960 (SE 0.41010919); dynamic e=0 1.22877731 (SE 0.19332733); see docs/literature/causal-did.md
