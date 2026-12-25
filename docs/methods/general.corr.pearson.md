# Pearson correlation

Method ID: `general.corr.pearson`. Profiles: `neutral`, `spss`, `stata`.

Measures the linear association of two variables with the product-moment coefficient, a two-sided t test, and a Fisher confidence interval.

## When to use it

Use it to measure the linear association between two numeric variables recorded on the same cases, one row of data per case. The first variable of `first` is paired with the first of `second`, and so on. The coefficient is Pearson's product-moment r, between -1 and 1.

## Assumptions

- The pairs are independent of each other.
- The relationship is linear. A curved pattern can still have r near zero despite a strong association, and no scatter plot is drawn, so inspect the data when the shape matters.
- For the t test and the Fisher interval the pair is approximately bivariate normal, without extreme outliers.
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

- `cases`: complete pairs and incomplete cases for each pair. Incomplete pairs do not count.
- `statistics`: mean and standard deviation of each variable on the same complete cases.
- `tests`: r with its Fisher confidence interval, t, degrees of freedom and the two-sided p-value. A constant variable leaves a reason in every cell, and the interval needs at least four complete pairs.

## References

- Pearson, K. (1900). On the criterion that a given system of deviations from the probable in the case of a correlated system of variables is such that it can be reasonably supposed to have arisen from random sampling. Philosophical Magazine, Series 5, 50(302), 157-175. <https://doi.org/10.1080/14786440009463897> Used for: The definition of the product-moment correlation coefficient.
- Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28. <https://doi.org/10.1007/BF02294183> Used for: Fisher-z interval variances for rank correlations and their stated ranges.

## Verification

T2, compared with published values.

- Stata manuals \[R\] correlate and \[R\] pwcorr: automobile matrix (n = 74 and 69)
- Tuna data of Hollander & Wolfe (printed in the R cor.test manual)
