# Confusion matrix metrics

Method ID: `general.diag.confusion_metrics`. Profiles: `neutral`, `spss`, `stata`.

Classification metrics from the confusion counts on complete cases: sensitivity, specificity, predictive values, accuracy, balanced accuracy, F1, Matthews correlation and Cohen's kappa.

## When to use it

Use it to score a binary classification against the observed classes. Put the observed class through `outcome` and the classification through `predicted`. The `confusion` table counts true and false positives and negatives, and `metrics` reports sensitivity, specificity, the predictive values, accuracy, balanced accuracy, F1, the Matthews correlation and Cohen's kappa derived from those counts.

## Assumptions

- Only complete cases are used; a case counts when the outcome and the predicted class are present.
- Both variables must have at most two levels in the whole dataset; the second (higher) level of each is the positive class (for `predicted`, the positive prediction).
- The counts are shown even when a group holds cases of one class only, but then every metric is undefined.
- A metric whose denominator is zero is undefined; for example the positive predictive value is undefined when nothing is predicted positive.
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Outcome | `outcome` | 1 | any | any |
| Predicted | `predicted` | 1 | any | any |

## Options

This method has no options.

## Output

- `cases`: complete cases used and cases left out.
- `confusion`: one row per group with the true positive, false positive, true negative and false negative counts.
- `metrics`: one row per group with sensitivity, specificity, the positive and negative predictive values, accuracy, balanced accuracy, F1, Matthews correlation and kappa.

## References

- Hanley, J. A., & McNeil, B. J. (1982). The meaning and use of the area under a receiver operating characteristic (ROC) curve. Radiology, 143, 29-36. <https://doi.org/10.1148/radiology.143.1.7063747> Used for: Definitions of sensitivity, specificity and predictive values for a binary diagnostic classification.

## Verification

T2, compared with published values.

- R caret confusionMatrix on the documented example (231 true positives, 27 false negatives, 32 false positives, 54 true negatives) as printed: sensitivity 0.8953488, specificity 0.6279070, positive predictive value 0.8783270, accuracy 0.8284883721, kappa 0.5335968379 and balanced accuracy 0.7616279; metrics recomputed with scikit-learn 1.9.1 (P-103); see docs/literature/diag.md
