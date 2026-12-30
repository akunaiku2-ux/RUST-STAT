# HonestDiD parallel-trends sensitivity

Method ID: `causal.did.honest_did`. Profiles: `neutral`, `spss`, `stata`.

Plug-in relative-magnitude Rambachan-Roth sensitivity intervals for the event-study post coefficients.

## When to use it

Use it to ask how large a post-treatment violation of parallel trends would overturn the event-study conclusions: on the Rambachan–Roth relative-magnitude scale, post violations up to `mbar` times the worst observed pre-trend are allowed, and a breakdown value reports the `mbar` at which the chosen horizon's interval first covers zero.

## Assumptions

- This is the plug-in relative-magnitude form: the interval for a post coefficient is the estimate plus or minus `mbar` times the largest absolute pre-treatment coefficient (e <= -2) plus the usual 1.96 standard errors. It is a documented simplification of the sharp Rambachan–Roth conditional confidence sets, so it is wider and more conservative.
- The underlying fit is the TWFE event study (covariates supported). The `horizon` option selects the relative period for the breakdown value. A zero or missing maximum pre-trend makes the sensitivity undefined.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Unit | `unit` | 1 | any | number, whole number, true or false |
| Time | `time` | 1 | any | number, whole number, true or false |
| First treated | `first_treat` | 1 | any | number, whole number, true or false |
| Covariates | `covariates` | 0 to 16, optional | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Mbar bound | `mbar` | number | `1.0` |
| Horizon | `horizon` | whole number | `0` |

## Output

The `sensitivity` table reports one row per post relative period with estimate, standard error, and the lower and upper sensitivity bounds at the chosen `mbar`. The `summary` table reports the maximum pre-trend coefficient, `mbar`, and the breakdown value.

## References

- Rambachan, A., & Roth, J. (2023). A more credible approach to parallel trends. The Review of Economic Studies, 90, 2555. <https://doi.org/10.1093/restud/rdad018> Used for: Relative-magnitude restrictions on parallel-trends violations.

## Verification

T2, compared with published values.

- Direct computation from event-study anchors (48x6): max pre 0.28827567; e=0 interval at Mbar=1 (0.70663235, 1.93871615); breakdown 3.45123821; see docs/literature/causal-did.md
