# Exploratory factor analysis

Method ID: `general.dimred.efa`. Profiles: `neutral`, `spss`, `stata`.

Principal-axis factoring of the correlation matrix with a chosen number of factors and optional varimax rotation: loadings, communalities, and uniquenesses on complete cases.

## When to use it

Use it to look for latent common factors behind several numeric variables through the `variables` role (at least two, and at least one more than the number of factors requested). Unlike principal components, the factor model separates common variance from uniqueness (specific plus error variance): each variable's communality is the share explained by the common factors, and the loadings matrix is interpreted after rotation toward simple structure.

## Assumptions

- Only complete cases count, and at least two are needed, as for the other multivariate methods.
- Extraction is iterated principal-axis factoring of the correlation matrix: communalities start from squared multiple correlations and iterate to a fixed point. The number of factors is yours to choose (parallel analysis and related rules are out of scope); the correlation eigenvalues table gives the context.
- Rotation is orthogonal varimax with Kaiser normalisation by default (`rotation` = `varimax`); `none` keeps the extracted orientation. Orthogonal rotation preserves every communality and only redistributes explained variance across factors. Factors are printed in descending order of summed squared loadings, and each factor is signed so its largest-absolute loading is positive.
- A singular correlation matrix, a non-positive retained eigenvalue, non-convergence, or a constant variable leaves the analysis undefined with its reason.
- Oblique rotation and factor scores are out of scope.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of factors | `factors` | whole number, at least 1 | `1` |
| Rotation | `rotation` | `none`, `varimax` | `varimax` |

## Output

- `cases`: complete cases and incomplete cases.
- `eigenvalues`: the correlation-matrix eigenvalues with proportions of the number of variables, as context for choosing the factor count.
- `factors`: one row per retained factor with its sum of squared loadings, proportion, and cumulative proportion.
- `loadings`: one row per variable with its loading on each factor, its communality, and its uniqueness (one minus the communality).

## References

- Kaiser, H. F. (1958). The varimax criterion for analytic rotation in factor analysis. Psychometrika, 23, 187-200. <https://doi.org/10.1007/BF02289233> Used for: The varimax criterion and Kaiser normalisation for orthogonal rotation.
- Kaiser, H. F. (1974). An index of factorial simplicity. Psychometrika, 39, 31-36. <https://doi.org/10.1007/BF02291575> Used for: An index of the factorial simplicity a rotation achieves.
- Bernaards, C. A., & Jennrich, R. I. (2005). Gradient projection algorithms and software for arbitrary rotation criteria in factor analysis. Educational and Psychological Measurement, 65, 676-696. <https://doi.org/10.1177/0013164404272507> Used for: Rotation to the varimax criterion for factor loadings.

## Verification

T4, checked by properties and simulation only; no reference values are available.

- Rotation invariance of communalities and simple-structure recovery properties; algorithm-replication fixtures in docs/literature/dimred.md
