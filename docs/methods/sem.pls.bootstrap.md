# Bootstrap PLS

Method ID: `sem.pls.bootstrap`. Profiles: `neutral`, `spss`, `stata`.

Nonparametric bootstrap standard errors, t-values, p-values and percentile intervals for PLS estimates.

## When to use it

Use it for nonparametric bootstrap inference on the PLS path coefficients and outer loadings (case resampling with replacement).

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- The `reps` option sets the number of bootstrap resamples (default 1000) and `seed` the random stream; the same seed gives the same result. Resamples that do not converge are skipped.
- Intervals are the 2.5 and 97.5 percentiles of the kept replicates; z and p use the normal approximation with the bootstrap standard error.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Reps | `reps` | whole number | `1000` |
| Seed | `seed` | whole number | `12345` |

## Output

The `paths` table reports each path estimate with bootstrap standard error, z, p-value and percentile interval. The `loadings` table reports the same quantities for every outer loading.

## References

- Henseler, J., Ringle, C. M., & Sarstedt, M. (2015). A new criterion for assessing discriminant validity in variance-based structural equation modeling. Journal of the Academy of Marketing Science, 43, 115. <https://doi.org/10.1007/s11747-014-0403-8> Used for: Variance-based structural equation modeling with PLS.

## Verification

T2, compared with published values.

- Direct numpy bootstrap (200 reps, seed 42) on a synthetic model (n=300): A-\>C 0.61449106 (SE 0.08184760); see docs/literature/sem-pls.md
