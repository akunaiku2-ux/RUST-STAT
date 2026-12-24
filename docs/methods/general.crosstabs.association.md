# Crosstabulation and tests of association

Method ID: `general.crosstabs.association`. Profiles: `neutral`, `spss`, `stata`.

A table of two categorical variables with chi-squared tests, Fisher's exact test and measures of the strength of association.

## When to use it

Use it to see how two categorical variables go together, for example region and preferred product, and to test whether
the pattern could be due to chance. The chi-squared tests suit tables with enough cases in every cell. Fisher's exact
test is always valid for a 2 x 2 table but rejects too rarely; its mid-p version comes closer to the chosen level. For a
larger table with small counts, ask for Monte Carlo simulations.

## Assumptions

- The cases are independent, and each is counted in one cell only. For the same persons measured twice, use a test for
  paired proportions.
- The chi-squared p-values need expected counts of 5 or more in at least 80 percent of the cells, and of 1 or more in
  all of them (Cochran 1954). A warning appears otherwise.
- Fisher's test and the simulation keep both margins fixed. They need whole counts.
- Case weights count as frequencies. For survey weights the tests are not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Rows | `row` | 1 | any | any |
| Columns | `column` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Percentages | `percentages` | `row`, `column`, `total`, `all`, `none` | `row`; `none` under `spss`; `none` under `stata` |
| Expected counts | `expected` | `true` or `false` | `false` |
| Adjusted standardized residuals | `residuals` | `true` or `false` | `false` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Monte Carlo simulations (0 = none) (advanced) | `simulations` | whole number, 0 to 1000000 | `0` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: valid and missing cases. A case without a value for one of the variables is left out.
- `counts`, and on request `row_percentages`, `column_percentages`, `total_percentages`, `expected` and `residuals`. All
  split groups show the same categories, also when a group has no case in one of them.
- `residuals`: `(O - E) / sqrt(E (1 - row share)(1 - column share))`. Values beyond 2 in size point to the cells that
  cause the association.
- `tests`: Pearson's chi-squared and the likelihood ratio; for a 2 x 2 table also the correction of Yates and Fisher's
  test. The two-sided p-value of Fisher adds all tables that are no more probable than the observed one. The one-sided
  p-value is that of the direction in which the table deviates.
- `monte_carlo`: p-values from random tables with the same margins, `(extreme + 1) / (simulations + 1)`. The test of
  Fisher, Freeman and Halton orders the tables by their probability. The same seed gives the same numbers.
- `measures`: phi with its sign (2 x 2 only), V of Cramér with an interval from the noncentral chi-squared
  distribution, the bias-corrected V, and the contingency coefficient. The interval is approximate and can miss in
  sparse tables.
- Empty rows and columns do not count towards the degrees of freedom.
- The bar chart shows the percentages within each row. It is left out for more than 30 rows, 12 columns or 12 groups.

## References

- Cochran, W. G. (1954). Some methods for strengthening the common χ² tests. Biometrics, 10(4), 417-451. <https://doi.org/10.2307/3001616> Used for: The limits of expected counts for the chi-squared test.
- Lydersen, S., Fagerland, M. W., & Laake, P. (2009). Recommended tests for association in 2 × 2 tables. Statistics in Medicine, 28(7), 1159-1175. <https://doi.org/10.1002/sim.3531> Used for: The choice of a test for 2 x 2 tables, including mid-p.
- Bergsma, W. (2013). A bias-correction for Cramér's V and Tschuprow's T. Journal of the Korean Statistical Society, 42(3), 323-328. <https://doi.org/10.1016/j.jkss.2012.10.002> Used for: The bias-corrected Cramér's V.
- Hope, A. C. A. (1968). A simplified Monte Carlo significance test procedure. Journal of the Royal Statistical Society, Series B, 30(3), 582-598. <https://doi.org/10.1111/j.2517-6161.1968.tb00759.x> Used for: The p-value of a Monte Carlo test.
- Smithson, M. (2003). Confidence intervals. Sage. <https://doi.org/10.4135/9781412983761> Used for: The interval of Cramér's V from the noncentral chi-squared distribution.

## Verification

T2, compared with published values.

- NIST e-Handbook 7.4.5: chi-squared test of a 3 x 4 table
- Stata manual, tabulate twoway: chi-squared, likelihood ratio, V and exact test
- SAS FREQ example, high-cholesterol diet: chi-squared and Fisher's exact test
