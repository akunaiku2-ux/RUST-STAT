# Power analysis

Method ID: `general.power.power_analysis`. Profiles: `neutral`, `spss`, `stata`.

Power and sample size for a mean under the normal approximation, from an assumed difference and a standard deviation.

## When to use it

Use it before collecting the data, to translate an assumed effect into the number of cases that gives a chosen chance of detecting that effect at the chosen level. The two normal-theory entries differ only in emphasis: `sample_size` centres the required size, `power_analysis` reports achieved power and required size together.

## Assumptions

- The observations are independent and about normal, with the standard deviation that is entered.
- The effect entered is a planning assumption: `difference` divided by `sd` is the standardised difference d.
- The normal approximation is the large-sample version of the one-sample t entry; for small sizes prefer `general.power.power_ttest`.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Target power | `target_power` | number, 0.01 to 0.999 | `0.8` |
| Sample size | `sample_size` | whole number, 1 to 10000000 | `30` |
| Mean difference | `difference` | number | `0.5` |
| Std. deviation | `sd` | number, 0.0001 to 1000000000000 | `1.0` |

## Output

- `power`: one row with d, the entered standard deviation, the supplied N, the achieved power at that N, the required N at the target power, the two-sided critical value, and the noncentrality |d| sqrt(N).
- A zero difference has power equal to the level at every size, so the required N is reported undefined with a reason.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect sizes d, f, and f squared and sample-size tables.
- Faul, F., Erdfelder, E., Lang, A.-G., & Buchner, A. (2007). G\*Power 3: A flexible statistical power analysis program for the social, behavioral, and biomedical sciences. Behavior Research Methods, 39(2), 175-191. <https://doi.org/10.3758/BF03193146> Used for: Exact noncentral t and F power.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 (normal): d = 0.5 requires n = 32; power at n = 30 is 0.781908, at n = 32 is 0.807430.
