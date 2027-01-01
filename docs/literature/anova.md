# Analysis of variance (C-105, C-205)

- Methods: `general.anova.oneway`, `twoway`, `ancova`, `manova` (P1); `welch_oneway`,
  `repeated_measures`, `mixed_design`, `nway_factorial`, `planned_contrasts`,
  `polynomial_trend_contrasts` (P2, C-205).

## Search log (2026-12-23)

| Purpose | Source opened | Verified |
|---|---|---|
| Definitions | NIST e-Handbook 7.4.3.6, 7.4.3.7 | one-way table, balanced two-way sums of squares |
| Types of sums of squares | Langsrud (2003), extract; SAS documentation, unbalanced example (two search extracts) | Type I, II and III values for one data set |
| Effect sizes | Okada (2013), abstract | bias of eta, epsilon and omega squared |
| MANOVA approximations | NCSS and Minitab manuals (extracts); Stata manual `manova` (extract) | F approximations, printed example |
| ANCOVA conventions | tutorial paper in Korean J. Anesthesiology and two pages on SPSS (extracts) | adjusted means at the covariate mean |
| Published data | Stata manual `anova` | full unbalanced data set |

## Search log (2026-12-24)

| Purpose | Query or source | What was read | Verified |
|---|---|---|---|
| Certified values | NIST StRD, files `SiRstv`, `AtmWtAg`, `SmLs01`, `SmLs07` | full files | sums of squares, F, R squared |
| Intervals of effect sizes | Steiger (2004) | search extract | inversion of the noncentral F distribution, balanced fixed designs |
| Partial effect sizes | Olejnik and Algina (2003) | search extract | partial eta and omega squared |
| Choice of test | Delacre et al. (2019) | search extract | recommendation of Welch's test |
| MANOVA criteria | Pillai (1955) | abstract | criteria from characteristic roots |
| Welch's test | Welch (1951) | bibliographic data only | citation; the formula is checked against printed SPSS and R output |
| Conventions | SPSS output (Newsom, course handout; a second one from Course Hero), extracts | printed tables | effect sizes and intervals; negative limits are kept |
| ANCOVA example | Field's covariate data with SPSS output | tables | Type III table, adjusted means, test of slopes |
| MANOVA examples | Stata manual `manova`; statsmodels test data (SAS output) | tables | four statistics, F and df |
| Recent work | Nakamura (2026), `10.1111/bmsp.70075` | bibliographic data only | not used: no usable description of the estimator was read |

The full texts of the primary sources were not read. Every formula below is therefore supported by printed
output of another program, not by the article alone.

## One-way

```text
SSB = sum n_i (m_i - m)^2,   SSW = sum sum (x_ij - m_i)^2,   F = (SSB/(k-1)) / (SSW/(N-k))
```

Welch, with `w_i = n_i / s_i^2`, `W = sum w_i`, `m~ = sum w_i m_i / W` and
`L = sum (1 - w_i/W)^2 / (n_i - 1)`:

```text
F_W = [ sum w_i (m_i - m~)^2 / (k-1) ] / [ 1 + 2 (k-2) L / (k^2 - 1) ]
df1 = k - 1,   df2 = (k^2 - 1) / (3 L)
```

Effect sizes, with `MSE = SSW/(N-k)`:

```text
eta^2 = SSB/SST    epsilon^2 = (SSB - (k-1) MSE)/SST    omega^2 = (SSB - (k-1) MSE)/(SST + MSE)
partial eta^2 = SS_effect / (SS_effect + SS_error)
```

With `a` and `b` degrees of freedom, these depend on F and on the number of cases `N` alone:

```text
eta^2 = a F / (a F + b)    epsilon^2 = 1 - (1 - eta^2)(a + b)/b    omega^2 = a(F - 1) / (a(F - 1) + N)
```

In designs with several effects they are the partial measures. The interval inverts the noncentral F
distribution: `lambda_L` and `lambda_U` place the observed F at its upper and lower `alpha/2` point, or
are 0, and the limits are `lambda / (lambda + N)`. All three measures estimate this proportion of the
population. SPSS instead corrects the limits of eta squared like the estimates, so that they can be
negative; this is the default of the profile `spss` only. Steiger states the interval for balanced
designs. For unbalanced and factorial designs it is an extension, and the output says so. The same
splitting applies to the headline test: `neutral` headlines the Welch F (5.181 on the
PlantGrowth data) and also prints the classic table, while `spss` and `stata` suppress the Welch
block and headline the classic F = 4.846 (p = 0.0159); the adjusted effect limits above are the
`spss` default only (verified in C-035; see `profiles.md`).

