# Quadratic discriminant analysis

Method ID: `general.discriminant.qda`. Profiles: `neutral`, `spss`, `stata`.

Quadratic discriminant analysis on complete cases: group means, group-specific covariances, and resubstitution classification by Gaussian scores with group priors.

## When to use it

Use it when the groups have different spreads or orientations, so that one pooled covariance matrix would mislead: every group carries its own covariance matrix and the classification boundaries curve (they are quadratic). Compare its resubstitution accuracy in `summary` with the linear method's; when the groups really share one covariance, the linear discriminant (with fewer parameters) is usually the steadier choice. The quadratic rule needs more cases per group than the linear one.

## Assumptions

- Only complete cases count: a case is in the training set when every predictor and the grouping variable are present.
- Each group needs at least two cases and a nonsingular covariance matrix (divisor n - 1 within the group); a group with fewer cases, or with collinear predictors, leaves the analysis undefined with a reason. This is stricter than the linear method, whose pooled covariance can stay invertible where a group covariance is not.
- The `priors` option works as for the linear method: `proportional` (default) uses the observed group proportions, `equal` weights every group equally.
- Classification maximises the Gaussian score with log-determinant term, -0.5 (log det S_g + quadratic form) + log prior; ties go to the lowest group.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Grouping | `grouping` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Group priors | `priors` | `proportional`, `equal` | `proportional` |

## Output

- `cases`: cases used and cases excluded as incomplete.
- `means`: one row per group with its size, its prior, and its mean on every predictor.
- `covariances`: one row per group and pair of predictors with the group's covariance entry (both triangles are printed).
- `confusion`: resubstitution classification matrix, actual group rows by predicted group columns.
- `summary`: the number of correctly classified training cases and the accuracy.
- `assignments`: one row per training case with its actual and predicted group.

## References

- Fisher, R. A. (1936). The use of multiple measurements in taxonomic problems. Annals of Eugenics, 7, 179-188. <https://doi.org/10.1111/j.1469-1809.1936.tb02137.x> Used for: The linear discriminant with equal within-group covariance.
- Friedman, J. H. (1989). Regularized discriminant analysis. Journal of the American Statistical Association, 84, 165-175. <https://doi.org/10.1080/01621459.1989.10478752> Used for: Quadratic boundaries from group-specific covariances and their shrinkage.

## Verification

T2, compared with published values.

- Resubstitution on iris: 147 of 150 correct with confusion \[\[50,0,0\],\[0,48,2\],\[0,1,49\]\], matching scikit-learn QuadraticDiscriminantAnalysis on the same data; group means as printed for lda in docs/literature/discriminant.md
