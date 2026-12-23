# Descriptive statistics (preparation for C-101)

- Status: prepared before C-101 starts; the task stays `TODO` and no code exists.
- Methods: `general.descriptives.summary`, `explore`, `frequencies`,
  `proportion_confidence_intervals` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 1.3.5.11; 7.2.4.1 | skewness and kurtosis; Wilson and Clopper-Pearson intervals |
| Quantile conventions | R manual `quantile`; NumPy `numpy.quantile`; spss-tutorials.com on percentiles | types 1 to 9 and which software uses which |
| Software defaults | Stata manual `summarize` | moments without small-sample correction, printed example |
| Published data | NIST `ZARR13.DAT` | 195 values, used under C-104 |

Not opened yet: Hyndman and Fan (1996), Joanes and Gill (1998), Brown, Cai and DasGupta (2001), and the
IBM algorithms document for `EXAMINE`. The first three are listed in the bibliography. The SPSS
percentile rule comes from a secondary source.

## Moments

With central moments `m_r = sum (x - mean)^r / n`:

```text
g1 = m3 / m2^1.5                        b2 = m4 / m2^2
G1 = g1 sqrt(n (n-1)) / (n-2)           G2 = (n-1) / ((n-2)(n-3)) * [(n+1)(b2 - 3) + 6]
SE(G1) = sqrt( 6 n (n-1) / ((n-2)(n+1)(n+3)) )
SE(G2) = sqrt( 4 (n^2-1) SE(G1)^2 / ((n-3)(n+5)) )
```

Means and moments use a compensated or pairwise sum with a fixed block layout, so the result does not
depend on the thread count (ADR `METHODS-0001`). The NIST StRD univariate sets are the T1 check.

## Quantiles

| Rule | Hyndman-Fan type | Used by |
|---|---|---|
| Interpolate at `(n+1) p` | 6 | SPSS (HAVERAGE), Minitab |
| Average at discontinuities of the empirical distribution | 2 | Stata `summarize` |
| Interpolate at `(n-1) p + 1` | 7 | R and NumPy defaults |
| Approximately median-unbiased | 8 | recommended by Hyndman and Fan |

For the 20 observations of the NIST one-way example (`anova.md`) the lower quartile is 5.65 (type 6),
5.70 (type 2), 5.75 (type 7) or 5.6833 (type 8). The output must name the rule.

Position arithmetic such as `(n+1) p` can miss an integer by rounding. R documents a fuzz of
`4 * eps` for this; the engine needs an equivalent rule and a test for it.

## Confidence intervals for a proportion

`x` successes in `n`, `p = x/n`, `z` the normal quantile:

```text
Wilson:           (p + z^2/(2n) +- z sqrt( p(1-p)/n + z^2/(4 n^2) )) / (1 + z^2/n)
Agresti-Coull:    Wald interval with n' = n + z^2, p' = (x + z^2/2) / n'
Clopper-Pearson:  lower = Beta^-1(alpha/2; x, n-x+1),  upper = Beta^-1(1-alpha/2; x+1, n-x)
Jeffreys:         Beta^-1 of (x + 1/2, n - x + 1/2)
```

Default: Wilson. Wald is offered only for comparison. The Agresti-Coull and Jeffreys lines are to be
checked against Brown, Cai and DasGupta (2001) before use.

## Edge cases

- `n < 3` for G1 and `n < 4` for G2: report "not defined", never zero.
- Constant variable: variance 0, skewness and kurtosis not defined.
- Clopper-Pearson with `x = 0` has lower limit 0; with `x = n` it has upper limit 1.
- Jeffreys: set the limit to 0 at `x = 0` and to 1 at `x = n`.
- Frequencies: several modes are all reported. Percentages of all cases and of valid cases are separate.

## Differences between profiles

| Item | SPSS | Stata | R |
|---|---|---|---|
| Skewness, kurtosis | G1, G2 (excess) | g1, b2 (normal = 3) | not in base R |
| Percentiles | type 6; Tukey hinges also in Explore | type 2 | type 7 |

## Published values for T2

| Data | Values | Source |
|---|---|---|
| Stata `auto`, `mpg`, n = 74 | mean 21.2973, sd 5.785503, skewness 0.9487176, kurtosis 3.975005, quartiles 18, 20, 25 | Stata manual `summarize` |
| 4 of 20, 90% Clopper-Pearson | 0.071354, 0.401029 | NIST 7.2.4.1 |
| p = 0.13, n = 200, z = 1.645, Wilson lower | 0.09577 | NIST 7.2.4.1 |

The exact Clopper-Pearson upper limit is 0.4010281173, so the last printed NIST digit is not
reproduced. The recomputed value is the reference and the difference is documented; the tolerance is
not loosened.
