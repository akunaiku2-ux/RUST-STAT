# Kernel density

Method ID: `general.descriptives.kernel_density`. Profiles: `neutral`, `spss`, `stata`.

Estimates the density of numeric variables with a Gaussian kernel and shows the chosen bandwidth and the density curve.

## When to use it

Use it to see the shape of a distribution smoothly: modes, shoulders and gaps that a histogram shows only roughly. The curve is the result; the table records the bandwidth that produced it.

## Assumptions

- The Gaussian kernel is smooth everywhere, so a hard boundary of the variable, such as counts at zero, is smoothed over.
- The grid runs from the smallest to the largest value; density outside that range is not drawn.
- With weights the sum of weights plays the role of the sample size in the bandwidth, and each value contributes with its weight.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Bandwidth rule | `bandwidth` | `silverman`, `scott`, `custom` | `silverman` |
| Custom bandwidth (advanced) | `bandwidth_value` | number, at least 0 | `1.0` |
| Number of grid points | `points` | whole number, 2 to 10000 | `100` |
| Missing values | `missing` | `pairwise`, `listwise` | `pairwise` |

## Output

- `bandwidth`: valid and missing cases, standard deviation, interquartile range and the bandwidth used.
- One density curve per variable, at most 12; a note on the chart repeats the bandwidth.

## References

- Silverman, B. W. (1986). Density estimation for statistics and data analysis. Chapman & Hall. ISBN 0-412-24620-1. Used for: The rule 0.9 min(sd, IQR/1.34) n^(-1/5) (equation 3.31).
- Scott, D. W. (1992). Multivariate density estimation: Theory, practice, and visualization. Wiley. ISBN 0-471-54770-2. Used for: The rule sd times n^(-1/5) for one variable.

## Verification

T3, compared with a second implementation that uses another algorithm.

- Manual Gaussian-kernel sums in Python on a 13-case twin sample, unweighted and weighted
- SciPy 1.17.1 gaussian\_kde with the scott bandwidth: the densities agree at the same bandwidth; its silverman factor (3n/4)^(-1/5) differs from the rule here
