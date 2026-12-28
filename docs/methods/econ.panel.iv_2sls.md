# Panel IV (2SLS)

Method ID: `econ.panel.iv_2sls`. Profiles: `neutral`, `spss`, `stata`.

Panel 2SLS: with instruments=true every variable is an instrument (the no-endogenous-regressor case); when false, the last variable is the endogenous regressor and the rest are included instruments.

## When to use it

Use it for linear IV estimation on pooled panel rows. With `instruments` true every variable serves as its own instrument (the no-endogenous-regressor, just-identified case, numerically OLS). With `instruments` false the last variable is the endogenous regressor and the earlier variables are included exogenous instruments as well as the excluded instrument set's partners in the design.

## Assumptions

- The order condition (at least as many instruments as regressors) is checked.
- Standard errors are the conventional 2SLS ones from the actual residuals.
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
| Variables are instruments | `instruments` | `true` or `false` | `true` |

## Output

The `coefficients` table lists the constant first, then each regressor. The `summary` reports N, entities, rank, residual degrees of freedom, RSS from the actual residuals, and the first-stage partial F statistic of the excluded instrument when an endogenous regressor is present (undefined in the just-identified case).

## References

- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels IV2SLS identity on balanced anchor equals pooled OLS: const -0.00837029, x1 2.59881843 (SE 0.04749045), x2 0.61869771 (SE 0.06350292); see docs/literature/econ-panel.md
