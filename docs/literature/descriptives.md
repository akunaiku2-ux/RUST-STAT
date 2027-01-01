# Descriptive statistics (C-101)

- Status: implemented in `rust-core/stat-methods-basics` (`src/sample.rs`, `src/descriptives/`).
- Methods: `general.descriptives.summary`, `explore`, `frequencies`,
  `proportion_confidence_intervals` (P1), `robust_location`, `outlier_screening`,
  `kernel_density`, `weighted_statistics` (P2, C-201).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 1.3.5.11; 7.2.4.1 | skewness and kurtosis; Wilson and Clopper-Pearson intervals |
| Quantile conventions | R manual `quantile`; NumPy `numpy.quantile`; spss-tutorials.com on percentiles | types 1 to 9 and which software uses which |
| Software defaults | Stata manual `summarize` | moments without small-sample correction, printed example |
| Published data | NIST `ZARR13.DAT` | 195 values, used under C-104 |

## Search log (2026-12-24)

| Purpose | Query or source opened | Verified |
|---|---|---|
| Primary source, proportions | Brown, Cai and DasGupta (2001), full text on core.ac.uk | formulas of Wilson, Agresti-Coull and Jeffreys; the limits at 0 and n; Table 5; recommendations by n |
| Implementation values, proportions | Stata manual `ci` | five intervals for 2 of 20; one-sided limit for 0 of 20; 22 of 74; 1 of 10 at 99% |
| Implementation conventions, proportions | IBM documentation 32.0.0, One-Sample Proportions | list of intervals; the last value is the success by default |
| Interval for a standard deviation | Bonett (2006), Stata manual `ci` | formula and examples; not in this version |
| Implementation values, Explore | Pindling (2007), SPSS Supplement Guide | Explore output for ten scores |
| Implementation conventions, Explore | IBM syntax reference, `EXAMINE` | default percentiles, five extreme values, listwise deletion |
| Trimmed means | SAS 9.4 `UNIVARIATE`, "Robust Estimators" and example 4.11 | standard errors, degrees of freedom, printed values |
| Box plots | Frigge, Hoaglin and Iglewicz (1989); McGill, Tukey and Larsen (1978); Kafadar (2026) | depth of the hinges, fences at 1.5 and 3 spreads |
| Frequencies | SPSS output for 30 scores (scribd.com/doc/139516624); SAS example 4.2 | percentages, several modes, type 6 percentiles |
| Accuracy | NIST StRD univariate files `Mavro`, `Michelso`, `NumAcc1` to `NumAcc4` | data and certified values |
| Means and intervals | philender.com, Interval Estimation; sekizgenacademy.com glossary (secondary) | hsb2 `write`: intervals at three levels, percentiles of four types |

Joanes and Gill (1998) and Hyndman and Fan (1996) were checked in Crossref, not read in full. The formulas
come from the manuals above and agree with their printed output.

## Search log (C-201, 2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Hodges-Lehmann estimator | Project Euclid, Annals of Mathematical Statistics 34(2) | median of Walsh averages; DOI 10.1214/aoms/1177704172 |
| Huber M-estimator | Project Euclid, Annals of Mathematical Statistics 35(1) | score clipped at the constant; DOI 10.1214/aoms/1177703732 |
| Modified z-score | NIST Handbook 1.3.5.17 | 0.6745 (x - median) / MAD of Iglewicz and Hoaglin |
| Bandwidth rules | R manual `bw.nrd0` and `bw.scott`; SciPy `gaussian_kde` | Silverman 0.9 min(sd, IQR/1.34) n^-1/5 (equation 3.31); Scott sd n^-1/5; SciPy silverman factor (3n/4)^(-1/5) |
| Weighted variance, effective size | Cochran (1977) and Kish (1965), publisher records | reliability divisor; (sum w)^2 / sum w^2 |
| Twin values | SciPy 1.17.1 (`trim_mean`, `mstats.winsorize`, `gaussian_kde`) and independent mirrors | the 13-case sample in the twin table below |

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

The certified standard deviation 0.1 of `NumAcc3` and `NumAcc4` holds for the decimal data. The stored `f64`
values have the exact standard deviations 0.10000000003492460 and 0.10000000055879354. The tests compare
with these, computed in rational arithmetic, to 1e-13.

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
`4 * eps` for this; a position within a few `eps` of an integer counts as that integer. A test covers all
whole percentages for up to 2000 cases.

Percentiles beyond the first or last case are the smallest or largest value. SPSS leaves such upper
percentiles empty.

## Confidence intervals for a proportion

`x` successes in `n`, `p = x/n`, `z` the normal quantile:

```text
Wilson:           (p + z^2/(2n) +- z sqrt( p(1-p)/n + z^2/(4 n^2) )) / (1 + z^2/n)
Agresti-Coull:    Wald interval with n' = n + z^2, p' = (x + z^2/2) / n'
Clopper-Pearson:  lower = Beta^-1(alpha/2; x, n-x+1),  upper = Beta^-1(1-alpha/2; x+1, n-x)
Jeffreys:         Beta^-1 of (x + 1/2, n - x + 1/2)
```

