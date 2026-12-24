# Multivariate analysis of variance

Method ID: `general.anova.manova`. Profiles: `neutral`, `spss`, `stata`.

Tests the effects of one or two factors on several variables together with the statistics of Pillai, Wilks, Hotelling-Lawley and Roy.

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

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 2 or more | any | number, whole number, true or false |
| First factor | `group` | 1 | any | any |
| Second factor | `second_group` | 1, optional | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Interaction of the two factors | `interaction` | `true` or `false` | `true` |
| Type of sums of squares | `sum_of_squares` | `type_1`, `type_2`, `type_3` | `type_3` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `fit`: valid and missing cases, and R squared, adjusted R squared and standard deviation of the error of each variable.
- `multivariate`: Pillai's trace, Wilks' lambda, the Hotelling-Lawley trace and Roy's largest root for the whole model and
  each effect, with F, degrees of freedom, `p` and multivariate partial eta squared. The column `accuracy` says whether F
  is exact, approximate or an upper bound. For an upper bound the true `p` is larger than the one shown.
- `effects`: the analysis of variance of each variable on its own. These tests are not corrected for their number.
- `means` and `cells`: adjusted means of the levels, and size, mean and standard deviation of each group.
- The Hotelling-Lawley F is the one of Stata. SAS also offers McKeon's F, which is not available here.
- The charts show the adjusted means. They are left out for more than 12 variables.

## References

- Pillai, K. C. S. (1955). Some new test criteria in multivariate analysis. Annals of Mathematical Statistics, 26(1), 117-121. <https://doi.org/10.1214/aoms/1177728599> Used for: Criteria from the characteristic roots and their distributions.
- Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: Measures of effect size for some common research designs. Psychological Methods, 8(4), 434-447. <https://doi.org/10.1037/1082-989X.8.4.434> Used for: Partial eta squared and partial omega squared.
- Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests of close fit in the analysis of variance and contrast analysis. Psychological Methods, 9(2), 164-182. <https://doi.org/10.1037/1082-989X.9.2.164> Used for: Intervals of effect sizes from the noncentral F distribution.

## Verification

T2, compared with published values.

- Stata manual, manova: coated fabrics; SAS output for pottery
