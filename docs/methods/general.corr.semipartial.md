# Semipartial correlation

Method ID: `general.corr.semipartial`. Profiles: `neutral`, `spss`, `stata`.

The semipartial correlation of the first variable with the second after the linear effect of the controls is removed from the second variable only, with a t test and a Fisher interval.

## When to use it

Use it to measure how much the `second` variable is associated with the `first` beyond the `controls`, when the controls are to be partialled out of the second variable only. Unlike the partial correlation, the part of the first variable that the controls also explain stays in. The pairs and the same controls for every pair are formed as in the partial correlation.

## Assumptions

- The pairs are independent of each other, and the relationship of the second variable with the controls is linear (regressed with an intercept).
- Cases complete on all involved variables are always used; there is no pairwise option.
- For the t test and the Fisher interval the residuals are approximately normal.
- If the controls explain the second variable completely, its residual is zero and the coefficient is undefined; a reason is shown instead.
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
- `tests`: the semipartial correlation r, its Fisher interval with variance 1/(n-g-3), t on n-2-g degrees of freedom (g being the effective number of controls), and the two-sided p-value.

## References

- Cohen, J., Cohen, P., West, S. G., & Aiken, L. S. (2003). Applied Multiple Regression/Correlation Analysis for the Behavioral Sciences (3rd ed.). Lawrence Erlbaum Associates. Used for: The definition of the semipartial correlation: only the outcome is residualized on the controls.
- Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28. <https://doi.org/10.1007/BF02294183> Used for: Fisher-z interval variances for rank correlations and their stated ranges.

## Verification

T2, compared with published values.

- Residual definition recomputed with SciPy 1.17.1 (least-squares residuals of the second variable on the controls, correlated with the first)
