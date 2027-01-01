# One-sample Kolmogorov-Smirnov test

Method ID: `general.nonpar.ks_one_sample`. Profiles: `neutral`, `spss`, `stata`.

Compares the empirical distribution of one variable with a hypothesised distribution (normal, uniform, or exponential) through the Kolmogorov-Smirnov D statistic.

## When to use it

Use it as an omnibus goodness-of-fit check of one variable against a fully specified distribution, for example normality with a given mean and standard deviation.

## Assumptions

- The hypothesised parameters are taken as known; estimating them from the same data invalidates the asymptotic p-value.
- The normal hypothesised distribution uses `mean` and `sd`; the uniform is flat on `location` to `location + scale`; the exponential starts at `location` with the given `scale`.
- Weighted cases are refused with a reason.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variable | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Hypothesised distribution | `distribution` | `normal`, `uniform`, `exponential` | `normal` |
| Mean | `mean` | number | `0.0` |
| Std. deviation | `sd` | number, 0.0001 to 1000000000000 | `1.0` |
| Location | `location` | number | `0.0` |
| Scale | `scale` | number, 0.0001 to 1000000000000 | `1.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `tests`: per variable and split group, D+, D-, D, and the asymptotic p-value from the Kolmogorov survival function at sqrt(N) times D.
- Empty groups report a reason instead of statistics.

## References

- Massey, F. J. (1951). The Kolmogorov-Smirnov test for goodness of fit. Journal of the American Statistical Association, 46(253), 68-82. <https://doi.org/10.1080/01621459.1951.10500769> Used for: The definition of the Kolmogorov-Smirnov goodness-of-fit test.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 kstest (asymptotic) and special.kolmogorov: standard-normal anchor D- 0.204260, p 0.892322
