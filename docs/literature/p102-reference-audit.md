# P-102 audit: evidence tiers for C-109 to C-116

Audit of the 18 `general.*` P1 method IDs completed in C-109 to
C-116, performed 2026-12-31.

## Tier inventory

- T2 `published` (13 IDs), each against printed/manual values
  documented in its family spec: `general.reliability.cronbach_alpha`
  and `general.reliability.mcdonald_omega` (MBESS on the R
  `attitude` data), `general.dimred.pca` (R `prcomp` on
  USArrests), `general.cluster.kmeans` (R `kmeans` on scaled
  USArrests, seed documented in `cluster.md`),
  `general.cluster.hierarchical` (hand-computed six-point Ward
  example), `general.discriminant.lda` (MASS `lda` on iris),
  `general.reg.ols` and `general.reg.logit_binary` (R `lm`/`glm`
  on mtcars), `general.glm.poisson` and `general.glm.negbin`
  (R `glm`/`glm.nb` on InsectSprays), `general.mixed.lmm`
  (lme4 on sleepstudy), `general.survival.kaplan_meier`
  (Therneau vignette, ovarian data) and `general.survival.cox`
  (R `coxph` on NCCTG lung).
- T3 `reference_impl` (4 IDs): `general.reg.influence_diagnostics`
  (statsmodels OLSInfluence compared case by case),
  `general.reg.multicollinearity_diagnostics` (auxiliary
  regressions and Belsley condition indices recomputed),
  `general.reg.logit_multinomial` (statsmodels MNLogit on a
  recorded fixture) and `general.reg.ordinal` (independent
  Newton fit on a recorded fixture).
- T4 `property_only` (1 ID): `general.dimred.efa` (rotation
  invariance and simple-structure recovery properties, fixtures
  in `dimred.md`); no reference values are claimed, which the
  catalog states openly.

## Independent recomputation

Eight IDs were recomputed with established external libraries
from the data embedded in the crate tests; their catalog source
strings now record the cross-check:

- `general.reg.ols` — statsmodels 0.15.0 OLS on mtcars
  (mpg ~ wt + hp): coefficients, standard errors, R-squared
  and sigma agree with the R `lm` anchors to 1e-8.
- `general.reg.logit_binary` — statsmodels Logit
  (am ~ disp + hp): coefficients, standard errors and
  log-likelihood agree to 1e-8.
- `general.glm.poisson` — statsmodels GLM (Poisson) on
  InsectSprays: coefficients and log-likelihood agree to
  1e-9, deviance 98.329 reproduced.
- `general.reliability.cronbach_alpha` — pingouin 0.7.0 on
  the attitude items: alpha 0.8431427696 vs MBESS printed
  0.8431428; interval consistent at printed precision.
- `general.dimred.pca` — numpy eigendecomposition of the
  USArrests correlation and covariance matrices: standard
  deviations and proportions match the R `prcomp` printed
  values at printed precision.
- `general.discriminant.lda` — group means recomputed with
  numpy from the embedded iris data match the MASS printed
  means (e.g. setosa 5.006, 3.428, 1.462, 0.246).
- `general.survival.kaplan_meier` — lifelines 0.30.3 on the
  ovarian data: first-event survival of group 1 is 0.909091,
  matching the vignette anchor.
- `general.survival.cox` — lifelines CoxPHFitter (Efron)
  on NCCTG lung with sex only: coefficient -0.5310220 vs
  anchor -0.5310235 (difference 1.6e-6, optimizer tolerance).

No failure arose, so no `reference-failure` issue was filed.
Harness-run reference data (qa/reference-data) still awaits
G3 (P-011/P-012); METHODS-READINESS keeps `belum` for all 18
IDs accordingly, noting the cross-checks where performed.
