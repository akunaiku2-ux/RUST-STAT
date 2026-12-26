# Survival analysis (C-116 specification)

- Status: specification completed 2026-12-26 before implementation (B.3).
- Methods, in A.8 order: `general.survival.kaplan_meier` (P1),
  `general.survival.cox` (P1). The P2 and P3 identifiers of the
  `general.survival.*` family are out of scope for this task.

## Search log (2026-12-26)

| Purpose | Source opened | Verified |
|---|---|---|
| Kaplan-Meier definition | Kaplan & Meier (1958), "Nonparametric Estimation from Incomplete Observations", JASA 53; Therneau, survival package vignette section 2.1 | the product-limit estimator as a product over event times of (Y(s) - d(s)) / Y(s), with Y(s) the number at risk at s |
| Printed Kaplan-Meier values | Therneau vignette, `survfit(Surv(futime, fustat) ~ resid.ds, ovarian)` summary at 0, 0.5, 1, 1.5 and 2 years | residual disease group 1: n = 11, 3 events, survival 0.909 (SE 0.0867) at 1 year and 0.682 (SE 0.1536) at 2 years, median not reached; group 2: n = 15, 9 events, survival 0.800 (SE 0.103, 95% CI 0.621 to 1.000) at 0.5 years, 0.600 (0.126, 0.397 to 0.907) at 1 year, 0.375 (0.130, 0.190 to 0.738) at 1.5 years, median 464 days |
| Cox model definition | Cox (1972), "Regression Models and Life-Tables", JRSS B 34 | hazard h(t\|x) = h0(t) times exp(x beta); estimation by the partial likelihood over risk sets, with no parameter for the baseline hazard |
| Tie handling | Efron (1977), "The Efficiency of Cox's Likelihood Function for Censored Data", JASA 72; the R `coxph` manual page (ties argument) | the Efron approximation is the default in R `coxph` and is used here; Breslow and exact tie handling are not offered |
| Printed Cox values | R `summary.coxph` manual example and published `coxph` summaries on the NCCTG lung data (228 patients, 165 events) | model `~ sex`: coefficient -0.5310 (SE 0.1672, z -3.176, p 0.00149), hazard ratio 0.5880, likelihood ratio statistic 10.63, concordance 0.579; model `~ age + sex`: age 0.017045 (SE 0.009223), sex -0.513219 (SE 0.167458); model `~ age + sex + ph.ecog` (227 cases, 164 events): 0.011067, -0.552612 and 0.463728 with standard errors 0.009267, 0.167739 and 0.113577, concordance 0.637 |
| Citations | `docs/research/methods-bibliography.md` lines 306-309 | Kaplan & Meier (1958) for the product-limit estimator; Cox (1972) for the proportional hazards model; Efron (1977) for the tie approximation |

Prototype computations (Python, an independent implementation of the
product-limit estimator and of Newton-Raphson on the Efron partial
likelihood) were used only to check readings of the printed values above
and to obtain full-precision constants for the tests. They are not
evidence for the printed anchors and are not committed.

## Survival outcome

Both methods share one outcome convention, mirroring `Surv(time, status)`
in R:

- `time`: one numeric variable with the observed time of event or
  censoring. Negative values are a validation error. Zero is allowed.
- `status`: one numeric variable coded 1 for an event and 0 for a
  censored observation. Any other non-missing value is a validation
  error. (The NCCTG lung coding 1/2 of R is recoded to 0/1 in tests.)
- Complete cases only: a case counts when the time, the status, the
  grouping variable (Kaplan-Meier) and every predictor (Cox) are
  present (listwise). Case weights are not supported; weighted cases
  make every fit cell of the split group undefined. Split groups behave
  as in `general.reg`, and the `cases` table (complete cases used,
  cases left out) comes first in both methods.
- At a time t the risk set holds the cases with time at least t; a case
  censored exactly at t is still at risk at t for the events at t.