Differences between values are formed from one origin before they are squared. Variation of at most
`N (16 eps max|x|)^2` counts as none, and F is then not defined.

Okada's simulation reports that epsilon squared is the least biased and that omega squared has the
smallest root mean squared error, so the common claim that omega squared is the least biased is not
supported. Negative estimates are shown as computed.

## Two-way and sums of squares

All types are differences between residual sums of squares of nested linear models:

| Type | A | B | AB |
|---|---|---|---|
| I (order A, B) | after the mean | after A | after A, B |
| II | after B | after A | after A, B |
| III | after B, AB | after A, AB | after A, B |

Type III needs contrasts that sum to zero. With treatment coding the same subtraction gives a
different, wrong hypothesis. The engine always uses sum-to-zero coding internally, and a test permutes
levels and reference categories to prove that the result does not change. The cases are reduced to a
triangle by QR in blocks, never by normal equations. A sum of squares is the squared length of the
projection of the response on the part of the columns of an effect that is orthogonal to the effects it is
adjusted for. This equals the difference of the residual sums of squares without its cancellation.

Weights are frequencies: the error has `sum of weights - parameters` degrees of freedom.

The adjusted mean of a level gives each level of the other factor the same weight (Searle, Speed and
Milliken 1980 call it a population marginal mean; SAS and SPSS call it least squares or estimated
marginal mean).

SPSS and SAS report Type III by default and Stata reports partial sums of squares, which are the same
here. Langsrud argues for Type II. Default: Type III, for compatibility, with Type II as an option and
a message when the design is unbalanced.

## ANCOVA

One slope `b_w` common to all groups. Adjusted mean `adj_i = y_i - b_w (x_i - x..)`, with

```text
SE(adj_i) = sqrt( MSE ( 1/n_i + (x_i - x..)^2 / E_xx ) ),   E_xx = within-group SS of x
```

`x..` is the mean over all cases. The test of equal slopes (group by covariate) is always reported
next to the main table. If it is significant, the adjusted means carry a warning.

## MANOVA

`H` and `E` are the hypothesis and error matrices, `l_i` the eigenvalues of `E^-1 H`, `p` responses,
`h` and `e` the degrees of freedom, `s = min(p, h)`, `m = (|p-h| - 1)/2`, `n = (e-p-1)/2`:

```text
Pillai     V = sum l/(1+l)     F = (2n+s+1)/(2m+s+1) * V/(s-V)          df s(2m+s+1), s(2n+s+1)
Wilks      L = prod 1/(1+l)    F = (1 - L^(1/t))/L^(1/t) * (f t - g)/(p h)       df p h, f t - g
           f = e - (p-h+1)/2,  g = (p h - 2)/2,
           t = sqrt( (p^2 h^2 - 4)/(p^2 + h^2 - 5) ),  or 1 when p^2 + h^2 <= 5
Hotelling-Lawley  T = sum l    F = 2(s n + 1) T / ( s^2 (2m+s+1) )      df s(2m+s+1), 2(s n + 1)
Roy        R = max l           F = R (e - d + h)/d,  d = max(p, h)      df d, e - d + h
```

The F for Roy's root is an upper bound, so its p-value is a lower bound; the output says so. The
eigenvalues are the squared singular values of `W R^-1`, where `R` is the triangle of the residuals
(`E = R^T R`) and `W` the projection of the responses on the effect (`H = W^T W`). Neither product is formed.

Multivariate partial eta squared: `1 - L^(1/s)`, `V/s`, `(T/s)/(1 + T/s)` and `R/(1 + R)`.

The F for Hotelling-Lawley follows Stata. The SAS output for the pottery data has the other degrees of
freedom of McKeon (1974), a variant that is not implemented. The test there compares only the statistic.

## Edge cases

- Levels without cases in a split group are left out of that group.
- An empty cell makes Type III hypotheses depend on the parametrisation: refuse with an explanation.
- One case per cell: no interaction test, because there is no error term.
- `e < p`: `E` is singular and MANOVA is refused.
- `SSW = 0`: F is not defined.

## Published values for T2

