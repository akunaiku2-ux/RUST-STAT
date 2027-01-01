# Power of a correlation

Method ID: `general.power.power_correlation`. Profiles: `neutral`, `spss`, `stata`.

Power of the correlation test from Fisher's z transform of an assumed population correlation.

## When to use it

Use it to plan a test of a Pearson correlation: the number of pairs needed so that a population correlation of the assumed size is detected with the chosen probability.

## Assumptions

- The pair is about bivariate normal, so Fisher's z transform applies with variance 1/(n-3).
- The correlation entered is the assumed population value rho, strictly between -1 and 1.
- Power uses the normal distribution on the z scale.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Target power | `target_power` | number, 0.01 to 0.999 | `0.8` |
| Sample size | `sample_size` | whole number, 1 to 10000000 | `30` |
| Correlation | `correlation` | number, -0.9999 to 0.9999 | `0.3` |

## Output

- `power`: one row with rho, its Fisher transform zeta, the supplied N, achieved power, required N, the critical value, and |zeta| sqrt(N-3) as noncentrality.
- The supplied N must be at least 4; the required N is always reported when rho is not zero.

## References

- Cohen, J. (1988). Statistical power analysis for the behavioral sciences (2nd ed.). Hillsdale, NJ: Lawrence Erlbaum. Used for: The effect sizes d, f, and f squared and sample-size tables.
- Faul, F., Erdfelder, E., Buchner, A., & Lang, A.-G. (2009). Statistical power analyses using G\*Power 3.1: Tests for correlation and regression analyses. Behavior Research Methods, 41(4), 1149-1160. <https://doi.org/10.3758/BRM.41.4.1149> Used for: Correlation and regression power.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 (normal): rho = 0.3 requires n = 85 (continuous 84.928); power at n = 85 is 0.800346.