## Kaplan-Meier (`general.survival.kaplan_meier`)

- Roles: `time` and `status` (each one numeric variable) and an
  optional `grouping` variable (at most one, categorical). Without
  `grouping` a single curve is estimated for the split group; with it,
  one curve per observed level of the grouping variable among the
  complete cases.
- Estimator: the product-limit estimator. At each distinct event time t
  with Y(t) cases at risk and d(t) events, the survival estimate is
  multiplied by (Y(t) - d(t)) / Y(t). The standard error is Greenwood's:
  S(t) times the square root of the sum, over event times up to t, of
  d(s) / (Y(s) (Y(s) - d(s))). Step rows are reported at event times
  only.
- Intervals: the confidence level comes from the `confidence_level`
  option (default 95). The interval uses the log transform,
  exp(log S(t) plus or minus z times SE(t) / S(t)), clipped to [0, 1],
  matching the intervals R `survfit` prints. When S(t) is 0 (the last
  case at risk has an event), the standard error and the interval are
  undefined at that step.
- Median survival: the smallest event time at which the estimate is at
  most 0.5. If the estimate equals 0.5 over a horizontal segment, the
  median is the average of the segment's start and end times, where the
  end is the next event time or, when there is none, the largest
  observed time of the curve. When the estimate never reaches 0.5 the
  median cell is undefined.
- Tables:
  - `cases`: complete cases used and cases left out.
  - `steps`: one row per event time of each curve with the time, the
    number at risk, the number of events, the survival estimate, its
    standard error and the confidence interval. A `group` column with
    the grouping level is present only when `grouping` is given.
  - `summary`: one row per curve with the number of cases, the number
    of events and the median survival time.
- No complete cases: no curve rows. A group without events has no step
  rows, a survival that stays at 1, and an undefined median.

## Cox model (`general.survival.cox`)

- Roles: `time` and `status` as above and one or more numeric
  `predictors`. There is no intercept and no strata role (stratified
  Cox is the separate P2 identifier `general.survival.cox_stratified`).
- Estimation: maximisation of the Efron partial likelihood by
  Newton-Raphson from beta = 0. At an event time with d events the
  denominator is the product, over l = 0 to d - 1, of the risk-set sum
  of exp(x beta) minus (l / d) times the event-set sum. A Newton step
  that decreases the log-likelihood is halved repeatedly (at most 30
  halvings). Iteration stops when the largest absolute coefficient
  change is at most 1e-12, after at most 100 iterations. Standard
  errors come from the inverse observed information at the optimum.
  A singular information matrix or non-convergence (including the
  monotone-likelihood case of separation, where a coefficient diverges)
  makes every fit cell of the split group undefined with the reason.
- Tables:
  - `cases`: complete cases used and cases left out.
  - `coefficients`: one row per predictor with the estimate, its
    standard error, the z ratio and its two-sided normal p-value, the
    hazard ratio exp(estimate), and the hazard-ratio interval
    exp(estimate plus or minus z times the standard error) at the
    `confidence_level` option (default 95).
  - `summary`: the number of cases, the number of events, the
    maximised log partial likelihood, Harrell's concordance index and
    the Newton iteration count. The concordance index compares every
    pair of cases with distinct times whose earlier case had an event:
    the pair scores 1 when the earlier case has the larger linear
    predictor, 0.5 on a risk tie, and the index is the mean score. It
    is undefined when no such pair exists.

## Edge cases

- A time variable that is constant with censoring at the same time, or
  a status variable with no events: Kaplan-Meier reports no step rows
  and an undefined median; Cox finds a zero information matrix and is
  undefined.
- Perfectly collinear predictors make the Cox information singular;
  the fit is undefined as a whole, as in `general.reg` singular cases.
- A predictor that separates the events (one level without events)
  sends its coefficient to infinity; the iteration does not converge
  and the fit is undefined.
- Times of zero with events at zero are ordinary event times for both
  methods.
