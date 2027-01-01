"""``general.crosstabs`` [P2] — McNemar, Cochran's Q, Mantel–Haenszel, Cohen's kappa (C-202).

Python twins of the Rust cores in ``rust-core/stat-methods-basics/src/crosstabs/``;
formulas and published values are in ``docs/literature/crosstabs.md`` and the tests
(``tests/stats/test_implementations_crosstabs.py``) twin them against statsmodels.
"""

from __future__ import annotations

import numpy as np
from scipy import stats

__all__ = ["mcnemar", "cochrans_q", "mantel_haenszel", "cohens_kappa"]

#: The 97.5% normal quantile used by the Woolf interval, as in the Rust engine.
Z_975 = 1.959963984540054


# ---------------------------------------------------------------------------
# McNemar


def mcnemar(table, level=0.95):
    """McNemar's test for paired binary measurements from a 2×2 table.

    `b` is the first row with the second column, `c` the second row with the
    first.  Returns the Edwards-corrected and uncorrected chi-squared forms
    (df = 1), the two-sided exact p-value (twice the smaller binomial tail,
    capped at 1), the paired odds ratio `b/c` and its Woolf interval.
    """
    t = np.asarray(table, dtype=float)
    if t.shape != (2, 2):
        raise ValueError("a 2x2 table is needed")
    b, c = float(t[0, 1]), float(t[1, 0])
    n = b + c
    z = float(stats.norm.ppf(0.5 + level / 2.0))
    out = {"b": b, "c": c}
    if n <= 0.0:
        out.update(
            chi2_corrected=float("nan"),
            chi2_uncorrected=float("nan"),
            p_corrected=1.0,
            p_uncorrected=1.0,
            exact_p=1.0,
            odds_ratio=float("nan"),
            or_ci=(float("nan"), float("nan")),
        )
        return out
    corrected = (abs(b - c) - 1.0) ** 2 / n
    uncorrected = (b - c) ** 2 / n
    exact_p = 1.0
    if float(n).is_integer():
        exact_p = min(1.0, 2.0 * float(stats.binom.cdf(min(b, c), int(n), 0.5)))
    if b > 0.0 and c > 0.0:
        odds_ratio = b / c
        half = Z_975 * np.sqrt(1.0 / b + 1.0 / c)
        ci = (float(np.exp(np.log(odds_ratio) - half)), float(np.exp(np.log(odds_ratio) + half)))
    else:
        odds_ratio = float("inf") if c == 0.0 else 0.0
        ci = (float("nan"), float("nan"))
    out.update(
        chi2_corrected=float(corrected),
        chi2_uncorrected=float(uncorrected),
        p_corrected=float(stats.chi2.sf(corrected, 1)),
        p_uncorrected=float(stats.chi2.sf(uncorrected, 1)),
        exact_p=float(exact_p),
        odds_ratio=float(odds_ratio),
        or_ci=ci,
    )
    return out


# ---------------------------------------------------------------------------
# Cochran's Q


def cochrans_q(table, weights=None):
    """Cochran's Q for `k` binary variables measured on the same subjects.

    `table` is subjects × variables with 0/1 entries (complete cases).  Subject
    weights count as frequencies: the statistic is the Q of the replicated data.
    For `k = 2`, Q is McNemar's uncorrected chi-squared.
    """
    x = np.asarray(table, dtype=float)
    if x.ndim != 2 or x.shape[1] < 2:
        raise ValueError("at least two binary variables are needed")
    n, k = x.shape
    if weights is None:
        w = np.ones(n)
    else:
        w = np.asarray(weights, dtype=float)
    row_sums = x.sum(axis=1)
    col_sums = (w[:, None] * x).sum(axis=0)
    numerator = (k - 1) * (k * float((col_sums**2).sum()) - float(col_sums.sum()) ** 2)
    denominator = k * float((w * row_sums).sum()) - float((w * row_sums**2).sum())
    if denominator <= 0.0:
        raise ValueError("every subject has the same result on all variables")
    q = numerator / denominator
    return {"q": float(q), "df": float(k - 1), "p": float(stats.chi2.sf(q, k - 1))}


# ---------------------------------------------------------------------------
# Mantel–Haenszel


