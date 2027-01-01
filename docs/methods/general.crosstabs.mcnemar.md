# McNemar's test for paired measurements

Method ID: `general.crosstabs.mcnemar`. Profiles: `neutral`, `spss`, `stata`.

Compares two binary measurements on the same cases: the discordant pairs in each direction determine McNemar's test and the paired odds ratio b/c.

## When to use it

Use it when the same cases are measured twice with a binary outcome — before and after a treatment, two diagnostic tests on the same patients, the same person asked at two times. Only the discordant pairs count: cases where both measurements agree carry no information about a change.

## Assumptions

- The cases are independent pairs: the two measurements of one case may be related, but different cases must not influence each other.
- Each measurement has two categories. Cases with a missing value in either measurement are left out.
- The exact test and the exact interval need whole counts. Case weights count as frequencies; for survey weights they are not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First measurement (two categories) | `first` | 1 | any | any |
| Second measurement (two categories) | `second` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| McNemar test method | `method` | `exact`, `corrected`, `uncorrected` | `corrected`; `exact` under `spss`; `exact` under `stata` |
| Interval of the odds ratio | `odds_interval` | `exact`, `woolf` | `exact` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `pairs`: the 2 x 2 table of the two measurements. b is the first row with the second column, c the second row with the first column.
- `tests`: the chosen McNemar test. The exact binomial test is the default under `spss` and `stata`; `neutral` defaults to the continuity-corrected chi-squared, as in R and SAS.
- `effects`: the paired odds ratio b/c with its interval. With no discordant pairs the chi-squared forms and the ratio are undefined; the exact test then gives p = 1.
- The odds ratio is b/c, not a risk ratio: it compares the two directions of change, not the final proportions.

## References

- McNemar, Q. (1947). Note on the sampling error of the difference between correlated proportions or percentages. Psychometrika, 12(2), 153-157. <https://doi.org/10.1007/BF02295996> Used for: The chi-squared test for paired proportions.
- Lydersen, S., Fagerland, M. W., & Laake, P. (2009). Recommended tests for association in 2 × 2 tables. Statistics in Medicine, 28(7), 1159-1175. <https://doi.org/10.1002/sim.3531> Used for: The choice of exact tests for 2 x 2 tables.

## Verification

T2, compared with published values.

- R manual, mcnemar.test: \[\[101, 33\], \[19, 47\]\] gives corrected chi-squared 3.25, p 0.07142
- Stata manual, epitab (mcc): exact probability and exact odds ratio interval
- statsmodels 0.15 contingency\_tables: mcnemar exact, corrected and uncorrected values
