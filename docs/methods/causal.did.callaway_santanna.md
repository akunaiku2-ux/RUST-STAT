# Callaway–Sant'Anna group-time ATT

Method ID: `causal.did.callaway_santanna`. Profiles: `neutral`, `spss`, `stata`.

Group-time ATT(g,t) effects with never-treated controls and a chosen aggregation.

## When to use it

Use it for cohort-by-period average treatment effects on the treated, ATT(g,t), each a clean two-group two-period DiD against never-treated (or not-yet-treated) controls, aggregated by event time, overall, by cohort, or by calendar period as heterogeneity requires.

## Assumptions

- Parallel trends for each cohort against its controls and no anticipation: the base period is always g - 1. Units must be observed at both t and g - 1 to enter a cell; cells without eligible units are omitted, and the method errors when no cell is identified.
- The `control_group` option chooses never-treated units (default) or units not yet treated at t; the `aggregation` option chooses the reported rows.
- Covariates are not supported. Standard errors are influence-function based (the analytic equivalent of the multiplier bootstrap).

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
| Control group | `control_group` | `never`, `not_yet` | `never` |
| Aggregation | `aggregation` | `dynamic`, `simple`, `group`, `calendar` | `dynamic` |

## Output

The `group_time` table reports every identified ATT(g,t) with cohort, period, estimate, standard error, z and p-value. The `aggregate` table reports the chosen aggregation (event-time rows, one overall row, cohort rows, or calendar rows).

## References

- Callaway, B., & Sant'Anna, P. H. C. (2021). Difference-in-differences with multiple time periods. Journal of Econometrics, 225, 200. <https://doi.org/10.1016/j.jeconom.2020.12.001> Used for: Group-time average treatment effects and their aggregation.

## Verification

T2, compared with published values.

- Direct formula implementation on synthetic staggered panel (48x6): ATT(4,4) 1.40687960; dynamic e=0 1.22877731 (SE 0.16361246); simple 1.43826125; see docs/literature/causal-did.md
