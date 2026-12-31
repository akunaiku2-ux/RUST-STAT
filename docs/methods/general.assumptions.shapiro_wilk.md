# Shapiro-Wilk test of normality

Method ID: `general.assumptions.shapiro_wilk`. Profiles: `neutral`, `spss`, `stata`.

Tests whether data come from a normal distribution, for all cases or within groups, with Q-Q plots.

## When to use it

Use it to see whether a sample could come from a normal distribution, for example residuals or the values within each
group. It has more power than most other tests of normality, also in small samples. Read it together with the Q-Q
plot, which shows where and how the data depart. For more than 5,000 cases use the plot alone.

Do not use it as a gate that decides which test comes next. In small samples it misses departures that matter, in large
ones it reports departures that do not, and the error rate of the second test changes (Rochon et al. 2012).

## Assumptions

- The cases are independent.
- The variable is continuous. Rounded values and other ties lower W.
- Case weights are frequencies and must be whole numbers.
- For a regression or an analysis of variance, test the residuals or each group on its own, not the outcome as a whole.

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
| Equal values (advanced) | `ties` | `ignored`, `averaged` | `ignored`; `averaged` under `stata` |

## Output

- `tests`: number of cases, `W`, `V`, `z` and `p` for each variable and group. `W` is close to 1 for normal data.
  `V` is `1 - W` divided by its median for normal data, as in Stata; around 1 is unremarkable.
- For three cases `p` is exact, and `V` and `z` do not exist.
- With `ties` set to `averaged`, the default under `stata`, equal values share the score of their mean rank. That can
  change the p-value much, and the result can differ when all values change their sign. The rule reproduces printed
  Stata output; Stata does not document it in detail.
- The Q-Q plots show the values against normal scores and the line of the fitted normal distribution. They are left out
  for more than 12 groups.

## References

- Shapiro, S. S., & Wilk, M. B. (1965). An analysis of variance test for normality (complete samples). Biometrika, 52(3-4), 591-611. <https://doi.org/10.1093/biomet/52.3-4.591> Used for: Definition of the statistic W.
- Royston, P. (1995). Remark AS R94: A remark on algorithm AS 181: The W-test for normality. Applied Statistics, 44(4), 547-551. <https://doi.org/10.2307/2986146> Used for: Weights and p-value for 3 to 5,000 cases.
- Rochon, J., Gondan, M., & Kieser, M. (2012). To test or not to test: Preliminary assessment of normality when comparing two independent samples. BMC Medical Research Methodology, 12, 81. <https://doi.org/10.1186/1471-2288-12-81> Used for: Why a test of normality is not used to choose the next test.

## Verification

T2, compared with published values.

- Example of Shapiro and Wilk (1965) and values of R, from the tests of SciPy; recomputed with SciPy 1.17.1 (P-101)
- Stata swilk output for the auto data (Cox 2007): W, V, z and p with ties
