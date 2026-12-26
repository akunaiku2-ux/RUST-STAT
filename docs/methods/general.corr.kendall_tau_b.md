# Kendall tau-b correlation

Method ID: `general.corr.kendall_tau_b`. Profiles: `neutral`, `spss`, `stata`.

Measures rank concordance through Kendall's score and the tie-corrected tau-b; the exact distribution for untied data, the normal approximation with or without a continuity correction otherwise.

## When to use it

Use it to measure rank concordance between two variables on the same cases, through the `first` and `second` roles. Concordant pairs order the same way in both variables, discordant pairs in opposite ways; tau-b divides the excess of concordant over discordant pairs by a tie-corrected denominator. It suits ordinal data and small samples.

## Assumptions

- The pairs are independent of each other.
- Only the orderings count. Pairs tied in either variable add nothing to the score, but they enter the tau-b denominator and the tie-corrected variance.
- The exact distribution is counted only without ties and up to 50 pairs; otherwise the normal approximation is used, with a continuity correction when the option (or the Stata profile) asks for it.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First variable | `first` | 1 or more | any | number, whole number, true or false |
| Second variable | `second` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Exact p-value | `exact_p` | `true` or `false` | `true`; `false` under `spss`; `false` under `stata` |
| Continuity correction | `continuity_correction` | `true` or `false` | `false`; `true` under `stata` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `cases`: complete pairs and incomplete cases for each pair. Incomplete pairs do not count.
- `statistics`: mean and standard deviation of the raw variables on the same complete cases.
- `tests`: tau-b, its interval, the standardized score z, the headline p-value with its method, and the exact p-value when it was counted. The interval uses the Bonett-Wright variance on the Fisher scale inside |tau| < 0.8; outside that range a percentile bootstrap interval with 2,000 resamples replaces it.

## References

- Kendall, M. G. (1938). A new measure of rank correlation. Biometrika, 30(1/2), 81-93. <https://doi.org/10.1093/biomet/30.1-2.81> Used for: The definition of Kendall's tau.
- Knight, W. R. (1966). A computer method for calculating Kendall's tau with ungrouped data. Journal of the American Statistical Association, 61(314), 436-439. <https://doi.org/10.1080/01621459.1966.10480879> Used for: The O(n log n) merge-sort computation of tau.
- Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28. <https://doi.org/10.1007/BF02294183> Used for: Fisher-z interval variances for rank correlations and their stated ranges.

## Verification

T2, compared with published values.

- R manual cor.test tuna example: exact 0.05972 and normal 0.04765 (greater tail)
- SciPy manual kendalltau tied example: -0.47140452079103173, p 0.2827454599327748
