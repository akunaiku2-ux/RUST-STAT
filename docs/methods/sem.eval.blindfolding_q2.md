# Blindfolding Q2

Method ID: `sem.eval.blindfolding_q2`. Profiles: `neutral`, `spss`, `stata`.

Stone-Geisser Q2 by cross-validated redundancy blindfolding of endogenous constructs.

## When to use it

Use it to judge the predictive relevance of the structural model for its endogenous constructs: a Q2 above zero means the model predicts the omitted indicator values better than the sample means.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Blindfolding here omits whole cases row-wise: in round r (0 to D-1) every D-th case is held out, the model is refitted on the rest, and the held-out indicators are predicted through the structural model (redundancy), so every case is predicted exactly once.
- Q2 is one minus the ratio of squared prediction errors to squared deviations from the full-sample indicator means, accumulated per construct over its indicators.
- The `distance` option is the omission distance D (at least 2); the customary range is 5 to 12.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Omission distance | `distance` | whole number | `7` |

## Output

The `blindfolding` table reports, per endogenous construct, Q2 with its summed squared errors (SSE) and total sums of squares (SSO). The `indicators` table reports the same per indicator.

## References

- Stone, M. (1974). Cross-validatory choice and assessment of statistical predictions. Journal of the Royal Statistical Society B, 36, 111. <https://doi.org/10.1111/j.2517-6161.1974.tb00994.x> Used for: Stone-Geisser Q2 cross-validatory criterion.
- Geisser, S. (1974). A predictive approach to the random effect model. Biometrika, 61, 101. <https://doi.org/10.1093/biomet/61.1.101> Used for: Predictive cross-validation by sample reuse.

## Verification

T2, compared with published values.

- Direct numpy row-wise omission blindfolding (D=7) on a synthetic model (n=300): Q2 of A 0.10094912, B 0.22019046, C 0.09240614; see docs/literature/sem-eval.md
