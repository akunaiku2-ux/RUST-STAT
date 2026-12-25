# Chi-square goodness-of-fit test

Method ID: `general.nonpar.chi_square_goodness_of_fit`. Profiles: `neutral`, `spss`, `stata`.

Compares the observed frequencies of a categorical variable with the expected frequencies under category probabilities; case weights are the frequencies.

## When to use it

Use it to compare the observed frequencies of one categorical variable with the frequencies expected under given
category probabilities: equal probabilities by default, or the comma-separated `probabilities` option in category
order. Cases carry the counts through their weights.

## Assumptions

- The cases are independent; case weights are frequencies.
- The degrees of freedom are the number of categories minus one and minus the number of `estimated_parameters`.
- Probabilities must be nonnegative and sum to one, unless `rescale_probabilities` normalizes them; a wrong count
  is a request error.
- When the smallest expected count is below 5 a warning says the chi-square approximation may be poor, but the
  test still runs. No Monte Carlo p-value is computed.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variable | `variables` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Probabilities (advanced) | `probabilities` | text | empty |
| Rescale probabilities | `rescale_probabilities` | `true` or `false` | `false` |
| Estimated parameters (advanced) | `estimated_parameters` | whole number, at least 0 | `0` |

## Output

- `cases`: the total count and the weight without a category.
- `categories`: per category the observed and expected counts, their difference, the contribution to the
  statistic and the Pearson residual.
- `tests`: the statistic X^2, its degrees of freedom and the upper-tail p-value.
- A category with a zero probability but a positive count makes the statistic undefined; the cells carry the
  reason.

## References

- Pearson, K. (1900). On the criterion that a given system of deviations from the probable in the case of a correlated system of variables is such that it can be reasonably supposed to have arisen from random sampling. Philosophical Magazine, Series 5, 50(302), 157-175. <https://doi.org/10.1080/14786440009463897> Used for: The chi-square criterion for goodness of fit.

## Verification

T2, compared with published values.

- R chisq.test example: counts 89 37 30 28 2 with expected counts and statistic
- SciPy chisquare manual: uniform example statistic 2.0 and p = 0.849145036
