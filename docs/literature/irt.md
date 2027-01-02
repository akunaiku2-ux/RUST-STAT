# Item response theory (C-215 specification)

- Status: specification completed 2026-12-23 before implementation (B.3).
- Methods, in A.8 order: `general.irt.rasch`, `general.irt.two_pl`,
  `general.irt.graded_response` (all P2).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Marginal ML by EM | Bock and Aitkin (1981), Psychometrika 46, 443-459 (Crossref) | Integrate the item likelihood over a standard normal latent distribution; iterate posterior expectations (E-step) and itemwise maximisation of the expected complete-data log-likelihood (M-step) to convergence |
| Rasch model | Rasch (1960), Probabilistic Models for Some Intelligence and Attainment Tests, Danish Institute for Educational Research, Copenhagen | One difficulty per item; discrimination fixed at 1. Crossref holds no DOI record for the book (only a 1963 review), so the reference is cited without a DOI |
| Graded response model | Samejima (1969), Psychometrika 34, 1-97 (Crossref) | Category probabilities from cumulative curves `C_k(theta) = logistic(a (theta - b_k))`; the probability of category c is `C_c - C_{c+1}` with `C_0 = 1` and `C_K = 0` |
| Quadrature | numpy `hermgauss` (probabilists' Hermite, weights normalised to sum 1) | Nodes and weights rebuilt by the Golub-Welsch algorithm agree to about 1e-15 (max node error 5.3e-15, max weight error 2.5e-16); the repository has no public Gauss-Hermite rule, so the kernel builds one from the symmetric eigenproblem |
| Printed and computed anchors | Independent Python replica of the algorithm below, plus direct marginal-likelihood optimisation with scipy on the binary fixture | Rasch difficulties 0 and 0 with log-likelihood -40.294489929952434, identical to the direct optimum; the symmetric two-parameter optimum a = 1.6868758169483327 (scipy) against the EM value 1.6868213177195972 at the stated tolerance |

Prototype computations (Python/NumPy/SciPy) were used only to fix the algorithm
and its anchors; they are not evidence and are not committed.

## Method

Each method takes an `items` role of numeric variables coded 0, 1, 2, ... and
fits on complete cases, separately in every split group. Persons are rows;
identical response patterns are aggregated with their counts. The latent
ability theta is standard normal. For item i with discrimination `a_i` and
ordered thresholds `b_{i1} < ... < b_{i,K-1}`, the cumulative curves are
`C_k(theta) = logistic(a_i (theta - b_{ik}))`, category probabilities are
differences of consecutive curves, and the Rasch model is the special case
`a_i = 1` with binary items (K = 2, one threshold). Estimation is marginal
maximum likelihood by the Bock-Aitkin EM algorithm:

- Quadrature: 21 Gauss-Hermite nodes and weights for the standard normal,
  from the Golub-Welsch algorithm on the symmetric tridiagonal Jacobi matrix
  with zero diagonal and off-diagonals sqrt(1), sqrt(2), ..., sqrt(20): the
  eigenvalues are the nodes and the squared first components of the
  eigenvectors are the weights.
- E-step: posterior weights of every pattern at every node, and the marginal
  log-likelihood (computed with the usual max-shift for stability).
- M-step (per item): Fisher scoring on the expected complete-data
  log-likelihood. The gradient uses expected counts over category
  probabilities; the Fisher information is the node-total-weighted sum of
  outer products of category-probability derivatives over probabilities. The
  direction solves the information system by Cholesky factorisation, with a
  ridge escalated through 0, 1e-8, 1e-6, 1e-4, 1e-2 times the mean diagonal
  until the factorisation succeeds. Step halving (at most 31 halvings) accepts
  a step when the expected log-likelihood does not fall below its current
  value minus 1e-12, and keeps the discrimination positive. At most 50 steps,
  stopping when the largest accepted step is below 1e-10 in absolute value.
- Initial thresholds come from the marginal cumulative proportions:
  `b_k = -logit(P(X >= k))` with the proportion clamped to [0.001, 0.999];
  discriminations start at 1.
- EM stops when the marginal log-likelihood changes by at most
  `1e-10 (1 + |ll|)`, after at most 500 cycles. Abilities are the posterior
  means (EAP) and posterior standard deviations at the final parameters.

Output tables: `cases` (used, missing); `summary` (persons, items,
log-likelihood, iterations, converged) and `persons` (case, theta, posterior
standard deviation) for all three methods; `items` carries difficulty
(Rasch), discrimination and difficulty (two-parameter), or discrimination and
category count (graded response); `thresholds` (item, threshold number,
value) is graded-response only.

## Fixtures

Binary symmetric fixture: patterns (1,1), (0,0), (1,0), (0,1) with counts
10, 10, 5, 5 (30 persons, 2 items). Rasch: difficulties (0, 0),
log-likelihood -40.294489929952434, converged in 2 cycles; EAP abilities
0.7042799212812334 for (1,1), -0.7042799212812332 for (0,0), 0 for the mixed
patterns, with posterior standard deviations 0.8465648011195873 and
0.8354727524939166. Two-parameter: common discrimination 1.6868213177195972
with difficulties 0 (the direct symmetric marginal optimum is
1.6868758169483327; the EM stop leaves the last 5e-5), log-likelihood
-39.88984046780112.

Graded fixture: simulated with seed 42, 120 persons, three items, true
discriminations (1.0, 1.5, 0.8) and true thresholds (-1, 0.5), (-0.5, 1),
(-1.5, 0); the 27 observed patterns and counts are in `tests/suite/irt.rs`.
Fit: discriminations 0.9274406231322153, 1.9263023225230524,
0.3157581435847618; thresholds (-1.059624676123305, 0.7925816998415226),
(-0.60392800622067, 1.0488632118824395), (-1.9614654722933902,
-0.10541020685432022); log-likelihood -372.75866816690746, converged in 342
cycles. EAP abilities: (0,0,0) -1.1993207164738702 (SD 0.7489996901566427),
(1,1,1) 0.05567617561646941 (SD 0.6426694845408182), (2,2,2)
1.2933495527894028 (SD 0.7336965734164217). The EM path in the discrimination
of the third item is flat, so tests allow 1e-3 absolute slack on graded
parameters and abilities; the log-likelihood, which is flat to second order,
is asserted to a relative 1e-8.

A direct unconstrained marginal-likelihood optimisation of the graded fixture
runs to a degenerate solution (one discrimination above 5, log-likelihood
-372.197537054328); the EM algorithm with its Fisher-scoring M-steps is the
specified estimator and its fixed point is the anchor, not that degenerate
optimum.

## Edge cases

- Validation errors: no items; an item repeated; a non-numeric item variable.
- Undefined (with reason): weighted cases; no complete cases; a response
  that is not a non-negative integer code; a binary response outside {0, 1}
  (for `rasch` and `two_pl`); an item with a single distinct response; codes
  that do not start at 0 or skip an intermediate category (the corresponding
  threshold is unidentified); a failed quadrature or a non-finite final
  log-likelihood.

## References

- Rasch, G. (1960). Probabilistic models for some intelligence and attainment
  tests. Copenhagen: Danish Institute for Educational Research.
- Bock, R. D., and Aitkin, M. (1981). Marginal maximum likelihood estimation
  of item parameters: Application of an EM algorithm. Psychometrika, 46,
  443-459. <https://doi.org/10.1007/BF02293801>
- Samejima, F. (1969). Estimation of latent ability using a response pattern
  of graded scores. Psychometrika, 34, 1-97.
  <https://doi.org/10.1007/BF03372160>
