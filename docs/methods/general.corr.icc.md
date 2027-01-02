# Intraclass correlation

Method ID: `general.corr.icc`. Profiles: `neutral`, `spss`, `stata`.

The intraclass correlation of subjects rated by several raters from the subjects-by-raters table: all six Shrout-Fleiss and McGraw-Wong forms with F tests and F intervals.

## When to use it

Use it for inter-rater reliability: subjects (rows) rated by several raters, given as the `raters` variables, one column per rater. All six Shrout-Fleiss/McGraw-Wong forms are reported; the Model, Measurement and Definition options select the headline form (default two-way random raters, single measurement, absolute agreement).

## Assumptions

- Only subjects complete on every rater are used; a subject with any missing rating drops out entirely. Case weights are not supported.
- The rater/measurement errors are (approximately) normal and homoscedastic for the F tests and the intervals.
- Absolute agreement under the mixed model is not estimable with fixed raters; those cells carry a reason. Choose the two-way random model, or a consistency definition (then the mixed forms are ICC(3,1) and ICC(3,k)).

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Raters | `raters` | 1 or more | any | number, whole number, true or false |

## Options

| Option | Key | Values | Default |
|---|---|---|---|
| Confidence level (%) | `confidence_level` | number, 1 to 99.999 | `95.0` |
| Model | `model` | `one_way`, `two_way_random`, `two_way_mixed` | `two_way_random` |
| Measurement | `measure` | `single`, `average` | `single` |
| Definition | `definition` | `absolute`, `consistency` | `absolute` |

## Output

- `cases`: subjects used and incomplete cases.
- `anova`: the decomposition of the selected model: source, sum of squares, degrees of freedom, mean square, F and p-value.
- `forms`: all six ICC forms with their intervals, the headline form first in the summary order of the tests table.
- `tests`: the six forms with the subjects-effect F statistic, its two degrees of freedom, and the p-value.

## References

- Shrout, P. E., & Fleiss, J. L. (1979). Intraclass correlations: Uses in assessing rater reliability. Psychological Bulletin, 86(2), 420-428. <https://doi.org/10.1037/0033-2909.86.2.420> Used for: The ICC(1,1) to ICC(3,k) forms from the ANOVA mean squares.
- McGraw, K. O., & Wong, S. P. (1996). Forming inferences about some intraclass correlation coefficients. Psychological Methods, 1(1), 30-46. <https://doi.org/10.1037/1082-989x.1.1.30> Used for: Confidence intervals for the ICC with Satterthwaite degrees of freedom for absolute agreement.

## Verification

T2, compared with published values.

- All six forms and McGraw-Wong intervals recomputed with pingouin 0.7.0 intraclass\_corr; mean squares from the two-way decomposition checked by hand
