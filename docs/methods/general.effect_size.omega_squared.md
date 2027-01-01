# Omega squared

Method ID: `general.effect_size.omega_squared`. Profiles: `neutral`, `spss`, `stata`.

The bias-adjusted proportion of variance of the differences of the group means in a one-way layout, with a population interval.

## When to use it

Use it when a less biased estimate of the population share of variation is wanted than eta squared gives. Omega squared adjusts eta squared for the degrees of freedom of the effect; the estimate can be negative for very small effects, while the interval is the population interval of the proportion.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group, with a common variance, for the population interval from the noncentral F distribution.
- At least two groups with cases are needed.
- Case weights are frequencies. Unequal group sizes are allowed.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation, variance and standard error of the mean of each group.
- `effect`: one row per set with omega squared, its population confidence interval, and the degrees of freedom `df 1` and `df 2` of the one-way model. The estimate can be negative; the interval is the same population interval as eta squared's.
- The charts show the box plots, subject to the usual limit for many comparisons.

## References

- Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: Measures of effect size for some common research designs. Psychological Methods, 8(4), 434-447. <https://doi.org/10.1037/1082-989X.8.4.434> Used for: Partial eta squared and partial omega squared.
- Okada, K. (2013). Is omega squared less biased? A comparison of three major effect size indices in one-way ANOVA. Behaviormetrika, 40(2), 129-147. <https://doi.org/10.2333/bhmk.40.129> Used for: Bias of eta, epsilon and omega squared.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 ncf inversion on the NIST four-group example: omega squared 0.566833; ToothGrowth by dose: 0.688847
