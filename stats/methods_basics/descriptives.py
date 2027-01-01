"""``general.descriptives`` [P2] cores (C-201) — Python exposure.

Mirrors the Rust cores of ``stat-methods-basics`` (``sample.rs`` quantile ranks,
``descriptives/{robust_location,outlier_screening,kernel_density,weighted_statistics}.rs``):
weighted medians use the averaged (type 2) rule, quartiles the Hyndman–Fan type 8
rule by default (type 6 `Weibull`, type 7 `Linear`, type 2 `Averaged` also accepted),
trimming counts fractional cases wholly like the Rust engine.
"""

from __future__ import annotations

import numpy as np

__all__ = [
    "percentile",
    "robust_location",
    "outlier_screening",
    "kernel_density",
    "weighted_statistics",
]

_SLACK = 8.0 * np.finfo(float).eps


def _prepare(values, weights):
    """Drop NaN values (with weights); return distinct values, weights, cumulative weights."""
    x = np.asarray(values, dtype=float)
    if weights is None:
        w = np.ones(x.shape)
    else:
        w = np.asarray(weights, dtype=float)
    keep = ~np.isnan(x)
    x, w = x[keep], w[keep]
    if x.size == 0:
        return x, w, np.array([])
    order = np.argsort(x, kind="stable")
    x, w = x[order], w[order]
    ux, inverse = np.unique(x, return_inverse=True)
    uw = np.zeros(ux.shape)
    np.add.at(uw, inverse, w)
    return ux, uw, np.cumsum(uw)


def _at(ux, cum, rank):
    """First value whose running weight is at least `rank` (Rust `Sample::at`)."""
    idx = int(np.searchsorted(cum, rank / (1.0 + _SLACK), side="left"))
    return float(ux[min(idx, ux.size - 1)])


def _after(ux, cum, rank):
    """First value whose running weight is above `rank` (Rust `Sample::after`)."""
    idx = int(np.searchsorted(cum, rank * (1.0 + _SLACK), side="right"))
    return float(ux[min(idx, ux.size - 1)])


def _percentile_prepared(ux, uw, percent, rule):
    if ux.size == 0:
        return float("nan")
    n = float(uw.sum())
    if rule == "type_2" or rule == "averaged":
        rank = n * percent / 100.0
        cum = np.cumsum(uw)
        low = _at(ux, cum, rank)
        high = _after(ux, cum, rank)
        return low + 0.5 * (high - low)
    if rule in ("type_6", "weibull"):
        position = (n + 1.0) * percent / 100.0
    elif rule in ("type_7", "linear"):
        position = ((n - 1.0) * percent + 100.0) / 100.0
    elif rule in ("type_8", "median_unbiased"):
        position = ((3.0 * n + 1.0) * percent + 100.0) / 300.0
    else:
        raise ValueError(f"unknown quantile rule: {rule}")
    position = min(max(position, 1.0), n)
    rank = np.floor(position)
    cum = np.cumsum(uw)
    low = _at(ux, cum, rank)
    high = _at(ux, cum, rank + 1.0)
    return float(low + (position - rank) * (high - low))


def percentile(values, percent, rule="type_8", weights=None):
    """Weighted percentile with the Rust engine's rank rules (type 2/6/7/8)."""
    ux, uw, _ = _prepare(values, weights)
    return _percentile_prepared(ux, uw, float(percent), rule)


def _median(values, weights=None):
    ux, uw, _ = _prepare(values, weights)
    return _percentile_prepared(ux, uw, 50.0, "type_2")


def _kept_weights(ux, uw, percent):
    """Case weights kept by trimming `percent`% at each end (fractional at the cuts)."""
    n = float(uw.sum())
    cut = n * percent / 100.0
    cum = np.cumsum(uw)
    prev = cum - uw
    kept = np.minimum(cum, n - cut) - np.maximum(prev, cut)
    kept = np.maximum(kept, 0.0)
    return kept, cut, n


