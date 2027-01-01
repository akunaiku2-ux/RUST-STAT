# Power for two proportions

Method ID: `general.power.power_proportions`. Profiles: `neutral`, `spss`, `stata`.

Power of the two-proportion test with equal group sizes, from the normal approximation with the pooled null standard error.

## When to use it

Use it to plan a comparison of two proportions with equal group sizes, for example an anticipated response rate under a control and a treatment condition.

## Assumptions

- The two proportions are entered planning values strictly between 0 and 1; their difference drives the power.
- The critical value uses the pooled standard error under the null and the power the separate standard errors under the alternative (the normal approximation).
- N is the size per group.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Target power | `target_power` | number, 0.01 to 0.999 | `0.8` |
| Sample size | `sample_size` | whole number, 1 to 10000000 | `64` |
| Proportion 1 | `proportion_1` | number, 0.0001 to 0.9999 | `0.5` |
| Proportion 2 | `proportion_2` | number, 0.0001 to 0.9999 | `0.6` |

## Output

- `power`: one row with both proportions, N per group, achieved power, required N per group, the critical value, and the standardised difference as noncentrality.
- Equal proportions have power equal to the level at every size, so the required N is undefined with a reason.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect sizes d, f, and f squared and sample-size tables.
- Faul, F., Erdfelder, E., Lang, A.-G., & Buchner, A. (2007). G\*Power 3: A flexible statistical power analysis program for the social, behavioral, and biomedical sciences. Behavior Research Methods, 39(2), 175-191. <https://doi.org/10.3758/BF03193146> Used for: Exact noncentral t and F power.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 (normal): 0.5 against 0.6 requires 388 per group (continuous 387.339).
