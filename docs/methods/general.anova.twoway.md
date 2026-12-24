# Two-way analysis of variance

Method ID: `general.anova.twoway`. Profiles: `neutral`, `spss`, `stata`.

Tests the effects of two factors and their interaction on the mean, also for unbalanced designs.

## When to use it

Use it to see how two factors affect a mean, and whether the effect of one depends on the other. The groups may have
different sizes.

Look at the interaction first. If it matters, the effect of a factor differs between the levels of the other one, and the
row of that factor describes only an average.

With unequal group sizes the types of sums of squares test different hypotheses:

- Type I adjusts each effect for those before it: first factor, second factor, interaction.
- Type II adjusts a factor for the other one, but not for the interaction.
- Type III adjusts every effect for all others and compares averages that give each group the same weight. It is the
  default, as in SPSS. Langsrud (2003) argues for type II.

## Assumptions

- The cases are independent.
- The variable is about normal with the same variance in every combination of the factors.
- With interaction, every combination has cases and there are more cases than combinations. Otherwise the method
  refuses and explains why.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| First factor | `group` | 1 | any | any |
| Second factor | `second_group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Interaction of the two factors | `interaction` | `true` or `false` | `true` |
| Type of sums of squares | `sum_of_squares` | `type_1`, `type_2`, `type_3` | `type_3` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `fit`: valid and missing cases, R squared, adjusted R squared and the standard deviation of the error.
- `effects`: for the whole model and each effect the sum of squares, degrees of freedom, mean square, F and `p`; partial
  eta squared with an interval, and partial omega squared, which can be negative. The interval is derived for balanced
  designs and approximate for others.
- `means`: the adjusted mean of each level, in which all levels of the other factor have the same weight, with a standard
  error from the pooled variance.
- `cells`: size, mean and standard deviation of each combination.
- A warning appears when the combinations have different sizes.
- The chart shows the means of the model: the first factor on the axis and one line for each level of the second. Charts are
  left out for more than 12 models.

## References

- Langsrud, O. (2003). ANOVA for unbalanced data: Use Type II instead of Type III sums of squares. Statistics and Computing, 13(2), 163-167. <https://doi.org/10.1023/A:1023260610025> Used for: Comparison of the types of sums of squares.
- Searle, S. R., Speed, F. M., & Milliken, G. A. (1980). Population marginal means in the linear model: An alternative to least squares means. The American Statistician, 34(4), 216-221. <https://doi.org/10.1080/00031305.1980.10483031> Used for: The meaning of adjusted means.
- Olejnik, S., & Algina, J. (2003). Generalized eta and omega squared statistics: Measures of effect size for some common research designs. Psychological Methods, 8(4), 434-447. <https://doi.org/10.1037/1082-989X.8.4.434> Used for: Partial eta squared and partial omega squared.
- Steiger, J. H. (2004). Beyond the F test: Effect size confidence intervals and tests of close fit in the analysis of variance and contrast analysis. Psychological Methods, 9(2), 164-182. <https://doi.org/10.1037/1082-989X.9.2.164> Used for: Intervals of effect sizes from the noncentral F distribution.

## Verification

T2, compared with published values.

- SAS and Stata manuals, 58 patients: types I, II and III; adjusted means
