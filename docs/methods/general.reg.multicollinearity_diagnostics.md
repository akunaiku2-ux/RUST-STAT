# Collinearity diagnostics

Method ID: `general.reg.multicollinearity_diagnostics`. Profiles: `neutral`, `spss`, `stata`.

Variance inflation factors per predictor from auxiliary regressions, tolerances, condition indices, and variance decomposition proportions of the centred predictor cross-product matrix.

## When to use it

Use it with the numeric `predictors` of a regression to see which predictors are nearly linear combinations of the others. The `vif` table gives each predictor's variance inflation factor and tolerance from its auxiliary regression on the remaining predictors. The `condition` table decomposes the centred, unit-length scaled predictor cross-products into components with their condition indices and variance decomposition proportions.

## Assumptions

- Only complete cases are used; a case counts when every predictor is present.
- The predictors must be numeric. A constant predictor makes every quantity undefined.
- A predictor that is an exact linear combination of the others has tolerance zero and no finite variance inflation factor.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `cases`: complete cases used and cases left out.
- `vif`: one row per predictor with its variance inflation factor, its tolerance and the R-squared of its auxiliary regression.
- `condition`: one row per component with its eigenvalue and condition index, and one variance decomposition proportion column per predictor.

## References

- Belsley, D. A., Kuh, E., & Welsch, R. E. (1980). Regression Diagnostics: Identifying Influential Data and Sources of Collinearity. Wiley. <https://doi.org/10.1002/0471725153> Used for: Condition indices and variance decomposition proportions for collinearity.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Auxiliary regressions and the Belsley scaled cross-product eigenanalysis recomputed independently on mtcars predictors wt, hp, disp; see docs/literature/reg.md
