# Formulas and design matrices (C-010)

- Implementation: `rust-core/stat-model`, modules `formula`, `contrast`, `basis`, `design`.

## Search log (2026-12-24)

| Purpose | Query | Source | Verified |
|---|---|---|---|
| Rules of the formula language and redundancy | contrast coding, structural redundancy, Wilkinson and Rogers | documentation of patsy 0.5.1 (BSD, chapter "How formulas work", first and last part read) | operators, precedence, order of terms, choice between full and reduced coding |
| Splines: formulas and conventions | restricted cubic spline, Harrell, percentiles | Stata 13 manual `mkspline` (read) | basis, percentiles, limits by the fifth value, percentiles as in `centile` |
| Sums of squares, corrections | Type II, Type III, empty cells | LaMotte, `arXiv 1804.00545` and `2402.19029` (search extracts); SPSS documentation (extract) | Type III by deleting columns is right with contrasts that sum to zero and without empty cells |

Works known from metadata only are named in `docs/research/methods-bibliography.md`. No GPL source was opened.

## Formula language

```text
sum     = ["-"] item { ("+" | "-") item }
item    = nest { ("*" | "/") nest }
nest    = power { ":" power }
power   = atom [ ("^" | "**") integer ]
atom    = "1" | "0" | name | function | "(" sum ")"
function = factor(x) | poly(x, degree) | rcs(x, knots) | bs(x, df)
```

A value is a list of different terms, and a term is a set of factors. The constant is the empty term.

- `a + b` union, `a - b` difference, `a:b` all unions of a term on the left with one on the right.
- `a * b = a + b + a:b`; `a / b = a + (all factors of a):b`; `a ^ n` is `a * a * ...` with `n` factors.
- The constant is included unless `0` or `- 1` removes it. `0` is allowed only as an item of a sum.
- Names are letters, digits, `_` and `.`, not starting with a digit. Any other name goes in backticks, a
  backtick inside doubled.
- Terms are ordered by their number of factors, otherwise as written. patsy first groups them
  by their numeric factors; the columns are the same.

There are no arithmetic expressions: variables are computed by the data engine, so a formula cannot run
code. Nesting and the number of terms are limited.

## Coding of categories

A factor with `k` levels is coded in `k` columns (one indicator per level) or in `k - 1` contrast columns.
Which one is needed follows from the terms before it, separately for each set of numeric factors:

1. A term with the categorical factors `F` consists of the pieces `S-`, one for every subset `S` of `F`.
2. Pieces that an earlier term already used are deleted.
3. The rest is joined by `P + P:f- = P:f`, where `f` is coded with one column per level.

The model then contains the space of every term, and it has full rank if every cell is observed.

| Contrast | Column `j` for level `i` (from 0) | Coefficient in a one-way layout |
|---|---|---|
| treatment | 1 if `i` is the `j`-th level that is not the reference | level minus reference |
| sum | 1 if `i = j`, -1 for the last level | level minus mean of the level means |
| Helmert | -1 for `i <= j`, `j + 1` for `i = j + 1` | proportional to level minus mean of the earlier levels |
| difference | `-(k - j - 1)/k` for `i <= j`, `(j + 1)/k` otherwise | level minus the previous level |
| polynomial | orthonormal polynomial of degree `j + 1` in the scores | trend |

Own contrasts are accepted if they and the constant are linearly independent.

Type III tests need contrasts whose columns sum to zero, all lower-order terms, and no empty cell. The
design reports the empty cells of every term.

## Numeric terms

**Polynomials** are orthonormal in the data: `sum_i w_i p_j(x_i) p_k(x_i) = 1` if `j = k`, otherwise 0. They are
built by orthogonalising `x p_j` against all earlier ones, twice (Forsythe 1957; Brubeck, Nakatsukasa and
Trefethen 2021), and evaluated at new points with the same coefficients. The leading coefficient is
positive.

**Restricted cubic splines** with knots `t_1 < ... < t_k` have the `k - 1` columns `x` and, for `j <= k - 2`,

```text
( (x - t_j)+^3 - ((x - t_{k-1})+^3 (t_k - t_j) - (x - t_k)+^3 (t_{k-1} - t_j)) / (t_k - t_{k-1}) ) / (t_k - t_1)^2
```

Beyond the last knot the cubes cancel, so the equal expression
`(t_{k-1} - t_j)(t_k - t_j)(3 x - t_j - t_{k-1} - t_k) / (t_k - t_1)^2` is used. Default knots for 3 to 7 knots are
Harrell's percentiles; the first is at least the fifth smallest value and the last at most the fifth
largest. Percentiles are those of Stata's `centile`, at position `(n + 1) p`.

**B-splines** of degree 3 with `df` columns have `df - 3` inner knots at equally spaced percentiles
(position `1 + (n - 1) p`) and the range as outer knots. The first function is left out because all of them
add up to 1. Outside the range they are not defined, and a prediction there is refused.

## Rows and weights

Rows with a missing value in any variable of the formula, in the response or in the weights are left out,
and so are rows with weight zero or less, as in SPSS. The design reports the rows it uses and the
numbers left out for either reason. Levels that no longer occur are dropped and reported.

Frequencies give the same knots and polynomials as repeated rows. Other weights only enter the model,
not the knots; polynomials are orthonormal with respect to them.

## Reference values

| Value | Source | Tolerance |
|---|---|---|
| design matrices of 16 formulas with treatment contrasts, 6 of them also with sum contrasts | patsy 1.0.3 | 1e-13 |
| contrasts for 2 to 6 levels | patsy 1.0.3 | 1e-14 |
| B-spline basis | patsy 1.0.3 (SciPy) | 1e-13 |
| orthogonal polynomials | QR factorisation in extended precision | 1e-12 |
| restricted cubic splines | formula above in 50 digits | 1e-13 |

Where patsy needs all `k` columns of a factor with sum contrasts, it uses the constant and the contrasts
instead of one indicator per level. The space is the same, so those cases are covered by the properties.

Properties on random data: the design contains the space of every term, has the rank that the cells allow,
does not depend on the order of rows, and predicts its own rows exactly; frequencies equal repeated rows.
