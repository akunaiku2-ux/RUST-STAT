"""Python twins of the Rust cores in ``rust-core/stat-methods-basics/src/anova/``.

Each function mirrors one Rust core (same formulas and guards) and is tested
in ``tests/stats/test_implementations_anova.py`` against statsmodels
(AnovaRM for repeated measures, OLS Type III for the balanced-factorial
anchor), SciPy, and independent NumPy recomputations.
"""

from __future__ import annotations

import numpy as np
from scipy import stats


def _groups_arrays(groups):
    return [np.asarray(g, dtype=float) for g in groups]


def _oneway(groups):
    arrays = _groups_arrays(groups)
    ns = np.array([a.size for a in arrays], dtype=float)
    means = np.array([a.mean() if a.size else np.nan for a in arrays])
    n_total = ns.sum()
    grand = float((ns * means).sum() / n_total) if n_total > 0 else float("nan")
    ssb = float((ns * (means - grand) ** 2).sum())
    ssw = float(sum(((a - m) ** 2).sum() for a, m in zip(arrays, means)))
    k = len(arrays)
    return {
        "ns": ns,
        "means": means,
        "k": k,
        "n": float(n_total),
        "ssb": ssb,
        "ssw": ssw,
        "df1": float(k - 1),
        "df2": float(n_total - k),
        "mse": ssw / (n_total - k) if n_total > k else float("nan"),
    }


def welch_oneway(groups):
    """Welch's F test for several means with unequal variances (1951).

    Returns None with fewer than two groups, a group of at most one case,
    or a group without variation.
    """
    arrays = _groups_arrays(groups)
    if len(arrays) < 2:
        return None
    stats_g = []
    for a in arrays:
        if a.size <= 1:
            return None
        v = float(a.var(ddof=1))
        if not v > 0.0:
            return None
        stats_g.append((float(a.size), float(a.mean()), v))
    k = float(len(stats_g))
    w = np.array([n / v for n, _, v in stats_g])
    means = np.array([m for _, m, _ in stats_g])
    total = w.sum()
    centre = float((w * means).sum() / total)
    between = float((w * (means - centre) ** 2).sum())
    spread = float(
        sum((1.0 - wi / total) ** 2 / (n - 1.0) for wi, (n, _, _) in zip(w, stats_g))
    )
    f = between / (k - 1.0) / (1.0 + 2.0 * (k - 2.0) * spread / (k * k - 1.0))
    df1 = k - 1.0
    df2 = (k * k - 1.0) / (3.0 * spread)
    return {"f": float(f), "df1": float(df1), "df2": float(df2), "p": float(stats.f.sf(f, df1, df2))}


def repeated_measures(matrix):
    """One-factor repeated-measures ANOVA (subjects x times, complete).

    Returns None with fewer than two subjects or two times, or ragged rows.
    The subject sum of squares is not tested.
    """
    y = np.asarray(matrix, dtype=float)
    if y.ndim != 2:
        return None
    n, t = y.shape
    if n < 2 or t < 2:
        return None
    grand = float(y.mean())
    ss_subject = float(t * ((y.mean(axis=1) - grand) ** 2).sum())
    ss_time = float(n * ((y.mean(axis=0) - grand) ** 2).sum())
    ss_total = float(((y - grand) ** 2).sum())
    ss_resid = ss_total - ss_subject - ss_time
    df_time = float(t - 1)
    df_resid = float((n - 1) * (t - 1))
    if ss_resid > 0.0 and df_resid > 0.0:
        f = (ss_time / df_time) / (ss_resid / df_resid)
        p = float(stats.f.sf(f, df_time, df_resid))
    else:
        f, p = float("nan"), float("nan")
    return {
        "ss_subject": ss_subject,
        "df_subject": float(n - 1),
        "ss_time": ss_time,
        "df_time": df_time,
        "ss_resid": ss_resid,
        "df_resid": df_resid,
        "f": float(f),
        "p": p,
    }


