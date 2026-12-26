# Diagnostic accuracy (C-117 specification)

- Status: specification completed 2026-12-26 before implementation (B.3).
- Methods, in A.8 order: `general.diag.roc_auc` (P1),
  `general.diag.confusion_metrics` (P1). The P2 and P3 identifiers of
  the `general.diag.*` family are out of scope for this task.

## Search log (2026-12-26)

| Purpose | Source opened | Verified |
|---|---|---|
| ROC curve and its area | Hanley & McNeil (1982), "The meaning and use of the area under a receiver operating characteristic (ROC) curve", Radiology 143 | sensitivity and specificity as the coordinates of the ROC curve traced by a thresholded score; the area equals the Mann-Whitney probability that a case scores above a control, with ties counting one half |
| Variance of the area | DeLong, DeLong & Clarke-Pearson (1988), "Comparing the areas under two or more correlated receiver operating characteristic curves", Biometrics 44 | the nonparametric (placement-value) variance of the area used here |
| Printed ROC values | R pROC summaries on the aSAH data (outcome Poor against Good, predictor s100b; 41 cases, 72 controls), as reproduced in the pROC documentation examples and independent write-ups | area under the curve 0.7314; DeLong 95% confidence interval 0.6301 to 0.8326 |
| Printed confusion values | R caret `confusionMatrix` documented example (231 true positives, 27 false negatives, 32 false positives, 54 true negatives); the same output is reproduced in the caret manual pages | sensitivity 0.8953488, specificity 0.6279070, positive predictive value 0.8783270, accuracy 0.8284883721, kappa 0.5335968379, balanced accuracy 0.7616279 |
| Citations | `docs/research/methods-bibliography.md` lines 310-311 | Hanley & McNeil (1982) for the ROC curve and its area; DeLong et al. (1988) for the variance of the area |

Prototype computations (Python, independent implementations of the
trapezoidal / Mann-Whitney area, the DeLong placement variance and the
confusion proportions) were used only to check readings of the printed
values above and to obtain full-precision constants for the tests.
They are not evidence for the printed anchors and are not committed.

## Binary outcome convention

Both methods share one convention for a binary variable (the outcome,
and the predicted class in the confusion method):

- The variable is categorical in the framework sense (any storage
  type); its levels in the whole dataset define the classes, with the
  second (higher) level the positive class, as in the binary response
  of `general.reg.logit_binary`. A numeric variable coded 0/1 (or 1/2)
  therefore works, with the larger value positive.
- At least two levels must exist in the whole dataset and at most two
  are allowed (validation). Within one split group, when the complete
  cases hold a single class only, every fit cell of that group is
  undefined: the method needs both classes.
- Complete cases only: a case counts when the outcome, the predictor
  (ROC) or predicted class (confusion) are present (listwise). Case
  weights are not supported; weighted cases make every fit cell of the
  split group undefined (the case counts are still shown). Split
  groups behave as in `general.reg`, and the `cases` table (complete
  cases used, cases left out) comes first in both methods.

## ROC curve and area (`general.diag.roc_auc`)

- Roles: `outcome` (one binary variable) and `predictor` (one numeric
  score; larger values indicate the positive class).
- The `curve` table traces the operating points. A case is predicted
  positive when its score is at least the threshold. Rows are the
  distinct observed scores in descending order, with the sensitivity
  (share of positive-class cases at or above the threshold), the
  specificity (share of negative-class cases below it) and Youden's
  J = sensitivity + specificity - 1.
- The area under the curve is the trapezoidal area of that trace,
  equivalently the Mann-Whitney probability over all case-control
  pairs with ties counting one half. Its standard error is DeLong's:
  with V10 the placement of each positive case against the negatives
  and V01 the placement of each negative case against the positives,
  the variance is var(V10)/n1 + var(V01)/n0 (sample variances; a term
  is 0 when its class has a single case). The interval is the Wald
  interval on the area scale at the `confidence_level` option
  (default 95), clipped to [0, 1]: the interval R pROC prints.
- Summary: the class counts, the area with its standard error and
  interval, and the operating point maximising Youden's J (the
  smallest threshold attaining the maximum, with its sensitivity and
  specificity).
- Tables: `cases`; `curve` (threshold, sensitivity, specificity,
  youden); `summary` (n_positive, n_negative, auc, se, lower, upper,
  best_threshold, best_sensitivity, best_specificity).

## Confusion metrics (`general.diag.confusion_metrics`)

- Roles: `outcome` and `predicted`, both binary variables with the
  positive class as above.
- The `confusion` table holds the four counts per split group: true
  positives, false positives, true negatives, false negatives.
- The `metrics` table holds one row per split group with sensitivity
  TP/(TP+FN), specificity TN/(TN+FP), positive predictive value
  TP/(TP+FP), negative predictive value TN/(TN+FN), accuracy
  (TP+TN)/n, balanced accuracy (sensitivity+specificity)/2, F1
  2TP/(2TP+FP+FN), the Matthews correlation coefficient and Cohen's
  kappa (po - pe)/(1 - pe) with po the accuracy and pe the chance
  agreement from the margins. A metric whose denominator is zero is
  undefined with the reason, cell by cell; balanced accuracy is
  undefined when either ingredient is.
- Tables: `cases`; `confusion` (true_positive, false_positive,
  true_negative, false_negative); `metrics` (sensitivity, specificity,
  positive_predictive_value, negative_predictive_value, accuracy,
  balanced_accuracy, f1, matthews_correlation, kappa).

## Edge cases

- A single class among the complete cases of a split group: every fit
  cell undefined (ROC area, curve points and metrics), counts shown.
- A constant score: one curve row, area 0.5, standard error 0.
- Perfect separation: area 1, standard error 0, interval [1, 1].
- A perfect classification: kappa and MCC are 1; a one-class
  prediction with a single actual class is already covered by the
  single-class rule above.
- Zero complete cases: no curve, confusion or metric rows.
