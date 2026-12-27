# High-dimensional fixed effects (HDFE)

Method ID: `econ.panel.hdfe`. Profiles: `neutral`, `spss`, `stata`.

OLS after residualizing the response and regressors against one or two sets of fixed effects by alternating projections.

## When to use it

Use it when one or two high-dimensional effect sets must be swept out before estimating the slopes: alternating projections residualize the response and regressors against the chosen effects, then OLS runs on the residualized data. Choose `effects` as `entity`, `time` (position within entity), or `entity_time`.

## Assumptions

- Time means position within each entity (first, second, ... row), not a calendar column.
- Regressors spanned by the effects are absorbed and reported as undefined.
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
| Effects | `effects` | `entity`, `time`, `entity_time` | `entity` |

## Output

The `coefficients` table lists each regressor with estimate, standard error, t and p-value. The `summary` reports N, entities, time positions, rank, residual degrees of freedom net of the effect counts (with the shared-mean correction for two effect sets), projection sweeps and convergence.

## References

- Guimaraes, P., & Portugal, P. (2010). A simple feasible procedure to fit models with high-dimensional fixed effects. The Stata Journal, 10, 628-649. <https://doi.org/10.1177/1536867X1101000406> Used for: Alternating-projection demeaning for high-dimensional fixed effects.
- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels PanelOLS entity+two time dummies on balanced anchor: x1 2.06733556 (SE 0.05324335), x2 0.55817247 (SE 0.05318856), t3 -0.07702539, t5 -0.17030325, df 346; see docs/literature/econ-panel.md
