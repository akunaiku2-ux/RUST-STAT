# Linear models and robust covariances (C-011)

- Implementation: `rust-core/stat-model`, `rust-core/stat-linalg/src/column_space.rs`.
- Convention: `n` observations, `k` estimated coefficients (the rank), `G` clusters, `T` periods,
  residuals `e`, `H = X (X'X)^-1 X'` with diagonal `h`.

## Search log (2026-12-23)

| Purpose | Query | Source | Verified |
|---|---|---|---|
| Clusters: primary source and recent advances | cluster jackknife CV3 MacKinnon Nielsen Webb | arXiv 2205.03288 and working paper 1485 (extracts) | definitions of CV1 to CV3, the equality of CV3 and the jackknife, the advice to prefer CV3 |
| Several dimensions: known defect | two-way clustering not positive definite | working paper 1415, linearmodels pull request 901 (extracts) | the estimator can be indefinite; repairs in use |
| Unequal variances: conventions and corrections | HC4 HC4m HC5 formula erratum | documentation of `hcinfer` (extract) | exponents of `1 - h` |
| Autocorrelation: conventions | Newey-West small sample, Driscoll-Kraay lag | Hoechle (2007), documentation of statsmodels and `sandwich` (extracts) | factors, the lag rule and its weakness |
| Bibliographic data | Crossref | six new records | see `docs/research/methods-bibliography.md` |
| Certified and published values | NIST StRD; Stata output stored in statsmodels | copies in `mathnet/mathnet-numerics` and `oysteinm/nist` (identical data); statsmodels, `regression/tests/results` (BSD-3-Clause) | see "Reference values" |

No GPL source was opened.

## Fit

Ordinary least squares uses `stat_linalg::least_squares` (pivoted QR with refinement in twice the
working precision). Weights and a general error covariance `V = L L'` are handled by transforming:

```text
weighted:     sqrt(w_i) x_i,  sqrt(w_i) y_i          generalised:   L^-1 X,  L^-1 y
```

Weights are inverse variances. Frequency weights are something else and must be expanded by the caller,
because they change `n`. The total sum of squares around the mean uses the transformed constant.

Generalised least squares never inverts `V` itself, only its factor `L`: digits are
lost in proportion to the square root of the condition number of `V`.

## Common form of the robust estimators

With `X = Q R`, `Q'Q = I`, every estimator is

```text
V = R^-1 M R^-T,     M = sum of products of the scores q_i e_i
```

`M` is formed in the orthonormal basis. Units and collinearity of the predictors then cannot disturb the
sums or the test for negative eigenvalues. Weighted models use the transformed design and residuals.

## Unequal variances

`M = sum_i a_i e_i^2 q_i q_i'` with

| Type | `a_i` |
|---|---|
| HC0 | `1` |
| HC1 | `n / (n - k)` |
| HC2 | `1 / (1 - h_i)` |
| HC3 | `1 / (1 - h_i)^2` |
| HC4 | `1 / (1 - h_i)^min(4, n h_i / k)` |

HC3 equals the sum of squared changes of the coefficients when one observation at a time is left out.

## Clusters

`M = c sum_g s_g s_g'` with the score sum `s_g = Q_g' e_g`.

| Type | Score | `c` | Names elsewhere |
|---|---|---|---|
| CR0 | `s_g` | 1 | |
| CR1 | `s_g` | `G/(G-1) (n-1)/(n-k)` | Stata `vce(cluster)` |
| CR2 | `(I - Q_g'Q_g)^(-1/2) s_g` | 1 | CV2; HC2 for `G = n` |
| CR3 | `(I - Q_g'Q_g)^-1 s_g` | `(G-1)/G` | CV3, cluster jackknife |

The usual definition of CR2 and CR3 needs a matrix of the size of the cluster, `(I - H_gg)^p`. Since
`Q_g' f(I - Q_g Q_g') = f(I - Q_g' Q_g) Q_g'` for every function `f`, a `k x k` eigenproblem is enough.

Some R packages leave out the factor `(G-1)/G` of CR3; their standard errors are larger.

### Several dimensions

For every non-empty set of dimensions, cluster by their intersection; add the term if the number of
dimensions is odd and subtract it if it is even. Without corrections this counts every pair of
observations that shares a cluster in any dimension exactly once.

