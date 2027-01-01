# Power of a one-way ANOVA

Method ID: `general.power.power_anova`. Profiles: `neutral`, `spss`, `stata`.

Power of the one-way ANOVA F test for Cohen's f and the number of groups, from the noncentral F distribution.

## When to use it

Use it to plan a one-way ANOVA: how many cases in total are needed so that the F test detects group-mean differences of Cohen's f with the chosen probability.

## Assumptions

- Groups are independent and about normal with a common variance; the design is balanced, so the total N is treated as divisible by the number of groups.
- f is the entered standard deviation of the group means over the common within-group standard deviation.
- Power is exact from the noncentral F distribution with noncentrality N f squared.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Target power | `target_power` | number, 0.01 to 0.999 | `0.8` |
| Sample size | `sample_size` | whole number, 1 to 10000000 | `60` |
| Effect size f | `effect_f` | number, 0 to 100 | `0.25` |
| Groups | `groups` | whole number, 2 to 10000 | `3` |

## Output

- `power`: one row with f, the number of groups, the supplied total N, achieved power, required total N, the critical value, the noncentrality, and both degrees of freedom.
- The supplied N must exceed the number of groups; otherwise achieved power is undefined with a reason.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect sizes d, f, and f squared and sample-size tables.
- Faul, F., Erdfelder, E., Lang, A.-G., & Buchner, A. (2007). G\*Power 3: A flexible statistical power analysis program for the social, behavioral, and biomedical sciences. Behavior Research Methods, 39(2), 175-191. <https://doi.org/10.3758/BF03193146> Used for: Exact noncentral t and F power.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 ncf: f = 0.25 with k = 3 requires total N = 158; power at N = 60 is 0.374431.
