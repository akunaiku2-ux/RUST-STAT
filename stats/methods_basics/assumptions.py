"""``general.assumptions`` [P2] — six classical assumption tests (C-203).

Each function mirrors the Rust core of the same name in
``rust-core/stat-methods-basics/src/assumptions/`` and returns a plain ``dict`` of the
statistics the Rust method reports.  Formulas, references and verification values are
documented in ``docs/literature/assumptions.md``; the Python tests
(``tests/stats/test_implementations_assumptions.py``) twin every function against
SciPy/statsmodels or published values.

Data ingest (`multi_reader_group_exposure`): every function accepts plain sequences —
a sample is a sequence of numbers, cases are a sequence of equal-length rows, groups
are a sequence of samples (or a mapping of label → sample).  Missing values are `NaN`.
"""

from __future__ import annotations

from collections.abc import Mapping

import numpy as np
from scipy import stats
from scipy.special import log_ndtr

__all__ = [
    "anderson_darling",
    "brown_forsythe",
    "mauchly_sphericity",
    "mauchly_from_data",
    "box_m",
    "box_m_from_groups",
    "mahalanobis_outliers",
    "little_mcar",
    "complete_rows",
    "as_groups",
]


# ---------------------------------------------------------------------------
# ingest helpers


def complete_rows(rows):
    """Rows without any `NaN`, as a float array (the complete-case reader)."""
    array = np.asarray(rows, dtype=float)
    if array.size == 0:
        return array.reshape(0, 0)
    return array[~np.isnan(array).any(axis=1)]


def as_groups(groups):
    """Normalise grouped data to a list of float arrays.

    Accepts a mapping label → sample/rows or a sequence of samples (or row blocks
    for multivariate groups have to pass rows to `box_m_from_groups` instead).
    """
    if isinstance(groups, Mapping):
        items = list(groups.values())
    else:
        items = list(groups)
    return [np.asarray(item, dtype=float) for item in items]


def _distinct(values, weights):
    """Sorted distinct values with summed weights and the total weight."""
    pairs: dict[float, float] = {}
    for value, weight in zip(values, weights):
        pairs[float(value)] = pairs.get(float(value), 0.0) + float(weight)
    xs = np.array(sorted(pairs))
    ws = np.array([pairs[x] for x in xs])
    return xs, ws


# ---------------------------------------------------------------------------
# Anderson-Darling


def _marsaglia_tsang_p(adjusted: float) -> float:
    """Marsaglia–Tsang piecewise approximation of the AD(adjusted) p-value."""
    a = adjusted
    if a <= 0.2:
        return float(1.0 - np.exp(-13.436 + 101.14 * a - 223.73 * a * a))
    if a <= 0.34:
        return float(1.0 - np.exp(-8.318 + 42.796 * a - 59.938 * a * a))
    if a <= 0.6:
        return float(np.exp(0.9177 - 4.279 * a - 1.38 * a * a))
    capped = min(a, 153.0)
    return float(np.exp(1.2937 - 5.709 * capped + 0.0186 * capped * capped))


def anderson_darling(values, weights=None):
    """Anderson–Darling test of normality with estimated mean and variance.

    ``values`` may contain `NaN` (dropped with their weight).  Weights are
    frequencies in the empirical distribution and enter the grouped form of the
    statistic over distinct values, which equals the expanded statistic for
    integer weights.  At least five cases (total weight) and positive variance
    are required.  Returns ``a2``, ``adjusted`` (= A²(1 + 0.75/N + 2.25/N²), the
    Stephens (1974) finite-sample modification) and ``p`` (Marsaglia–Tsang).
    """
    values = np.asarray(values, dtype=float)
    if weights is None:
        weights = np.ones(values.shape)
    weights = np.asarray(weights, dtype=float)
    keep = ~np.isnan(values)
    xs, ws = _distinct(values[keep], weights[keep])
    total = float(ws.sum())
    if total < 5.0:
        raise ValueError("at least five cases are needed")
    mean = float((ws * xs).sum() / total)
    var = float((ws * (xs - mean) ** 2).sum() / (total - 1.0))
    if not var > 0.0:
        raise ValueError("all values are equal")
    z = (xs - mean) / np.sqrt(var)
    log_f = log_ndtr(z)
    log_s = log_ndtr(-z)
    cum = np.cumsum(ws)
    prev = cum - ws
    # Grouped coefficients: sum of (2i - 1) over the group's positions is
    # cum^2 - prev^2 for the log-F part and w(2(N - cum) + w) for the log-S part.
    coef_f = cum**2 - prev**2
    coef_s = ws * (2.0 * (total - cum) + ws)
    a2 = -total - float(((coef_f * log_f + coef_s * log_s) / total).sum())
    adjusted = a2 * (1.0 + 0.75 / total + 2.25 / total**2)
    return {"a2": a2, "adjusted": adjusted, "p": _marsaglia_tsang_p(adjusted), "n": total}


