# Relative risk and odds ratio

Method ID: `general.crosstabs.risk_odds_ratio`. Profiles: `neutral`, `spss`, `stata`.

Compares the risk of an event in two groups: risk difference, risk ratio and odds ratio with confidence intervals.

## When to use it

Use it to compare how often an event occurs in two groups, for example a disease among exposed and unexposed persons or
a purchase after two versions of an advertisement. Report the risk difference or the risk ratio for groups that were
followed from the start. For a case-control study, where the sample was chosen by outcome, only the odds ratio has a
meaning.

## Assumptions

- The cases are independent, and the two groups are independent samples. Matched pairs need another method.
- Within each group all cases have the same risk. Other influences on the outcome are not adjusted for.
- The exact and mid-p intervals need whole counts. Case weights count as frequencies; for survey weights the intervals
  are not valid.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Group (two categories) | `group` | 1 | any | any |
| Outcome (two categories) | `outcome` | 1 | any | any |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Category of the group to compare (exposed) | `exposed` | `last`, `first` | `last`; `first` under `spss` |
| Category of the outcome that counts as the event | `event` | `last`, `first` | `last`; `first` under `spss` |
| Interval of the risk difference | `difference_interval` | `newcombe`, `miettinen_nurminen`, `agresti_caffo`, `wald`, `all` | `newcombe`; `wald` under `stata` |
| Interval of the risk ratio | `ratio_interval` | `koopman`, `miettinen_nurminen`, `katz`, `all` | `koopman`; `katz` under `spss`; `katz` under `stata` |
| Interval of the odds ratio | `odds_interval` | `baptista_pike_mid_p`, `baptista_pike`, `mid_p`, `exact`, `gart`, `woolf`, `cornfield`, `miettinen_nurminen`, `all` | `baptista_pike_mid_p`; `woolf` under `spss`; `exact` under `stata` |
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |

## Output

- `risks`: events, cases and risk of both groups, with Wilson's interval.
- `effects`: the risk difference, the risk ratio and the odds ratio, each with the chosen interval. The first group is
  the one chosen by `exposed`.
- Which category is the event and which group is compared changes the risk ratio: the ratio of the risks of illness is
  not the inverse of the ratio of the chances to stay healthy. Check both options.
- Intervals by Newcombe, Koopman, and Baptista and Pike (mid-p) are the default because they keep close to their level in
  small samples (Fagerland, Lydersen and Laake 2015). `spss` and `stata` choose the interval of that program.
- `baptista_pike` and `exact` never cover less than the chosen level; `exact` is the wider of the two in most tables.
- `cornfield` has no continuity correction. It is solved exactly, so the last digits can differ from Stata.
- With an empty cell a ratio is 0 or infinite, and one limit of the score and exact intervals remains informative. No
  number is added to the cells, except by `gart`, which adds 1/2.

## References

- Fagerland, M. W., Lydersen, S., & Laake, P. (2015). Recommended confidence intervals for two independent binomial proportions. Statistical Methods in Medical Research, 24(2), 224-254. <https://doi.org/10.1177/0962280211415469> Used for: The comparison and recommendation of intervals.
- Newcombe, R. G. (1998). Interval estimation for the difference between independent proportions: Comparison of eleven methods. Statistics in Medicine, 17(8), 873-890. <https://doi.org/10.1002/(sici)1097-0258(19980430)17:8<873::aid-sim779>3.0.co;2-i> Used for: Intervals of the risk difference.
- Koopman, P. A. R. (1984). Confidence intervals for the ratio of two binomial proportions. Biometrics, 40(2), 513-517. <https://doi.org/10.2307/2531405> Used for: The score interval of the risk ratio.
- Fagerland, M. W. (2012). Exact and mid-p confidence intervals for the odds ratio. The Stata Journal, 12(3), 505-514. <https://doi.org/10.1177/1536867X1201200311> Used for: The Baptista-Pike intervals of the odds ratio.

## Verification

T2, compared with published values.

- Newcombe (1998), Table II: intervals of the risk difference
- Stata manual, epitab: csi and cci examples
- SAS FREQ example, high-cholesterol diet: relative risks and odds ratio
- Fagerland (2012): Baptista-Pike intervals of the odds ratio
