# Reliability coefficients (C-109 specification)

- Status: specification completed 2026-12-25 before implementation (B.3).
- Methods, in A.8 order: `general.reliability.cronbach_alpha`,
  `general.reliability.mcdonald_omega` (both P1).

## Search log (2026-12-25)

| Purpose | Source opened | Verified |
|---|---|---|
| Alpha definition and item statistics | R manual `alpha` (psych) | raw alpha as Guttman lambda 3 from covariances; standardized alpha from correlations; item-whole correlation against the remaining items (`r.drop`); alpha if an item is omitted; no automatic reversal by default (`check.keys = FALSE`) |
| Omega definition and estimator | R manual `omega` (psych), MBESS manual `ci.reliability` | coefficient omega is the composite reliability under a one-factor congeneric model; MBESS fits that model by maximum likelihood on the covariance matrix and Kelley & Pornprasertmanit (2016) recommend bootstrap intervals |
| Feldt interval | MBESS manual `ci.reliability` (method 03) | `(1 - alpha) / (1 - alpha-hat)` follows an F distribution with `N - 1` and `(N - 1)(p - 1)` degrees of freedom (Feldt, 1965) |
| Printed examples | MBESS examples on the R `attitude` data (30 companies, 7 ratings), as reproduced in a course lab page | alpha 0.8431428 with Feldt interval 0.7393757 to 0.9157731 (printed to seven digits); omega printed as 0.86 (two digits) |
| Software guidance | Flora (2020) tutorial record and abstract; McNeish (2018) and Hayes & Coutts (2020) records | one-factor omega is the form of omega for a unidimensional scale scored as a sum |
| Citations | Crossref records | Cronbach (1951), Feldt (1965), McNeish (2018), Hayes & Coutts (2020), Kelley & Pornprasertmanit (2016), Flora (2020); DOIs in `methods-bibliography.md` |

The Stata `[R] alpha` manual could not be fetched in this session (the publisher host
refused the request), so no Stata printed values are used. The Stata conventions that do
appear below (raw alpha of the sum score; item-rest correlation) agree with the psych
manual definitions and with the MBESS headline values, which are reproduced exactly.

Prototype computations (Python/NumPy/SciPy) were used only to check readings of printed
values; they are not evidence and are not committed.

## Shared conventions

- One scale per run: the `items` role holds at least two numeric variables, scored in the
  direction recorded. A variable listed twice is a validation error. There is no automatic
  reversal of negatively keyed items (the psych default is off); the user recodes first.
- Only complete cases count: a case contributes when every item is present. A sum score is
  not defined under pairwise deletion, so there is no `missing` option. The `cases` table
  reports complete and incomplete cases.
- Case weights are not supported: a set whose cases carry weights other than 1 in total
  reports a reason in every cell (precedent: C-107 and C-108; weighted alpha and weighted
  factor fits disagree on degrees of freedom). Frequencies can be expanded by the user.
- Split groups give one scale per group, as in the other methods.
- Covariances use denominator `n - 1` over the complete cases. Alpha is a ratio of
  variances and does not depend on the choice; the omega fit uses the same matrix.
- Sums over cases use `stat_math::summation`.
- No profile changes any default: the three profiles share one behaviour, and the
  descriptors list them without profile-specific defaults.

## Cronbach's alpha

For `k` items with sample covariance matrix S and sum score T:

