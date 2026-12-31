# FIMIX-PLS segmentation

Method ID: `sem.pls.fimix`. Profiles: `neutral`, `spss`, `stata`.

Finite-mixture (EM) segmentation of the structural path coefficients into latent segments.

## When to use it

Use it to uncover latent segments with different structural regressions: an EM finite mixture over segment-specific path coefficients on the pooled PLS scores (FIMIX-PLS style).

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- The `segments` option sets the number of segments (at least 2) and `seed` the random initial partition. Observation densities are products of normal densities over the endogenous constructs (scores are standardized, so no intercepts); segment sizes are the hard assignments at convergence.
- Measurement weights are not re-estimated per segment, and the segment count comes from the option, not from information criteria.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Segments | `segments` | whole number | `2` |
| Seed | `seed` | whole number | `12345` |

## Output

The `segments` table reports each segment share and hard-assignment size. The `paths` table reports the segment-specific structural path coefficients.

## References

- Hahn, C., Johnson, M. D., Herrmann, A., & Huber, F. (2002). Capturing customer heterogeneity using a finite mixture PLS approach. Schmalenbach Business Review, 54, 243. <https://doi.org/10.1007/BF03396655> Used for: Finite-mixture FIMIX-PLS segmentation.

## Verification

T2, compared with published values.

- Direct numpy EM implementation (2 segments, seed 3) on a synthetic model (n=300): segment sizes 281/19, A-\>C 0.31409774 vs 0.84075400; see docs/literature/sem-pls.md