`Cr1` multiplies all terms by the factor for the smallest `G` (as `ivreg2` does),
`Cr1EachTerm` uses the `G` of each term (Cameron, Gelbach and Miller). CR2 and CR3 are only offered for one
dimension.

The result can be indefinite. Negative eigenvalues of `M` are then set to zero and
`truncated` is reported. Other software repairs `V` in the units of the predictors, or not at all, and can
print different values in exactly these cases.

## Autocorrelation

For a series of scores `s_t`, a kernel `w` and a bandwidth `b`:

```text
M = sum_t sum_u w(|t - u| / b) s_t s_u'
Bartlett            1 - x                                              x < 1
Parzen              1 - 6 x^2 + 6 x^3 (x <= 1/2),   2 (1 - x)^3        x < 1
Quadratic spectral  3 / z^2 (sin(z) / z - cos(z)),  z = 6 pi x / 5
```

- Newey-West with `L` lags is the Bartlett kernel with `b = L + 1`.
- Distances are taken from the time variable, so gaps stay gaps. All three kernels are positive
  definite functions, so `M` has no negative eigenvalues for any set of times.
- Panels: one series per unit. Driscoll-Kraay: one series, the sums of the scores over all units in a
  period.
- Factors for small samples: `n/(n-k)`, and `T/(T-1) (n-1)/(n-k)` for Driscoll-Kraay.

The rule `floor(4 (T/100)^(2/9))` ignores the data. It is only the preliminary lag of Newey and West
(1994). Methods that use it must say so. A choice of the bandwidth from the data belongs to C-119.

## Degrees of freedom for small samples

For a contrast `c'b` with HC2 or CR2 under independent errors with equal variance (Bell and McCaffrey
2002, Imbens and Kolesár 2016): with `a = R^-T c`, the variance estimate is `sum_g (p_g'u)^2`, and

```text
p_g'p_g =  a' Q_g'Q_g a
p_g'p_h = -w_g'w_h,     w_g = Q_g'Q_g (I - Q_g'Q_g)^(-1/2) a
df = trace(B)^2 / trace(B^2),     B_gh = p_g'p_h
```

A running sum of `w_g w_g'` gives the trace of `B^2` in one pass, without the `G x G` matrix. For two
groups and HC2 this is Welch's formula for equal variances.

## Saturation

If `1 - h_i`, or an eigenvalue of `I - Q_g'Q_g`, is at most `1e-10`, the observation or cluster fixes a
coefficient by itself. Its residuals are zero in that direction whatever its errors were. These
directions are left out and the number of such observations or clusters is reported as `saturated`.
Methods must warn: the standard errors of the coefficients concerned are too small. Leaving out such
a cluster is impossible, so CR3 is then not a complete jackknife.

## Joint tests

`(R b - r)' (R V R')^-1 (R b - r)`, computed from the eigenvalues of the correlation matrix of the
hypotheses. An eigenvalue of at most `1e-12` times their number is an error. This happens when more
hypotheses are tested than the covariance has degrees of freedom, such as more than `G - 1`.

## Polynomials

Rounding `x^10` in the NIST problem Filip already moves the exact solution by `2.5e-8`, so no solver can
help. `PolynomialFit` uses powers of `x - m`, where `m` is the middle of the range, and converts
coefficients and covariance with synthetic division in twice the working precision. The conversion
enlarges relative errors by a factor of 4 (coefficients) and 9 (variances) for Filip.

The conversion starts from coefficients rounded to `f64`. If the coefficients of the powers of `x` are much
smaller than those of the powers of `x - m`, digits are lost in that proportion.

## Reference values

- NIST StRD, linear regression: all 11 problems, coefficients, standard deviations, residual sum of
  squares, `R^2`, relative tolerance `1e-10`.
- Stata (`regress`, `newey`, `ivreg2`, `xtscc`) for two data sets, tolerance `1e-11`: US macroeconomic data
  1959-2009 and the Grunfeld investment data (10 firms, 20 years). Both are in the public domain.
  Stata kept the Grunfeld data in single precision: with double precision its results are missed by
  about `1e-7`, with single precision all printed digits agree.
- R, cluster jackknife for the Grunfeld data, 10 digits.
- The weighted cluster jackknife values stored in statsmodels belong to weights that could not be
  identified (several powers of each variable were tried). They are not used.
- CR2 and its degrees of freedom have no published values here. They are tested against the definition
  with `n x n` matrices and against cases solved by hand.
- Every estimator is compared with its direct definition on random data.
