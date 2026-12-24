# Analysis of covariance

Method ID: `general.anova.ancova`.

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
