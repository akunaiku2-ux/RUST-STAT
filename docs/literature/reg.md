# Regression models (C-113 specification)

- Status: specification completed 2026-12-26 before implementation (B.3).
- Methods, in A.8 order: `general.reg.ols`, `general.reg.logit_binary`,
  `general.reg.logit_multinomial`, `general.reg.ordinal`,
  `general.reg.influence_diagnostics`,
  `general.reg.multicollinearity_diagnostics` (all P1).

## Search log (2026-12-26)

| Purpose | Source opened | Verified |
|---|---|---|
| OLS definition and outputs | R manual `lm` | QR least squares; coefficients, residuals, fitted values, rank and residual degrees of freedom; an implied intercept unless removed. Aliased columns are dropped (coefficient `NA` in R) |
| Printed OLS values | R `lm(mpg ~ wt + hp, mtcars)` as reproduced in two independent tutorials | intercept 37.22727012 (SE 1.59878754), wt -3.87783074 (0.63273349), hp -0.03177295 (0.00902971); residual standard error 2.593 on 29 df; R-squared 0.8268, adjusted 0.8148; F 69.21 on 2 and 29 df, p 9.109e-12. Both reproductions agree |
| Binary logit definition | R manual `glm` (binomial family, logit link) | iteratively reweighted least squares; a factor response models the probability of the last level; fitted probabilities numerically 0 or 1 signal separation |
| Printed binary-logit values | R `glm(am ~ disp + hp, mtcars, family = binomial)` as printed by Statology | intercept 1.40342 (SE 1.36757), disp -0.09518 (0.04800), hp 0.12170 (0.06777); null deviance 43.230 on 31 df, residual deviance 16.713 on 29 df, AIC 22.713 |
| Multinomial logit definition | R manual `multinom` (nnet) | log-linear model with coefficients zero (reference) for the first class; deviance is minus twice the log-likelihood |
| Ordinal logit definition | R manual `polr` (MASS) | cumulative link model `logit P(Y <= k \| x) = zeta_k - eta`, eta without intercept; thresholds zeta increasing; note other software may use the opposite sign for eta |
| Influence diagnostics | R manual `influence.measures` | hat values, standardized and externally Studentized residuals, Cook's distance with `sd = sqrt(deviance/df.residual)` for linear models; references Belsley, Kuh & Welsch (1980) and Cook & Weisberg (1982) |
| Citations | `methods-bibliography.md` (C-113 to C-118 section) | Nelder & Wedderburn (1972) for the GLM frame, Albert & Anderson (1984) for separation in logistic models, McCullagh (1980) for ordinal models, Cook (1977) for influence |

Prototype computations (Python/statsmodels, a second implementation using
different algorithms) were used only to check readings of printed values and
to derive fixtures for the multinomial, ordinal, influence and collinearity
methods; they are not evidence for the printed anchors above and are not
committed.

## Shared conventions

- One `response` variable and one or more numeric `predictors` through the
  roles of those names; a repeated predictor, or the response among the
  predictors, is a validation error. `multicollinearity_diagnostics` takes
  only `predictors`.
- Complete cases only (response and every predictor present), numbered in
  dataset order. Case weights are not supported (a set whose weights are not
  all 1 reports a reason in every fit cell).
- Split groups give one analysis per group.
- Where an intercept is offered (option `intercept`, default true) it is the
  first term. Multinomial and ordinal models have no intercept term: class
  intercepts and thresholds absorb it.
- Categorical responses use the categories present among the complete cases,
  in ascending order of the whole dataset. Binary logit models the last
  category; multinomial logit takes the first present category as reference;
  ordinal logit orders the present categories as recorded.

## Ordinary least squares

