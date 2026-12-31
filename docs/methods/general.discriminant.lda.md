# Linear discriminant analysis

Method ID: `general.discriminant.lda`. Profiles: `neutral`, `spss`, `stata`.

Fisher's linear discriminant on complete cases: group means, canonical roots, discriminant coefficients, and resubstitution classification by Mahalanobis distance with group priors.

## When to use it

Use it to classify cases into known groups from numeric predictors, and to see which linear combinations of the predictors separate the groups. Put the predictors through `variables` and the group membership through `grouping`. The `roots` table shows how much of the separation each discriminant carries, and `coefficients` shows how the predictors enter it. The `confusion` table and `accuracy` describe how the fitted rule reclassifies the cases it was fitted on.

## Assumptions

- Only complete cases are used; a case counts when the grouping and every predictor are present.
- The linear discriminant pools one within-group covariance matrix across groups, so it fits best when the groups have similar covariance. With very different covariances the pooled rule can mislead.
- Predictors must be numeric. The grouping variable supplies the categories.
- By default the prior of a group is its share of the complete cases (`priors` = `proportional`), and those priors also weight the between-group matrix. Set `priors` to `equal` to give every group the same prior.
- Classification is resubstitution accuracy on the training cases, so it is optimistic as an estimate of accuracy on new cases.
- Case weights are not supported. A singular pooled within-group covariance (for example collinear predictors) makes the analysis undefined.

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

- `cases`: complete cases used and cases left out.
- `means`: one row per group with its size, its prior, and the mean of every predictor.
- `roots`: one row per discriminant with its eigenvalue and its share of the total separation.
- `coefficients`: one row per predictor with its coefficient on every discriminant. Each discriminant is scaled so the within-group variance of its scores is 1, and signed so its largest-absolute coefficient is positive.
- `confusion`: actual group rows by predicted group columns from the resubstitution classification.
- `summary`: how many training cases are classified into their own group, and the overall accuracy.
- `assignments`: the actual and predicted group of every complete case.

## References

- Fisher, R. A. (1936). The use of multiple measurements in taxonomic problems. Annals of Eugenics, 7, 179-188. <https://doi.org/10.1111/j.1469-1809.1936.tb02137.x> Used for: The linear discriminant with equal within-group covariance.

## Verification

T2, compared with published values.

- MASS lda(Species ~ ., iris) as printed: group means, scaling coefficients, and proportions of trace 0.9912 and 0.0088; group means recomputed with numpy 2.4.6 (P-102); see docs/literature/discriminant.md
