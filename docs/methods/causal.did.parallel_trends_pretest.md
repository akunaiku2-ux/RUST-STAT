# Parallel-trends pre-test

Method ID: `causal.did.parallel_trends_pretest`. Profiles: `neutral`, `spss`, `stata`.

Joint Wald test that all pre-treatment event-study coefficients are zero.

## When to use it

Use it to test jointly whether the pre-treatment event-study coefficients (relative periods -2 and earlier) are all zero, as a specification check before interpreting post-treatment effects.

## Assumptions

- The test uses the same TWFE event-study fit (with the reference period -1 omitted) and covariates as the event study method; at least one pre-treatment coefficient at e <= -2 must be estimated.
- A passing pre-test does not prove parallel trends, and with staggered timing pre-coefficients can be contaminated under effect heterogeneity; treat rejection or acceptance accordingly.
- Unit, time, and first_treat values must be whole numbers.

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

The `pretest` table reports the F statistic, numerator and denominator degrees of freedom, and the p-value. The `summary` table reports the number of observations, units, and periods.

## References

- Roth, J., Sant'Anna, P. H. C., Bilinski, A., & Poe, J. (2023). What's trending in difference-in-differences? A synthesis of the recent econometrics literature. Journal of Econometrics, 235, 2218. <https://doi.org/10.1016/j.jeconom.2023.03.008> Used for: A synthesis of staggered DiD assumptions and practice.

## Verification

T2, compared with published values.

- Direct dummy-OLS/numpy on synthetic staggered panel (48x6): F 0.69756556 on (4,227), p 0.59435029; see docs/literature/causal-did.md
