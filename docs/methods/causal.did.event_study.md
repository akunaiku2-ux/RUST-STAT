# TWFE event study

Method ID: `causal.did.event_study`. Profiles: `neutral`, `spss`, `stata`.

TWFE lead-lag coefficients by relative period to adoption (period -1 omitted).

## When to use it

Use it to trace dynamic effects and pre-trends around adoption: one coefficient per relative period `e = t - first_treat`, with `e = -1` omitted as the reference period. Leads should be near zero under parallel trends; lags show the effect path. Prefer the Callaway–Sant'Anna, Sun–Abraham, or imputation estimators when effects are heterogeneous across cohorts.

## Assumptions

- Every relative period present in the data except -1 gets a coefficient (no endpoint binning); relative periods with no observations are omitted.
- Unit, time, and first_treat values must be whole numbers. Standard errors are conventional with the two-way fixed-effects degrees-of-freedom correction.
- With staggered timing the lead-lag coefficients are contaminated by effects from other relative periods under heterogeneity (Sun and Abraham 2021).

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Unit | `unit` | 1 | any | number, whole number, true or false |
| Time | `time` | 1 | any | number, whole number, true or false |
| First treated | `first_treat` | 1 | any | number, whole number, true or false |
| Covariates | `covariates` | 0 to 16, optional | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `coefficients` table reports one row per relative period with estimate, standard error, t and p-value. The `summary` table reports the number of observations, units, and periods.

## References

- Sun, L., & Abraham, S. (2021). Estimating dynamic treatment effects in event studies with heterogeneous treatment effects. Journal of Econometrics, 225, 175. <https://doi.org/10.1016/j.jeconom.2020.09.006> Used for: TWFE lead-lag contamination and the interaction-weighted estimator.
- Roth, J., Sant'Anna, P. H. C., Bilinski, A., & Poe, J. (2023). What's trending in difference-in-differences? A synthesis of the recent econometrics literature. Journal of Econometrics, 235, 2218. <https://doi.org/10.1016/j.jeconom.2023.03.008> Used for: A synthesis of staggered DiD assumptions and practice.

## Verification

T2, compared with published values.

- Direct dummy-OLS/numpy on synthetic staggered panel (48x6): e=0 1.32267425 (SE 0.16723074), e=2 2.04448305 with covariate; see docs/literature/causal-did.md
