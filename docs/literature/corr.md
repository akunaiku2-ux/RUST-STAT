# Correlation (preparation for C-108)

- Status: prepared before C-108 starts; the task stays `TODO` and no code exists.
- Methods: `general.corr.pearson`, `spearman`, `kendall`, `partial` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | Stata manual `spearman` and `ktau`, methods section | tau-a, tau-b, variance with ties, permutation moments |
| Intervals for rank correlations | search extract on Bonett and Wright (2000); Crossref records of Ruscio (2008), Bishara and Hittner (2017) | variance formulas; the other works exist |
| Software conventions | R manual `cor.test`; SciPy manual `spearmanr` | exact rules, accuracy warning, printed example |
| Partial correlation | search extracts | df and Fisher z variance |

Not opened yet: Bonett and Wright (2000), Fieller, Hartley and Pearson (1957), Knight (1966), Best and
Roberts (1975).

## Pearson

```text
r = Sxy / sqrt(Sxx Syy),   t = r sqrt( (n-2)/(1-r^2) ),  df = n - 2
CI: tanh( atanh(r) +- z / sqrt(n-3) )
```

Sums are formed from centred data. `1 - r^2` is computed as `(1-r)(1+r)`.

## Spearman

Pearson's `r` on average ranks. The shortcut `1 - 6 sum d^2 / (n^3 - n)` is wrong with ties and is not
used. P-values:

| Method | Used by |
|---|---|
| t approximation, df n - 2 | R when AS 89 is not used; SciPy |
| AS 89: exact for n < 10, Edgeworth above | R for n < 1290 |
| Four-parameter beta fitted to the exact permutation moments | Stata |
| Exact permutation | planned for small n, ties included |

SciPy's manual states that the t approximation is accurate only above about 500 cases. Its example with
n = 6 gives 0.0724 against an exact 0.1028, so the engine uses the exact distribution for small `n`.

## Kendall

`S = C - D` over all pairs, `N = n(n-1)/2`, `U` and `V` the number of pairs tied in x and in y:

```text
tau_a = S / N,   tau_b = S / sqrt( (N-U)(N-V) )
Var(S) = (1/18) [ n(n-1)(2n+5) - sum u(u-1)(2u+5) - sum v(v-1)(2v+5) ]
       + [ sum u(u-1)(u-2) ][ sum v(v-1)(v-2) ] / ( 9 n(n-1)(n-2) )
       + [ sum u(u-1) ][ sum v(v-1) ] / ( 2 n(n-1) )
```

Counting uses Knight's merge sort, `O(n log n)`. Stata uses `z = (|S| - 1)/sqrt(Var S)`; R applies no
continuity correction by default. Counts must be integers of 64 bits: `N` exceeds 32 bits at
`n = 92,683`.

## Intervals for rank correlations

On the Fisher z scale:

| Coefficient | Variance | Stated range |
|---|---|---|
| Spearman | `(1 + r^2/2)/(n-3)` | `abs(r) < 0.95` |
| Spearman, Fieller et al. | `1.06/(n-3)` | |
| Kendall | `0.437/(n-4)` | `abs(tau) < 0.8` |

For `r = 0.6` and `n = 20` the 95% intervals are 0.214 to 0.824 (Pearson), 0.201 to 0.828 (Fieller) and
0.175 to 0.837 (Bonett-Wright). The last one is the planned default. Outside the stated range the engine
offers a seeded bootstrap interval.

## Partial correlation

Correlation of the residuals of x and y after regression on `g` controls, computed with QR. It is not
computed by inverting the correlation matrix.

```text
t = r sqrt( (n-2-g)/(1-r^2) ),  df = n - 2 - g,     Fisher z variance 1/(n-g-3)
g = 1:  r_xy.z = (r_xy - r_xz r_yz) / sqrt( (1-r_xz^2)(1-r_yz^2) )      (test identity)
```

## Edge cases

- Constant variable: not defined.
- `abs(r) = 1`: p is 0 and the interval collapses; report without infinite values.
- Pearson interval needs `n >= 4`; partial needs `n > g + 3`.
- Listwise or pairwise deletion is always stated, with `n` for each coefficient.
- A control that explains x or y completely leaves zero residuals: error, not a rounding artefact.
- Matrices of coefficients: Bonferroni, Sidak or Holm adjustment is an option and is labelled.

## Published values for T2

Tuna data (Hollander and Wolfe, reproduced in the R manual), n = 9:
`x = 44.4 45.9 41.9 53.3 44.7 44.1 50.7 45.2 60.1`, `y = 2.6 3.1 2.5 5.0 3.6 4.0 5.2 2.8 3.8`,
alternative "greater".

| Statistic | Value | Source |
|---|---|---|
| Kendall, exact p | 0.05972 | R `cor.test` |
| Kendall, normal p without correction | 0.04765 | R `cor.test` |
| tau, Spearman, Pearson | 0.444444, 0.6, 0.571182 | own calculation |
| Spearman of `1 2 3 4 5` and `5 6 7 8 7` | 0.8207826816681233 | SciPy manual |

The two printed Kendall p-values were reproduced.
