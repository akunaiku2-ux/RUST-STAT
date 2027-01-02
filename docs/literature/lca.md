# Latent class analysis (C-216 specification)

- Status: specification completed 2026-12-23 before implementation (B.3).
- Methods, in A.8 order: `general.lca.latent_class` (P2).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Latent class model | Lazarsfeld and Henry (1968), Latent Structure Analysis, Houghton Mifflin, Boston | J categorical items, C latent classes; responses are independent given the class; parameters are the class prevalences and one probability vector per item and class. Crossref holds no DOI record for the book (only reviews), so the reference is cited without a DOI |
| Identifiable models and estimation | Goodman (1974), Biometrika 61, 215-231 (Crossref) | The latent class model as an identifiable statistical model with maximum likelihood estimation |
| EM algorithm | Dempster, Laird and Rubin (1977), Journal of the Royal Statistical Society B 39, 1-22 (Crossref) | Alternate posterior expectations over class membership with weighted-proportion updates until the log-likelihood stabilises |
| Computed anchors | Independent Python replica of the algorithm below, plus direct marginal-likelihood optimisation with scipy on the fixture | EM log-likelihood -521.8439628226902 against the direct optimum -521.8439625338951 (3e-10 relative) |

Prototype computations (Python/NumPy/SciPy) were used only to fix the algorithm
and its anchors; they are not evidence and are not committed.

## Method

The `items` role holds numeric variables coded 0, 1, 2, ...; the fit uses
complete cases, separately in every split group. Persons are rows; identical
response patterns are aggregated with their counts. With `C` classes
(option `classes`, default 2, at least 1), class prevalences `pi_c` and
response probabilities `theta[c][i][k]` (item i, category k), the pattern
likelihood is the finite mixture

`P(x) = sum_c pi_c prod_i theta[c][i][x_i]`,

estimated by EM:

- Starts: 20 deterministic starts from one SplitMix64 stream seeded
  20261223 (the stream is part of the specification). Each start draws the
  prevalences and then every probability vector as normalised values
  `uniform + 0.05`, the uniforms being the generator's `(next_u64 >> 11)`
  scaled by `1 / 2^53`.
- E-step: posterior class probabilities of every pattern and the marginal
  log-likelihood, computed with the usual max-shift; probabilities are
  floored at 1e-300 inside logarithms.
- M-step: prevalences are the posterior class shares; each probability is
  the posterior-weighted proportion of its category within its class (a
  class with no posterior mass keeps its previous probabilities).
- A start stops when the log-likelihood changes by at most
  `1e-10 (1 + |ll|)`, after at most 1000 cycles. The start with the best
  log-likelihood wins (ties to the earlier start); its iterations and
  convergence flag are reported.
- Classes are then ordered by decreasing prevalence (stable for ties) and
  every output follows that order. Person posteriors are recomputed at the
  final parameters; `persons` reports the modal class (1-based, ties to
  the lowest class) and its posterior probability.

Output tables: `cases` (used, missing); `summary` (persons, items, classes,
log-likelihood, iterations, converged); `prevalence` (class, proportion);
`item_probabilities` (item, class, category code, probability);
`persons` (case, modal class, modal posterior).

## Fixture

Simulated: 200 persons, four binary items, two classes with prevalences
0.4 and 0.6 and success probabilities (0.8, 0.7, 0.3, 0.2) and
(0.2, 0.3, 0.7, 0.8), generated with seed 7; the 16 observed pattern counts
are in `tests/suite/lca.rs`. The two-class fit gives prevalences
0.6136745351618265 and 0.3863254648381736 (decreasing order), response
probabilities for category 1 of (0.6521845455191614, 0.6603247324362602,
0.37391163043057696, 0.358725510861815) in the first class and
(0.07706184266489449, 0.167670869932051, 0.7779449747890865,
0.8667802652135679) in the second, and log-likelihood -521.8439628226902,
converged in 130 cycles of the winning start. Pattern posteriors include
(0,0,0,0) -> (0.768289957980927, 0.23171004201907294),
(1,1,0,0) -> (0.9986102721102668, 0.0013897278897332843) and
(1,1,1,1) -> (0.9132808190143058, 0.08671918098569414) in the ordered
classes. With one class the fit is the marginal proportions:
log-likelihood -550.6184063733067 (item a success proportion 0.43, item d
0.555). Tests allow 1e-5 absolute slack on prevalences, probabilities and
posteriors for summation-order rounding across implementations; the
log-likelihood is asserted to a relative 1e-9.

## Edge cases

- Validation errors: no items; an item repeated; a non-numeric item
  variable; `classes` below 1.
- Undefined (with reason): weighted cases; no complete cases; a response
  that is not a non-negative integer code; an item with a single distinct
  response; codes that do not start at 0 or skip an intermediate category;
  a non-finite winning log-likelihood.

## References

- Lazarsfeld, P. F., and Henry, N. W. (1968). Latent structure analysis.
  Boston: Houghton Mifflin.
- Goodman, L. A. (1974). Exploratory latent structure analysis using both
  identifiable and unidentifiable models. Biometrika, 61, 215-231.
  <https://doi.org/10.1093/biomet/61.2.215>
- Dempster, A. P., Laird, N. M., and Rubin, D. B. (1977). Maximum likelihood
  from incomplete data via the EM algorithm. Journal of the Royal
  Statistical Society: Series B (Methodological), 39, 1-22.
  <https://doi.org/10.1111/j.2517-6161.1977.tb01600.x>
