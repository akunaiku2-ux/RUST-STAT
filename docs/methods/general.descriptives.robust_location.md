# Robust location

Method ID: `general.descriptives.robust_location`. Profiles: `neutral`, `spss`, `stata`.

Estimates the centre of numeric variables with outlier-resistant estimators: the median, Hodges-Lehmann, the trimmed and Winsorised means, and Huber's M-estimate.

## When to use it

Use it when a few extreme cases pull the mean away from the bulk of the data and a centre that resists them is still needed. The median and the MAD need no distributional assumption; the Hodges-Lehmann estimator uses every case but bounds the influence of the tails; the trimmed mean and Huber's estimate stay closer to an average while discounting the extremes. For the mean with its interval use Summary; for trimmed means by factors use Explore.

## Assumptions

- The estimators aim at the centre of a symmetric distribution. With a skewed variable they estimate different centres and need not agree.
- Case weights count as frequencies: a case with weight 3 equals three cases. Survey weights need other standard errors.
- Only the trimmed mean carries a standard error (from the Winsorised sum of squares); the other estimators are point estimates.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Trimming at each end (%) | `trim_percent` | number, 0 to 45 | `20.0` |
| Huber constant (advanced) | `huber_tuning` | number, 0 to 10 | `1.345` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `robust_location`: valid and missing cases, median, MAD, the Hodges-Lehmann estimate, the trimmed mean with its standard error, the Winsorised mean and Huber's M-estimate.
- Notes name the trimming share, Huber's constant and scale, and the Walsh-average definition.

## References

- Hodges, J. L., & Lehmann, E. L. (1963). Estimates of location based on rank tests. The Annals of Mathematical Statistics, 34(2), 598-611. <https://doi.org/10.1214/aoms/1177704172> Used for: Definition of the Hodges-Lehmann estimator from Walsh averages.
- Huber, P. J. (1964). Robust estimation of a location parameter. The Annals of Mathematical Statistics, 35(1), 73-101. <https://doi.org/10.1214/aoms/1177703732> Used for: The M-estimator with the score clipped at Huber's constant.
- Dixon, W. J., & Tukey, J. W. (1968). Approximate behavior of the distribution of Winsorized t (Trimming/Winsorization 2). Technometrics, 10(1), 83-98. <https://doi.org/10.1080/00401706.1968.10490537> Used for: Interval of the trimmed mean from the Winsorised sum of squares.

## Verification

T3, compared with a second implementation that uses another algorithm.

- SciPy 1.17.1 on a 13-case twin sample: mstats.winsorize mean agrees with the Winsorised mean here; stats.trim\_mean differs by its integer trimming
- Independent Python implementation of the median of Walsh averages and of Huber's iteratively reweighted mean, unweighted and weighted
