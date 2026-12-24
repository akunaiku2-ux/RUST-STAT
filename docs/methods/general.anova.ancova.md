# Analysis of covariance

Method ID: `general.anova.ancova`. Profiles: `neutral`, `spss`, `stata`.

Compares group means adjusted for covariates, and tests whether the slopes of the covariates are the same in all groups.

## When to use it

Use it to compare groups after adjusting for numeric variables that also affect the outcome, for example a score before the
treatment. This removes variation and makes the comparison more precise.

Covariates should be measured before the treatment, or at least not be affected by it. If the groups were not formed at
random, the adjustment does not replace randomisation.

## Assumptions

- The cases are independent.
- The outcome is linear in each covariate, with the same slope in all groups.
- The deviations from the model are about normal with the same variance in all groups.
- No covariate is constant or determined by the groups and the other covariates.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |
| Covariates | `covariates` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Type of sums of squares | `sum_of_squares` | `type_1`, `type_2`, `type_3` | `type_3` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `fit`: valid and missing cases, R squared, adjusted R squared and the standard deviation of the error.
- `effects`: for the whole model, each covariate and the groups the sum of squares, degrees of freedom, mean square, F and
  `p`; partial eta squared with an approximate interval, and partial omega squared. Type I takes the covariates first and
  then the groups; types II and III are the same here.
- `slopes`: the common slope of each covariate with standard error, t, `p` and interval.
- `equal_slopes`: for each covariate, the test that its slope is the same in all groups. A warning appears when it rejects at
  the level of the intervals.
- `means`: the mean of each group at the means of the covariates over all cases.
- `cells`: size, mean and standard deviation of each group without adjustment.
- The chart shows the adjusted means with their intervals. Charts are left out for more than 12 models.

## References

- Searle, S. R., Speed, F. M., & Milliken, G. A. (1980). Population marginal means in the linear model: An alternative to least squares means. The American Statistician, 34(4), 216-221. <https://doi.org/10.1080/00031305.1980.10483031> Used for: The meaning of adjusted means.
- Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: Measures of effect size for some common research designs. Psychological Methods, 8(4), 434-447. <https://doi.org/10.1037/1082-989X.8.4.434> Used for: Partial eta squared and partial omega squared.
- Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests of close fit in the analysis of variance and contrast analysis. Psychological Methods, 9(2), 164-182. <https://doi.org/10.1037/1082-989X.9.2.164> Used for: Intervals of effect sizes from the noncentral F distribution.

## Verification

T2, compared with published values.

- Printed SPSS output (Field): effects, adjusted means and the test of equal slopes
