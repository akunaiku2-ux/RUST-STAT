# Multivariate analysis of variance

Method ID: `general.anova.manova`.

## When to use it

Use it to test whether groups differ in several related variables together. It can find differences that no variable shows
alone, and it gives one test instead of one for each variable.

Pillai's trace is the usual choice, because it is the least sensitive to violated assumptions. Roy's root has the most power
when the groups differ along a single direction.

## Assumptions

- The cases are independent.
- The variables are together about normal, with the same covariance matrix in all groups.
- No variable is determined by the others, and the error has at least as many degrees of freedom as there are variables.
- With a second factor and interaction, every combination has cases.
- Only cases with values for all variables count. Case weights are frequencies.

## Output

- `fit`: valid and missing cases, and R squared, adjusted R squared and standard deviation of the error of each variable.
- `multivariate`: Pillai's trace, Wilks' lambda, the Hotelling-Lawley trace and Roy's largest root for the whole model and
  each effect, with F, degrees of freedom, `p` and multivariate partial eta squared. The column `accuracy` says whether F
  is exact, approximate or an upper bound. For an upper bound the true `p` is larger than the one shown.
- `effects`: the analysis of variance of each variable on its own. These tests are not corrected for their number.
- `means` and `cells`: adjusted means of the levels, and size, mean and standard deviation of each group.
- The Hotelling-Lawley F is the one of Stata. SAS also offers McKeon's F, which is not available here.
- The charts show the adjusted means. They are left out for more than 12 variables.
