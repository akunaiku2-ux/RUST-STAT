# Survey sample size

Method ID: `general.power.sample_size_survey`. Profiles: `neutral`, `spss`, `stata`.

Survey sample size for a proportion at a target margin of error, with the finite-population correction, design effect, and response rate.

## When to use it

Use it to size a survey that estimates one proportion: the number of completed responses needed for the confidence interval half-width (the margin) to be no larger than the target, after allowing for the design and for nonresponse.

## Assumptions

- The anticipated proportion p is a planning value between 0 and 1; p = 0.5 gives the largest size.
- Population 0 means an infinite (or very large) population; otherwise the finite-population correction shrinks the size.
- The design effect inflates the size and the response rate divides it, so the required N is the number to approach.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Anticipated proportion | `proportion` | number, 0.0001 to 0.9999 | `0.5` |
| Margin of error | `margin` | number, 0.0001 to 0.5 | `0.05` |
| Population | `population` | whole number, 0 to 2000000000 | `0` |
| Design effect | `design_effect` | number, 0.01 to 100 | `1.0` |
| Response rate | `response_rate` | number, 0.01 to 1 | `1.0` |

## Output

- `power`: one row with the anticipated proportion, the population (0 for infinite), the target margin, the required N, the margin achieved at that N, and the normal quantile used.
- The achieved margin inverts the same formula at the rounded required size.

## References

- Lakens, D., Scheel, A. M., & Isager, P. M. (2022). Sample size justification. Collabra: Psychology, 8(1), 33267. <https://doi.org/10.1525/COLLABRA.33267> Used for: Justifying a sample size a priori.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Independent recomputation with SciPy 1.17 (normal): p = 0.5 and margin 0.05 require 385; population 10000 requires 370.
