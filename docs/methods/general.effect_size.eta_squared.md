# Eta squared

Method ID: `general.effect_size.eta_squared`. Profiles: `neutral`, `spss`, `stata`.

The share of the total sum of squares explained by the differences of the group means in a one-way layout, with a population interval.

## When to use it

Use it to say what share of the total variation of a variable is associated with the group mean differences in a one-way layout. Eta squared is descriptive for the observed layout, and its interval estimates the corresponding share in the population.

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
- `effect`: one row per set with eta squared, its population confidence interval, and the degrees of freedom `df 1` and `df 2` of the one-way model.
- The charts show the box plots, subject to the usual limit for many comparisons.

## References

- Cohen, J. (1973). Eta-squared and partial eta-squared in fixed factor ANOVA designs. Educational and Psychological Measurement, 33(1), 107-112. <https://doi.org/10.1177/001316447303300111> Used for: Eta squared and partial eta squared in fixed-factor designs.
- Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests of close fit in the analysis of variance and contrast analysis. Psychological Methods, 9(2), 164-182. <https://doi.org/10.1037/1082-989X.9.2.164> Used for: Effect-size confidence intervals from the noncentral F distribution.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 ncf inversion on the NIST four-group example: eta squared 0.645795, interval \[0.213614, 0.758095\]; ToothGrowth by dose: 0.702864 \[0.554487, 0.776615\]
