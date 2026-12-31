# Multi-group analysis (PLS)

Method ID: `sem.pls.mga`. Profiles: `neutral`, `spss`, `stata`.

Per-group PLS path coefficients with permutation tests of group differences.

## When to use it

Use it to compare PLS path coefficients across the split groups of the dataset (for example countries or segments), with a permutation test of every path difference against the first group.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- The dataset must have at least two split groups; measurement invariance is assumed, not tested (see `sem.pls.micom`). Group labels are shuffled, both models refitted, and the p-value is the share of permuted differences at least as large in absolute value.
- The `reps` and `seed` options control the permutation stream.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Reps | `reps` | whole number | `1000` |
| Seed | `seed` | whole number | `12345` |

## Output

The `paths` table reports the path coefficients per group. The `difference` table reports, per path and group compared with the first, the coefficient difference and its permutation p-value.

## References

- Henseler, J., Ringle, C. M., & Sinkovics, R. R. (2009). The use of partial least squares path modeling in international marketing. Advances in International Marketing, 20, 277. <https://doi.org/10.1108/S1474-7979(2009)0000020014> Used for: Multi-group analysis in PLS path modeling.

## Verification

T2, compared with published values.

- Direct numpy permutation test (200 reps, seed 7) on a synthetic model (n=300): A-\>C difference -0.08701151 (p 0.7200); see docs/literature/sem-pls.md
