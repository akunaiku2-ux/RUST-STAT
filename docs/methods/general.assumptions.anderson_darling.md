# Anderson-Darling test of normality

Method ID: `general.assumptions.anderson_darling`. Profiles: `neutral`, `spss`, `stata`.

Tests whether data come from a normal distribution with Stephens's adjusted Anderson-Darling statistic A2, for all cases or within groups, with Q-Q plots.

## When to use it

Use it to see whether a sample could come from a normal distribution, for example residuals or the values within each group. The Anderson-Darling statistic weights the tails of the distribution more heavily than Kolmogorov-Smirnov type tests, so it notices departures in the tails — the region that matters most for prediction intervals — earlier. Read it together with the Q-Q plot. Do not use it as a gate that decides which test comes next (Rochon et al. 2012).

## Assumptions

- The cases are independent.
- The variable is continuous. Case weights enter as frequencies in the empirical distribution, grouped by distinct values; fractional weights follow the same grouped formula.
- At least five cases (counting weights) and some variation are needed; smaller or constant samples get a reason instead of a statistic.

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

## Output

- `tests`: the number of cases, the Anderson-Darling statistic `A2`, Stephens's adjusted `A2` (which corrects for estimating the mean and standard deviation from the same data), and its approximate p-value from the Marsaglia-Tsang piecewise approximation.
- Q-Q plots of the values against normal scores, one per variable and group.
- Larger adjusted A2 means a greater departure from normality. At the 5% level the critical value of the adjusted statistic is about 0.752.

## References

- Anderson, T. W., & Darling, D. A. (1952). Asymptotic theory of certain 'goodness of fit' criteria based on stochastic processes. Annals of Mathematical Statistics, 23(2), 193-212. <https://doi.org/10.1214/aoms/1177729437> Used for: Definition of the statistic A2.
- Stephens, M. A. (1974). EDF statistics for goodness of fit and some comparisons. Journal of the American Statistical Association, 69(347), 730-737. <https://doi.org/10.2307/2286009> Used for: The adjusted A2 statistic and its critical values for the normal distribution with estimated parameters.
- Minitab Support. Methods and formulas for the Normality Test: Anderson-Darling statistic and p-value. <https://support.minitab.com/en-us/minitab/help-and-how-to/statistics/basic-statistics/how-to/normality-test/methods-and-formulas/> Used for: The piecewise Marsaglia-Tsang p-value approximation for the adjusted statistic.
- Rochon, J., Gondan, M., & Kieser, M. (2012). To test or not to test: Preliminary assessment of normality when comparing two independent samples. BMC Medical Research Methodology, 12, 81. <https://doi.org/10.1186/1471-2288-12-81> Used for: Why a test of normality is not used to choose the next test.

## Verification

T2, compared with published values.

- A2 recomputed with SciPy 1.17.1 anderson for the normal distribution (P-101); rerun of the systolic sample of the SAS UNIVARIATE example
- Adjusted statistic checked against the critical values of Stephens (1974) and by simulation of its null distribution
