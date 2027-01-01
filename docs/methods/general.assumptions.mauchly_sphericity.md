# Mauchly's test of sphericity for repeated measures

Method ID: `general.assumptions.mauchly_sphericity`. Profiles: `neutral`, `spss`, `stata`.

Tests the sphericity of repeated measures given as one variable per measurement occasion, on complete cases; the Greenhouse-Geisser and Huynh-Feldt epsilons correct the degrees of freedom when sphericity is violated.

## When to use it

Use it for repeated measurements stored as one variable per occasion — the same person measured at three times, say — to learn whether the variances of all differences between occasions are equal (sphericity), which the univariate repeated-measures F test assumes. With two occasions sphericity always holds, so at least three measurement variables are needed. The epsilons, not this p-value, are what repair the F test when sphericity fails.

## Assumptions

- Complete cases only: a case missing any occasion is left out and counted in the missing column.
- The occasions are jointly normal with a common covariance structure; the test is sensitive to that assumption in small samples.
- Weighted data are refused: the covariance and the chi-square transformation are the unweighted ones. More complete cases than occasions are needed, and a singular covariance matrix (for example a constant occasion) leaves the test undefined.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Measurement variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

This method has no options.

## Output

- `tests`: the complete-case count `N`, the number of incomplete cases, Mauchly's `W`, the chi-square statistic with its degrees of freedom and p-value, and the Greenhouse-Geisser and Huynh-Feldt epsilons.
- `W` lies between 0 and 1 and is 1 exactly when the sample contrast covariance is spherical. The epsilons lie between `1/(k-1)` and 1; multiply the F degrees of freedom by one of them to correct the repeated-measures test.

## References

- Mauchly, J. W. (1940). Significance test for sphericity of a normal n-variate distribution. Annals of Mathematical Statistics, 11(2), 204-209. <https://doi.org/10.1214/aoms/1177731915> Used for: The W statistic and its null distribution.
- Box, G. E. P. (1954). Some theorems on quadratic forms applied in the study of analysis of variance problems, I. Effect of inequality of variance in the one-way classification. Annals of Mathematical Statistics, 25(2), 290-302. <https://doi.org/10.1214/aoms/1177728786> Used for: The chi-squared approximation for W and the epsilon correction factor.
- Greenhouse, S. W., & Geisser, S. (1959). On methods in the analysis of profile data. Psychometrika, 24(2), 95-112. <https://doi.org/10.1007/BF02289823> Used for: The Greenhouse-Geisser epsilon.
- Huynh, H., & Feldt, L. S. (1976). Estimation of the Box correction for degrees of freedom from sample data in randomized block and split-plot designs. Journal of Educational Statistics, 1(1), 69-82. <https://doi.org/10.3102/10769986001001069> Used for: The less conservative Huynh-Feldt epsilon.
- Zimmerman, D. W. (2004). A note on preliminary tests of equality of variances. British Journal of Mathematical and Statistical Psychology, 57(1), 173-181. <https://doi.org/10.1348/000711004849222> Used for: Why this test is not used to choose the next test.

## Verification

T3, compared with a second implementation that uses another algorithm.

- The chi-squared transformation, df, p-value and Huynh-Feldt epsilon verified against three published worked examples (Mauchly W = 0.261, 0.312, 0.644)
- W and the Greenhouse-Geisser epsilon recomputed with an independent Python implementation; null distribution checked by simulation (P-101)
