# Descriptive statistics

Method ID: `general.descriptives.summary`. Profiles: `neutral`, `spss`, `stata`.

Summarises numeric variables: number of cases, mean with confidence interval, spread, skewness, kurtosis and percentiles.

## When to use it

Use it first with every numeric variable: to see how many cases there are, where the values lie, how much they
vary, and whether the distribution is skewed. For groups, trimmed means, outliers and charts, use Explore. For
categories, use Frequencies.

## Assumptions

- The mean and the standard deviation need numbers with equal distances; for codes of categories they mean nothing.
- The confidence interval of the mean assumes independent cases, and a normal distribution or a large sample.
- The standard errors of skewness and kurtosis hold for normal data only. With many cases, even small deviations
  exceed twice the standard error.
- Case weights count as frequencies: a case with weight 3 equals three cases. Survey weights need other standard
  errors.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Percentiles | `percentiles` | text | `25, 50, 75` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Percentile rule (advanced) | `quantile_rule` | `type_2`, `type_6`, `type_7`, `type_8` | `type_8`; `type_6` under `spss`; `type_2` under `stata` |
| Skewness and kurtosis (advanced) | `shape` | `adjusted`, `moment` | `adjusted`; `moment` under `stata` |

## Output

- `summary`: valid and missing cases, mean, standard deviation, variance (divisor n - 1), minimum, maximum, range,
  sum.
- `mean_interval`: mean, standard error and limits from Student's t distribution.
- `shape`: skewness and kurtosis with standard errors. `adjusted` gives G1 and G2, `moment` gives the moment ratios,
  for which a normal distribution has kurtosis 3.
- `percentiles`: the requested percentiles. A note names the rule. Percentiles beyond the first or last case equal the
  smallest or largest value; SPSS leaves the largest ones empty.

## References

- Joanes, D. N., & Gill, C. A. (1998). Comparing measures of sample skewness and kurtosis. Journal of the Royal Statistical Society: Series D, 47(1), 183-189. <https://doi.org/10.1111/1467-9884.00122> Used for: Definitions of G1, G2 and the moment ratios.
- Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical packages. The American Statistician, 50(4), 361-365. <https://doi.org/10.1080/00031305.1996.10473566> Used for: The types of percentiles and the recommendation of type 8.

## Verification

T1, compared with certified reference values.

- NIST StRD univariate summary statistics: NumAcc1 to NumAcc4, Mavro, Michelso
- Stata manual, summarize: variable mpg of auto
