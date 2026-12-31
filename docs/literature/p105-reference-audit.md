# P-105 audit: evidence tiers for C-125 to C-129

Audit of the 15 `causal.*` P1 method IDs completed in C-125 to
C-129 (causal.did 8, causal.sdid 1, causal.matching 3,
causal.rdd 2, causal.experiment 1), performed 2026-12-31.
All 15 claim T2 `published` on the basis stated in their
catalog source strings: direct numpy/statsmodels
implementations of the documented formulas on synthetic
anchors (seeded, printed in the family specs and asserted in
the crate tests). No catalog entry claims external published
values that were not reproduced.

## Independent recomputation

Four IDs were recomputed from the data embedded in the crate
tests with independent libraries; their catalog source
strings now record the cross-check:

- `causal.experiment.difference_in_means` — numpy Neyman
  estimator on the anchor experiment (n=200): ATE
  0.61769226 and SE 0.15895714 reproduced exactly, including
  arm sizes 93/107 and arm means.
- `causal.matching.aipw` — statsmodels Logit propensity and
  per-arm OLS outcome models on the anchor cross-section
  (n=300): AIPW estimate 1.97062441 and influence-function
  SE 0.12351341 reproduced to 1e-8.
- `causal.did.twfe_classic` — statsmodels dummy-variable
  OLS (unit and time effects, covariate x) on the anchor
  panel (48x6): ATT 1.45433198 and classical SE 0.14844395
  reproduced exactly.
- `causal.rdd.sharp` — rdrobust (triangular kernel, local
  linear, bandwidth 0.5) on the anchor cross-section
  (n=400): conventional point estimate 1.209117 reproduced.
  rdrobust's conventional standard error (0.228441) uses the
  nearest-neighbour variance estimator and differs from the
  engine profile variances (0.22311828 triangular); only the
  point estimate was cross-checked.

`causal.sdid.synthetic_did` rests on the documented SLSQP
twin: no usable established Python implementation of
Arkhangelsky et al.'s estimator was available in the sandbox
(the `synthdid` package on PyPI carries no estimator), so no
external recomputation was run for it; this is recorded
rather than papered over. The remaining 10 IDs rest on their
documented direct twins in the crate tests.

No failure arose, so no `reference-failure` issue was filed.
Harness-run reference data (qa/reference-data) still awaits
G3 (P-011/P-012); METHODS-READINESS keeps `belum` for all 15
IDs accordingly, noting the cross-checks where performed.
