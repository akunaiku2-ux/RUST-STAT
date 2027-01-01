# Little's MCAR test

Method ID: `general.assumptions.little_mcar`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the data are missing completely at random (MCAR) with Little's chi-squared statistic, using means and covariances estimated by EM under a multivariate normal model.

## When to use it

Use it to check whether the missing values could plausibly be completely at random (MCAR) — unrelated to both the observed and the unobserved data — before choosing a missing-data treatment. Little's test compares the variable means of the observed patterns with the means estimated by EM under multivariate normality. A small p-value rejects MCAR; it cannot distinguish missing at random (MAR) from missing not at random (MNAR).

## Assumptions

- The data are multivariate normal, or close enough that the EM means and covariance are sensible.
- Every variable needs at least two observed values with variation, and the observed patterns must leave degrees of freedom (their observed-variable counts must exceed the number of variables in total).
- Weighted data are refused. If nothing is missing there is nothing to test. Cases missing on every variable carry no information and are ignored.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `tests`: the number of cases, the number of missing-value patterns with at least one observed variable, Little's chi-squared statistic, its degrees of freedom and the p-value.
- A large p-value does not prove MCAR; it only says this test found no evidence against it.

## References

- Little, R. J. A. (1988). A test of missing completely at random for multivariate data with missing values. Journal of the American Statistical Association, 83(404), 1198-1202. <https://doi.org/10.1080/01621459.1988.10478722> Used for: The test statistic and its degrees of freedom.
- Rubin, D. B. (1976). Inference and missing data. Biometrika, 63(3), 581-592. <https://doi.org/10.1093/biomet/63.3.581> Used for: Missing-data mechanisms and the ignorable likelihood used by EM.

## Verification

T2, compared with published values.

- airquality data set (R datasets): chi2 = 35.106, df = 14, p = 0.00142, 4 patterns, as printed by naniar mcar\_test (P-101)
- EM estimates recomputed with an independent Python implementation; the MCAR null distribution checked by simulation
