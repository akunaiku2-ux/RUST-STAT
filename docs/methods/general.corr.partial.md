# Partial correlation

Method ID: `general.corr.partial`. Profiles: `neutral`, `spss`, `stata`.

The correlation of two variables after the linear effect of the controls is removed from both by regression, with a t test and a Fisher interval.

## When to use it

Use it to measure the association between the `first` and `second` variables after the linear effects of the `controls` are removed from both. Pairs are formed as in the bivariate methods, and the same controls apply to every pair.

## Assumptions

- The pairs are independent of each other, and every relationship involved is linear: both variables are regressed on the controls (with an intercept) and the residuals are correlated.
- Cases complete on all involved variables are always used; there is no pairwise option.
- For the t test and the Fisher interval the residuals are approximately normal.
- If the controls explain a variable completely, its residual is zero and the coefficient is undefined; a reason is shown instead.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First variable | `first` | 1 or more | any | number, whole number, true or false |
| Second variable | `second` | 1 or more | any | number, whole number, true or false |
| Controls | `controls` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: the pair, its controls, complete cases and incomplete cases. Incomplete cases do not count.
- `statistics`: mean and standard deviation of the first variable, the second variable and every control on the same complete cases.
- `tests`: the partial correlation r, its Fisher interval with variance 1/(n-g-3), t on n-2-g degrees of freedom (g being the effective number of controls), and the two-sided p-value.

## References

- Pearson, K. (1900). On the criterion that a given system of deviations from the probable in the case of a correlated system of variables is such that it can be reasonably supposed to have arisen from random sampling. Philosophical Magazine, Series 5, 50(302), 157-175. <https://doi.org/10.1080/14786440009463897> Used for: The definition of the product-moment correlation coefficient.
- Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28. <https://doi.org/10.1007/BF02294183> Used for: Fisher-z interval variances for rank correlations and their stated ranges.

## Verification

T2, compared with published values.

- Stata manual \[R\] pcorr: automobile example (price on mpg, weight, foreign)
