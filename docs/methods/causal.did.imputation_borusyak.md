# Borusyak–Jaravel–Spiess imputation estimator

Method ID: `causal.did.imputation_borusyak`. Profiles: `neutral`, `spss`, `stata`.

Imputation of unit and time effects from untreated observations, averaging treated residuals.

## When to use it

Use it for the efficient imputation estimator: fit unit and time effects on untreated observations only, impute the untreated potential outcome for treated observations, and average the residuals by event time, overall, by cohort, or by calendar period.

## Assumptions

- Untreated potential outcomes follow an additive unit-and-time-effects model; a treated observation is used only when its unit effect and its period effect are both identified from untreated observations.
- The `aggregation` option chooses the reported rows. Standard errors are unit-clustered second-stage standard errors that treat the imputed effects as data (a documented simplification of the efficient Borusyak–Jaravel–Spiess variance).
- Covariates are not supported.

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
| Aggregation | `aggregation` | `dynamic`, `simple`, `group`, `calendar` | `dynamic` |

## Output

The `aggregate` table reports the chosen aggregation of imputed effects with estimate, standard error, z and p-value. The `summary` table reports the number of observations, treated observations used, and treated units.

## References

- Borusyak, K., Jaravel, X., & Spiess, J. (2024). Revisiting event-study designs: robust and efficient estimation. The Review of Economic Studies, 91, 3253. <https://doi.org/10.1093/restud/rdae007> Used for: The efficient imputation estimator for event studies.

## Verification

T2, compared with published values.

- Direct alternating-projections/numpy on synthetic staggered panel (48x6): dynamic e=0 1.30227905 (SE 0.12317815); simple 1.46270342; see docs/literature/causal-did.md