def mantel_haenszel(tables, level=0.95):
    """Mantel–Haenszel common odds ratio over strata of 2×2 tables.

    Each stratum is `[[a, b], [c, d]]` (rows exposure, columns outcome; `a` =
    exposed with event).  Returns the Mantel–Haenszel odds ratio with the
    Robins–Breslow–Greenland interval, and the Cochran–Mantel–Haenszel statistic
    in uncorrected and continuity-corrected forms (df = 1).  Strata with `n <= 1`
    or a constant margin contribute nothing to the CMH statistic.
    """
    strata = [np.asarray(t, dtype=float) for t in tables]
    r_sum = s_sum = 0.0
    diff_sum = var_sum = 0.0
    terms = []
    for t in strata:
        a, b = t[0, 0], t[0, 1]
        c, d = t[1, 0], t[1, 1]
        n = a + b + c + d
        if n <= 0.0:
            continue
        r_i = a * d / n
        s_i = b * c / n
        p_i = (a + d) / n
        q_i = (b + c) / n
        terms.append((r_i, s_i, p_i, q_i))
        r_sum += r_i
        s_sum += s_i
        if n > 1.0:
            n1 = a + b
            m1 = a + c
            diff_sum += a - n1 * m1 / n
            var_sum += n1 * (n - n1) * m1 * (n - m1) / (n * n * (n - 1.0))
    if s_sum <= 0.0:
        raise ValueError("the common odds ratio is not defined")
    odds_ratio = r_sum / s_sum
    var_log = (
        sum(p * r for r, _, p, _ in terms) / (2.0 * r_sum**2)
        + sum(p * s + q * r for r, s, p, q in terms) / (2.0 * r_sum * s_sum)
        + sum(q * s for _, s, _, q in terms) / (2.0 * s_sum**2)
    )
    z = float(stats.norm.ppf(0.5 + level / 2.0))
    half = z * np.sqrt(var_log)
    ci = (float(np.exp(np.log(odds_ratio) - half)), float(np.exp(np.log(odds_ratio) + half)))
    cmh = diff_sum**2 / var_sum if var_sum > 0.0 else float("nan")
    cmh_corrected = (abs(diff_sum) - 0.5) ** 2 / var_sum if var_sum > 0.0 else float("nan")
    return {
        "odds_ratio": float(odds_ratio),
        "or_ci": ci,
        "var_log_or": float(var_log),
        "cmh": float(cmh),
        "cmh_p": float(stats.chi2.sf(cmh, 1)) if var_sum > 0.0 else float("nan"),
        "cmh_corrected": float(cmh_corrected),
        "cmh_corrected_p": float(stats.chi2.sf(cmh_corrected, 1)) if var_sum > 0.0 else float("nan"),
        "strata": len(terms),
    }


# ---------------------------------------------------------------------------
# Cohen's kappa


def cohens_kappa(table):
    """Cohen's kappa for two raters, with the Fleiss–Cohen–Everitt variance.

    `table` is the square contingency table of paired ratings (same category
    order for both raters).  Returns kappa, its large-sample variance and
    standard error, the z statistic under the null variance (Cohen 1960), and
    the normal interval `kappa ± 1.96·SE` cut off at [-1, 1].
    """
    t = np.asarray(table, dtype=float)
    if t.ndim != 2 or t.shape[0] != t.shape[1]:
        raise ValueError("a square table is needed")
    n_total = t.sum()
    if n_total <= 0.0:
        raise ValueError("the table is empty")
    p = t / n_total
    k = p.shape[0]
    row = p.sum(axis=1)
    col = p.sum(axis=0)
    p_o = float(np.trace(p))
    p_e = float(row @ col)
    if p_e >= 1.0:
        raise ValueError("kappa is undefined when p_e = 1")
    kappa = (p_o - p_e) / (1.0 - p_e)
    # Fleiss, Cohen & Everitt (1969) large-sample variance.
    diag_term = sum(p[i, i] * (1.0 - (row[i] + col[i]) * (1.0 - kappa)) ** 2 for i in range(k))
    off_term = (1.0 - kappa) ** 2 * sum(
        p[i, j] * (col[i] + row[j]) ** 2 for i in range(k) for j in range(k) if i != j
    )
    bracket = diag_term + off_term - (kappa - p_e * (1.0 - kappa)) ** 2
    var = bracket / (n_total * (1.0 - p_e) ** 2)
    var0 = (p_e + p_e**2 - float((row * col * (row + col)).sum())) / (n_total * (1.0 - p_e) ** 2)
    se = float(np.sqrt(var)) if var >= 0.0 else float("nan")
    z_stat = kappa / np.sqrt(var0) if var0 > 0.0 else float("nan")
    ci = (max(-1.0, kappa - Z_975 * se), min(1.0, kappa + Z_975 * se))
    return {
        "kappa": float(kappa),
        "var": float(var),
        "se": se,
        "var0": float(var0),
        "z": float(z_stat),
        "p": float(2.0 * stats.norm.sf(abs(z_stat))) if var0 > 0.0 else float("nan"),
        "ci": (float(ci[0]), float(ci[1])),
        "n": float(n_total),
    }
