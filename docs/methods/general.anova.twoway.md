# Two-way analysis of variance

Method ID: `general.anova.twoway`.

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