def robust_location(values, weights=None, trim_percent=20.0, huber_c=1.345):
    """Median, MAD, Hodges–Lehmann, trimmed and Winsorised means, Huber's M-estimate.

    The MAD is the unscaled median absolute deviation; Huber iterates from the
    median with scale `1.4826 · MAD` (100 iterations max).  The Hodges–Lehmann
    estimator is the weighted median of Walsh averages of distinct values
    (pair of distinct values with weights a, b counts a·b times; a value with
    itself counts a(a+1)/2), limited to 2000 distinct values.
    """
    x = np.asarray(values, dtype=float)
    w = np.ones(x.shape) if weights is None else np.asarray(weights, dtype=float)
    keep = ~np.isnan(x)
    x, w = x[keep], w[keep]
    ux, uw, cum = _prepare(x, w)
    if ux.size == 0:
        raise ValueError("no values")
    median = _percentile_prepared(ux, uw, 50.0, "type_2")
    deviations = np.abs(x - median)
    mad = _median(deviations, w)

    trimmed_mean = float("nan")
    winsorised_mean = float("nan")
    kept, cut, total = _kept_weights(ux, uw, trim_percent)
    if total - 2.0 * cut > 0.0 and kept.sum() > 0.0:
        trimmed_mean = float((kept * ux).sum() / kept.sum())
        low = _after(ux, cum, cut)
        high = _at(ux, cum, total - cut)
        winsorised_mean = float((uw * np.clip(ux, low, high)).sum() / total)

    hl = float("nan")
    if ux.size <= 2000:
        walsh_v = []
        walsh_w = []
        for i in range(ux.size):
            for j in range(i, ux.size):
                walsh_v.append(0.5 * (ux[i] + ux[j]))
                walsh_w.append(uw[i] * (uw[i] + 1.0) / 2.0 if i == j else uw[i] * uw[j])
        hl = _median(np.array(walsh_v), np.array(walsh_w))

    scale = 1.4826 * mad
    huber = median
    if scale > 0.0:
        for _ in range(100):
            away = np.abs(ux - huber) / scale
            factor = np.where(away > huber_c, huber_c / np.maximum(away, 1e-300), 1.0)
            nxt = float((uw * factor * ux).sum() / (uw * factor).sum())
            done = abs(nxt - huber) <= 1e-12 * (1.0 + abs(nxt))
            huber = nxt
            if done:
                break
    return {
        "median": float(median),
        "mad": float(mad),
        "hodges_lehmann": float(hl),
        "trimmed_mean": trimmed_mean,
        "winsorised_mean": winsorised_mean,
        "huber": float(huber),
        "n": float(w.sum()),
    }


def outlier_screening(values, weights=None, fence_multiplier=1.5, extreme_multiplier=3.0, rule="type_8"):
    """Quartiles, Tukey fences and the cases beyond them with modified z-scores.

    The modified z is `0.6745 (x - median) / MAD` (Iglewicz & Hoaglin 1993);
    quartiles follow the chosen Hyndman–Fan rule (type 8 default).
    """
    x = np.asarray(values, dtype=float)
    w = np.ones(x.shape) if weights is None else np.asarray(weights, dtype=float)
    keep = ~np.isnan(x)
    x, w = x[keep], w[keep]
    if x.size == 0:
        raise ValueError("no values")
    q1 = percentile(x, 25.0, rule, w)
    median = percentile(x, 50.0, "type_2", w)
    q3 = percentile(x, 75.0, rule, w)
    iqr = q3 - q1
    mad = _median(np.abs(x - median), w)
    lower = q1 - fence_multiplier * iqr
    upper = q3 + fence_multiplier * iqr
    extreme_lower = q1 - extreme_multiplier * iqr
    extreme_upper = q3 + extreme_multiplier * iqr
    outliers = []
    for idx, value in enumerate(x):
        if value < lower or value > upper:
            z = 0.6745 * (value - median) / mad if mad > 0.0 else float("nan")
            outliers.append(
                {
                    "index": int(idx),
                    "value": float(value),
                    "modified_z": float(z),
                    "extreme": bool(value < extreme_lower or value > extreme_upper),
                }
            )
    return {
        "q1": float(q1),
        "median": float(median),
        "q3": float(q3),
        "iqr": float(iqr),
        "lower": float(lower),
        "upper": float(upper),
        "extreme_lower": float(extreme_lower),
        "extreme_upper": float(extreme_upper),
        "mad": float(mad),
        "outliers": outliers,
    }