Default: Wilson; Clopper-Pearson in the Stata profile and all five in the SPSS profile. Wald is offered only
for comparison. Brown, Cai and DasGupta recommend Wilson or Jeffreys for `n <= 40` and Agresti-Coull above.

To avoid cancellation, the limits are computed for the rarer outcome; the other half is the mirror image.
The lower Wilson limit follows from the upper one, because their product is `x^2 / (n (n + z^2))`.
Agresti-Coull and Wald limits are cut off at 0 and 1. Fractional counts from weights are allowed.

## Trimmed mean

With trimming of a share `t` at each end, `g = t n` cases are removed there. If `g` is not an integer,
`k = floor(g)` cases are removed and the next one keeps the weight `1 - (g - k)`, as in SPSS. For the
standard error, the removed cases take the value of the outermost remaining one (Winsorised sum of
squares `SSW`):

```text
h  = n - 2 g            mean_t = weighted sum of the remaining cases / h
SE = sqrt( SSW / (h (h - 1)) ),   df = h - 1
```

For integer `g` this is the formula of SAS (Tukey and McLaughlin 1963; Dixon and Tukey 1968). For other `g`,
no published standard error was found: `h` is then not an integer. This is our extension, and the published
check covers integer `g` only.

## Hinges, box plots, histogram and Q-Q plot

- Hinges have the depth `(1 + floor((n + 1) / 2)) / 2`; half depths average two cases.
- Outliers lie more than 1.5 hinge spreads beyond a hinge, far outliers more than 3.
- Bar width: `2 H / n^(1/3)` with the hinge spread `H` (Freedman and Diaconis 1981) rounded to 1, 2 or 5 times a power of ten.
- Normal scores for the Q-Q plot use Blom's positions `(i - 3/8) / (n + 1/4)`; tied values
  share one point at their mean rank.

## Weights and split groups

Weights are frequencies: the statistic equals that of repeated cases. Rows with a missing, zero or negative
weight are left out with a warning. Each split group has its own rows in every table.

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

Numerical effect (verified in C-035, `tests/suite/profiles.rs`): on the sample 1 to 74 the quartiles p25/p75 are
18.9166667/56.0833333 (type 8, `neutral`), 18.75/56.25 (type 6, `spss`) and 19/56 (type 2, `stata`). On the skewed
sample (1, 1, 2, 3, 4, 5, 9, 20) the adjusted form gives skewness 2.02148913 and excess kurtosis 4.26718692, while the
moment form of the `stata` profile gives 1.62079709 and b2 = 4.36532711. In Explore the `spss` profile counts
listwise: with each of two variables missing once at different rows, pairwise counting gives n = (7, 7) and listwise
n = (6, 6). See `profiles.md`.

## Published values for T2

| Data | Values | Source |
|---|---|---|
| Stata `auto`, `mpg`, n = 74 | mean 21.2973, sd 5.785503, skewness 0.9487176, kurtosis 3.975005, quartiles 18, 20, 25 | Stata manual `summarize` |
| 4 of 20, 90% Clopper-Pearson | 0.071354, 0.401029 | NIST 7.2.4.1 |
| p = 0.13, n = 200, z = 1.645, Wilson lower | 0.09577 | NIST 7.2.4.1 |
| 2 of 20, 95% | exact 0.0123485, 0.3169827; Wilson 0.0278665, 0.3010336; Agresti-Coull 0.0156562, 0.3132439; Jeffreys 0.0213725, 0.2838533 | Stata manual `ci` |
| 22 of 74; 0 of 20; 1 of 10 at 99% | exact 0.196584, 0.4148353; 0, 0.1684335; 0.0005011, 0.5442871 | Stata manual `ci` |
| Ten scores 82 to 90 | mean 85.7, SE 0.78951, 5% trimmed 85.6667, skewness 0.373, kurtosis -0.336 | Pindling (2007) |
| Blood pressure, n = 22, k = 1 and k = 3 | trimmed 120.3500 (SE 2.573536) and 120.3125 (SE 2.395387) | SAS example 4.11 |
| hsb2 `write`, n = 200 | mean 52.775, SE 0.6702372, 90% interval 51.6674 to 53.8826 | philender.com |

Pindling prints statistics, not data. The ten integers were rebuilt from the printed percentiles, mean and
variance; the other printed statistics then agree. The hsb2 values were rebuilt from value counts.

Table 5 of Brown, Cai and DasGupta (2001) has rounding errors in the last digit. Of the 127 limits for n = 7
to 12, 19, 20 and 30 (x up to 9 for n = 30), seven differ from the value computed with 40 digits: n = 7, x = 3
upper (printed 0.766, exact 0.765499) and x = 4 lower; n = 11, x = 3 lower; n = 12, x = 4 lower; n = 19, x = 2
lower; n = 30, x = 4 upper and x = 9 upper (printed 0.476, exact 0.476544). The tests use the exact values there.

