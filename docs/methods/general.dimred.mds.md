# Multidimensional scaling

Method ID: `general.dimred.mds`. Profiles: `neutral`, `spss`, `stata`.

Classical (metric) multidimensional scaling of the cases as points in the variables' Euclidean space: eigenvalues of the double-centred distances and the coordinates of each case.

## When to use it

Use it to place the cases as points in a low-dimensional Euclidean space that preserves their distances in the original variable space — a classical (Torgerson) scaling of the complete cases. The eigenvalues show how much of the squared-distance structure each dimension recovers.

## Assumptions

- Only complete cases count, because a distance needs every variable.
- Distances are Euclidean on the variables as recorded, so variables on larger scales dominate them; standardise the variables first if that is not intended.
- Only dimensions with a positive eigenvalue get coordinates; when all cases are identical there is no distance to scale and a reason is shown.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of dimensions | `dimensions` | whole number, at least 1 | `2` |

## Output

- `cases`: complete cases and incomplete cases.
- `eigenvalues`: one row per dimension of the double-centred distance matrix, with the eigenvalue and its proportion of the positive eigenvalues.
- `coordinates`: one row per case with the coordinates of the retained dimensions.

## References

- Torgerson, W. S. (1952). Multidimensional scaling: I. Theory and method. Psychometrika, 17, 401-419. <https://doi.org/10.1007/BF02288916> Used for: Classical multidimensional scaling by double centring and eigendecomposition.
- Gower, J. C. (1966). Some distance properties of latent root and vector methods used in multivariate analysis. Biometrika, 53, 325-338. <https://doi.org/10.2307/2333639> Used for: Distance properties of the latent-root scaling method.

## Verification

T2, compared with published values.

- Classical-scaling eigenvalues and coordinates of eight USArrests cases recomputed with NumPy 2.4.6
