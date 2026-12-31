# ROC curve and area under the curve

Method ID: `general.diag.roc_auc`. Profiles: `neutral`, `spss`, `stata`.

Receiver operating characteristic curve on complete cases: sensitivity and specificity at every observed score threshold, the area under the curve with its DeLong standard error and interval, and the Youden-optimal operating point.

## When to use it

Use it to judge how well a score separates the two classes of a binary outcome. Put the class through `outcome` and the score whose higher values should point to the positive class through `predictor`. The `curve` table gives sensitivity, specificity and Youden's index at every observed score read as a threshold, and `summary` reports the area under the curve with its DeLong standard error and confidence interval and the Youden-optimal operating point. The `confidence_level` option sets the interval level (default 95).

## Assumptions

- Only complete cases are used; a case counts when the outcome and the predictor are present.
- The outcome must have at most two levels in the whole dataset; the second (higher) level is the positive class. A numeric 0/1 outcome works the same way.
- The predictor must be numeric, and a higher value is taken to point more strongly to the positive class.
- A case is predicted positive when its score is at least the threshold; the curve has one row per distinct observed score, from the highest down.
- The area equals the Mann-Whitney probability that a positive case outscores a negative case, with ties counting one half; its standard error is the DeLong nonparametric estimate, and the interval is the Wald interval at the `confidence_level`, clipped to [0, 1].
- The best operating point is the smallest threshold that attains the largest Youden index (sensitivity + specificity - 1).
- When a split group holds cases of one class only, the sensitivities and specificities of its curve rows and the fitted summary estimates are undefined for that group.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Outcome | `outcome` | 1 | any | any |
| Predictor | `predictor` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases used and cases left out.
- `curve`: one row per distinct score of each group with the threshold, sensitivity, specificity and Youden index.
- `summary`: one row per group with the numbers of positive and negative cases, the area under the curve, its standard error and confidence interval, and the best threshold with its sensitivity and specificity.

## References

- Hanley, J. A., & McNeil, B. J. (1982). The meaning and use of the area under a receiver operating characteristic (ROC) curve. Radiology, 143, 29-36. <https://doi.org/10.1148/radiology.143.1.7063747> Used for: The ROC curve, its area, and printed values on the aSAH data.
- DeLong, E. R., DeLong, D. M., & Clarke-Pearson, D. L. (1988). Comparing the areas under two or more correlated receiver operating characteristic curves: A nonparametric approach. Biometrics, 44, 837-845. <https://doi.org/10.2307/2531595> Used for: The nonparametric DeLong variance of the area under the curve.

## Verification

T2, compared with published values.

- pROC on aSAH (outcome Poor against Good, predictor s100b; 41 cases, 72 controls) as printed: area under the curve 0.7314 with DeLong 95% confidence interval 0.6301 to 0.8326; AUC, DeLong interval and Youden point recomputed with scikit-learn 1.9.1 (P-103); see docs/literature/diag.md
