# P-103 audit: evidence tiers for C-117 to C-118

Audit of the 3 `general.*` P1 method IDs completed in C-117 and
C-118, performed 2026-12-31. All three claim T2 `published`
against printed values:

- `general.diag.roc_auc` — pROC on the aSAH data (outcome Poor
  against Good, predictor s100b): AUC 0.7314 with DeLong 95%
  interval 0.6301 to 0.8326 as printed.
- `general.diag.confusion_metrics` — R caret
  `confusionMatrix` documented example (231 TP, 27 FN, 32 FP,
  54 TN) as printed.
- `general.missing.pattern_analysis` — R naniar
  `miss_var_summary` on the airquality data (153 cases) as
  printed: Ozone 37 missing, Solar.R 7, 44 missing cells in
  total, both missing together in 2 cases.

## Independent recomputation

All three IDs were recomputed from the data embedded in the
crate tests; their catalog source strings now record the
cross-check:

- `general.diag.roc_auc` — scikit-learn 1.9.1 `roc_auc_score`
  on the embedded aSAH subset (41 cases, 72 controls): AUC
  0.7313685636856367 reproduced to 1e-16; an independent
  Sun-Xu DeLong implementation gives SE 0.05165929207 and the
  interval [0.6301182118, 0.8326189156]; Youden point 0.22
  with sensitivity 0.6341463415 reproduced.
- `general.diag.confusion_metrics` — scikit-learn 1.9.1
  metrics from the caret counts: sensitivity, specificity,
  F1 and MCC agree to 1e-12; accuracy, kappa, balanced
  accuracy and NPV agree at printed precision.
- `general.missing.pattern_analysis` — numpy `isnan` counts
  on the embedded airquality columns: per-variable missing
  [37, 7, 0, 0, 0, 0], 111 complete cases, and pattern
  frequencies 111/35/5/2 reproduced exactly.

No failure arose, so no `reference-failure` issue was filed.
Harness-run reference data (qa/reference-data) still awaits
G3 (P-011/P-012); METHODS-READINESS keeps `belum` for all
three IDs accordingly, noting the cross-checks.
