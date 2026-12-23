# Normality and equal variances (preparation for C-103)

- Status: prepared before C-103 starts; the task stays `TODO` and no code exists.
- Methods: `general.assumptions.shapiro_wilk`, `ks_lilliefors`, `levene`, `bartlett` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 7.2.1.3, 1.3.5.10, 1.3.5.7 | W statistic, Levene and Bartlett statistics |
| Cautions | Crossref records of Zimmerman (2004) and Rochon et al. (2012) | the works exist; content not read |
| Implementation | SciPy 1.18.0 source of `swilk` (BSD); statsmodels `_lilliefors` (BSD); manual page `lillie.test`; Stata manual `swilk` (extract) | AS R94 structure, Lilliefors approximation, sample limits |
| Published data | NIST `GEAR.DAT` | 10 groups of 10 |

Not opened yet: Royston (1992, 1995), Dallal and Wilkinson (1986), Stephens (1974), Brown and Forsythe
(1974).

## Shapiro-Wilk

```text
W = ( sum a_i x_(i) )^2 / sum (x_i - mean)^2
```

Weights and p-value follow Royston's algorithm AS R94. For `n = 3` the p-value is exact:
`p = 1 - (6/pi) acos( sqrt(W) )`. The approximation covers `n <= 5000`; beyond that the engine warns.
Stata documents 4 to 2000 observations and cites Royston (1992), so its p-value may differ.

## Lilliefors

With `z_i = Phi((x_(i) - mean)/s)`, `D = max( i/n - z_i, z_i - (i-1)/n )`. For `5 <= n <= 100`:

```text
p = exp( -7.01256 D^2 (n + 2.78019) + 2.99587 D sqrt(n + 2.78019)
         - 0.122119 + 0.974598/sqrt(n) + 1.67997/n )
```

For `n > 100` replace `D` by `D (n/100)^0.49` and `n` by 100. The formula is valid only for
`p <= 0.10`. One web page misprints 2.78019 as 2.789019; it must be checked in the paper.

For `p > 0.10` the approximations in circulation are fits to simulations. The plan is to report
"p > 0.10" or a seeded Monte Carlo p-value until a table with a traceable origin is available.
Kolmogorov critical values for a fully specified distribution are wrong here, because the mean and the
variance are estimated.

## Levene and Bartlett

Levene is the one-way F test on `z_ij = |x_ij - c_i|`, with `c_i` the group mean (Levene), median
(Brown-Forsythe) or trimmed mean. Bartlett, with `k` groups, `N` cases and pooled variance `sp2`:

```text
T = [ (N-k) ln sp2 - sum (n_i - 1) ln s_i^2 ]
    / ( 1 + (1/(3(k-1))) ( sum 1/(n_i - 1) - 1/(N-k) ) )     ~ chi2(k-1)
```

The median version is recommended. Bartlett is sensitive to non-normality and its result page says so.
The help text also warns against using these tests as a gate for choosing the main test
(Zimmerman 2004; Rochon et al. 2012, both to be read in C-103).

## Edge cases

- Constant data: W, D and Bartlett are not defined; return a message.
- A group of size 1 contributes no variance: error for Bartlett, warning for Levene.
- `z_ij` all equal within groups gives a zero error sum; report it instead of an infinite F.
- Heavy ties reduce W; the output mentions rounding of the data.

## Published values for T2

| Data | Statistic | Printed by NIST | Exact from the data |
|---|---|---|---|
| GEAR | Levene, median | 1.705910 | 1.7059176930 |
| GEAR | Levene, mean | not printed | 2.1594598565 |
| GEAR | Bartlett | 20.78580 | 20.7858734281 |

The printed values miss the exact ones by more than half a unit in the last digit. The exact values are
the reference, computed with rational arithmetic (Bartlett also needs logarithms, evaluated to high
precision). The tolerance is not loosened.
