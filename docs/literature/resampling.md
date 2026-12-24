# Resampling (C-012)

- Implementation: `rust-core/stat-resample`; bounded integers and shuffling in
  `rust-core/stat-math/src/random.rs`.
- Convention: `t` is the estimate, `t*` a replicate, `B` the number of replicates, `Phi` the standard
  normal distribution function.

## Search log (2026-12-23)

| Purpose | Query | Source | Verified |
|---|---|---|---|
| Intervals, primary source and conventions | BCa bootstrap interval, bias correction and acceleration | PMC7958418 (opened); SciPy `test_resampling.py` (BSD, opened) | formulas for `z0`, `a` and both ends; ties count half; reference values |
| p-values from random permutations | permutation p-values should never be zero | abstracts and metadata of Phipson and Smyth | `(b + 1) / (m + 1)` for draws with replacement |
| Block length: algorithm and correction | Politis and White block length correction | preprint of the 2004 paper, part 1 (opened); the correction, Table 1 (search extract); `arch` source (NCSA licence, opened) | constants `2 g^2` and `4/3 g^2`, tuning constants, Table 1 |
| Wild cluster bootstrap, recent advances | fast jackknife and bootstrap methods for cluster-robust inference | arXiv 2301.04527 section 5 and arXiv 2604.02000 (opened) | the variants `C` and `S`, restricted and unrestricted |

Works known from extracts or metadata only are named in `docs/research/methods-bibliography.md`. No GPL
source was opened.

## Random streams

The generator is ChaCha20. The key holds the seed (bytes 0-7) and the number of a step of a method
(bytes 8-15), both little-endian; the nonce is the number of the replicate. A replicate uses only its own
stream. Results are collected in the order of the replicates before anything is added up. They depend
therefore neither on the number of threads nor on the order of execution.

Integers in `0..n` come from the high half of a 128-bit product, with rejection (Lemire). Orders come
from the Fisher-Yates algorithm.

## Bootstrap samples

| Scheme | Draws |
|---|---|
| independent | `n` observations |
| stratified | within every stratum as many observations as it has |
| clustered | `G` whole clusters out of `G` |
| moving blocks | starts `0..=n - b`; the last block is cut off at `n` |
| circular blocks | starts `0..n`, continued at the beginning |
| stationary | as circular, but after every observation a new block starts with probability `1/b` |

## Intervals

Quantile `p` of the sorted replicates is at position `p (B + 1)`, with linear interpolation. If the
position is below 1 or above `B`, the extreme replicate is returned and the result says so (`limited`).

```text
normal       t - bias -+ z se*                          (bias optional)
percentile   [q(alpha/2), q(1 - alpha/2)]
basic        [2t - q(1 - alpha/2), 2t - q(alpha/2)]
studentized  [t - se q_t(1 - alpha/2), t - se q_t(alpha/2)]
BCa          q(Phi(z0 + (z0 + z) / (1 - a (z0 + z)))) for z = -z_{alpha/2} and z_{alpha/2}
z0         = Phi^-1((#{t* < t} + #{t* = t} / 2) / B)
u_ki       = (n_k - 1) / n_k (mean_i t_k(i) - t_k(i))
a          = sum u^3 / (6 (sum u^2)^(3/2)),   0 if all u are 0
```

BCa is refused if `z0` is infinite, or if `1 - a (z0 + z) <= 0` at either end: the formula then has no
meaning. Replicates that are not finite are left out and counted.

## Jackknife

`bias = (n - 1)(mean_i t(i) - t)`, `se = sqrt((n - 1)/n sum (t(i) - mean)^2)`. The standard error is
inconsistent for the median and other statistics that are not smooth.

## Permutation tests

An arrangement assigns the observed labels to the observations, within strata if there are any. There are
`n! / (n_1! ... n_g!)` per stratum. If all arrangements are at most as many as the draws asked for, each is
evaluated once and `p = #{at least as extreme} / count`. Otherwise `p = (b + 1) / (m + 1)`.

- Statistics that differ by at most `1e-12` times the largest one are ties, and ties count as extreme.
- Undefined statistics count as extreme, which can only raise the p-value.
- The two-sided p-value is twice the smaller one-sided one, at most 1. Methods that need another
  definition pass a statistic that measures the distance and use the upper tail.

## Wild bootstrap weights

| Weights | Values |
|---|---|
| Rademacher | -1, 1 with probability 1/2 |
| Mammen | `(1 - sqrt 5)/2` with probability `(sqrt 5 + 1)/(2 sqrt 5)`, else `(1 + sqrt 5)/2` |
| Webb | `-+sqrt(1/2)`, `-+1`, `-+sqrt(3/2)`, each 1/6 |
| normal | standard normal |

With few clusters all `2^G` Rademacher patterns can be enumerated.

## Block length

```text
k = max(5, ceil(log10 n)),  m_max = ceil(sqrt n) + k,  limit = 2 sqrt(log10(n) / n)
m = first lag after which k autocorrelations in a row are below the limit
M = min(2 max(m, 1), m_max);   m_max if there is no such lag
w(x) = 1 for x <= 1/2, 2 (1 - x) up to 1
g = sum_{|j| <= M} w(|j|/M) R(j),   G = sum_{|j| <= M} w(|j|/M) |j| R(j)
b = (2 G^2 n / D)^(1/3),   D = 2 g^2 (stationary), 4/3 g^2 (circular)
1 <= b <= ceil(min(3 sqrt n, n/3))
```

Table 1 of the correction prints 10.23 for the circular length with `rho = -0.4` and `n = 800`, in the
journal version and in the preprint. The formulas of the same paper give 10.286: the ratio of both lengths
is always `(3/2)^(1/3)`, and the printed 8.99 times that is 10.29. The other eleven values agree. This is
probably a misprint; the value is not used as a reference and was not replaced by another.

## Reference values

- ChaCha20: RFC 8439, appendix A.1, test vector 1.
- Lady tasting tea: 1/70 and 17/70.
- Acceleration for the mouse data: 0.011008228344026734 (SciPy).
- Intervals for 16 values: R `boot` with a million replicates, as stored in SciPy, relative tolerance 0.5%.
- Everything else is compared with its definition or with a closed form.

## Limits

- The wild cluster bootstrap for linear models is not part of this crate.
- The estimated block length has only been compared with theory (Table 1 and long simulated series), not
  with another program: the reference series of `arch` needs the legacy generator of NumPy.
