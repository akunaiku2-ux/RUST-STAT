# Sign test

Method ID: `general.nonpar.sign_test`. Profiles: `neutral`, `spss`, `stata`.

Tests the median of paired differences, or of one variable against a hypothesised value, from the signs of the differences with exact binomial probabilities.

## When to use it

Use it for paired measurements when only the direction of the change is trustworthy, or to test one variable against a hypothesised median. It is the weakest of the paired tests because it uses signs only, but it needs no symmetry assumption.

## Assumptions

- Pairs are independent; within a pair the two measurements are linked.
- Zero differences are counted and reported, then excluded from the binomial count.
- The median estimate uses all differences, zeros included; its interval comes from the sign order statistics at the chosen level.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First measurement | `first` | 1 or more | any | number, whole number, true or false |
| Second measurement | `second` | 1 or more, optional | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Alternative hypothesis | `alternative` | `two_sided`, `less`, `greater` | `two_sided` |
| Hypothesised value | `test_value` | number | `0.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `cases`: pairs used and missing.
- `tests`: positive, negative and zero counts, the median difference, its confidence interval, and the exact p-value for the chosen alternative.
- With no nonzero differences the p-value is undefined with a reason; the counts and median are still shown.

## References

- Siegel, S. (1956). Nonparametric statistics for the behavioral sciences. McGraw-Hill. Used for: The definition of the sign test and its exact binomial probabilities.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 binomtest and binomial sums: 7 positive, 2 negative, 1 zero differences give two-sided p = 0.1796875 and median interval \[-1, 6\] at 95%
