# CVPAT predictive comparison

Method ID: `sem.pls.cvpat`. Profiles: `neutral`, `spss`, `stata`.

K-fold CVPAT comparison of PLS predictions against naive and linear benchmarks.

## When to use it

Use it to test whether the PLS predictions are more accurate out of sample than benchmark predictions (naive training mean and a linear model on the ancestor indicators), following the CVPAT idea.

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- The `folds` and `seed` options work as in `sem.pls.plspredict`. The reported statistic is the average out-of-sample loss difference (benchmark minus PLS) over all holdout observations, with a t-type statistic and normal-approximation p-value, per construct and overall.
- The linear benchmark regresses each endogenous indicator on all indicators of its ancestor constructs, with intercept.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Folds | `folds` | whole number | `10` |
| Seed | `seed` | whole number | `12345` |

## Output

The `cvpat` table reports, per scope (each endogenous construct and Overall) and benchmark (naive, linear), the average loss difference ALD with t and p-value. Positive ALD means the PLS predictions are better.

## References

- Liengaard, B. D., Sharma, P. N., Hult, G. T. M., Jensen, M. B., Sarstedt, M., Hair, J. F., & Ringle, C. M. (2021). Prediction: Coveted, yet forsaken? Introducing a cross-validated predictive ability test in partial least squares path modeling. Decision Sciences, 52, 362. <https://doi.org/10.1111/deci.12445> Used for: The cross-validated predictive ability test (CVPAT).

## Verification

T2, compared with published values.

- Direct numpy CVPAT (5 folds, seed 5) on a synthetic model (n=300): overall ALD vs naive 0.14323924; see docs/literature/sem-pls.md