def mixed_design(groups_matrix):
    """Two-factor mixed ANOVA: between factor (groups) x within factor (times).

    ``groups_matrix`` is a list of subject-by-time matrices, one per between
    group, all with the same number of subjects (balanced, complete).
    Returns None when unbalanced or too small. The between effect is tested
    against subjects within groups; the within effects against the residual.
    """
    blocks = [np.asarray(m, dtype=float) for m in groups_matrix]
    if len(blocks) < 2 or any(b.ndim != 2 for b in blocks):
        return None
    g = len(blocks)
    n = blocks[0].shape[0]
    t = blocks[0].shape[1] if n else 0
    if any(b.shape != (n, t) for b in blocks) or n < 2 or t < 2:
        return None
    y = np.stack(blocks)  # g x n x t
    grand = float(y.mean())
    gmean = y.mean(axis=(1, 2))
    smean = y.mean(axis=2)
    tmean = y.mean(axis=(0, 1))
    gtmean = y.mean(axis=1)
    ss_total = float(((y - grand) ** 2).sum())
    ss_b = float(n * t * ((gmean - grand) ** 2).sum())
    ss_sb = float(sum(t * ((smean[gi] - gmean[gi]) ** 2).sum() for gi in range(g)))
    ss_a = float(g * n * ((tmean - grand) ** 2).sum())
    inter = gtmean - gmean[:, None] - tmean[None, :] + grand
    ss_ab = float(n * (inter**2).sum())
    ss_resid = ss_total - ss_b - ss_sb - ss_a - ss_ab
    out = {
        "ss_between": ss_b,
        "df_between": float(g - 1),
        "ss_subjects": ss_sb,
        "df_subjects": float(g * (n - 1)),
        "ss_within": ss_a,
        "df_within": float(t - 1),
        "ss_interaction": ss_ab,
        "df_interaction": float((g - 1) * (t - 1)),
        "ss_resid": ss_resid,
        "df_resid": float(g * (n - 1) * (t - 1)),
    }

    def _f(ss, df, err_ss, err_df):
        if err_ss > 0.0 and err_df > 0.0 and df > 0.0:
            f = (ss / df) / (err_ss / err_df)
            return float(f), float(stats.f.sf(f, df, err_df))
        return float("nan"), float("nan")

    out["f_between"], out["p_between"] = _f(
        ss_b, out["df_between"], ss_sb, out["df_subjects"]
    )
    out["f_within"], out["p_within"] = _f(ss_a, out["df_within"], ss_resid, out["df_resid"])
    out["f_interaction"], out["p_interaction"] = _f(
        ss_ab, out["df_interaction"], ss_resid, out["df_resid"]
    )
    return out


def _subsets(k):
    out = []
    for mask in range(1, 1 << k):
        out.append(tuple(i for i in range(k) if mask & (1 << i)))
    return out


def nway_factorial(cells):
    """Balanced complete factorial ANOVA (all main effects and interactions).

    ``cells`` maps a tuple of factor levels (one entry per factor) to the
    observations in that cell. Every combination must occur with the same
    number of cases; returns None otherwise.
    """
    if not cells:
        return None
    keys = list(cells)
    k = len(keys[0])
    if k < 2 or any(len(key) != k for key in keys):
        return None
    levels = [sorted({key[j] for key in keys}) for j in range(k)]
    counts = {len(np.asarray(cells[key], dtype=float)) for key in keys}
    expected = 1
    for lv in levels:
        expected *= len(lv)
    if len(keys) != expected or len(counts) != 1:
        return None
    n_rep = counts.pop()
    arrays = {
        key: np.asarray(cells[key], dtype=float) for key in keys
    }
    cell_mean = {key: float(a.mean()) for key, a in arrays.items()}
    ss_error = float(
        sum(((a - cell_mean[key]) ** 2).sum() for key, a in arrays.items())
    )
    df_error = float(len(keys) * (n_rep - 1))
    n_total = len(keys) * n_rep

    def marginal(term):
        others = [j for j in range(k) if j not in term]
        result = {}
        for combo in _cartesian([levels[j] for j in term]):
            sel = [
                cell_mean[key]
                for key in keys
                if tuple(key[j] for j in term) == combo
            ]
            result[combo] = float(np.mean(sel))
        return result

    def effect(term):
        # Moebius inversion over subsets of the term.
        out = {}
        for combo in _cartesian([levels[j] for j in term]):
            value = 0.0
            for r in range(len(term) + 1):
                for sub in _choose(term, r):
                    sign = -1.0 if (len(term) - r) % 2 else 1.0
                    value += sign * _marginal_at(marginal(sub), sub, term, combo, levels)
            out[combo] = value
        return out

    def _marginal_at(marg, sub, term, combo, levels_all):
        # Mean over the term's levels with the levels outside `sub` fixed at the combo values,
        # averaged over the complement levels: equal to the marginal mean at the projection.
        proj = tuple(combo[term.index(j)] for j in sub)
        return marg[proj]

    terms = []
    ms_error = ss_error / df_error if df_error > 0 else float("nan")
    for term in _subsets(k):
        eff = effect(term)
        per_cell = n_total / float(np.prod([len(levels[j]) for j in term]))
        ss = float(per_cell * sum(v * v for v in eff.values()))
        df = float(np.prod([len(levels[j]) - 1 for j in term]))
        if ms_error > 0.0 and df_error > 0.0:
            f = (ss / df) / ms_error
            p = float(stats.f.sf(f, df, df_error))
        else:
            f, p = float("nan"), float("nan")
        terms.append({"term": term, "ss": ss, "df": df, "f": float(f), "p": p})
    return {
        "terms": terms,
        "ss_error": ss_error,
        "df_error": df_error,
        "n_rep": int(n_rep),
        "levels": levels,
    }


