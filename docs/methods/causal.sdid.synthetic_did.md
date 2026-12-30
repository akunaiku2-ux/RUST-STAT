# Synthetic difference-in-differences

Method ID: `causal.sdid.synthetic_did`. Profiles: `neutral`, `spss`, `stata`.

Synthetic difference-in-differences with ridge-regularised simplex unit and time weights, estimated cohort by cohort against never-treated units.

## When to use it

Use it when a difference-in-differences design has a clean panel of never-treated units to reweight: synthetic DiD chooses unit weights so the weighted controls reproduce the treated group's pre-treatment path, and time weights so pre-periods reproduce the post-period average, then contrasts the two.

## Assumptions

- Adoption is estimated cohort by cohort against the never-treated pool; the original estimator assumes a single adoption time, so read multi-cohort results as the documented generalisation. Each cohort needs at least two pre-periods.
- Only units observed at every period enter a cohort estimation. Covariates are not supported.
- Standard errors treat the estimated weights as fixed and use stacked influence functions; placebo-permutation inference is not implemented.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Unit | `unit` | 1 | any | number, whole number, true or false |
| Time | `time` | 1 | any | number, whole number, true or false |
| First treated | `first_treat` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Aggregation | `aggregation` | `simple`, `group` | `simple` |

## Output

The `aggregate` table reports either one overall effect weighted by treated observations per cohort (`aggregation = simple`, the default) or one row per cohort (`aggregation = group`), with standard errors, z and p-values. The `summary` table reports observations, units, periods, never-treated units, and estimated cohorts.

## References

- Arkhangelsky, D., Athey, S., Hirshberg, D. A., Imbens, G. W., & Wager, S. (2021). Synthetic difference-in-differences. American Economic Review, 111, 4088. <https://doi.org/10.1257/aer.20190159> Used for: The synthetic difference-in-differences estimator.

## Verification

T2, compared with published values.

- Direct scipy SLSQP implementation of the documented weight problems on synthetic staggered panel (48x6): overall 1.55146146 (SE 0.15413301); tau(4) 1.77544397; see docs/literature/causal-sdid.md
