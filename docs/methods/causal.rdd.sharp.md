# Regression discontinuity (sharp)

Method ID: `causal.rdd.sharp`. Profiles: `neutral`, `spss`, `stata`.

Local-linear estimate of the outcome jump at the cutoff from two-sided local regressions.

## When to use it

Use it to estimate the effect of a treatment that is assigned deterministically by whether a running variable crosses a known cutoff (sharp), comparing outcomes just above and just below the cutoff with local linear regressions on each side.

## Assumptions

- Potential outcomes are continuous through the cutoff, so any jump in the outcome at the cutoff is the local treatment effect.
- The running variable is not precisely manipulated around the cutoff. Rows are complete cases; each side needs at least two positively weighted observations within the bandwidth, otherwise the estimate is undefined.
- The `bandwidth` option sets the half-width `h`; 0 uses the Silverman rule of thumb. The standard error is the heteroskedasticity-robust (HC0) sandwich form.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Running variable | `running` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Cutoff | `cutoff` | number | `0.0` |
| Bandwidth | `bandwidth` | number | `0.0` |
| Kernel | `kernel` | `triangular`, `uniform`, `epanechnikov` | `triangular` |

## Output

The `effect` table reports the jump at the cutoff with standard error, z and p-value. The `summary` table reports observations, observations left and right of the cutoff within the bandwidth, the bandwidth used, and the cutoff.

## References

- Imbens, G. W., & Lemieux, T. (2008). Regression discontinuity designs: A guide to practice. Journal of Econometrics, 142, 615. <https://doi.org/10.1016/j.jeconom.2007.05.001> Used for: Local linear regression around the cutoff.
- Hahn, J., Todd, P., & van der Klaauw, W. (2001). Identification and estimation of treatment effects with a regression-discontinuity design. Econometrica, 69, 201. <https://doi.org/10.1111/1468-0262.00183> Used for: Identification of the effect at the cutoff and the fuzzy Wald ratio.

## Verification

T2, compared with published values.

- Direct numpy local-linear implementation on synthetic cross-section (n=400): jump 1.20911687 (SE 0.22311828) at bandwidth 0.5 with triangular kernel; point estimate recomputed with rdrobust (P-105); see docs/literature/causal-rdd.md
