# Confidence intervals for proportions

Method ID: `general.descriptives.proportion_confidence_intervals`. Profiles: `neutral`, `spss`, `stata`.

Estimates the proportion of cases in a category with a Wilson, Jeffreys, Agresti-Coull, Clopper-Pearson or Wald confidence interval.

## When to use it

Use it to say how precisely a sample determines a proportion, for example the share of customers who would buy
again. The interval of Wilson suits every sample size. Clopper-Pearson never covers less than the chosen level, at the
price of longer intervals. Wald is offered for comparison with textbooks: with small samples, or a proportion near 0 or
1, it misses the true value far too often.

## Assumptions

- The cases are independent, and each has the same probability of falling into the category.
- The population is much larger than the sample.
- Case weights count as frequencies. For survey weights, clusters or strata the intervals are too narrow.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Interval | `interval` | `wilson`, `jeffreys`, `agresti_coull`, `clopper_pearson`, `wald`, `all` | `wilson`; `all` under `spss`; `clopper_pearson` under `stata` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Category to count | `success` | `last`, `first`, `each`, `value` | `last` |
| Value of the category (for the choice "value") | `success_value` | text | empty |

## Output

- `proportions`: for each variable, category and kind of interval the count, the number of valid cases, the proportion,
  its standard error `sqrt(p(1 - p)/n)` and the limits.
- The category is the last one in ascending order by default, so that 1 is counted in a variable with 0 and 1. All
  split groups use the same category.
- Limits of Wald and Agresti-Coull outside 0 to 1 are cut off there.
- The interval of Jeffreys starts at 0 without any success and ends at 1 without any failure.

## References

- Brown, L. D., Cai, T. T., & DasGupta, A. (2001). Interval estimation for a binomial proportion. Statistical Science, 16(2), 101-133. <https://doi.org/10.1214/ss/1009213286> Used for: Comparison of coverage and recommended intervals.
- Wilson, E. B. (1927). Probable inference, the law of succession, and statistical inference. Journal of the American Statistical Association, 22(158), 209-212. <https://doi.org/10.1080/01621459.1927.10502953> Used for: The Wilson interval.
- Clopper, C. J., & Pearson, E. S. (1934). The use of confidence or fiducial limits illustrated in the case of the binomial. Biometrika, 26(4), 404-413. <https://doi.org/10.1093/biomet/26.4.404> Used for: The exact interval.
- Agresti, A., & Coull, B. A. (1998). Approximate is better than "exact" for interval estimation of binomial proportions. The American Statistician, 52(2), 119-126. <https://doi.org/10.1080/00031305.1998.10480550> Used for: The Agresti-Coull interval.

## Verification

T2, compared with published values.

- Stata manual, ci: 2 of 20, 0 of 20, 1 of 10 and 22 of 74
- Brown, Cai and DasGupta (2001), Table 5