# ---------------------------------------------------------------------------
# Brown–Forsythe (Levene with median centres)


def _levene(groups, centre):
    arrays = [g[~np.isnan(g)] for g in as_groups(groups)]
    arrays = [a for a in arrays if a.size > 0]
    if len(arrays) < 2:
        raise ValueError("at least two groups are needed")
    centres = [np.median(a) if centre == "median" else a.mean() for a in arrays]
    dev = [np.abs(a - c) for a, c in zip(arrays, centres)]
    k = len(dev)
    n_total = sum(d.size for d in dev)
    grand = np.concatenate(dev).mean()
    ss_between = sum(d.size * (d.mean() - grand) ** 2 for d in dev)
    ss_within = sum(float(((d - d.mean()) ** 2).sum()) for d in dev)
    df1 = k - 1
    df2 = n_total - k
    if ss_within <= 0.0 or df2 <= 0:
        raise ValueError("the within-group deviation sum of squares is zero")
    f_stat = (ss_between / df1) / (ss_within / df2)
    return {
        "f": float(f_stat),
        "df1": float(df1),
        "df2": float(df2),
        "p": float(stats.f.sf(f_stat, df1, df2)),
        "centre": centre,
    }


def brown_forsythe(groups):
    """Brown–Forsythe test: Levene's test on absolute deviations from group medians."""
    return _levene(groups, "median")


def levene(groups, centre="mean"):
    """Levene's test with `centre` in {"mean", "median"} (Brown–Forsythe is "median")."""
    if centre not in ("mean", "median"):
        raise ValueError("centre must be 'mean' or 'median'")
    return _levene(groups, centre)


# ---------------------------------------------------------------------------
# Mauchly's sphericity test


def _helmert(k: int) -> np.ndarray:
    """Orthonormal Helmert contrasts (rows orthogonal to the constant vector)."""
    c = np.zeros((k - 1, k))
    for r in range(1, k):
        c[r - 1, :r] = 1.0 / np.sqrt(r * (r + 1))
        c[r - 1, r] = -r / np.sqrt(r * (r + 1))
    return c


def mauchly_sphericity(covariance, cases):
    """Mauchly's sphericity test from a sample covariance matrix and its case count.

    With `k` occasions, `p = k - 1` Helmert contrasts and `M = C S C'`,
    `W = det(M) / (tr(M)/p)^p`; the chi-square transformation uses
    `c = (2p² + p + 2) / (6p)` and `df = p(p + 1)/2 - 1`.  Also reports the
    Greenhouse–Geisser and Huynh–Feldt epsilons.  `covariance` is the usual
    divisor-`n - 1` sample covariance of `cases` complete cases.
    """
    s = np.asarray(covariance, dtype=float)
    k = s.shape[0]
    if s.shape != (k, k) or k < 3:
        raise ValueError("at least three variables are needed")
    n = float(cases)
    if not n > k:
        raise ValueError("more cases than variables are needed")
    p = k - 1
    m = _helmert(k) @ s @ _helmert(k).T
    evals = np.linalg.eigvalsh(m)
    if evals[0] <= 0.0:
        raise ValueError("the covariance matrix is singular")
    w_stat = float(np.linalg.det(m) / (np.trace(m) / p) ** p)
    c = (2 * p * p + p + 2) / (6 * p)
    chi2 = float(-(n - 1.0 - c) * np.log(w_stat))
    df = p * (p + 1) / 2.0 - 1.0
    eps_gg = float(np.trace(m) ** 2 / ((k - 1) * np.trace(m @ m)))
    denom = (k - 1) * (n - 1.0 - (k - 1) * eps_gg)
    if denom > 0.0:
        eps_hf = min(1.0, (n * (k - 1) * eps_gg - 2.0) / denom)
    else:
        eps_hf = 1.0
    return {
        "w": w_stat,
        "chi2": chi2,
        "df": float(df),
        "p": float(stats.chi2.sf(chi2, df)) if chi2 > 0.0 else 1.0,
        "epsilon_gg": eps_gg,
        "epsilon_hf": float(eps_hf),
        "n": n,
    }


def mauchly_from_data(rows):
    """Mauchly's test of complete cases in `rows` (divisor-`n - 1` covariance)."""
    complete = complete_rows(rows)
    if complete.shape[1] < 3:
        raise ValueError("at least three variables are needed")
    cov = np.cov(complete, rowvar=False, ddof=1)
    return mauchly_sphericity(cov, complete.shape[0])


# ---------------------------------------------------------------------------
# Box's M


