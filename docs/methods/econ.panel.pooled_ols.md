# Pooled panel OLS

Method ID: `econ.panel.pooled_ols`. Profiles: `neutral`, `spss`, `stata`.

OLS regression of the response on a constant and the regressors over all rows, ignoring the panel structure.

## When to use it

Use it as the baseline that ignores entity structure: OLS of the response on a constant and the regressors over every row. It is the estimator to beat for the within, between and random-effects variants, and the reference for the Hausman comparison.

## Assumptions

- Observations are treated as independent draws; serial or within-entity correlation is ignored.
- The entity column only counts entities and mean group size in the summary.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Regressors | `variables` | 1 to 32 | any | number, whole number, true or false |
| Entity | `entity` | 1 | any | number, whole number, true or false |

## Options

This method has no options.

## Output

The `coefficients` table lists the constant first, then each regressor, with estimate, conventional standard error, t and p-value. The `summary` table reports N, entities, mean observations per entity, rank, residual degrees of freedom, RSS, R-squared and sigma.

## References

- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels PooledOLS on balanced anchor (50x8): const -0.00837029, x1 2.59881843 (SE 0.04749045), x2 0.61869771 (SE 0.06350292), RSS 620.80910870; see docs/literature/econ-panel.md
