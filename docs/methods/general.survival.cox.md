# Cox proportional hazards model

Method ID: `general.survival.cox`. Profiles: `neutral`, `spss`, `stata`.

Cox proportional hazards model on complete cases: coefficients with standard errors, hazard ratios with intervals, estimated by the Efron partial likelihood.

## When to use it

Use it to relate numeric predictors to the hazard of an event over time when some follow-up times are censored. Put the follow-up time through `time`, the event indicator through `status`, and the predictors through `predictors`. The `coefficients` table gives every predictor with its standard error, z ratio, p-value and hazard ratio with interval, and `summary` reports the maximised log partial likelihood and the concordance index.

## Assumptions

- Only complete cases are used; a case counts when the time, the status and every predictor are present.
- The time must be numeric and non-negative; the status must be numeric and coded 0 for censored and 1 for an event; the predictors must be numeric.
- Estimation maximises the Efron partial likelihood, so tied event times need no special handling from the user.
- A singular information matrix or non-convergence (for example when one group has no events and a coefficient diverges) makes every fit cell of the split group undefined. (Split groups are the by-groups of the request.)
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Time | `time` | 1 | any | number, whole number, true or false |
| Event status | `status` | 1 | any | number, whole number, true or false |
| Predictors | `predictors` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases used and cases left out.
- `coefficients`: one row per predictor with its estimate, standard error, z ratio and p-value, hazard ratio and the hazard-ratio interval.
- `summary`: the number of cases and events, the maximised log partial likelihood, Harrell's concordance index and the iteration count.

## References

- Cox, D. R. (1972). Regression models and life-tables. Journal of the Royal Statistical Society: Series B, 34, 187-202. <https://doi.org/10.1111/j.2517-6161.1972.tb00899.x> Used for: The Cox proportional hazards model and its partial likelihood.
- Efron, B. (1977). The efficiency of Cox's likelihood function for censored data. Journal of the American Statistical Association, 72, 557-565. <https://doi.org/10.1080/01621459.1977.10480613> Used for: The Efron approximation for tied event times.

## Verification

T2, compared with published values.

- R coxph on NCCTG lung (n=228, 165 events) as printed: Surv(time, status) ~ sex gives coefficient -0.5310 (SE 0.1672, z -3.176, p 0.00149), hazard ratio 0.5880, likelihood ratio statistic 10.63 and concordance 0.579; ~ age + sex + ph.ecog (n=227, 164 events) gives coefficients 0.011067, -0.552612 and 0.463728 with SE 0.009267, 0.167739 and 0.113577 and concordance 0.637; sex coefficient recomputed with lifelines 0.30.3 (P-102); see docs/literature/survival.md
