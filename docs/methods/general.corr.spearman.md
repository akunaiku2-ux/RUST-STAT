# Spearman rank correlation

Method ID: `general.corr.spearman`. Profiles: `neutral`, `spss`, `stata`.

Measures monotone association through average ranks; an exact permutation p-value for small samples, the t or Stata moment-beta approximation for larger ones, and an interval on the Fisher z scale.

## When to use it

Use it to measure monotone association between two variables on the same cases through their average ranks, as the paired variables of `first` and `second`. Because only the ordering counts, extreme values and a nonlinear but monotone shape do not distort the coefficient, often called rho.

## Assumptions

- The pairs are independent of each other.
- Ties share the average of their ranks; the coefficient is Pearson's r computed on the ranks, never the no-ties shortcut.
- The exact p-value permutes one rank vector against the other and is counted for at most 12 pairs. Larger samples use the t approximation or Stata's moment-beta approximation; the Method column names the route behind the printed p.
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
| Approximation | `approximation` | `t`, `beta` | `t`; `beta` under `stata` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `cases`: complete pairs and incomplete cases for each pair. Incomplete pairs do not count.
- `statistics`: mean and standard deviation of the raw variables on the same complete cases.
- `tests`: rho, its interval, t and degrees of freedom of the t approximation, the headline p-value with its method, and the exact p-value when it was counted. The interval uses the Bonett-Wright variance on the Fisher scale inside |rho| < 0.95; outside that range a percentile bootstrap interval with 2,000 resamples replaces it.

## References

- Spearman, C. (1904). The proof and measurement of association between two things. American Journal of Psychology, 15(1), 72-101. <https://doi.org/10.2307/1412159> Used for: The origin of the rank correlation coefficient.
- Best, D. J., & Roberts, D. E. (1975). Algorithm AS 89: The upper tail probabilities of Spearman's rho. Applied Statistics, 24(3), 377-378. <https://doi.org/10.2307/2347111> Used for: The exact distribution of Spearman's rho for small samples.
- Bonett, D. G., & Wright, T. A. (2000). Sample size requirements for estimating Pearson, Kendall and Spearman correlations. Psychometrika, 65(1), 23-28. <https://doi.org/10.1007/BF02294183> Used for: Fisher-z interval variances for rank correlations and their stated ranges.
- Ruscio, J. (2008). Constructing confidence intervals for Spearman's rank correlation with ordinal data: A simulation study comparing analytic and bootstrap methods. Journal of Modern Applied Statistical Methods, 7(2), 416-434. <https://doi.org/10.22237/jmasm/1225512360> Used for: Bootstrap intervals for rank correlations outside the analytic range.

## Verification

T2, compared with published values.

- SciPy manual spearmanr: tied example (1 2 3 4 5, 5 6 7 8 7); rho recomputed with SciPy 1.17.1 (P-101)
- Stata manual \[R\] spearman: beta Prob 0.0222 (n = 22) and 0.0722, exact enumerated 0.0747 (n = 11)
- Tuna data of Hollander & Wolfe: exact permutation p-value by enumeration