def _cartesian(lists):
    if not lists:
        yield ()
        return
    for first in lists[0]:
        for rest in _cartesian(lists[1:]):
            yield (first,) + rest


def _choose(items, r):
    if r == 0:
        yield ()
        return
    if r > len(items):
        return
    for i in range(len(items)):
        for rest in _choose(items[i + 1:], r - 1):
            yield (items[i],) + rest


def _contrast_ss(groups, coefficients):
    info = _oneway(groups)
    c = np.asarray(coefficients, dtype=float)
    estimate = float((c * info["means"]).sum())
    denom = float((c * c / info["ns"]).sum())
    if info["df2"] <= 0.0 or not denom > 0.0:
        return None
    ss = estimate * estimate / denom
    se = float(np.sqrt(info["mse"] * denom)) if info["mse"] > 0.0 else float("nan")
    t = estimate / se if se > 0.0 else float("nan")
    f = ss / info["mse"] if info["mse"] > 0.0 else float("nan")
    p = float(stats.f.sf(f, 1.0, info["df2"])) if f == f else float("nan")
    return {
        "estimate": estimate,
        "se": se,
        "t": float(t),
        "f": float(f),
        "ss": float(ss),
        "df": float(info["df2"]),
        "p": p,
        "ssb": info["ssb"],
        "mse": info["mse"],
    }


def planned_contrast(groups, coefficients):
    """One planned contrast of one-way group means against the pooled error.

    Returns None when the coefficients do not match the groups, do not sum
    to zero, or leave no error degrees of freedom.
    """
    arrays = _groups_arrays(groups)
    if len(arrays) < 2:
        return None
    c = np.asarray(coefficients, dtype=float)
    if c.size != len(arrays) or abs(float(c.sum())) > 1e-9 * max(1.0, float(np.abs(c).sum())):
        return None
    return _contrast_ss(arrays, c)


def contrast_coefficients(kind, k, custom=None):
    """Coefficient rows (name, vector) for a planned-contrast kind, mirroring the Rust generators."""
    if k < 2:
        return []
    rows = []
    if kind == "custom":
        if custom is None:
            return []
        c = [float(x) for x in custom]
        if len(c) != k:
            return []
        return [("custom", c)]
    if kind == "helmert":
        for j in range(1, k):
            c = [0.0] * k
            for i in range(j):
                c[i] = 1.0
            c[j] = -float(j)
            rows.append((f"helmert {j}", c))
    elif kind == "deviation":
        for j in range(k - 1):
            c = [-1.0] * k
            c[j] = float(k - 1)
            rows.append((f"deviation {j + 1}", c))
    elif kind == "simple":
        for j in range(1, k):
            c = [0.0] * k
            c[0] = -1.0
            c[j] = 1.0
            rows.append((f"simple {j + 1}", c))
    elif kind == "difference":
        for j in range(1, k):
            c = [0.0] * k
            c[j] = 1.0
            for i in range(j):
                c[i] = -1.0 / j
            rows.append((f"difference {j + 1}", c))
    elif kind == "repeated":
        for j in range(1, k):
            c = [0.0] * k
            c[j - 1] = -1.0
            c[j] = 1.0
            rows.append((f"repeated {j + 1}", c))
    return rows


def _gram_polynomials(k):
    """Orthonormal polynomial vectors for equally spaced levels 0..k-1 (degrees 1..k-1)."""
    x = np.arange(k, dtype=float)
    basis = []
    for degree in range(k):
        v = x**degree
        for u in basis:
            v = v - float(v @ u) * u
        norm = float(np.sqrt(v @ v))
        if norm == 0.0:
            continue
        v = v / norm
        # Sign convention: the leading coefficient (of x^degree) is positive.
        # For equally spaced points the value at the last point has that sign.
        if degree > 0 and v[-1] < 0.0:
            v = -v
        basis.append(v)
    return basis


def polynomial_trend(groups, degree=None):
    """Orthogonal polynomial trend contrasts for equally spaced group levels.

    ``degree`` 0 or None gives every degree 1..k-1; a positive degree gives
    only that degree. Returns None with fewer than two groups or no error
    degrees of freedom.
    """
    arrays = _groups_arrays(groups)
    info = _oneway(arrays)
    if info["k"] < 2 or info["df2"] <= 0.0:
        return None
    polys = _gram_polynomials(info["k"])
    rows = []
    for d in range(1, info["k"]):
        if degree not in (None, 0, d):
            continue
        got = _contrast_ss(arrays, polys[d])
        if got is None:
            return None
        got["degree"] = d
        got["coefficients"] = polys[d]
        rows.append(got)
    return rows