One-way (NIST 7.4.3.6; groups `6.9 5.4 5.8 4.6 4.0`, `8.3 6.8 7.8 9.2 6.5`, `8.0 10.5 8.1 6.9 9.3`,
`5.8 3.8 6.1 5.6 6.2`): SSB 38.820, SSW 21.292, F 9.724. Recomputed: F 9.7238399, p 0.00068445,
eta^2 0.645795, omega^2 0.566833.

GEAR data (`assumptions.md`): F 2.2969124134, p 0.02266; Welch F 2.0558024, df2 36.5472 (own
calculation, not printed by NIST).

Two-way, unbalanced (Afifi and Azen, reproduced in the Stata and SAS manuals; 58 patients):

| Drug | Disease 1 | Disease 2 | Disease 3 |
|---|---|---|---|
| 1 | 42 44 36 13 19 22 | 33 26 33 21 | 31 -3 25 25 24 |
| 2 | 28 23 34 42 13 | 34 33 31 36 | 3 26 28 32 4 16 |
| 3 | 1 29 19 | 11 9 7 1 -6 | 21 1 9 3 |
| 4 | 24 9 22 -2 15 | 27 12 12 -5 16 15 | 22 7 25 5 12 |

| Source | df | Type I | Type II | Type III |
|---|---|---|---|---|
| drug | 3 | 3133.238506 | 3063.432863 | 2997.471860 |
| disease | 2 | 418.833741 | 418.833741 | 415.873046 |
| drug x disease | 6 | 707.266259 | 707.266259 | 707.266259 |
| error | 46 | 5080.816667 | | |

All ten numbers were reproduced from the table with the definitions above.

MANOVA, rootstock data (Rencher and Christensen; Stata manual), `p = 4`, `h = 5`, `e = 42`:

| Statistic | Value | df | F |
|---|---|---|---|
| Wilks | 0.1540 | 20, 130.3 | 4.94 |
| Pillai | 1.3055 | 20, 168 | 4.07 |
| Hotelling-Lawley | 2.9214 | 20, 150 | 5.48 |
| Roy | 1.8757 | 5, 42 | 15.76 |

The formulas above turn the printed statistics into every printed F and df. The raw data were not
obtained.

One-way, certified by NIST:

| Data | SSB (df) | SSW (df) | F |
|---|---|---|---|
| SiRstv | 5.11462616E-02 (4) | 2.1663656E-01 (20) | 1.18046237440255 |
| AtmWtAg | 3.638341875E-09 (1) | 1.04951729166667E-08 (46) | 15.9467335677930 |
| SmLs01, SmLs07 | 1.68 (8) | 1.80 (180) | 21 |

SmLs07 adds 1e12 to SmLs01. Double precision cannot hold its data: the nearest numbers have other sums of
squares. Its test compares with the exact result for the stored numbers.

MANOVA, pottery (SAS output, from the test data of statsmodels), three responses, 13 cases in 3 groups: Pillai .44702843,
Wilks .60143661, Hotelling-Lawley .58210348, Roy .35530890; p .5397, .6032, not comparable, .4109.

ANCOVA (Field; SPSS output), 30 cases in groups of 9, 8 and 13: model 34.750, covariate 17.906, groups 28.337, error
76.216; adjusted means 3.313, 3.027, 5.920; equal slopes F 3.510, p .046.

Effect sizes: Stata `esizei` for F(4, 50) = 4.2317 at 90% gives eta squared .2529151 [.0521585, .3603621], epsilon squared
.1931483 and omega squared .1903049. SPSS (Newsom) for F(2, 12) = 8.182 gives .577 [.087, .734], .506 [-.066, .690] and .489
[-.061, .675].

MANOVA, wear of coated fabrics (Box 1950; Stata manual), 12 cells of two cases:

| Effect | Wilks | Pillai | Hotelling-Lawley | Roy |
|---|---|---|---|---|
| all | .0007 | 2.3030 | 74.4794 | 59.1959 |
| proportion | .1375 | .9766 | 5.4405 | 5.2834 |

## The P2 methods of C-205

