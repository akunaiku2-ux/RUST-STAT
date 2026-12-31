# Importance-performance map (IPMA)

Method ID: `sem.pls.ipma`. Profiles: `neutral`, `spss`, `stata`.

Importance (total effects) and performance (rescaled scores) of constructs for a target construct.

## When to use it

Use it for importance-performance map analysis: for a target construct, the importance of every construct is its total effect on the target and its performance is the mean of its min-max rescaled composite (0 to 100).

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- The `target` option names the target construct; the default is the first sink construct (no outgoing paths) in model order. Performance uses the raw composite from the fitted outer weights, rescaled per construct.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Target | `target` | text | empty |

## Output

The `ipma` table reports, per construct, its importance (total effect on the target) and its performance on the 0-100 scale.

## References

- Ringle, C. M., & Sarstedt, M. (2016). Gain more insight from your PLS-SEM results: The importance-performance map analysis. Industrial Management & Data Systems, 116, 1865. <https://doi.org/10.1108/IMDS-10-2015-0449> Used for: Importance-performance map analysis (IPMA).

## Verification

T2, compared with published values.

- Direct numpy IPMA on a synthetic model (n=300): target D, importance of A 0.54553257, performance 25.74644612; see docs/literature/sem-pls.md
