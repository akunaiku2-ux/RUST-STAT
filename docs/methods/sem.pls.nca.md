# Necessary condition analysis

Method ID: `sem.pls.nca`. Profiles: `neutral`, `spss`, `stata`.

Necessity effect sizes from CE-FDH and CR-FDH ceiling lines over PLS scores, with permutation tests and bottleneck tables.

## When to use it

Use it to test whether a predictor is a necessary (but not sufficient) condition for an outcome along a structural path: high outcome levels can only occur above a minimum level of the predictor.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- Each structural path is analysed as a bivariate scatter of PLS scores. The CE-FDH ceiling is the step function through the upper-left ceiling points and envelops every case; the CR-FDH ceiling is the least-squares line through those points, and its accuracy is the share of cases on or below it.
- The necessity effect size d is the ceiling zone above the ceiling line divided by the scope rectangle (benchmarks: 0.1 small, 0.3 medium, 0.5 large). Permutation p-values reshuffle the outcome scores against the predictor scores and count how often the permuted effect reaches the observed one.
- The bottleneck table reports, for each outcome level in steps of 10 percent of its score range, the minimum level of every predictor (percent of its score range) compatible with that outcome under the CE-FDH ceiling.
- The `reps` and `seed` options control the permutation stream.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Reps | `reps` | whole number | `1000` |
| Seed | `seed` | whole number | `12345` |

## Output

The `nca` table reports, per structural path, the CE-FDH and CR-FDH effect sizes, their permutation p-values and the CR-FDH ceiling accuracy. The `bottleneck` table reports the required predictor level per outcome level.

## References

- Dul, J. (2016). Necessary condition analysis (NCA): Logic and methodology of 'necessary but not sufficient' causality. Organizational Research Methods, 19(1), 10-52. <https://doi.org/10.1177/1094428115584005> Used for: Necessity effect size and the CE-FDH/CR-FDH ceiling lines.
- Dul, J., van der Laan, E., & Kuik, R. (2020). A statistical significance test for necessary condition analysis. Organizational Research Methods, 23(2), 385-395. <https://doi.org/10.1177/1094428118795272> Used for: Permutation significance test for NCA effects.

## Verification

T2, compared with published values.

- Direct numpy implementation of CE-FDH/CR-FDH necessity effects with 200 permutations (seed 7) on a synthetic model (n=300): A-\>C d 0.53893350 (p 0.0000); see docs/literature/sem-pls.md
