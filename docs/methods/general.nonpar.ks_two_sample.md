# Two-sample Kolmogorov-Smirnov test

Method ID: `general.nonpar.ks_two_sample`. Profiles: `neutral`, `spss`, `stata`.

Compares two independent distributions through the largest difference of their empirical distribution functions, with exact conditional and asymptotic p-values.

## When to use it

Use it to test whether two independent samples come from the same distribution at all, without assuming a location shift or any parametric form.

## Assumptions

- The two samples are independent.
- Exactly two groups with cases are required per set; other sets are reported undefined with a reason.
- The exact p-value is conditional on the pooled values: tie groups are split hypergeometrically, so ties are handled exactly.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |
| Group | `group` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |
| Charts | `charts` | `true` or `false` | `true` |

## Output

- `tests`: D, the asymptotic p-value, and the exact p-value when the dynamic program fits the work budget (otherwise a reason replaces it).
- Weighted cases are refused with a reason, as in the other rank tests.

## References

- Massey, F. J. (1951). The Kolmogorov-Smirnov test for goodness of fit. Journal of the American Statistical Association, 46(253), 68-82. <https://doi.org/10.1080/01621459.1951.10500769> Used for: The definition of the two-sample Kolmogorov-Smirnov test.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 ks\_2samp (exact, untied case: p 0.433566) and brute-force enumeration of all assignments (tied case: 86/126 = 0.682540)
