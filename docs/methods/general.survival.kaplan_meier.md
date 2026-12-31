# Kaplan-Meier survival curve

Method ID: `general.survival.kaplan_meier`. Profiles: `neutral`, `spss`, `stata`.

Kaplan-Meier survival curves on complete cases: survival steps with Greenwood standard errors and confidence intervals, and the median of each curve.

## When to use it

Use it to summarise event times with censoring. Put the follow-up time through `time`, the event indicator (1 for an event, 0 for censored) through `status`, and optionally a categorical variable through `grouping` for one curve per level. The `steps` table gives the survival estimate, its Greenwood standard error and confidence interval at every event time, and `summary` reports the number of cases and events and the median survival time of each curve.

## Assumptions

- Only complete cases are used; a case counts when the time, the status and (when given) the grouping variable are present.
- The time must be numeric and non-negative; the status must be numeric and coded 0 for censored and 1 for an event.
- Cases censored at a time t still count as at risk for the events at t.
- The confidence interval uses the log transform at the `confidence_level` (default 95).
- When the survival estimate reaches 0 the standard error and interval of that step are undefined.
- The median is undefined when a curve never reaches a survival of 0.5. (Split groups are the by-groups of the request, not the levels of the grouping variable.)
- Case weights are not supported.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Time | `time` | 1 | any | number, whole number, true or false |
| Event status | `status` | 1 | any | number, whole number, true or false |
| Grouping | `grouping` | 0 to 1, optional | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `cases`: complete cases used and cases left out.
- `steps`: one row per event time of each curve with the time, the number at risk, the number of events, the survival estimate, its standard error and the confidence interval.
- `summary`: one row per curve with the number of cases and events and the median survival time.

## References

- Kaplan, E. L., & Meier, P. (1958). Nonparametric estimation from incomplete observations. Journal of the American Statistical Association, 53, 457-481. <https://doi.org/10.1080/01621459.1958.10501452> Used for: The Kaplan-Meier product-limit estimator and printed values on the ovarian data.

## Verification

T2, compared with published values.

- Therneau survival vignette survfit(Surv(futime, fustat) ~ resid.ds, ovarian) as printed: group 1 (n=11, 3 events) survival 0.909 with SE 0.0867 at 1 year and 0.682 (SE 0.1536) at 2 years, median not reached; group 2 (n=15, 9 events) survival 0.800, 0.600 and 0.375 with SE 0.103, 0.126 and 0.130 at 0.5, 1 and 1.5 years, median 464 days; first-event survival recomputed with lifelines 0.30.3 (P-102); see docs/literature/survival.md
