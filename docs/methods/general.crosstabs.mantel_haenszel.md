# The Mantel–Haenszel test

Method ID: `general.crosstabs.mantel_haenszel`. Profiles: `neutral`, `spss`, `stata`.

Computes the common odds ratio of several 2 x 2 tables formed within strata, with the Cochran–Mantel–Haenszel test and the Robins–Breslow–Greenland confidence interval.

## When to use it

Use it when a 2 x 2 table is repeated within strata — cases and controls from several hospitals, exposed and unexposed in several age groups — and one common odds ratio is wanted. It is the stratified counterpart of `risk_odds_ratio`.

## Assumptions

- Within each stratum the cases are independent, and the common odds ratio is the same in every stratum. The pooled estimate is a weighted average of the strata; strong heterogeneity makes it hard to interpret.
- `exposed` and `event` choose the categories (last by default, first under `spss`, as in `risk_odds_ratio`). Swapping one of them inverts the odds ratio.
- Case weights count as frequencies; for survey weights the interval is not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Group (two categories) | `group` | 1 | any | any |
| Outcome (two categories) | `outcome` | 1 | any | any |
| Stratum | `stratum` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Category of the group to compare (exposed) | `exposed` | `last`, `first` | `last`; `first` under `spss` |
| Category of the outcome that counts as the event | `event` | `last`, `first` | `last`; `first` under `spss` |
| Continuity correction | `correction` | `true` or `false` | `false` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `strata`: for each stratum the four cells under the chosen categories, the number of cases and that stratum's odds ratio.
- `tests`: the Cochran–Mantel–Haenszel statistic on one degree of freedom, with or without the continuity correction (`correction`).
- `effects`: the pooled odds ratio of Mantel and Haenszel with the Robins–Breslow–Greenland interval.
- Strata with a constant margin (for example no exposed cases) add nothing to the test or the pooled ratio, but they are still listed.

## References

- Cochran, W. G. (1954). Some methods for strengthening the common χ² tests. Biometrics, 10(4), 417-451. <https://doi.org/10.2307/3001616> Used for: The extension of the chi-squared test to many strata.
- Mantel, N., & Haenszel, W. (1959). Statistical aspects of the analysis of data from retrospective studies of disease. Journal of the National Cancer Institute, 22(4), 719-748. <https://doi.org/10.1093/jnci/22.4.719> Used for: The test and the common estimate for stratified data.
- Robins, J., Breslow, N., & Greenland, S. (1986). Estimators of the Mantel–Haenszel variance consistent in both sparse data and large-strata limiting models. Biometrics, 42(2), 311-323. <https://doi.org/10.2307/2531052> Used for: The variance of the pooled odds ratio.

## Verification

T2, compared with published values.

- R package DescTools, mantelhaen.test: pooled odds ratio 3.5912, continuity-corrected statistic 11.8852, p 0.0005658
- R mantelhaen.test example: pooled odds ratio 7, corrected statistic 3.9286, p 0.04747
