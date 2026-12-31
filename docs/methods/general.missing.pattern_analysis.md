# Missing-value pattern analysis

Method ID: `general.missing.pattern_analysis`. Profiles: `neutral`, `spss`, `stata`.

Counts of missing values per variable and of the distinct missing-value patterns across the variables, on all cases: complete cases, missing counts and percentages per variable, and the pattern frequencies with their percentages and cumulative percentages.

## When to use it

Use it to describe how missing values are spread over a set of variables before any analysis that needs them present. Put the variables whose missingness interests you through `variables`, at least two of them, of any type. The `summary` table counts the complete and incomplete cases, `variables` counts and percentages the missing values of each variable, and `patterns` lists every combination of missingness that occurs, with its frequency and percentage of the cases. A pattern is written as a string of digits, one per variable in the order given: `1` where the value is missing and `0` where it is present, so `100` reads as "only the first variable missing".

## Assumptions

- Every case counts; a case is complete when it has a value for every requested variable and incomplete otherwise. Only the presence or absence of values is read, never the values themselves.
- At least two distinct variables are needed; the same variable twice is not allowed.
- Patterns are ordered by decreasing frequency, ties by the pattern string in increasing order. Percentages use the cases of the split group as their base, and the cumulative percentage runs over the patterns in that order.
- A variable that is missing for every case draws a warning and contributes a `1` to every pattern; the tables are still computed.
- Case weights are not supported: the counts are still shown, but every percentage of a weighted split group is undefined.

## Variables

| Role | Key | Columns | Measurement level | Storage type |
|---|---|---|---|---|
| Variables | `variables` | 2 or more | any | any |

## Options

This method has no options.

## Output

- `summary`: one row per split group with the number of cases, the complete and incomplete cases, and the percentage incomplete.
- `variables`: one row per split group and variable with the variable name, the number of missing values and their percentage.
- `patterns`: one row per split group and observed pattern with the pattern, the number of variables missing in it, its frequency, its percentage and the cumulative percentage.

## References

- Rubin, D. B. (1976). Inference and missing data. Biometrika, 63, 581-592. <https://doi.org/10.1093/biomet/63.3.581> Used for: Missing-data patterns and mechanisms summarised by the pattern table.
- Little, R. J. A. (1988). A test of missing completely at random for multivariate data with missing values. Journal of the American Statistical Association, 83, 1198-1202. <https://doi.org/10.1080/01621459.1988.10478722> Used for: The multivariate pattern framework the table reports.

## Verification

T2, compared with published values.

- R naniar miss\_var\_summary on the R airquality data (153 cases) as printed: Ozone 37 missing (24.2%), Solar.R 7 (4.58%), the other variables none; Ozone and Solar.R missing together in 2 cases and 44 missing cells in all; counts recomputed with numpy 2.4.6 (P-103); see docs/literature/missing.md
