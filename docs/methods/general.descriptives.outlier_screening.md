# Outlier screening

Method ID: `general.descriptives.outlier_screening`. Profiles: `neutral`, `spss`, `stata`.

Flags outlying cases of numeric variables: quartiles, fences at the chosen multiples of the interquartile range, and the cases beyond them with their modified z-scores.

## When to use it

Use it to name the cases beyond the fences of a variable, for example before deciding whether they are recording errors or genuine extremes. Explore shows the same idea as a box plot with Tukey hinges; this method uses quartiles and lists the cases.

## Assumptions

- Fences are screening rules, not tests. With many cases some values pass them by chance alone.
- The fences follow the quartile rule of the profile; the box plot of Explore uses Tukey hinges instead, so the two can disagree.
- The modified z-score of a case needs a nonzero MAD; where the MAD is zero the score is left out.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Inner fence multiplier | `fence_multiplier` | number, 0 to 10 | `1.5` |
| Extreme fence multiplier (advanced) | `extreme_multiplier` | number, 0 to 20 | `3.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Percentile rule (advanced) | `quantile_rule` | `type_2`, `type_6`, `type_7`, `type_8` | `type_8`; `type_6` under `spss`; `type_2` under `stata` |

## Output

- `fences`: quartiles, median, interquartile range, the inner and extreme fences, and the counts of outlying and extreme cases.
- `cases`: one row per case beyond the inner fences, with the case number, the value, the modified z-score and whether the case is mild or extreme.

## References

- Frigge, M., Hoaglin, D. C., & Iglewicz, B. (1989). Some implementations of the boxplot. The American Statistician, 43(1), 50-54. <https://doi.org/10.1080/00031305.1989.10475612> Used for: Differences between definitions of quartiles and fences in box plots.
- Iglewicz, B., & Hoaglin, D. C. (1993). How to detect and label outliers. In Understanding robust and exploratory data analysis (pp. 62-87). New York: Wiley. <https://www.itl.nist.gov/div898/handbook/eda/section3/eda35h.htm> Used for: The modified z-score 0.6745 (x - median) / MAD.
- Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical packages. The American Statistician, 50(4), 361-365. <https://doi.org/10.1080/00031305.1996.10473566> Used for: The types of percentiles and the recommendation of type 8.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent Python computation of the type 8 quartiles, fences and modified z-scores on a 13-case twin sample; the type 6 and type 2 fences recomputed the same way
- NIST Handbook 1.3.5.17 for the modified z-score
