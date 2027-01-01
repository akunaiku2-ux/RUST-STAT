# Power of a t test

Method ID: `general.power.power_ttest`. Profiles: `neutral`, `spss`, `stata`.

Power of a one-sample or equal-two-sample t test for Cohen's d, from the exact noncentral t distribution.

## When to use it

Use it to plan a one-sample t test, or a two-sample t test with the same number of cases in each group, for a standardised mean difference d that you are willing to call worth detecting.

## Assumptions

- The effect entered is Cohen's d, a planning assumption rather than an estimate.
- In the two-sample design the groups have equal sizes and a common variance; N is the size per group.
- Power is exact from the noncentral t distribution at the chosen two-sided level.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Target power | `target_power` | number, 0.01 to 0.999 | `0.8` |
| Sample size | `sample_size` | whole number, 1 to 10000000 | `30` |
| Effect size d | `effect_d` | number | `0.5` |
| Design | `design` | `one_sample`, `two_samples` | `one_sample` |

## Output

- `power`: one row with d, the design, N (per group for two samples), achieved power, required N, the critical value, the noncentrality, and the degrees of freedom.
- The supplied N must leave at least one degree of freedom; otherwise the achieved power is undefined but the required N is still reported.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect sizes d, f, and f squared and sample-size tables.
- Faul, F., Erdfelder, E., Lang, A.-G., & Buchner, A. (2007). G\*Power 3: A flexible statistical power analysis program for the social, behavioral, and biomedical sciences. Behavior Research Methods, 39(2), 175-191. <https://doi.org/10.3758/BF03193146> Used for: Exact noncentral t and F power.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 nct: two-sample d = 0.5 requires 64 per group (power 0.801460); one-sample requires 34.
