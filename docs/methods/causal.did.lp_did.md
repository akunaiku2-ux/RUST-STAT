# Local-projection DiD (Dube et al.)

Method ID: `causal.did.lp_did`. Profiles: `neutral`, `spss`, `stata`.

Local-projection regressions of outcome changes on treatment-status changes by horizon.

## When to use it

Use it for horizon-by-horizon dynamic effects in the local-projections style: at each horizon h, regress the outcome change from period s to s+h+1 on the treatment-status change over the same window, with baseline-period effects absorbing common dynamics.

## Assumptions

- Units must be observed at both ends of each horizon window; windows with no pairs are skipped. The `max_horizon` option (default 2) caps the reported horizons.
- Standard errors are conventional least-squares errors per horizon. Covariates are not supported; the clean-control weighting variants of Dube et al. are not implemented.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Response | `response` | 1 | any | number, whole number, true or false |
| Unit | `unit` | 1 | any | number, whole number, true or false |
| Time | `time` | 1 | any | number, whole number, true or false |
| First treated | `first_treat` | 1 | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Maximum horizon | `max_horizon` | whole number | `2` |

## Output

The `horizons` table reports one row per horizon with estimate, standard error, t, p-value, and the number of pairs. The `summary` table reports the number of observations, units, and periods.

## References

- Dube, A., Girardi, D., Jorda, O., & Taylor, A. M. (2025). A local projections approach to difference-in-differences. Journal of Applied Econometrics, 40, 741. <https://doi.org/10.1002/jae.70000> Used for: The LP-DiD estimator with clean controls.

## Verification

T2, compared with published values.

- Direct dummy-OLS/numpy on synthetic staggered panel (48x6): h=0 1.15607269 (SE 0.18875980), h=1 1.36673284; see docs/literature/causal-did.md
