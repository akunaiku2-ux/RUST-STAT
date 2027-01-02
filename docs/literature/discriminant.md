# Linear discriminant analysis (C-112 specification)

- Status: specification completed 2026-12-25 before implementation (B.3).
- Methods, in A.8 order: `general.discriminant.lda` (P1; QDA is P2).

## Search log (2026-12-25)

| Purpose | Source opened | Verified |
|---|---|---|
| LDA definition and outputs | R manual `lda` (MASS) | pooled within-group covariance ("moment" estimators by default); `prior` defaults to class proportions and also weights the between-group matrix, so it rotates the discriminants; components `prior`, `means`, `scaling` (normalised so the within-group covariance of the linear discriminants is spherical/identity), `svd` (square roots of the canonical eigenvalues, i.e. ratios of between- to within-group standard deviations) |
| Printed values | MASS `lda(Species ~ ., data = iris)` as reproduced in two independent write-ups (HakyImLab lab note; Datanovia discriminant lesson for the scaled variant) | group means to 3 decimals for all three species; coefficients Sepal.Length 0.8293776/0.02410215, Sepal.Width 1.5344731/2.16452123, Petal.Length -2.2012117/-0.93192121, Petal.Width -2.8104603/2.83918785 (LD1/LD2); proportion of trace 0.9912/0.0088; first scores (8.061800, 0.3004206) and (8.132309, 0.5144625) for observations 1 and 5 up to the arbitrary per-axis signs. The two reproductions agree digit for digit on the unscaled fit |
| Data | R `iris` via Rdatasets CSV; cross-checked against UCI `iris.data` | the two sources differ in row 38 Petal.Length (1.4 in R/Rdatasets, 1.5 in UCI). With the Rdatasets value the group means reproduce the printed means exactly and the discriminant coefficients reproduce the printed scaling to 5e-8 under the normalisation below, which settles that cell |
| Citations | `methods-bibliography.md` (C-109 to C-112 section) | Fisher (1936) |

Prototype computations (Python/NumPy) were used only to check readings of printed
values and the normalisation; they are not evidence and are not committed.

## Method

Cases with a grouping and every predictor present (listwise) form the training
set. Let G be the number of groups with at least one case, N the number of
cases, p the number of predictors, mu_g the group means, and pi_g the priors
(option `priors`: `proportional`, the default, pi_g = n_g/N; or `equal`,
pi_g = 1/G).

- Pooled within-group covariance S_W with divisor N - G.
- Prior-weighted between-group matrix B = sum_g pi_g (mu_g - mu)(mu_g - mu)',
  mu = sum_g pi_g mu_g.
- With the Cholesky factor S_W = L L', the canonical roots are the eigenvalues
  of the symmetric matrix L^{-1} B L^{-T}, in decreasing order; at most
  min(G - 1, p) are reported. Discriminant coefficients a_j = L^{-T} u_j are
  normalised so a_j' S_W a_j = 1 (within-group variance of the scores is 1),
  and signed so the largest-absolute coefficient of each discriminant is
  positive.
- Classification: a case goes to the group maximising
  -0.5 (x - mu_g)' S_W^{-1} (x - mu_g) + log pi_g (ties to the lowest group).

These are the MASS "moment" estimators: on `iris` they reproduce the printed
means, scaling (to 5e-8, up to the documented sign convention), proportions of
trace (0.9912/0.0088), and first scores.

Output tables: `cases` (used, missing); `means` (group, n, prior, one mean
column per predictor); `roots` (discriminant, eigenvalue, proportion,
cumulative proportion); `coefficients` (one row per predictor, one column per
discriminant); `confusion` (actual group rows by predicted group columns);
`summary` (correct count and accuracy); `assignments` (case, actual group,
predicted group).

## Edge cases

- Validation errors: no grouping variable or more than one; fewer than one
  predictor; a predictor repeated or equal to the grouping variable; the
  grouping variable with fewer than two categories.
- Undefined (with reason): weighted cases; no complete cases; fewer than two
  groups with cases; N - G below 1 (every group a singleton); a singular
  pooled within-group covariance (for example collinear predictors or a
  predictor constant within every group).

## P2 addition (C-214): quadratic discriminant analysis

`general.discriminant.qda` follows the LDA specification — same roles
(`variables`, `grouping`), the same `priors` option (`proportional` default,
`equal`), complete cases, and resubstitution classification — with one
covariance matrix per group instead of the pooled matrix. Each group g gets
its mean `mu_g` and its covariance `S_g` with divisor `n_g - 1` (the usual
sample covariance, as in MASS `qda` and scikit-learn's
`QuadraticDiscriminantAnalysis`). A case is assigned to the group maximising
the Gaussian score

`-0.5 (log det S_g + (x - mu_g)' S_g^-1 (x - mu_g)) + log pi_g`,

with ties to the lowest group. The log-determinant and the quadratic form
come from the Cholesky factor of `S_g`. Output tables: `cases`; `means`
(group, n, prior, one mean column per predictor); `covariances` (group, row
variable, column variable, covariance — one row per group and variable
pair); `confusion`; `summary`; `assignments` — the LDA tables minus the
canonical roots and discriminant coefficients, which the quadratic rule does
not produce.

Fixtures: the squares (0,0), (2,0), (0,2), (2,2) and (8,-2), (12,-2), (8,2),
(12,2) give means (1,1) and (10,0), covariances diag(4/3) and diag(16/3)
with zero off-diagonals, and perfect resubstitution — exactly the
covariances (divisor 3) and predictions scikit-learn's
`QuadraticDiscriminantAnalysis` computes for the same points. On `iris` the
resubstitution confusion is [[50,0,0],[0,48,2],[0,1,49]] (147 of 150
correct, accuracy 0.98), again matching scikit-learn on the same data; the
group means are the printed MASS values of the LDA section.

### Edge cases (P2)

- Validation errors are those of LDA (roles, priors choice, grouping levels).
- Undefined (with reason): weighted cases; no complete cases; fewer than two
  groups with cases; a group with fewer than two cases (its covariance has no
  divisor); a singular group covariance matrix, for example collinear
  predictors within one group. Note a group can have a singular covariance
  while the pooled matrix of LDA is still invertible, and vice versa.

## References (P2 addition)

- Friedman, J. H. (1989). Regularized discriminant analysis. Journal of the
  American Statistical Association, 84, 165-175.

## References

- Fisher, R. A. (1936). The use of multiple measurements in taxonomic problems.
  Annals of Eugenics, 7, 179-188.
