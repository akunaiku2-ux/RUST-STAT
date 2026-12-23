# t tests (preparation for C-104)

- Status: prepared before C-104 starts; the task stays `TODO` and no code exists.
- Methods: `general.ttest.one_sample`, `independent`, `paired` (P1).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 1.3.5.2, 1.3.5.3, 7.3.1 | one-sample, pooled and Welch tests |
| Recent practice | Crossref records on Welch as default, Hedges correction and noncentral intervals; `effectsize` documentation | exact correction, interval method |
| Software conventions | Stata manual `ttest` | two different degrees-of-freedom formulas, printed examples |
| Published data | NIST `ZARR13.DAT`; Kent State SPSS tutorial | values below |

Not opened yet: Hedges (1981), Goulet-Pelletier and Cousineau (2018), Delacre et al. (2017).

## Tests

```text
One sample  t = (mean - mu0) / (s / sqrt(n)),                    df = n - 1
Pooled      t = (m1 - m2) / ( sp sqrt(1/n1 + 1/n2) ),            df = n1 + n2 - 2
Welch       t = (m1 - m2) / sqrt(v1 + v2),  v_i = s_i^2 / n_i
            df = (v1 + v2)^2 / ( v1^2/(n1-1) + v2^2/(n2-1) )               (Satterthwaite)
            df = (v1 + v2)^2 / ( v1^2/(n1+1) + v2^2/(n2+1) ) - 2           (Stata option welch)
Paired      one-sample test on the differences
```

Degrees of freedom are not rounded. Stata `unequal` uses Satterthwaite's formula, which is what most
software calls "Welch"; Stata `welch` uses the second formula. The option label must say which one is
used.

## Effect sizes

```text
d_s = (m1 - m2) / sp          d_z = mean(diff) / sd(diff)
J(m) = Gamma(m/2) / ( sqrt(m/2) Gamma((m-1)/2) ),   g = J d
```

The exact `J` is used, through log-gamma, instead of `1 - 3/(4m - 1)`. Confidence intervals invert the
noncentral t distribution in its noncentrality parameter. That works for the one-sample, paired and
pooled cases. For unequal variances the standardiser changes, and C-104 selects a documented method.

## Default

Welch is the default for two independent samples; the pooled test is an option. Results show both
descriptive statistics and the interval for the difference.

## Edge cases

- Each group needs at least 2 cases for Welch; pooled needs `n1 + n2 >= 3`.
- Standard error zero: no statistic, with a message that the data do not vary. C-104 designs its own rule for
  variation that is only rounding noise.
- Paired data: incomplete pairs are removed and counted in the output.
- One-sided intervals have one infinite limit.

## Published values for T2

| Data | Values | Source |
|---|---|---|
| ZARR13, mu0 = 5, n = 195 | mean 9.261460, sd 0.022789, t = 2611.284, 95% CI 9.258242 to 9.264679 | NIST 1.3.5.2 |
| AUTO83B, n = 249 and 79 | t = -12.62059, df 326, sp 6.34260 | NIST 1.3.5.3 |
| NIST 7.3.1 assembly times | Welch t 2.269, df 15.53 (recomputed 2.26937, 15.5325) | NIST 7.3.1 |
| Stata `ttesti 24 62.6 15.8 75` | t = -3.8448, 95% CI 55.92825 to 69.27175 | Stata `ttest` |

Assembly times: `32 37 35 28 41 44 35 31 34 38 42` and `36 31 30 31 34 36 29 32 31`.

Stata `fuel` data, 12 cars. `mpg1 = 20 23 21 25 18 17 18 24 20 24 23 19`,
`mpg2 = 24 25 21 22 23 18 17 28 24 27 21 23`:

| Test | t | df | p | 95% CI of the difference |
|---|---|---|---|---|
| Pooled | -1.4280 | 22 | 0.1673 | -4.291568, 0.7915684 |
| Stata `welch` | -1.4280 | 23.2465 | 0.1666 | -4.28369, 0.7836902 |
| Paired | -2.2444 | 11 | 0.0463 | -3.46614, -0.0338602 |

Recomputing gave all printed digits of t and p, the pooled and paired intervals, and 23.2465 for the
second formula. Satterthwaite's formula gives 21.3624 for the same data, so this example separates the
two conventions.

NIST obtains 2611.284 from the raw data. Using the rounded mean and sd gives 2611.262, so tests must
use the raw data.