def box_m(covariances, sizes):
    """Box's M test of equal covariance matrices from per-group covariances/sizes.

    Both approximations of Box (1949): the chi-square form `chi2 = (1 - c1) M`
    with `df = (g - 1) p (p + 1) / 2`, and the F forms — when `c2 > c1²`,
    `F = (1 - c1 - a1/a2) M / a1` with `a1 = df`, `a2 = (a1 + 2)/|c2 - c1²|`;
    otherwise `F = a2 M / (a1 (b - M))` with `b = a2 / (1 - c1 + 2/a2)`, and
    `M >= b` gives `F = inf`, `p = 0`.  Covariances use divisor `n - 1`; every
    group needs more cases than variables.
    """
    covs = [np.asarray(c, dtype=float) for c in covariances]
    ns = [float(n) for n in sizes]
    g = len(covs)
    if g < 2:
        raise ValueError("at least two groups are needed")
    p = covs[0].shape[0]
    if any(n <= p for n in ns):
        raise ValueError("each group needs more cases than variables")
    total = sum(ns)
    pooled = sum((n - 1.0) * s for s, n in zip(covs, ns)) / (total - g)
    logdets = []
    for s in covs + [pooled]:
        sign, logdet = np.linalg.slogdet(s)
        if sign <= 0:
            raise ValueError("a covariance matrix is singular")
        logdets.append(logdet)
    m_stat = (total - g) * logdets[-1] - sum((n - 1.0) * ld for n, ld in zip(ns, logdets[:-1]))
    c1 = (sum(1.0 / (n - 1.0) for n in ns) - 1.0 / (total - g)) * (2 * p * p + 3 * p - 1) / (
        6 * (p + 1) * (g - 1)
    )
    df = (g - 1) * p * (p + 1) / 2.0
    chi2 = (1.0 - c1) * m_stat
    c2 = (sum(1.0 / (n - 1.0) ** 2 for n in ns) - 1.0 / (total - g) ** 2) * (p - 1) * (p + 2) / (
        6 * (g - 1)
    )
    a1 = df
    a2 = (a1 + 2.0) / abs(c2 - c1**2)
    if c2 > c1**2:
        f_stat = (1.0 - c1 - a1 / a2) * m_stat / a1
        df2 = a2
    else:
        b = a2 / (1.0 - c1 + 2.0 / a2)
        if m_stat >= b:
            f_stat = float("inf")
        else:
            f_stat = a2 * m_stat / (a1 * (b - m_stat))
        df2 = a2
    return {
        "m": float(m_stat),
        "chi2": float(chi2),
        "df": float(df),
        "chi2_p": float(stats.chi2.sf(chi2, df)),
        "f": float(f_stat),
        "df1": float(a1),
        "df2": float(df2),
        "f_p": 0.0 if np.isinf(f_stat) else float(stats.f.sf(f_stat, a1, a2)),
    }


def box_m_from_groups(groups):
    """Box's M of grouped complete cases: a mapping or sequence of row blocks."""
    blocks = as_groups(groups)
    covs = []
    sizes = []
    for block in blocks:
        complete = complete_rows(block)
        covs.append(np.cov(complete, rowvar=False, ddof=1))
        sizes.append(complete.shape[0])
    return box_m(covs, sizes)


# ---------------------------------------------------------------------------
# Mahalanobis distances


def mahalanobis_outliers(rows):
    """Squared Mahalanobis distances of complete cases, with chi-square p-values.

    `rows` are complete cases (drop incomplete rows with `complete_rows` first,
    as the Rust method reports them as missing).  `D² = (x - x̄)' S⁻¹ (x - x̄)`
    with the divisor-`n - 1` covariance; `p` from χ² with `p` degrees of freedom
    — the usual screen, only an approximation because centre and covariance are
    estimated from the same data.
    """
    x = np.asarray(rows, dtype=float)
    n, p = x.shape
    if p == 0 or n <= p:
        raise ValueError("more complete cases than variables are needed")
    mean = x.mean(axis=0)
    cov = np.cov(x, rowvar=False, ddof=1) if p > 1 else np.array([[x.var(ddof=1)]])
    chol = np.linalg.cholesky(cov)  # raises LinAlgError when singular
    y = np.linalg.solve(chol, (x - mean).T)
    d2 = np.sum(y * y, axis=0)
    return {"d2": d2, "p": stats.chi2.sf(d2, p), "n": n, "variables": p}


# ---------------------------------------------------------------------------
# Little's MCAR test (EM)


def _pattern_loglik(x, patterns, mean, sigma):
    total = 0.0
    for observed, idx in patterns:
        sub = sigma[np.ix_(observed, observed)]
        sign, logdet = np.linalg.slogdet(sub)
        if sign <= 0:
            return None
        diff = x[np.ix_(idx, observed)] - mean[observed]
        sol = np.linalg.solve(sub, diff.T)
        total += -0.5 * (
            len(idx) * (len(observed) * np.log(2.0 * np.pi) + logdet) + float((diff.T * sol).sum())
        )
    return total


