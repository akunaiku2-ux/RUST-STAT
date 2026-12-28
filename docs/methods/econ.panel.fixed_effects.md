# Panel fixed effects (within)

Method ID: `econ.panel.fixed_effects`. Profiles: `neutral`, `spss`, `stata`.

The within estimator: response and regressors are demeaned by entity (and optionally by time position), then OLS on the demeaned data.

## When to use it

Use it when entity effects may correlate with the regressors: demeaning by entity removes every time-invariant entity component, so the slopes are identified only from within-entity variation. Turn on `time_effects` to also sweep out common time-position shocks (two-way within).

## Assumptions

- Regressors that do not vary within entities (or within entity and time) are fully absorbed and reported as undefined.
- Rows within an entity are taken in dataset order as the time order when time effects are requested.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 to 32 | any | number, whole number, true or false |
| Entity | `entity` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Time effects | `time_effects` | `true` or `false` | `false` |

## Output

The `coefficients` table lists each regressor (absorbed ones as undefined) with estimate, standard error, t and p-value. The `summary` reports N, entities, mean group size, rank, residual degrees of freedom net of the effect counts, within RSS, within R-squared and sigma; with `time_effects` the two-way counts apply.

## References

- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels PanelOLS entity\_effects on balanced anchor: x1 2.06856109 (SE 0.05303940), x2 0.56218134 (SE 0.05289036), within R2 0.82220239; two-way x1 2.07394273; see docs/literature/econ-panel.md