Coefficients from the QR least-squares solution; aliased columns (rank
deficiency) get undefined coefficient cells. With residual degrees of
freedom `df = n - rank`, sigma^2 = RSS/df, standard errors from
sigma^2 (X'X)^-1 over the kept columns, t and two-sided p on `df` degrees of
freedom, and Wald intervals at the confidence level. R-squared is centred
when an intercept is fitted and uncentred otherwise; the F statistic compares
against the intercept-only (or zero) model.

Tables: `cases` (used, missing); `coefficients` (term, estimate, standard
error, t, p, interval); `summary` (n, rank, residual df, RSS, sigma,
R-squared, adjusted R-squared, F and its p-value); `residuals` (case, fitted,
residual).

## Binary logistic regression

Maximum likelihood by Newton-Raphson on the logit log-likelihood with step
halving (the IRLS system of `glm`); standard errors from the inverse observed
information at the optimum, z and two-sided normal p-values. Non-convergence
or a singular information matrix (including separation) leaves every fit cell
undefined with its reason.

Tables: `cases`; `coefficients` (term, estimate, standard error, z, p,
interval, odds ratio); `summary` (n, events, parameters, log-likelihood,
null log-likelihood, McFadden R-squared, AIC); `fitted` (case, actual,
predicted probability of the last category, predicted category at 0.5).

## Multinomial logistic regression

Maximum likelihood for the reference-category logits by Newton-Raphson with
step halving; block information matrix over the (K-1) logit coefficient
vectors. Tables: `cases`; `coefficients` (category, term, estimate, standard
error, z, p, interval); `summary` (n, categories, parameters,
log-likelihood, null log-likelihood, McFadden R-squared, AIC);
`probabilities` (case, actual, one probability column per category).

## Ordinal logistic regression (proportional odds)

Cumulative logit `logit P(Y <= j | x) = theta_j - x'b` with increasing
thresholds, fitted by Newton-Raphson with step halving (steps that break the
threshold order are halved). Tables: `cases`; `coefficients` (term, estimate,
standard error, z, p, interval) for the predictors; `thresholds` (boundary,
estimate, standard error); `summary` (as multinomial); `assignments` (case,
actual, predicted category by largest fitted probability).

## Influence diagnostics

From the OLS fit: leverage h_i from (X'X)^-1, internally standardized
residuals are not reported; the Studentized residual is the externally
Studentized one, `e_i / (s_(i) sqrt(1 - h_i))` with
`s_(i)^2 = (df * s^2 - e_i^2 / (1 - h_i)) / (df - 1)`, and Cook's distance
`D_i = (r_i^2 / rank) * (h_i / (1 - h_i))` with r_i the internally
standardized residual. Cells are undefined when the needed degrees of
freedom or `1 - h_i` vanish.

Tables: `cases`; `summary` (n, rank, residual df, sigma); `diagnostics`
(case, fitted, residual, leverage, Studentized residual, Cook's distance).

## Multicollinearity diagnostics

For each predictor, the variance inflation factor from the auxiliary
regression of that predictor on the others (with intercept):
VIF = 1 / (1 - R^2), tolerance = 1 - R^2. Condition indices and variance
decomposition proportions follow Belsley, Kuh & Welsch (1980): predictors are
centred and scaled to unit length, the eigenvalues of their cross-product
matrix give condition indices `sqrt(lambda_max / lambda_j)`, and the
proportions split each eigenvector component's contribution.

Tables: `cases`; `vif` (variable, VIF, tolerance, auxiliary R-squared);
`condition` (component, eigenvalue, condition index, one variance-proportion
column per predictor).

## Edge cases

- Validation errors: missing, repeated or multiple response; no predictor; a
  repeated predictor; the response among the predictors; fewer than two
  response categories overall for the categorical-response methods (the
  binary logit also rejects more than two).
- Undefined (with reason): weighted cases; no complete cases; too few
  present response categories (binary/multinomial/ordinal); no residual
  degrees of freedom (standard errors and tests); a singular information
  matrix or non-convergence (logistic fits, including separation); a constant
  predictor in the collinearity diagnostics.

## References

- Albert, A., & Anderson, J. A. (1984). On the existence of maximum
  likelihood estimates in logistic regression models. Biometrika, 71, 1-10.
- Belsley, D. A., Kuh, E., & Welsch, R. E. (1980). Regression Diagnostics:
  Identifying Influential Data and Sources of Collinearity. Wiley.
- Cook, R. D. (1977). Detection of influential observation in linear
  regression. Technometrics, 19, 15-18.
- McCullagh, P. (1980). Regression models for ordinal data. Journal of the
  Royal Statistical Society B, 42, 109-127.
- Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models.
  Journal of the Royal Statistical Society A, 135, 370-384.