The exact Clopper-Pearson upper limit is 0.4010281173, so the last printed NIST digit is not
reproduced. The recomputed value is the reference and the difference is documented; the tolerance is
not loosened.

## Robust location (C-201)

```text
Walsh averages    (x_i + x_j) / 2 for i <= j
Hodges-Lehmann    median of the Walsh averages
Winsorised mean   the cut share at each end replaced by after(cut) and at(n - cut)
Huber             iterate mu with weights w_i min(1, k s / |x_i - mu|), s = 1.4826 MAD, k = 1.345
```

- Weighted Hodges-Lehmann over the distinct values: a pair (i, j), i < j, counts w_i w_j; a pair
  (i, i) counts w_i (w_i + 1) / 2. With frequency weights this is the classical estimator of the expanded
  sample; other weights enter as mass. All pairs are formed, so above 2000 distinct values the estimate is
  reported as undefined.
- The Winsorised mean clamps every value between `after(cut)` and `at(n - cut)`. Clamping gives the same
  number as the Winsorised-sum formulation, because the boundary values can move only within the cut share.
- The trimmed standard error is the Winsorised-sum standard error of Explore; with a fractional cut share
  it is the extension documented under Trimmed mean.
- Huber starts at the median; a zero MAD returns the median unchanged.

## Outlier screening (C-201)

```text
fences          Q1 - k IQR, Q3 + k IQR        k = 1.5 by default
extreme fences  Q1 - 3 IQR, Q3 + 3 IQR
modified z      0.6745 (x - median) / MAD     (Iglewicz and Hoaglin)
```

- Quartiles follow the `quantile_rule` option. The median and MAD behind the modified z-score use the
  averaged rule, as the median of Explore. The box plot of Explore uses Tukey hinges, so its fences can
  differ from these.
- The cases table names dataset rows (from 1), whatever their weight; the counts in the fences table count
  cases, not weight.
- A zero MAD leaves the modified z-score undefined; the fences still screen.

## Kernel density (C-201)

```text
f(x) = sum_i w_i phi((x - x_i) / h) / (W h),   phi the standard normal density, W the sum of weights
Silverman   h = 0.9 min(sd, IQR/1.34) W^(-1/5)   (IQR of type 8)
Scott       h = sd W^(-1/5)
```

- When sd or IQR/1.34 is zero, the other part carries Silverman's rule, as in R `bw.nrd0`; when both are
  zero the bandwidth is undefined, and a constant sample has no curve.
- SciPy `gaussian_kde` with the scott bandwidth uses the same h and the densities agree at equal h; its
  silverman factor is (3n/4)^(-1/5) times sd, a different rule.
- The grid is `points` equally spaced values from the smallest to the largest value. At most 12 curves are
  drawn, as in Explore.

## Weighted statistics (C-201)

```text
W = sum w_i,  S = sum w_i (x_i - mean_w)^2
frequency     variance = S / (W - 1)
reliability   variance = S / (W - sum(w_i^2) / W)
effective n   W^2 / sum(w_i^2)     (Kish)
```

- The frequency variance is the `Moments` variance (divisor sum of weights minus 1) and equals the variance
  of the expanded sample. The reliability variance (Cochran) is for weights that stand for inverse
  inclusion probabilities. Both coincide for unit weights.
- Squared weights are summed over cases, not over distinct values; grouping weights first would overstate
  them.
- Weighted quartiles use the `quantile_rule` option on the weighted sample, as in Summary.

## Twin values for C-201 (T3)

Sample (2, 3, 3, 4, 5, 5, 6, 7, 8, 9, 10, 15, 40), weights (1, 2, 1, 1, 3, 1, 2, 1, 1, 2, 1, 1, 1):

| Quantity | Value | Source |
|---|---|---|
| Hodges-Lehmann | 6.5 | median of the 91 Walsh averages (mirror) |
| trimmed mean 20% | 6.30769231, SE 1.32470523 | fractional mirror; SciPy `trim_mean` gives 6.33333333 by integer trimming |
| Winsorised mean 20% | 6.38461538 | SciPy `mstats.winsorize` mean agrees |
| Huber, k = 1.345 | 6.72405291 | reweighted-mean mirror |
| weighted Huber | 6.24815531 | mirror with weights (median 5.5, MAD 2.5) |
| type 8 fences | -4.83333333, 17.83333333 | mirror; case 13 (value 40) beyond, modified z 7.64433333 |
| Silverman h | 2.27864520 | mirror; SciPy silverman h = 6.31512476 by its own rule |
| Scott h | 5.96203041 | SciPy `gaussian_kde` scott factor times sd |
| density at 2, Silverman | 0.06308101 | manual kernel sum on the 100-point grid |
| weighted mean; variances | 8.05555556; 73.58496732; 76.58843537 | the first variance is the expanded-sample variance |
| effective n | 10.8 | 18^2 / 30 |

## Not in this version

Tukey, Hampel and Andrews M-estimators, and intervals for a variance or a standard deviation. Huber's
M-estimate and the Winsorised mean are implemented in `general.descriptives.robust_location` (C-201) but
not in Explore; the rest stays open as extensions.
