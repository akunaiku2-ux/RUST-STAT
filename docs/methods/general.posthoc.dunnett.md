# Dunnett's test

Method ID: `general.posthoc.dunnett`. Profiles: `neutral`, `spss`, `stata`.

Compares each group with the first group (the control) simultaneously through Dunnett's multivariate t distribution, using the pooled error of the one-way model.

## When to use it

Use it when several groups each have to be compared with one control group (for example, treatments against a placebo), instead of all pairs of groups. The comparisons are against the first group of the set, which is the control; order the groups accordingly. Dunnett's procedure is sharper for this many-to-one question than all-pairs adjustments, because it uses the correlation between the comparisons.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group.
- All groups have the same variance: the comparisons use the pooled error of the one-way model.
- Case weights are frequencies. Unequal group sizes are allowed.
- At most 20 comparisons against the control; larger families are left undefined with a reason.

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
- `comparisons`: one row per non-control group with the difference `(group i) - (control)`, its standard error, the t statistic, degrees of freedom, the adjusted `p`, and the simultaneous interval. An adjusted `p` below the level exactly when the interval excludes zero.
- With two groups the result is the pooled t test.
- The charts show the box plots and, for at most 12 comparisons of a set, the differences with their intervals.

## References

- Dunnett, C. W. (1955). A multiple comparison procedure for comparing several treatments with a control. Journal of the American Statistical Association, 50(272), 1096-1121. <https://doi.org/10.1080/01621459.1955.10501294> Used for: Comparisons of several groups with one control.

## Verification

T2, compared with published values.

- SciPy 1.17 stats.dunnett on the NIST example against the first group: critical value 2.592321 and adjusted p-values 0.013020, 0.001204, 0.992403 at the 5% level
