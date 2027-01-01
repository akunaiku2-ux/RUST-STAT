"""Python twins of the Rust cores in ``rust-core/stat-methods-basics/src/ttest/``.

Each function mirrors one Rust core exactly (same formulas, same guards
returning ``None`` where Rust returns ``None``) and is tested against
SciPy/statsmodels output and published R values in
``tests/stats/test_implementations_ttest.py``.
"""

from __future__ import annotations

import numpy as np
from scipy import stats


def _contrast(a, b, equal_var):
    """Difference a - b with pooled or Welch (Satterthwaite) standard error."""
    a = np.asarray(a, dtype=float)
    b = np.asarray(b, dtype=float)
    na, nb = a.size, b.size
    if na < 2 or nb < 2:
        return None
    ma, mb = a.mean(), b.mean()
    va, vb = a.var(ddof=1), b.var(ddof=1)
    if equal_var:
        df = na + nb - 2.0
        sp2 = ((na - 1) * va + (nb - 1) * vb) / df
        se = float(np.sqrt(sp2 * (1.0 / na + 1.0 / nb)))
    else:
        sa, sb = va / na, vb / nb
        se = float(np.sqrt(sa + sb))
        df = (sa + sb) ** 2 / (sa**2 / (na - 1) + sb**2 / (nb - 1)) if se > 0 else float("nan")
    if not se > 0.0:
        return None
    return float(ma - mb), se, float(df)


def tost(a, b, low, upp, equal_var=False):
    """Two one-sided t tests for equivalence of two independent means.

    H0: diff <= low or diff >= upp, against low < diff < upp, where
    diff = mean(a) - mean(b). Returns None without variation, with fewer
    than two cases in a group, or when low >= upp.
    """
    if not low < upp:
        return None
    found = _contrast(a, b, equal_var)
    if found is None:
        return None
    diff, se, df = found
    law = stats.t(df)
    t_low = (diff - low) / se
    t_upp = (diff - upp) / se
    p_low = float(law.sf(t_low))
    p_upp = float(law.cdf(t_upp))
    return {
        "diff": diff,
        "se": se,
        "df": df,
        "t_low": float(t_low),
        "p_low": p_low,
        "t_upp": float(t_upp),
        "p_upp": p_upp,
        "p_tost": max(p_low, p_upp),
    }


def _p_value(z, alternative, cdf):
    """Two-sided is twice the smaller tail (capped); cdf is the centre-based tail."""
    if alternative == "less":
        return float(cdf)
    if alternative == "greater":
        return float(1.0 - cdf)
    return float(min(1.0, 2.0 * min(cdf, 1.0 - cdf)))


def one_proportion_z(count, n, pi0, alternative="two-sided", level=0.95):
    """Score z test for one proportion, with the Wilson interval.

    The statistic uses the standard error under the null hypothesis, as
    R's ``prop.test(..., correct = FALSE)`` does; the interval inverts the
    score test. Returns None unless 0 < pi0 < 1 and 0 <= count <= n, n > 0.
    """
    if not (n > 0 and 0.0 < pi0 < 1.0 and 0.0 <= count <= n):
        return None
    phat = count / n
    se0 = float(np.sqrt(pi0 * (1.0 - pi0) / n))
    z = float((phat - pi0) / se0)
    p = _p_value(z, alternative, stats.norm.cdf(z))
    alpha = 1.0 - level
    zc = float(stats.norm.ppf(1.0 - alpha / 2.0))
    denom = 1.0 + zc * zc / n
    centre = (phat + zc * zc / (2.0 * n)) / denom
    half = zc * np.sqrt(phat * (1.0 - phat) / n + zc * zc / (4.0 * n * n)) / denom
    return {
        "phat": float(phat),
        "se_null": se0,
        "z": z,
        "p": p,
        "ci_low": float(centre - half),
        "ci_high": float(centre + half),
    }


