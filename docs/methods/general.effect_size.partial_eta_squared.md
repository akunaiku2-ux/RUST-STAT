# Partial eta squared

Method ID: `general.effect_size.partial_eta_squared`. Profiles: `neutral`, `spss`, `stata`.

The sum of squares of the effect divided by that sum of squares plus the error; in a one-way layout equal to eta squared.

## When to use it

Use it for the share of an effect when other effects and error are set aside. In this one-way layout the effect sum of squares plus the error sum of squares is the total, so the value coincides with eta squared; the factorial methods report the partial values that differ from eta squared in multi-factor models.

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
- `effect`: one row per set with partial eta squared, its population confidence interval, and the degrees of freedom `df 1` and `df 2` of the one-way model.
- The charts show the box plots, subject to the usual limit for many comparisons.

## References

- Cohen, J. (1973). Eta-squared and partial eta-squared in fixed factor ANOVA designs. Educational and Psychological Measurement, 33(1), 107-112. <https://doi.org/10.1177/001316447303300111> Used for: Eta squared and partial eta squared in fixed-factor designs.
- Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: Measures of effect size for some common research designs. Psychological Methods, 8(4), 434-447. <https://doi.org/10.1037/1082-989X.8.4.434> Used for: Partial eta squared and partial omega squared.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 ncf inversion on the NIST four-group example: partial eta squared 0.645795, interval \[0.213614, 0.758095\], coinciding with eta squared in the one-way layout
