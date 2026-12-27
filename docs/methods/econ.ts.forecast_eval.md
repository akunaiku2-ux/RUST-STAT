# Diebold-Mariano forecast evaluation

Method ID: `econ.ts.forecast_eval`. Profiles: `neutral`, `spss`, `stata`.

Measures the accuracy of each forecast (MSE, RMSE, MAE, bias, mean absolute percentage error) and compares the first forecast with each subsequent one by the Diebold-Mariano test with Newey-West standard errors and an optional HLN correction.

## When to use it

Use it to score competing forecasts of the `response` and to test whether one forecast is significantly more accurate than another. The `variables` slot holds at least two forecasts aligned row by row with the actuals. The `accuracy` table reports MSE, RMSE, MAE, bias (the mean of actual minus forecast) and MAPE for every forecast. The `dm_test` table compares the first forecast with each subsequent one by the Diebold-Mariano test under the loss `criterion` (`mse` by default, or `mae`, `mape`, or `poly` with |error|^`power`): the mean loss differential divided by its Newey-West (Bartlett) standard error. `harvey_adj` applies the Harvey-Leybourne-Newey small-sample rescaling and uses the t distribution; `lags` sets the Newey-West lag count (0, the default, selects max(h - 1, ceil(T^(1/3))) at forecast horizon `horizon`).

## Assumptions

- The tests are two-sided throughout and compare the first forecast (forecast A) against each later one (forecast B) in turn; a significant statistic with the reported sign says forecast A has the larger mean loss when the statistic is positive.
- MAPE is undefined (reported empty) when any actual value is zero, and the mape criterion should not be used then.
- The forecasts must be supplied already aligned: no lagging or re-estimation happens here, and the sample is the rows complete in the actuals and in every forecast.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Actual | `response` | 1 | any | number, whole number, true or false |
| Forecasts | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Loss criterion | `criterion` | `mse`, `mae`, `mape`, `poly` | `mse` |
| Power | `power` | number, at least 0 | `2.0` |
| Horizon | `horizon` | whole number, at least 1 | `1` |
| NW lags | `lags` | whole number, at least 0 | `0` |
| HLN correction | `harvey_adj` | `true` or `false` | `false` |

## Output

- `accuracy`: one row per forecast with mse, rmse, mae, bias and mape.
- `dm_test`: one row per comparison with the criterion, the DM statistic, its p-value, the Newey-West lag count and the number of observations.

## References

- Diebold, F. X., & Mariano, R. S. (1995). Comparing predictive accuracy. Journal of Business & Economic Statistics, 13, 134-144. <https://doi.org/10.1198/073500195000000001> Used for: The DM test of predictive accuracy.
- Harvey, D., Leybourne, S., & Newey, W. (1997). Testing the equality of prediction mean squared errors. International Journal of Forecasting, 13, 281-291. <https://doi.org/10.1016/S0169-2070(96)00782-1> Used for: The HLN small-sample correction of the DM test.

## Verification

T2, compared with published values.

- statsmodels diebold\_mariano\_test on diff-log realcons (n=202), fa = naive lag with fa\[0\]=0, fb = mean forecast: mse plain stat 3.0889492693970673 p 0.002008657349727996 lags 6; mse HLN stat 3.081293869103605 p 0.0023498210920925838; mae plain 3.5647876295558256; see docs/literature/econ-ts.md
