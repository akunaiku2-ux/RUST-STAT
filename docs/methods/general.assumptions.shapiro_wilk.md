## When to use it

Use it to see whether a sample could come from a normal distribution, for example residuals or the values within each
group. It has more power than most other tests of normality, also in small samples. Read it together with the Q-Q
plot, which shows where and how the data depart. For more than 5,000 cases use the plot alone.

Do not use it as a gate that decides which test comes next. In small samples it misses departures that matter, in large
ones it reports departures that do not, and the error rate of the second test changes (Rochon et al. 2012).

## Assumptions

- The cases are independent.
- The variable is continuous. Rounded values and other ties lower W.
- Case weights are frequencies and must be whole numbers.
- For a regression or an analysis of variance, test the residuals or each group on its own, not the outcome as a whole.

## Output

- `tests`: number of cases, `W`, `V`, `z` and `p` for each variable and group. `W` is close to 1 for normal data.
  `V` is `1 - W` divided by its median for normal data, as in Stata; around 1 is unremarkable.
- For three cases `p` is exact, and `V` and `z` do not exist.
- With `ties` set to `averaged`, the default under `stata`, equal values share the score of their mean rank. That can
  change the p-value much, and the result can differ when all values change their sign. The rule reproduces printed
  Stata output; Stata does not document it in detail.
- The Q-Q plots show the values against normal scores and the line of the fitted normal distribution. They are left out
  for more than 12 groups.
