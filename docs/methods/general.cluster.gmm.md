# Gaussian mixture

Method ID: `general.cluster.gmm`. Profiles: `neutral`, `spss`, `stata`.

Gaussian mixture model on complete cases fitted by EM: weights, means, log-likelihood, BIC, and probabilistic assignments.

## When to use it

Use it to model the complete cases as a mixture of Gaussian components — for example when clusters overlap or differ in shape and size. Each component has a mixing weight and a mean, and every case carries a probability for its assigned component, so uncertain cases are visible instead of silently forced into one cluster. Compare BIC across values of `clusters` and across the covariance structures to choose a fit.

## Assumptions

- Only complete cases count: a case contributes when every variable is present.
- EM starts from the deterministic k-means solution (the same fixed starts as `general.cluster.kmeans`), so repeated runs on the same data agree; the optimum is local to that start. Iterations stop when the log-likelihood change is tiny (relative tolerance 1e-10), at most 500 cycles.
- The `covariance` structure is yours to choose: `full` fits an unrestricted covariance per component, `diagonal` drops the within-component correlations, and `spherical` fits one variance per component. Constrained structures use fewer parameters (see BIC/AIC).
- Components are printed in descending weight order. Their labels are a set with no intrinsic order.
- `clusters` must be at least 1 and no more than the number of complete cases; 1 component is the single-Gaussian fit.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Number of components | `clusters` | whole number, at least 1 | `2` |
| Standardize variables | `standardize` | `true` or `false` | `false` |
| Covariance | `covariance` | `full`, `diagonal`, `spherical` | `full` |

## Output

- `cases`: complete cases and incomplete cases.
- `summary`: the requested components, the log-likelihood, BIC and AIC, the EM iterations, and whether the fit converged.
- `components`: one row per component with its mixing weight and its hard-assignment size.
- `means`: one row per component with its mean on every variable (in the analysed scale: standardised values when `standardize` is on).
- `assignments`: one row per complete case with its component and the largest responsibility (probability).

## References

- Dempster, A. P., Laird, N. M., & Rubin, D. B. (1977). Maximum likelihood from incomplete data via the EM algorithm. Journal of the Royal Statistical Society: Series B (Methodological), 39, 1-22. <https://doi.org/10.1111/j.2517-6161.1977.tb01600.x> Used for: The EM algorithm maximising the Gaussian-mixture likelihood.

## Verification

T2, compared with published values.

- Two separated four-point squares recover means (0.5, 0.5) and (10.5, 10.5) with weights 0.5; see docs/literature/cluster.md
