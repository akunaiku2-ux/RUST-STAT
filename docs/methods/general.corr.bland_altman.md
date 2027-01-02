# Bland–Altman agreement

Method ID: `general.corr.bland_altman`. Profiles: `neutral`, `spss`, `stata`.

Agreement of two measurement methods: mean bias, standard deviation of the differences, 95% limits of agreement with their intervals, and the regression of differences on means.

## When to use it

Use it to assess agreement between two measurement methods on the same subjects: the mean bias, the limits within which most differences fall, and whether the difference grows with the magnitude of the measurement (proportional bias). The difference is the second variable minus the first.

## Assumptions

- The differences are approximately normally distributed for the limits of agreement and their intervals, and independent between subjects; repeated measures on the same subject are out of scope.
- The limits, bias plus/minus 1.96 standard deviations of the differences, describe where 95% of future differences fall only under that normality.
- Pairs follow the missing-values option; case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| First variable | `first` | 1 or more | any | number, whole number, true or false |
| Second variable | `second` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `cases`: the pair, complete cases and missing cases.
- `statistics`: mean and standard deviation of both variables on the used cases.
- `agreement`: the bias, the standard deviation of the differences, and both limits of agreement, each with its interval at the chosen level (Student t critical values; the limit standard error is root(3) times the standard deviation over root(n)).
- `trend`: the OLS regression of the differences on the pair means: slope, its standard error, t, degrees of freedom and p-value. A slope far from zero signals proportional bias.
- With the charts option on, a Bland-Altman plot (differences against pair means, with lines at the bias and both limits) is drawn for at most 12 pairs.

## References

- Bland, J. M., & Altman, D. G. (1986). Statistical methods for assessing agreement between two methods of clinical measurement. The Lancet, 327(8476), 307-310. <https://doi.org/10.1016/s0140-6736(86)90837-8> Used for: Bias, limits of agreement, and the regression of differences on means.
- Bland, J. M., & Altman, D. G. (1999). Measuring agreement in method comparison studies. Statistical Methods in Medical Research, 8(2), 135-160. <https://doi.org/10.1191/096228099673819272> Used for: The standard error of a limit of agreement, root(3) times the standard deviation over root(n).

## Verification

T2, compared with published values.

- Bias, limits of agreement and their intervals recomputed with SciPy 1.17.1 (Student t critical values); proportional-bias slope from the OLS fit of differences on means
