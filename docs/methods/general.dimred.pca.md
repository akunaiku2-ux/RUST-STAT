# Principal component analysis

Method ID: `general.dimred.pca`. Profiles: `neutral`, `spss`, `stata`.

Principal components of the covariance (or correlation) matrix of several variables: eigenvalues, variance proportions, and loadings on complete cases.

## When to use it

Use it to summarise several numeric variables through the `variables` role (at least two) as a small set of uncorrelated components, each a linear combination of the variables ordered by the variance it captures. The eigenvalue table shows how concentrated the variation is; the loadings show which variables define each retained component. This is descriptive dimension reduction, not factor analysis: components are exact combinations of the observed variables and absorb measurement error as well as common variance.

## Assumptions

- Only complete cases count: a case contributes when every variable is present, because the covariance and correlation matrices must come from one case set. At least two complete cases are needed.
- By default the decomposition uses the correlation matrix, so every variable counts equally regardless of units (the SPSS and Stata default). Set `correlation` to `false` for the covariance matrix, as in R's `prcomp` default, when units are comparable and variance differences are meaningful.
- Loadings are eigenvectors scaled by the square roots of their eigenvalues; in the correlation form they are the correlations between variables and components. Signs follow the eigensolver convention that the largest-absolute loading of each component is positive, so signs are comparable across runs but carry no meaning on their own.
- A constant variable is allowed in the covariance form (it contributes nothing) but makes the correlation form undefined.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Based on the correlation matrix | `correlation` | `true` or `false` | `true` |
| Number of components shown (0 = all) | `components` | whole number, at least 0 | `0` |

## Output

- `cases`: complete cases and incomplete cases.
- `eigenvalues`: every component with its eigenvalue, its proportion of the trace, and the cumulative proportion.
- `loadings`: one row per variable with the loading on each shown component (all components unless `components` limits them).

## References

- Pearson, K. (1900). On the criterion that a given system of deviations from the probable in the case of a correlated system of variables is such that it can be reasonably supposed to have arisen from random sampling. Philosophical Magazine, 50, 157-175. <https://doi.org/10.1080/14786440009463897> Used for: Principal components as the axes of largest variance of a correlated system.

## Verification

T2, compared with published values.

- R prcomp(USArrests, scale = TRUE): standard deviations 1.5749, 0.9949, 0.59713, 0.41645 and proportions 0.62006, 0.24744, 0.08914, 0.04336; recomputed with numpy 2.4.6 (P-102)
- R prcomp(USArrests): standard deviations 83.732, 14.2124, 6.4894, 2.48279