```text
Welch one-way        F_W as in the One-way section above, per outcome variable; no pooled error,
                     no effect sizes (the pooled proportion of variance does not apply)
Repeated measures    subjects x times (long format: outcome, within factor, subject id),
                     complete and balanced, unweighted. With grand mean G, subject means S_i,
                     time means T_j:
                       SS_subject = t * sum (S_i - G)^2              (df n-1, not tested)
                       SS_time    = n * sum (T_j - G)^2              (df t-1)
                       SS_resid   = SS_total - SS_subject - SS_time  (df (n-1)(t-1))
                       F = (SS_time/(t-1)) / (SS_resid/((n-1)(t-1)))
                     Sphericity corrections (Greenhouse-Geisser, Huynh-Feldt) are not applied;
                     the table is the univariate table of statsmodels AnovaRM.
Mixed design         additionally one between factor with g groups of n subjects (balanced):
                       SS_between  = n*t * sum_g (G_g - G)^2          (df g-1, vs subjects)
                       SS_subjects = t * sum within-group subject SS (df g(n-1), error for between)
                       SS_within   = g*n * sum_j (T_j - G)^2          (df t-1)
                       SS_interact = n * sum (GT_gj - G_g - T_j + G)^2 (df (g-1)(t-1))
                       SS_resid    = remainder                        (df g(n-1)(t-1))
                     statsmodels AnovaRM refuses between-subject effects, so this decomposition
                     is anchored by an independent NumPy recomputation and calibration.
N-way factorial      two or more factors, every combination of levels present with the same
                     number of cases (balanced, complete, unweighted). For a term T the effect
                     at a level combination is the Moebius inversion of the marginal means over
                     subsets of T; SS_T = (N / prod levels in T) * sum effect^2. All main effects
                     and interactions (2^k - 1 terms) are tested against the within-cell error.
                     Unbalanced data are refused with a reason. This is the orthogonal
                     decomposition that Type III sums of squares give on balanced data.
Planned contrasts    one-way layout. kind: custom (coefficients from the text option), helmert
                     ((1,-1,0,..), (1,1,-2,0,..), ..), deviation (each level against the others),
                     simple (each level against the first), difference (each level against the
                     mean of the previous levels), repeated (each level against the previous).
                     estimate = sum c_i m_i,  SS = estimate^2 / sum(c_i^2/n_i),  F = SS/MSE,
                     t = estimate / sqrt(MSE * sum(c_i^2/n_i)) with the pooled error of the one-way.
Polynomial trend     equally spaced levels. Orthogonal polynomial coefficients of degree
                     1..k-1 from Gram-Schmidt on 1, x, x^2, ... at x = 0..k-1 (sign: leading
                     coefficient positive), each tested as a planned contrast. The trend sums of
                     squares add up to the between-groups sum of squares. Option degree 0 tests
                     all degrees; a positive degree tests only that one.
```

Conventions and guards:

- The within-subject methods take the long format: one outcome variable, a within factor and a
  subject identifier (and, for the mixed design, a between factor). Every subject must occur at
  every within level, and (mixed) every between group must have the same number of subjects.
  Weighted data are refused: the subject sums of squares are unweighted definitions.
- Missing values in the involved columns leave the affected subject (repeated/mixed) or case
  (n-way) out; an incomplete subject makes the whole table undefined with a reason, because the
  decomposition needs balance.
- Planned contrasts need at least as many coefficients as groups and coefficients that sum to
  zero (within rounding of their size); a zero vector has no contrast.
- Case weights are frequencies in the one-way-based methods (Welch, contrasts, trend).

| Data | Values | Source |
|---|---|---|
| 8 subjects x 3 times, repeated | F 14.007853, df (2, 14), p .000456; SS_time 5.507046, SS_resid 2.751979 | statsmodels `AnovaRM` |
| 2 groups x 6 subjects x 3 times, mixed | SS_between 4.938326, SS_subjects 15.492848, SS_within 12.741584, SS_interaction 1.372664, SS_resid 5.187278 | NumPy (independent) |
| 3 groups (Welch hand data) | F 38.350875, df2 8.960838, p .0000405 | NumPy (independent) |
| groups of 8, means 5, 7.5, 11.5 | contrasts (1,-1,0): SS 25, F 11.931818; (1,1,-2): SS 147, F 70.159091; (-1,2,-1): SS 3, F 1.431818 | hand / statsmodels OLS `t_test` |
| same groups, polynomial | linear SS 169, quadratic SS 3 (sum = between SS 172) | NumPy (independent) |
| balanced 2x2x2, 4 per cell | all seven terms and residual match to 1e-12 | statsmodels OLS Type III (sum coding) |

Simulation checks during development: the Welch test rejects .02-.09 of 600 true nulls after
600 replicates (nominal .05); the mixed design rejects each of its three effects at rates inside
.015-.10 over 300 replicates. The Python twins in `stats/methods_basics/anova.py` are tested
against these values in `tests/stats/test_implementations_anova.py`.
