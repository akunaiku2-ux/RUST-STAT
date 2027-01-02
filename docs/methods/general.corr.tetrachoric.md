# Tetrachoric correlation

Method ID: `general.corr.tetrachoric`. Profiles: `neutral`, `spss`, `stata`.

Estimates the correlation of two latent normal variables from their two-by-two table by two-step maximum likelihood, with a standard error and a Wald interval.

## When to use it

Use it for the two-by-two case of the polychoric correlation: both variables must be dichotomies, interpreted as thresholds of underlying continuous normal variables, and the latent correlation is estimated from the four cell counts.

## Assumptions

- Each variable must have exactly two distinct values on the used cases; otherwise the coefficient is undefined and a reason is shown.
- At most 20 categories per variable in the shared machinery; pairs follow the missing-values option.
- The thresholds come from the marginal proportions; the correlation then maximizes the profile likelihood.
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
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `cases`: the pair, complete cases and missing cases.
- `statistics`: mean and standard deviation of both variables on the used cases.
- `tests`: rho, its observed-information standard error, the Wald interval on the rho scale clipped to [-1, 1], the z statistic rho/SE, the two-sided p-value, and the maximized log-likelihood.

## References

- Olsson, U. (1979). Maximum likelihood estimation of the polychoric correlation coefficient. Psychometrika, 44(4), 443-460. <https://doi.org/10.1007/bf02296207> Used for: The two-step estimate: thresholds from the margins, then the latent correlation by maximum likelihood.

## Verification

T2, compared with published values.

- Two-by-two case of the polychoric two-step ML, recomputed independently with SciPy 1.17.1
