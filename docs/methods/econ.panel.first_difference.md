# Panel first differences

Method ID: `econ.panel.first_difference`. Profiles: `neutral`, `spss`, `stata`.

OLS on consecutive first differences within each entity, without a constant.

## When to use it

Use it when entity effects are present but the errors may be serially correlated in levels: differencing consecutive rows within each entity removes the effects and leaves errors that are moving-average correlated under the textbook model, which this estimator still treats with conventional standard errors, exactly as the reference implementation.

## Assumptions

- Only entities with at least two consecutive rows contribute; singleton entities drop out.
- No constant is fitted (a differenced constant is zero).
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

The `coefficients` table lists each differenced regressor with estimate, standard error, t and p-value. The `summary` reports the number of differences as N, the entities used, mean differences per entity, rank, residual degrees of freedom, RSS, R-squared on the differenced response and sigma.

## References

- Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press. <https://doi.org/10.1017/CBO9780511751883> Used for: Estimators in panels with fixed and random effects.

## Verification

T2, compared with published values.

- linearmodels FirstDifferenceOLS on balanced anchor: x1 2.14563173 (SE 0.05622446), x2 0.56777908 (SE 0.05398383), n 350; see docs/literature/econ-panel.md
