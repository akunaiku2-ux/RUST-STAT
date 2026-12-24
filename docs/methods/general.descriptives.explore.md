# Explore

Method ID: `general.descriptives.explore`. Profiles: `neutral`, `spss`, `stata`.

Examines the distribution of numeric variables, for all cases and by factors: trimmed mean, percentiles, Tukey's hinges, extreme values and charts.

## When to use it

Use it before a test or a model: to compare groups, to find outliers and wrong entries, and to judge whether the
data are close to a normal distribution. Each factor divides the cases on its own; to combine two factors, compute a
variable with their combinations or split the data.

## Assumptions

- The trimmed mean estimates the centre well when the distribution is symmetric or has heavy tails. In a skewed
  distribution it estimates another quantity than the mean.
- The confidence intervals assume independent cases.
- The limits for outliers are a rule of display, not a test. In a normal sample, a few cases beyond them are to be
  expected.
- Case weights count as frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Dependent variables | `variables` | 1 or more | any | number, whole number, true or false |
| Factors | `factors` | 1 or more, optional | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Trimming at each end (%) | `trim_percent` | number, 0 to 45 | `5.0` |
| Percentiles | `percentiles` | text | `5, 10, 25, 50, 75, 90, 95` |
| Number of extreme values at each end | `extremes` | whole number, 0 to 100 | `5` |
| Include all cases besides the factors | `total` | `true` or `false` | `true` |
| Charts | `charts` | `true` or `false` | `true` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise`; `listwise` under `spss` |
| Percentile rule (advanced) | `quantile_rule` | `type_2`, `type_6`, `type_7`, `type_8` | `type_8`; `type_6` under `spss`; `type_2` under `stata` |
| Skewness and kurtosis (advanced) | `shape` | `adjusted`, `moment` | `adjusted`; `moment` under `stata` |

## Output

- `summary`, `mean_interval`, `shape`, `percentiles`: as in Descriptive statistics.
- `robust`: median, interquartile range, and the trimmed mean with standard error and interval. If the share to trim is
  not a whole number of cases, the outermost remaining case counts in part, as in SPSS.
- `box`: Tukey's hinges, the outermost values that are not outliers, and the number of outliers.
- `extremes`: the highest and lowest cases with their row numbers.
- Charts: a box plot for each variable; a histogram and a normal Q-Q plot for each group, for at most 12 groups.

## References

- Joanes, D. N., & Gill, C. A. (1998). Comparing measures of sample skewness and kurtosis. Journal of the Royal Statistical Society: Series D, 47(1), 183-189. <https://doi.org/10.1111/1467-9884.00122> Used for: Definitions of G1, G2 and the moment ratios.
- Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical packages. The American Statistician, 50(4), 361-365. <https://doi.org/10.1080/00031305.1996.10473566> Used for: The types of percentiles and the recommendation of type 8.
- Dixon, W. J., & Tukey, J. W. (1968). Approximate behavior of the distribution of Winsorized t (Trimming/Winsorization 2). Technometrics, 10(1), 83-98. <https://doi.org/10.1080/00401706.1968.10490537> Used for: Interval of the trimmed mean from the Winsorised sum of squares.
- Frigge, M., Hoaglin, D. C., & Iglewicz, B. (1989). Some implementations of the boxplot. The American Statistician, 43(1), 50-54. <https://doi.org/10.1080/00031305.1989.10475612> Used for: Differences between definitions of quartiles and fences in box plots.
- Freedman, D., & Diaconis, P. (1981). On the histogram as a density estimator: L2 theory. Zeitschrift fur Wahrscheinlichkeitstheorie und verwandte Gebiete, 57, 453-476. <https://doi.org/10.1007/BF01025868> Used for: Bar width of the histogram.

## Verification

T2, compared with published values.

- SPSS Explore output, Pindling (2007), 10 cases
- SAS Base 9.4 Procedures Guide, UNIVARIATE examples 4.1 and 4.11
