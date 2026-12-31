# PLSpredict predictive assessment

Method ID: `sem.pls.plspredict`. Profiles: `neutral`, `spss`, `stata`.

K-fold out-of-sample predictive assessment of endogenous indicators (RMSE, MAE, Q2predict).

## When to use it

Use it to assess the out-of-sample predictive power of a PLS model with k-fold cross-validation at the indicator level (PLSpredict).

## Assumptions

The structural model (constructs with indicator columns and measurement modes, structural paths and moderations) is supplied with the request, not through variable slots. Rows are complete cases over all indicators; case weights are rejected.

- The `folds` option sets the number of folds (default 10) and `seed` the fold assignment. Models are refitted per training fold; test endogenous scores are predicted structurally in topological order and indicators from training means, standard deviations and loadings.
- Q2predict compares the prediction mean squared error with the naive benchmark (training mean): values above zero indicate predictive relevance.

## Variables

This method takes no variables.

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Folds | `folds` | whole number | `10` |
| Seed | `seed` | whole number | `12345` |

## Output

The `predictions` table reports, per endogenous indicator, the RMSE and MAE of the PLS predictions, the naive-benchmark RMSE, and Q2predict.

## References

- Shmueli, G., Sarstedt, M., Hair, J. F., Cheah, J.-H., Ting, H., Vaithilingam, S., & Ringle, C. M. (2019). Predictive model assessment in PLS-SEM: Guidelines for using PLSpredict. European Journal of Marketing, 53, 2322. <https://doi.org/10.1108/EJM-02-2019-0189> Used for: Out-of-sample predictive assessment with PLSpredict.

## Verification

T2, compared with published values.

- Direct numpy PLSpredict (5 folds, seed 5) on a synthetic model (n=300): indicator C.1 RMSE 1.25212331, Q2predict 0.08953038; see docs/literature/sem-pls.md