- raw alpha: `k / (k - 1) * (1 - trace(S) / Var(T))`, the reliability of the unweighted
  sum (Cronbach, 1951; Guttman's lambda 3).
- standardized alpha: `k * rbar / (1 + (k - 1) * rbar)` with `rbar` the mean off-diagonal
  inter-item correlation; equal to raw alpha when all item variances are equal.
- Feldt interval (Feldt, 1965): with `df1 = n - 1` and `df2 = (n - 1)(k - 1)`,
  lower `= 1 - (1 - alpha-hat) * F_{1-a/2}(df1, df2)` and
  upper `= 1 - (1 - alpha-hat) * F_{a/2}(df1, df2)`, where `a` is the outside
  probability of the confidence level. Requires `n` at least 2 and alpha-hat below 1.

Item statistics (per item, on the same complete cases): its mean, its standard deviation,
the corrected item-total correlation (the item against the sum of the remaining items),
and alpha recomputed without the item. Alpha-if-deleted needs at least two remaining
items.

### Fixtures

The R `attitude` ratings with all seven variables as items (n = 30 companies):

- alpha = 0.8431428, Feldt 95% interval 0.7393757 to 0.9157731 (MBESS, printed).
- standardized alpha = 0.839083803.
- Item-rest correlations and alpha-if-deleted are in the implementation tests; the
  weakest item is `critical` (rest correlation 0.265034339), so alpha rises to 0.863872311
  without it.

A constructed four-item check (six cases) gives alpha 0.963333333 and standardized alpha
0.964796527.

## McDonald's omega

Coefficient omega is the reliability of the sum score under a one-factor congeneric
model `Sigma = lambda lambda' + Psi` with diagonal Psi and factor variance 1
(McDonald, 1999, as presented by Flora, 2020). The parameters are fitted by maximum
likelihood on the sample covariance matrix, minimising the normal-theory discrepancy
`log |Sigma| + tr(S Sigma^{-1})`, as MBESS does (Kelley & Pornprasertmanit, 2016).
Omega is then

`omega = (sum lambda_i)^2 / ((sum lambda_i)^2 + sum psi_i)`,

with signed loadings (the factor is oriented so the loading sum is not negative; the
square makes the orientation irrelevant to omega itself). The fit needs at least three
items: with two items the standardized loadings are not identified.

Implementation notes fixed by this specification:

- Start from iterated principal-axis loadings on the correlation matrix, scaled by the
  item standard deviations, with uniquenesses `max(var_i - lambda_i^2, small floor)`.
- Optimise over loadings and log-uniquenesses by a deterministic Nelder-Mead simplex
  (fixed initial step sizes, at most 20000 iterations, stopping when the
  coordinate spread of the simplex is below 1e-10 relative to each coordinate's size). The discrepancy uses the
  Cholesky factor of Sigma for the log-determinant and trace term; a non-positive
  definite Sigma scores infinity.
- The interval is a percentile bootstrap over complete cases (500 seeded resamples,
  each refitted from the full-sample solution; at least 100 finite replicates required),
  following the recommendation of Kelley & Pornprasertmanit (2016).

### Fixtures

On the same `attitude` items (seven variables, n = 30):

- omega = 0.856329 by the covariance-matrix ML fit above (MBESS prints 0.86).
- Under equicorrelation with equal variances the one-factor fit is exact with equal
  loadings, and omega reduces to standardized alpha; the tests assert this identity.

## Output design

`general.reliability.cronbach_alpha` reports, per split group:

- `cases`: complete cases and incomplete cases.
- `reliability`: k items is in the row lead; columns are alpha, standardized alpha, and
  the Feldt lower and upper bounds.
- `items`: one row per item with mean, standard deviation, item-rest correlation, and
  alpha if deleted.

`general.reliability.mcdonald_omega` reports, per split group:

- `cases`: complete cases and incomplete cases.
- `reliability`: omega with its bootstrap lower and upper bounds.
- `loadings`: one row per item with the fitted loading and uniqueness.

## Edge cases

- Fewer than two items, or an item listed twice: validation error.
- Fewer than two complete cases: every statistic carries the reason; the `cases` table
  still counts.
- A constant item has standard deviation 0 (printed); its item-rest correlation is
  undefined, standardized alpha and omega are undefined, and raw alpha remains computable
  (the item adds no variance). A zero-variance sum score leaves raw alpha undefined.
- With two items, alpha-if-deleted and omega carry reasons (alpha needs two items to
  remain; omega needs three to be identified).
- Alpha-if-deleted is undefined when the remaining sum has zero variance.
- The Feldt interval is unavailable when alpha-hat is at least 1 (negative average
  covariance) or n is below 2; the point estimate is still printed.
- Omega is undefined when fewer than three items remain after constant items are
  considered, when the complete-case covariance matrix is not positive definite, or when
  the optimiser does not converge inside its budget; each case carries its reason.
- The bootstrap interval is undefined with fewer than 100 finite replicates.
- Weighted cases: a reason in every cell of every table.

## P2 additions (C-211)

### Split-half reliability

The items are split into two halves and scored as sums H1 and H2 over the complete
cases. Split rule (option `split`, default `odd_even`): the items at even and odd
positions (0-based), or the first `k / 2` items against the rest (`first_second`).
With the block sums of the covariance matrix S (`V1`, `V2` the half-score variances,
`C12` the cross-covariance, `VT` the total-score variance):

```text
r_hh     = C12 / sqrt(V1 V2)                    halves correlation
SB       = 2 r_hh / (1 + r_hh)                  Spearman-Brown step-up (Spearman 1910; Brown 1910)
lambda4  = 2 (1 - (V1 + V2) / VT)               Guttman (1945), from VT = V1 + V2 + 2 C12
Fisher interval of r_hh: variance 1 / (n - 3); the step-up interval steps up both
bounds (the step-up is monotone on (-1, 1]).
```

Undefined with reasons: a half without variance (correlation and step-up), a total
score without variance (lambda 4), a correlation of -1 (step-up), fewer than four cases
or a perfect correlation (intervals). With two items the halves are the items and
SB equals standardized alpha. Fixture (R attitude, n = 30, odd-even): r_hh = 0.856207,
SB = 0.922534 with 95% interval [0.835283, 0.963568], lambda4 = 0.905232; first/second
split: r_hh = 0.610455, SB = 0.758115, lambda4 = 0.758058; recomputed with SciPy 1.17.1
(the halves correlation independently by the direct row-sum correlation).

### Item analysis

Per item on the complete cases: mean, standard deviation, the uncorrected item-total
correlation `r(x_j, T)`, the corrected item-rest correlation `r(x_j, T - x_j)`, alpha
without the item, and the mean of the item's correlations with the other items (pairs
with a constant partner are skipped). Fixture (R attitude, n = 30): the first item
(rating) has mean 64.633333, SD 12.172562, item-total 0.778826, item-rest 0.671262,
alpha-if-deleted 0.809760, mean inter-item 0.462813; the weakest item (critical) has
item-rest 0.265034 and raises alpha to 0.863872 when deleted; recomputed with
SciPy 1.17.1 from the raw cases (full-scale alpha 0.843143 agrees with pingouin 0.7.0).

## References

- Cronbach, L. J. (1951). Coefficient alpha and the internal structure of tests.
  Psychometrika, 16, 297-334.
- Feldt, L. S. (1965). The approximate sampling distribution of the Kuder-Richardson
  reliability coefficient twenty. Psychometrika, 30, 357-370.
- McNeish, D. (2018). Thanks coefficient alpha, we'll take it from here. Psychological
  Methods, 23, 412-433.
- Kelley, K., & Pornprasertmanit, S. (2016). Confidence intervals for population
  reliability coefficients: Evaluation of methods, recommendations, and software for
  composite measures. Psychological Methods, 21, 69-92.
- Flora, D. B. (2020). Your coefficient alpha is probably wrong, but which coefficient
  omega is right? A tutorial on using R to obtain better reliability estimates. Advances
  in Methods and Practices in Psychological Science, 3, 484-501.
- Spearman, C. (1910). Correlation calculated from faulty data. British Journal of
  Psychology, 3, 271-295. DOI `10.1111/j.2044-8295.1910.tb00206.x` (C-211 addition).
- Brown, W. (1910). Some experimental results in the correlation of mental abilities.
  British Journal of Psychology, 3, 296-322. DOI
  `10.1111/j.2044-8295.1910.tb00207.x` (C-211 addition).
- Guttman, L. (1945). A basis for analyzing test-retest reliability. Psychometrika, 10,
  255-282. DOI `10.1007/bf02288892` (C-211 addition).
