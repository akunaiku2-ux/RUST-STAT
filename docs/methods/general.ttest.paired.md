# Paired-samples t test

Method ID: `general.ttest.paired`. Profiles: `neutral`, `spss`, `stata`.

## When to use it

Use it to compare the means of two measurements of the same cases, such as before and after a treatment, or of matched
pairs. Each row of the data holds both measurements. The first variable of `first` is paired with the first of `second`,
and so on.

For two groups of different cases use the independent-samples t test.

## Assumptions

- The pairs are independent of each other.
- The mean of the differences is approximately normal. The two measurements themselves need not be normal. The Q-Q plot
  shows the differences.
- Case weights are frequencies.

## Output

- `cases`: complete and incomplete pairs, and the correlation of the two measurements. Incomplete pairs do not count.
- `statistics`: mean, standard deviation and standard error of each measurement in the complete pairs.
- `tests`: the mean of the differences, first less second, with its confidence interval, `t`, degrees of freedom and `p`.
- `effects`: Cohen's d in standard deviations of the differences, often called d_z, and Hedges' g, which corrects its
  bias. Their intervals come from the noncentral t distribution.
- The last row divides by the root of the average variance of the measurements. It can be compared with d of independent
  groups. It has no interval, because the usual one has the wrong coverage when the measurements correlate (Fitts 2020).
- There is no test if all differences are equal or differ only by rounding.
- The charts are left out for more than 12 pairs.
