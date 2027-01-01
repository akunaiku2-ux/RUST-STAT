# Weighted statistics

Method ID: `general.descriptives.weighted_statistics`. Profiles: `neutral`, `spss`, `stata`.

Weighted summaries of numeric variables: the weighted mean, frequency-weight and reliability-weight variances, the effective sample size, and weighted quartiles.

## When to use it

Use it when cases carry weights and the variance must match what the weights mean: frequency weights, where a weight counts cases, or reliability weights, where it stands for inverse inclusion probabilities. The effective sample size shows how much unequal weights cost.

## Assumptions

- Rows with a missing, zero or negative weight are left out with a warning, as in the other descriptives.
- The reliability variance needs variation in the weights; with one effective case it is not defined.
- Neither variance is a survey-design variance: strata, clusters and finite-population corrections belong to other methods.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Variance | `variance` | `both`, `frequency`, `reliability` | `both` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Percentile rule (advanced) | `quantile_rule` | `type_2`, `type_6`, `type_7`, `type_8` | `type_8`; `type_6` under `spss`; `type_2` under `stata` |

## Output

- `weighted`: cases, sum of weights and weighted mean, the requested variances with their standard deviations, the effective sample size, and the weighted quartiles under the chosen rule.

## References

- Cochran, W. G. (1977). Sampling techniques (3rd ed.). Wiley. ISBN 0-471-16240-X. Used for: Variance estimator for reliability weights.
- Kish, L. (1965). Survey sampling. Wiley. ISBN 0-471-48900-X. Used for: Effective sample size (sum of weights)^2 over sum of squared weights.
- Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical packages. The American Statistician, 50(4), 361-365. <https://doi.org/10.1080/00031305.1996.10473566> Used for: The types of percentiles and the recommendation of type 8.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent Python computation on a 13-case twin sample: the frequency-weight variance equals the variance of the expanded sample
- Weighted percentiles mirror the type rules of Hyndman and Fan on the weighted sample
