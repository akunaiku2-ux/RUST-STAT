# Repeated-measures analysis of variance

Method ID: `general.anova.repeated_measures`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the mean of a variable is the same at several times for the same subjects, with the within-subject sums of squares table.

## When to use it

Use it when the same subjects are measured at several times (or under several conditions) and you want to test whether the mean changes over the within-subject factor. The data are in long format: one row per subject and time, with the outcome, the within-subject factor and the subject identifier.

## Assumptions

- Every subject must have a value at every level of the within-subject factor; incomplete subjects make the table undefined with a reason.
- The univariate F test assumes sphericity of the within-subject covariance; this table does not apply the Greenhouse-Geisser or Huynh-Feldt corrections.
- The test needs unweighted cases.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Outcome | `variables` | 1 or more | any | number, whole number, true or false |
| Within-subject factor | `within` | 1 | any | any |
| Subject | `subject` | 1 | any | any |

## Options

This method has no options.

## Output

- `anova`: the sums of squares of subjects (not tested), of the within-subject factor tested against the residual, and of the residual.
- Only complete subjects are used.

## References

- Greenhouse, S. W., & Geisser, S. (1959). On methods in the analysis of profile data. Psychometrika, 24(2), 95-112. <https://doi.org/10.1007/BF02289823> Used for: Correction of the degrees of freedom for violated sphericity.
- Huynh, H., & Feldt, L. S. (1970). Conditions under which mean square ratios in repeated measurements designs have an exact F-distribution. Journal of the American Statistical Association, 65(332), 1582-1589. <https://doi.org/10.3102/10769986001001069> Used for: The Huynh-Feldt correction of the degrees of freedom.

## Verification

T2, compared with published values.

- statsmodels AnovaRM, Python twin in stats/ of this repository: 8 subjects by 3 times, F 14.007853, df (2, 14), p 0.000456 (P-101)
