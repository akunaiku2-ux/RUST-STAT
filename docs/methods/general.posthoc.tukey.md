# Tukey's test

Method ID: `general.posthoc.tukey`. Profiles: `neutral`, `spss`, `stata`.

Compares all pairs of group means simultaneously with the studentized range \\
                 distribution and gives simultaneous confidence intervals; the Tukey-Kramer form \\
                 is used for unequal group sizes.

## When to use it

Use it to compare every pair of group means at once, for example after a one-way analysis of variance. The intervals
are simultaneous: the stated confidence level holds for all pairs together, and a pair is also judged at that level by
its adjusted p-value.

With equal group sizes the procedure is exact. With unequal sizes the Tukey-Kramer form is used, which Hayter (1984)
proved conservative: it can miss differences, but does not invent them. The omnibus F test is not a precondition,
because the procedure controls the error rate by itself.

## Assumptions

- The cases are independent, also between the groups.
- The variable is about normal within each group.
- All groups have the same variance: the comparisons use the pooled error of the one-way model.
- Case weights are frequencies.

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
- `comparisons`: one row per pair with the difference of the means `(group i) - (group j)`, its standard error, the
  studentized range `q`, degrees of freedom, the adjusted `p`, and the simultaneous interval. An adjusted `p` below
  the level exactly when the interval excludes zero.
- Group means with fewer cases than groups, or without variation within the groups, keep their differences but get
  no test.
- The charts show the box plots and, for at most 12 pairs of a set, the differences with their intervals.

## References

- Kramer, C. Y. (1956). Extension of multiple range tests to group means with unequal \\
         numbers of replications. Biometrics, 12(3), 307. <https://doi.org/10.2307/3001469> Used for: The Tukey-Kramer form for unequal group sizes.
- Hayter, A. J. (1984). A proof of the conjecture that the Tukey-Kramer multiple \\
         comparisons procedure is conservative. Annals of Statistics, 12(1), 61-75. <https://doi.org/10.1214/aos/1176346392> Used for: The procedure is conservative for unequal group sizes and needs no preceding F test.

## Verification

T2, compared with published values.

- NIST e-Handbook 7.4.7.1: simultaneous intervals for the four-group example
- Stata manual, pwcompare: Tukey adjusted p-values and intervals for fertilizer data
