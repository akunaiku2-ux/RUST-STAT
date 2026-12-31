# Classic two-way fixed-effects DiD

Method ID: `causal.did.twfe_classic`. Profiles: `neutral`, `spss`, `stata`.

The classic TWFE regression coefficient on the treatment indicator with unit and time effects.

## When to use it

Use it as the classic benchmark two-way fixed-effects difference-in-differences estimate: the coefficient on the post-adoption indicator in a regression with unit and time effects (and optional covariates). Read it knowing that with staggered timing and heterogeneous effects it is a weighted average that can use already-treated units as controls.

## Assumptions

- Treatment adoption is absorbing and parallel trends hold for untreated potential outcomes; the `first_treat` slot gives each unit's first treated period (0 = never treated).
- Unit, time, and first_treat values must be whole numbers. Standard errors are conventional with the two-way fixed-effects degrees-of-freedom correction; no clustering is applied.
- A covariate constant within a unit is absorbed by the unit effects.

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

The `effect` table reports the ATT coefficient with its standard error, t and p-value. The `summary` table reports the number of observations, units, periods, and treated units.

## References

- Goodman-Bacon, A. (2021). Difference-in-differences with variation in treatment timing. Journal of Econometrics, 225, 254. <https://doi.org/10.1016/j.jeconom.2021.03.014> Used for: The negative-weighting critique of the classic TWFE regression.

## Verification

T2, compared with published values.

- Direct dummy-OLS/numpy on synthetic staggered panel (48x6): ATT 1.45433198 (SE 0.14844395) with covariate; recomputed with statsmodels 0.15.0 (P-105); see docs/literature/causal-did.md
