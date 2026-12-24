## When to use it

Use it to compare the spread of a numeric variable between two or more independent groups. The version based on the
median is a good choice if you do not know the shape of the distribution. The version based on the mean has more power
for symmetric distributions without long tails; the one based on the trimmed mean suits long tails.

Do not use it to choose between the t test with and without equal variances: that changes the error rate of the t test
(Zimmerman 2004). The Welch version is a safe default for means.

## Assumptions

- The cases are independent, also between the groups.
- Normality is not required. In small samples the median version rejects somewhat too rarely.
- Case weights are frequencies.

## Output

- `cases`: valid and missing cases, number of groups, and the largest variance divided by the smallest.
- `groups`: size, mean, median, standard deviation and variance of each group.
- `tests`: an analysis of variance of the distances from the centre of each group, for four versions. The third row has
  the same `F` as the second but fewer denominator degrees of freedom, because the distances may vary more in some groups
  (Satterthwaite 1946). SPSS has such a row too; no published SPSS value was found to compare it with.
- `F` does not exist if the distances do not vary within any group, as with two cases per group.
- The box plots are left out for more than 12 comparisons.
