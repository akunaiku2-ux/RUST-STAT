# Equivalence test TOST (two independent groups)

Method ID: `general.ttest.equivalence_tost`. Profiles: `neutral`, `spss`, `stata`.

Tests whether the difference of two means lies inside given equivalence bounds, with two one-sided t tests (TOST).

## When to use it

Use it to show that two group means are practically equal: the difference of the means lies inside a margin that was fixed before the data were seen. Two one-sided t tests (TOST) test the difference against both bounds; equivalence is declared only if both tests reject, that is, if the larger of the two p-values is below the level. This is the same as the confidence interval of level 100(1-2α)% lying entirely inside the bounds.

## Assumptions

- The cases are independent, and within each group the mean is approximately normal.
- The lower bound must be below the upper bound, and the confidence level must be above 50 percent: the level gives α, and the equivalence interval has level 100(1-2α) percent.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Lower equivalence bound | `lower_bound` | number | `-0.5` |
| Upper equivalence bound | `upper_bound` | number | `0.5` |
| Variances of the groups | `variances` | `unequal`, `equal`, `both` | `unequal`; `both` under `spss`; `equal` under `stata` |
| Subtract the first group from the second | `reverse` | `true` or `false` | `false` |
| Degrees of freedom for unequal variances (advanced) | `df` | `satterthwaite`, `welch` | `satterthwaite` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise`; `listwise` under `spss` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases` and `groups`: the cases, and the size, mean, median, standard deviation, variance and standard error of each group, as in the independent-samples t test.
- `tests`: the difference of the means, the two bounds, its standard error, the t statistics against both bounds, the degrees of freedom, and the three p-values. The test is declared at the bounds.
- `effects`: Cohen's d, Hedges' g and Glass's delta for both groups, with intervals of level 100(1-2α) percent.
- Box plots are left out for more than 12 comparisons.

## References

- Schuirmann, D. J. (1987). A comparison of the Two One-Sided Tests Procedure and the Power Approach for Assessing the Equivalence of Average Bioavailability. Journal of Pharmacokinetics and Biopharmaceutics, 15(6), 657-680. <https://doi.org/10.1007/BF01068419> Used for: The TOST procedure.
- Lakens, D. (2017). Equivalence tests: A practical primer for t tests, correlations, and meta-analyses. Social Psychological and Personality Science, 8(8), 355-362. <https://doi.org/10.1177/1948550617697177> Used for: An explanation of TOST and its relation to the confidence interval.
- Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related estimators. Journal of Educational Statistics, 6(2), 107-128. <https://doi.org/10.3102/10769986006002107> Used for: Correction for bias and distribution of the effect sizes.
- Cumming, G., & Finch, S. (2001). A primer on the understanding, use, and calculation of confidence intervals that are based on central and noncentral distributions. Educational and Psychological Measurement, 61(4), 532-574. <https://doi.org/10.1177/0013164401614002> Used for: Intervals of effect sizes from the noncentral t distribution.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Python twin in stats/ of this repository: sleep data against statsmodels ttost\_ind (unequal), Welch p\_tost 0.890110 with bounds -0.5 to 0.5, pooled p\_tost 0.055871 with bounds -3 to 3 (P-101)
