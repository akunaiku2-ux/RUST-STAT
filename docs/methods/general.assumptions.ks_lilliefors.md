# Kolmogorov-Smirnov test of normality with Lilliefors correction

Method ID: `general.assumptions.ks_lilliefors`. Profiles: `neutral`, `spss`, `stata`.

Compares the distribution of the data with a normal distribution whose mean and standard deviation are estimated from the same data, with Q-Q plots.

## When to use it

Use it to compare the distribution of a sample with a normal distribution when the mean and the standard deviation are
not known beforehand, or to reproduce the SPSS table "Tests of Normality". The Shapiro-Wilk test usually has more power;
this test also works for more than 5,000 cases. The Q-Q plot shows where the data depart.

Do not use it as a gate that decides which test comes next (Rochon et al. 2012).

## Assumptions

- The cases are independent and the variable is continuous. Ties enlarge the distance.
- The mean and the standard deviation come from the same data. Tables of the ordinary Kolmogorov-Smirnov test are wrong
  in that case; this test accounts for it.
- Case weights are frequencies.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Factors | `factors` | 1 or more, optional | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Include all cases besides the factors | `total` | `true` or `false` | `false` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise`; `listwise` under `spss` |
| Charts | `charts` | `true` or `false` | `true` |
| Monte Carlo simulations (0 = none) (advanced) | `simulations` | whole number, 0 to 1000000 | `0` |

## Output

- `tests`: number of cases, mean, standard deviation, the largest distance `D` between the two distributions, and `p`.
- `p` is an approximation. Up to .10 it is that of Dallal and Wilkinson (1986), as in other software. Above, it is that of
  Abdi and Molin (2007), good to about two decimals. SPSS prints `.200*` as a lower bound where this table shows an
  estimate. Above .90 no number is given. The approximation needs five cases.
- `monte_carlo_p` with its standard error, if simulations are asked for: the share of random normal samples of the same
  size with a distance at least as large, `(reached + 1) / (simulations + 1)`. The same seed gives the same numbers.
- The Q-Q plots are left out for more than 12 groups.

## References

- Lilliefors, H. W. (1967). On the Kolmogorov-Smirnov test for normality with mean and variance unknown. Journal of the American Statistical Association, 62(318), 399-402. <https://doi.org/10.1080/01621459.1967.10482916> Used for: Definition of the test with estimated parameters.
- Dallal, G. E., & Wilkinson, L. (1986). An analytic approximation to the distribution of Lilliefors's test statistic for normality. The American Statistician, 40(4), 294-296. <https://doi.org/10.1080/00031305.1986.10475419> Used for: P-values up to .10.
- Abdi, H., & Molin, P. (2007). Lilliefors/Van Soest's test of normality. In N. Salkind (Ed.), Encyclopedia of measurement and statistics. Sage. <https://personal.utdallas.edu/~herve/Abdi-Lillie2007-pretty.pdf> Used for: P-values between .10 and .90. (citation not checked)
- Rochon, J., Gondan, M., & Kieser, M. (2012). To test or not to test: Preliminary assessment of normality when comparing two independent samples. BMC Medical Research Methodology, 12, 81. <https://doi.org/10.1186/1471-2288-12-81> Used for: Why a test of normality is not used to choose the next test.

## Verification

T2, compared with published values.

- Abdi and Molin (2007): worked example and table of critical values
- Values of the R package nortest, from the tests of statsmodels
