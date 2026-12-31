# `sem.cb`: covariance-based SEM (C-133)

Specification for `sem.cb.cbsem_ml`, `sem.cb.cbsem_mlm` and
`sem.cb.fit_indices_report`. All three methods share one ML engine
built on the sample covariance matrix; MLM adds Satorra-Bentler
scaling and robust standard errors; the fit report adds the 90%
RMSEA interval.

## Model and parameterization

The model comes from `MethodRequest::model`. Only reflective
constructs are estimable: no formatted modes, no higher-order
constructs, no moderations. The first indicator of every construct
is the marker with loading fixed to 1. Free parameters, in order:
8 free loadings (indicators 2..k of each construct), 12 log error
variances, exogenous log-variances and their covariances,
endogenous log-disturbances, and the structural paths. With p
indicators the model-implied covariance is

Sigma(theta) = Lambda (I - B)^-1 Psi (I - B)^-T Lambda^T + diag(psi)

where Psi is diagonal except for the exogenous block. The ML
discrepancy is F = log|Sigma| + tr(S Sigma^-1) - log|S| - p and
the test statistic is (n-1) F with df = p(p+1)/2 - t.

## Estimation and standard errors

BFGS with central-difference gradients (h = 1e-6), Armijo
backtracking, started from loadings 0.8 and error variances 0.36.
Normal-theory standard errors use the central-difference Hessian
(h = 1e-5) of F, scaled by 2/(n-1). Variances are parameterized
in logs, so their standard errors are delta-method transformed
(SE of the variance = variance x SE of the log).

## Satorra-Bentler scaling (MLM)

With vech(Sigma) derivatives Delta, normal-theory Gamma and the
empirical Gamma-hat of vech(x-centered outer products minus
Sigma): A = Delta^T Gamma^-1 Delta, U = Gamma^-1 - Gamma^-1 Delta
A^-1 Delta^T Gamma^-1, c = tr(U Gamma-hat)/df, scaled chi-square
= chi-square / c, robust covariance = (2/(n-1)) A^-1 (Delta^T
Gamma^-1 Gamma-hat Gamma^-1 Delta) A^-1. The baseline independence
model is scaled with its own c_b (analytic Jacobian, Gamma-hat
centered at diag(S)).

## Fit indexes

CFI, TLI, NFI, RFI and IFI against the independence baseline;
RMSEA = sqrt(max(chi2 - df, 0) / (df (n-1))) with a 90% interval
from inverting the noncentral chi-square; SRMR from standardized
residual correlations; GFI/AGFI from the residual quadratic form
tr((Sigma^-1 (S - Sigma))^2) relative to tr((Sigma^-1 S)^2).

## Twin anchors (n=300, seed 777)

Reflective DGP: X1, X2 correlated 0.3; M = 0.5 X1 + 0.3 X2 + e
(sd sqrt(0.6)); Y = 0.4 X1 + 0.5 M + e (sd sqrt(0.5)); loadings
0.9/0.8/0.85, residual sd 0.45. Direct numpy/scipy (BFGS +
Nelder-Mead + BFGS) anchors used by the Rust tests:

- F = 0.1277806543, chi2 = 38.20641564, df = 49, p = 0.86732288.
- Loadings X1 [1, 0.87158015, 0.87724544], X2 [1, 0.86236773,
  0.93074551], M [1, 0.88743153, 0.99006449], Y [1, 0.87612624,
  0.89594058].
- Paths X1-M 0.46786059, X2-M 0.32887041, X1-Y 0.33531181,
  M-Y 0.55554085.
- ML fit: CFI 1.0, TLI 1.00497245, RMSEA 0.0 (90% CI 0 to
  0.02033584), SRMR 0.02636392, GFI 0.97970998, AGFI 0.96770160,
  NFI 0.98722095, RFI 0.98278741, IFI 1.00367033; baseline
  chi2 = 2989.77025665, df = 66.
- MLM: c = 0.98200629, scaled chi2 = 38.90648784, scaled
  p = 0.84868529, baseline c_b = 1.46251839; scaled CFI 1.0, TLI
  1.00687237, NFI 0.98096795.

## References

- Joreskog, K. G. (1969). A general approach to confirmatory
  maximum likelihood factor analysis. Psychometrika, 34, 183.
  <https://doi.org/10.1007/BF02289343>
- Hu, L., & Bentler, P. M. (1999). Cutoff criteria for fit indexes
  in covariance structure analysis. Structural Equation Modeling,
  6, 1. <https://doi.org/10.1080/10705519909540118>
- Chou, C.-P., Bentler, P. M., & Satorra, A. (1991). Scaled test
  statistics and robust standard errors for non-normal data in
  covariance structure analysis: A Monte Carlo study. British
  Journal of Mathematical and Statistical Psychology, 44, 347.
  <https://doi.org/10.1111/j.2044-8317.1991.tb00966.x>
- Satorra, A., & Bentler, P. M. (1994). Corrections to test
  statistics and standard errors in covariance structure analysis.
  In von Eye & Clogg (Eds.), Latent variables analysis: Applications
  for developmental research (pp. 399-419). Sage. (Book chapter;
  no DOI.)

## P-106 audit (independent cross-check)

On 2026-12-31 the ML fit was cross-checked with semopy 2.3.11
(an established independent Python CB-SEM implementation; MLW
objective, SLSQP optimizer) on the same synthetic data:

- Paths: X1-M 0.467762, X2-M 0.328613, X1-Y 0.335738, M-Y
  0.555815 — all within 5e-4 of the anchors above; free loadings
  likewise within 5e-4; standard errors within 2e-3.
- Objective: 0.12778156 vs twin 0.12778065 (semopy stops slightly
  earlier, hence its chi2 38.33447 vs 38.20642 at the same df 49).
- TLI 1.004897 vs 1.004972; RMSEA 0.0 both. semopy's CFI is the
  uncapped variant (1.003635) and its GFI/AGFI use a different
  normalization (its "GFI" equals the NFI value 0.987221), so
  those two indexes were not compared; the engine follows the
  Hu-Bentler definitions in `fit_indices`.

No disagreement beyond optimizer tolerance was found, so no
`reference-failure` issue was raised. The MLM scaling has no
semopy counterpart and remains verified by the direct twin only.
Harness-run reference data (qa/reference-data) still awaits the
G3 infrastructure (P-011/P-012), as recorded in METHODS-READINESS.