def two_proportions_z(x1, n1, x2, n2, alternative="two-sided", level=0.95):
    """Pooled z test for two independent proportions, unpooled Wald interval.

    The test statistic uses the pooled proportion under the null; the
    interval for the difference uses the unpooled standard error, as
    statsmodels ``confint_proportions_2indep(method="wald")`` does.
    Returns None for invalid counts or a pooled proportion of 0 or 1.
    """
    if not (n1 > 0 and n2 > 0 and 0.0 <= x1 <= n1 and 0.0 <= x2 <= n2):
        return None
    p1, p2 = x1 / n1, x2 / n2
    pooled = (x1 + x2) / (n1 + n2)
    se_pool = float(np.sqrt(pooled * (1.0 - pooled) * (1.0 / n1 + 1.0 / n2)))
    if not se_pool > 0.0:
        return None
    diff = float(p1 - p2)
    z = float(diff / se_pool)
    p = _p_value(z, alternative, stats.norm.cdf(z))
    se = float(np.sqrt(p1 * (1.0 - p1) / n1 + p2 * (1.0 - p2) / n2))
    zc = float(stats.norm.ppf(1.0 - (1.0 - level) / 2.0))
    return {
        "p1": float(p1),
        "p2": float(p2),
        "diff": diff,
        "se": se,
        "z": z,
        "p": p,
        "ci_low": float(diff - zc * se),
        "ci_high": float(diff + zc * se),
    }


def exact_binomial(count, n, pi0, alternative="two-sided", level=0.95):
    """Exact binomial test (R ``binom.test`` semantics) with the
    Clopper-Pearson interval. Returns None for invalid inputs.
    """
    if not (n > 0 and 0.0 < pi0 < 1.0 and 0.0 <= count <= n):
        return None
    if float(count) != int(count) or float(n) != int(n):
        return None
    count, n = int(count), int(n)
    pmf = stats.binom.pmf(np.arange(n + 1), n, pi0)
    if alternative == "less":
        p = float(pmf[: count + 1].sum())
    elif alternative == "greater":
        p = float(pmf[count:].sum())
    else:
        p = float(min(1.0, pmf[pmf <= pmf[count] * (1.0 + 1e-7)].sum()))
    alpha = 1.0 - level
    if alternative == "less":
        lo = 0.0
        hi = 1.0 if count == n else float(stats.beta.ppf(1.0 - alpha, count + 1, n - count))
    elif alternative == "greater":
        lo = 0.0 if count == 0 else float(stats.beta.ppf(alpha, count, n - count + 1))
        hi = 1.0
    else:
        lo = 0.0 if count == 0 else float(stats.beta.ppf(alpha / 2.0, count, n - count + 1))
        hi = 1.0 if count == n else float(stats.beta.ppf(1.0 - alpha / 2.0, count + 1, n - count))
    return {
        "phat": count / n,
        "p": p,
        "ci_low": float(lo),
        "ci_high": float(hi),
    }


def variance_ratio_f(var1, n1, var2, n2, ratio0=1.0, alternative="two-sided", level=0.95):
    """F test for the ratio of two variances against `ratio0`, with the
    interval from the F quantiles. Returns None without variation, with
    fewer than two cases in a group, or for a non-positive `ratio0`.
    """
    if not (n1 >= 2 and n2 >= 2 and var1 > 0.0 and var2 > 0.0 and ratio0 > 0.0):
        return None
    ratio = float(var1 / var2)
    f = ratio / ratio0
    d1, d2 = float(n1 - 1), float(n2 - 1)
    law = stats.f(d1, d2)
    if alternative == "less":
        p = float(law.cdf(f))
    elif alternative == "greater":
        p = float(law.sf(f))
    else:
        p = float(min(1.0, 2.0 * min(law.cdf(f), law.sf(f))))
    alpha = 1.0 - level
    return {
        "ratio": ratio,
        "f": float(f),
        "df1": d1,
        "df2": d2,
        "p": p,
        "ci_low": float(ratio / law.ppf(1.0 - alpha / 2.0)),
        "ci_high": float(ratio / law.ppf(alpha / 2.0)),
    }


def _f_p(f, alternative, cdf):
    return _p_value(f, alternative, cdf)


def hotelling_t2(rows, mu0=0.0):
    """One-sample Hotelling T^2 of the mean vector against `mu0` (a scalar
    applied to every variable, or a vector). Returns None with singular
    covariance or at most as many complete cases as variables.
    """
    x = np.asarray(rows, dtype=float)
    if x.ndim != 2:
        return None
    n, p = x.shape
    if p == 0 or n <= p:
        return None
    mu = np.broadcast_to(np.asarray(mu0, dtype=float), (p,))
    cov = np.cov(x, rowvar=False)
    try:
        sol = np.linalg.solve(cov, x.mean(axis=0) - mu)
    except np.linalg.LinAlgError:
        return None
    t2 = float(n * (x.mean(axis=0) - mu) @ sol)
    f = float((n - p) / (p * (n - 1)) * t2)
    return {
        "t2": t2,
        "f": f,
        "df1": float(p),
        "df2": float(n - p),
        "p": float(stats.f.sf(f, p, n - p)),
    }