def little_mcar(rows, tol=1e-12, max_iter=10_000):
    """Little's (1988) MCAR test with EM estimates under multivariate normality.

    `rows` may contain `NaN` for missing values; all-missing rows carry no
    information and are ignored.  Means and the covariance come from EM
    (ignorable likelihood; complete-case start when it determines a positive
    definite covariance, else the diagonal of available-case variances).
    The statistic sums `n_j (x̄_j - μ_j)' Σ_j⁻¹ (x̄_j - μ_j)` over patterns with
    at least one observed variable; `df = Σ k_j - p`.
    """
    x = np.asarray(rows, dtype=float)
    if x.ndim != 2 or x.shape[1] < 2:
        raise ValueError("at least two variables are needed")
    n_rows, p = x.shape
    pattern_map: dict[tuple[int, ...], list[int]] = {}
    for i in range(n_rows):
        observed = tuple(np.where(~np.isnan(x[i]))[0])
        if not observed:
            continue
        pattern_map.setdefault(observed, []).append(i)
    patterns = [(list(key), idx) for key, idx in pattern_map.items()]
    if not patterns:
        raise ValueError("no row has an observed value")
    df = float(sum(len(obs) for obs, _ in patterns) - p)
    if df <= 0.0:
        raise ValueError("the observed patterns leave no degrees of freedom")
    pattern_means = []
    for observed, idx in patterns:
        pattern_means.append(x[np.ix_(idx, observed)].mean(axis=0))

    mean = np.empty(p)
    variance = np.empty(p)
    for j in range(p):
        observed_j = x[~np.isnan(x[:, j]), j]
        if observed_j.size < 2:
            raise ValueError("a variable has fewer than two observed values")
        mean[j] = observed_j.mean()
        variance[j] = observed_j.var(ddof=1)
        if not variance[j] > 0.0:
            raise ValueError("a variable has no variation")

    complete = x[~np.isnan(x).any(axis=1)]
    sigma = np.diag(variance)
    if complete.shape[0] >= 2:
        cov = np.cov(complete, rowvar=False, ddof=1)
        sign, _ = np.linalg.slogdet(cov)
        if sign > 0:
            sigma = cov
            mean = complete.mean(axis=0)

    n = float(sum(len(idx) for _, idx in patterns))
    ll = _pattern_loglik(x, patterns, mean, sigma)
    if ll is None:
        raise ValueError("a starting covariance is singular")
    iterations = 0
    converged = False
    for iterations in range(1, max_iter + 1):
        s1 = np.zeros(p)
        s2 = np.zeros((p, p))
        for observed, idx in patterns:
            missing = [j for j in range(p) if j not in observed]
            filled = np.tile(mean, (len(idx), 1))
            cond = np.zeros((p, p))
            if observed:
                filled[:, observed] = x[np.ix_(idx, observed)]
            if missing and observed:
                soo = sigma[np.ix_(observed, observed)]
                smo = sigma[np.ix_(missing, observed)]
                gain = np.linalg.solve(soo, smo.T)
                filled[:, missing] = mean[missing] + (x[np.ix_(idx, observed)] - mean[observed]) @ gain
                cond[np.ix_(missing, missing)] = sigma[np.ix_(missing, missing)] - smo @ gain
            elif missing:
                cond[np.ix_(missing, missing)] = sigma[np.ix_(missing, missing)]
            s1 += filled.sum(axis=0)
            s2 += filled.T @ filled + len(idx) * cond
        new_mean = s1 / n
        new_sigma = 0.5 * (s2 + s2.T) / n - np.outer(new_mean, new_mean)
        new_ll = _pattern_loglik(x, patterns, new_mean, new_sigma)
        if new_ll is None:
            raise ValueError("the EM covariance estimate is singular")
        mean, sigma = new_mean, new_sigma
        if abs(new_ll - ll) <= tol * (1.0 + abs(new_ll)):
            converged = True
            ll = new_ll
            break
        ll = new_ll

    chi2 = 0.0
    for (observed, idx), xbar in zip(patterns, pattern_means):
        sub = sigma[np.ix_(observed, observed)]
        sign, _ = np.linalg.slogdet(sub)
        if sign <= 0:
            raise ValueError("the EM covariance estimate is singular")
        diff = xbar - mean[observed]
        chi2 += len(idx) * float(diff @ np.linalg.solve(sub, diff))
    return {
        "chi2": float(chi2),
        "df": df,
        "p": float(stats.chi2.sf(chi2, df)),
        "patterns": len(patterns),
        "iterations": iterations,
        "converged": converged,
        "mean": mean,
        "covariance": sigma,
    }
