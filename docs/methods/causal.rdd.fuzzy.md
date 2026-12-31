# Regression discontinuity (fuzzy)

Method ID: `causal.rdd.fuzzy`. Profiles: `neutral`, `spss`, `stata`.

Local treatment effect at the cutoff as the ratio of the outcome jump to the treatment jump.

## When to use it

Use it when crossing the cutoff changes the probability of treatment but does not determine it (fuzzy): the local average treatment effect at the cutoff is the ratio of the outcome jump to the treatment jump.

## Assumptions

- Crossing the cutoff moves the treatment probability in one direction for every unit, the cutoff affects the outcome only through treatment, and potential outcomes are continuous through the cutoff.
- The treatment column must contain only 0 and 1, in complete cases. The same bandwidth and kernel are used for the outcome and treatment jumps; the standard error is the delta-method influence-function form.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Running variable | `running` | 1 | any | number, whole number, true or false |
| Treatment | `treatment` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Cutoff | `cutoff` | number | `0.0` |
| Bandwidth | `bandwidth` | number | `0.0` |
| Kernel | `kernel` | `triangular`, `uniform`, `epanechnikov` | `triangular` |

## Output

The `effect` table reports the local average treatment effect with standard error, z and p-value. The `summary` table reports observations, observations left and right within the bandwidth, the bandwidth used, the cutoff, the reduced-form outcome jump, and the first-stage treatment jump.

## References

- Hahn, J., Todd, P., & van der Klaauw, W. (2001). Identification and estimation of treatment effects with a regression-discontinuity design. Econometrica, 69, 201. <https://doi.org/10.1111/1468-0262.00183> Used for: Identification of the effect at the cutoff and the fuzzy Wald ratio.
- Imbens, G. W., & Lemieux, T. (2008). Regression discontinuity designs: A guide to practice. Journal of Econometrics, 142, 615. <https://doi.org/10.1016/j.jeconom.2007.05.001> Used for: Local linear regression around the cutoff.

## Verification

T2, compared with published values.

- Direct numpy local-linear implementation on synthetic cross-section (n=400): LATE 1.65122721 (SE 0.26843619) at bandwidth 0.5 with triangular kernel; see docs/literature/causal-rdd.md
