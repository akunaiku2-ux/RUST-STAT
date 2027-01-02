# Runs test

Method ID: `general.nonpar.runs_test`. Profiles: `neutral`, `spss`, `stata`.

Tests the randomness of the order of one variable through the number of runs after dichotomisation at the median, the mean, or a chosen value.

## When to use it

Use it to check whether a sequence behaves like a random ordering, for example residuals over time, runs of successes and failures, or the signs of successive changes.

## Assumptions

- The order of the cases is the order in the data; split groups are tested separately.
- Values equal to the cut are dropped from the sequence and counted in their own column.
- The exact p-value (doubled smaller tail) is reported whenever the recursion fits the work budget; otherwise an asymptotic p-value with continuity correction is used, and the basis column says which.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variable | `variables` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Dichotomisation | `split` | `median`, `mean`, `value` | `median` |
| Cut value | `test_value` | number | `0.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `tests`: runs, counts above, below and equal to the cut, expected runs, z, p, and the basis of p (exact or asymptotic).
- If all kept values fall on one side, the test is undefined with a reason.

## References

- Wald, A., & Wolfowitz, J. (1940). On a test whether two samples are from the same population. Annals of Mathematical Statistics, 11(2), 147-162. <https://doi.org/10.1214/aoms/1177731909> Used for: The definition of the runs test.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation by integer enumeration of the arrangement counts (math.comb): sequence 1,1,0,1,0,0,1,1,1,0 has R = 6 and exact p = 1; alternating twelve has R = 12 and exact p = 4/924 = 0.004329