def kernel_density(values, weights=None, bandwidth="silverman", bandwidth_value=1.0, points=512):
    """Gaussian-kernel density on a `points` grid between the extremes.

    Bandwidth rules match the Rust engine: Scott `s·N^(-1/5)`; Silverman
    `0.9·min(s, IQR8/1.34)·N^(-1/5)` with the larger part when either is zero
    (R's `bw.nrd0` convention), IQR from the type 8 rule.
    """
    x = np.asarray(values, dtype=float)
    w = np.ones(x.shape) if weights is None else np.asarray(weights, dtype=float)
    keep = ~np.isnan(x)
    x, w = x[keep], w[keep]
    if x.size == 0:
        raise ValueError("no values")
    total = float(w.sum())
    mean = float((w * x).sum() / total)
    var = float((w * (x - mean) ** 2).sum() / (total - 1.0)) if total > 1.0 else 0.0
    sd = np.sqrt(var) if var > 0.0 else 0.0
    if bandwidth == "scott":
        bw = sd * total ** (-1.0 / 5.0)
    elif bandwidth == "custom":
        bw = float(bandwidth_value)
    else:  # silverman
        iqr8 = percentile(x, 75.0, "type_8", w) - percentile(x, 25.0, "type_8", w)
        spread = iqr8 / 1.34
        base = max(sd, spread) if (sd == 0.0 or spread == 0.0) else min(sd, spread)
        bw = 0.9 * base * total ** (-1.0 / 5.0)
    if not (bw > 0.0) or not np.isfinite(bw):
        raise ValueError("the bandwidth is not positive")
    ux, uw, _ = _prepare(x, w)
    lo, hi = float(ux[0]), float(ux[-1])
    grid = np.linspace(lo, hi, int(points))
    z = (grid[:, None] - ux[None, :]) / bw
    density = (np.exp(-0.5 * z * z) @ uw) / (bw * np.sqrt(2.0 * np.pi) * total)
    return {"bandwidth": float(bw), "grid": grid, "density": density}


def weighted_statistics(values, weights=None, rule="type_8"):
    """Weighted mean, frequency- and reliability-weight variances, Kish's effective
    sample size, and weighted quartiles (unweighted when `weights` is None)."""
    x = np.asarray(values, dtype=float)
    has_weights = weights is not None
    w = np.ones(x.shape) if weights is None else np.asarray(weights, dtype=float)
    keep = ~np.isnan(x)
    x, w = x[keep], w[keep]
    if x.size == 0:
        raise ValueError("no values")
    total = float(w.sum())
    mean = float((w * x).sum() / total)
    s = float((w * (x - mean) ** 2).sum())
    sum_sq = float((w * w).sum()) if has_weights else float(x.size)
    var_frequency = s / (total - 1.0) if total > 1.0 else float("nan")
    divisor = total - sum_sq / total
    var_reliability = s / divisor if divisor > 0.0 else float("nan")
    return {
        "cases": int(x.size),
        "sum_weights": total,
        "mean": mean,
        "var_frequency": float(var_frequency),
        "var_reliability": float(var_reliability),
        "effective_n": float(total * total / sum_sq),
        "p25": float(percentile(x, 25.0, rule, w)),
        "p50": float(percentile(x, 50.0, rule, w)),
        "p75": float(percentile(x, 75.0, rule, w)),
    }
