"""Method registry: A.8 method ID → Python implementation + metadata.

The keys are exactly the contracted IDs (``general.*``); the Rust catalogue
(``stat_methods::register_all``) carries the same IDs.  ``verification`` states
the evidence tier honestly per method (D.8): `published` for values checked
against published/SciPy/statsmodels output, `reference_impl` for an independent
recomputation, `property_only` where no trusted implementation exists.
"""

from __future__ import annotations

from . import anova, assumptions, crosstabs, descriptives, ttest

METHODS = {
    "general.assumptions.anderson_darling": {
        "function": assumptions.anderson_darling,
        "references": [
            "10.1214/aoms/1177729437",  # Anderson & Darling (1952)
            "10.2307/2286009",  # Stephens (1974)
        ],
        "verification": "published",
    },
    "general.assumptions.brown_forsythe": {
        "function": assumptions.brown_forsythe,
        "references": [
            "10.1080/01621459.1974.10482955",  # Brown & Forsythe (1974)
            "10.1080/00401706.1981.10487680",  # Conover, Johnson & Johnson (1981)
        ],
        "verification": "published",
    },
    "general.assumptions.mauchly_sphericity": {
        "function": assumptions.mauchly_sphericity,
        "references": [
            "10.1214/aoms/1177731915",  # Mauchly (1940)
            "10.1007/BF02289823",  # Greenhouse & Geisser (1959)
            "10.3102/10769986001001069",  # Huynh & Feldt (1976)
        ],
        "verification": "published",
    },
    "general.assumptions.box_m": {
        "function": assumptions.box_m,
        "references": [
            "10.1093/biomet/36.3-4.317",  # Box (1949)
            "10.1002/9781118391686",  # Rencher & Christensen (2012)
        ],
        "verification": "published",
    },
    "general.assumptions.mahalanobis_outliers": {
        "function": assumptions.mahalanobis_outliers,
        "references": ["10.1007/s13171-019-00164-5"],  # Mahalanobis (1936, reprint 2018)
        "verification": "reference_impl",
    },
    "general.assumptions.little_mcar": {
        "function": assumptions.little_mcar,
        "references": [
            "10.1080/01621459.1988.10478722",  # Little (1988)
            "10.1093/biomet/63.3.581",  # Rubin (1976)
        ],
        "verification": "published",
    },
    "general.crosstabs.mcnemar": {
        "function": crosstabs.mcnemar,
        "references": ["10.1007/BF02295996"],  # McNemar (1947)
        "verification": "published",
    },
    "general.crosstabs.cochran_q": {
        "function": crosstabs.cochrans_q,
        "references": ["10.2307/2332378"],  # Cochran (1950)
        "verification": "published",
    },
    "general.crosstabs.mantel_haenszel": {
        "function": crosstabs.mantel_haenszel,
        "references": [
            "10.1093/jnci/22.4.719",  # Mantel & Haenszel (1959)
            "10.2307/2531052",  # Robins, Breslow & Greenland (1986)
        ],
        "verification": "published",
    },
    "general.crosstabs.cohens_kappa": {
        "function": crosstabs.cohens_kappa,
        "references": [
            "10.1177/001316446002000104",  # Cohen (1960)
            "10.1037/h0028106",  # Fleiss, Cohen & Everitt (1969)
        ],
        "verification": "published",
    },
    "general.descriptives.robust_location": {
        "function": descriptives.robust_location,
        "references": [
            "10.1214/aoms/1177704172",  # Hodges & Lehmann (1963)
            "10.1214/aoms/1177703732",  # Huber (1964)
        ],
        "verification": "reference_impl",
    },
    "general.descriptives.outlier_screening": {
        "function": descriptives.outlier_screening,
        "references": ["10.1080/00031305.1989.10475612"],  # Frigge et al. (1989)
        "verification": "reference_impl",
    },
    "general.descriptives.kernel_density": {
        "function": descriptives.kernel_density,
        "references": [],  # Silverman (1986); Scott (1992) — books, no DOI checked
        "verification": "reference_impl",
    },
    "general.descriptives.weighted_statistics": {
        "function": descriptives.weighted_statistics,
        "references": [],  # Kish (1965) effective sample size — book, no DOI checked
        "verification": "reference_impl",
    },
    "general.ttest.equivalence_tost": {
        "function": ttest.tost,
        "references": [
            "10.1007/BF01068419",  # Schuirmann (1987)
            "10.1177/1948550617697177",  # Lakens (2017)
        ],
        "verification": "reference_impl",
    },
    "general.ttest.one_proportion_z": {
        "function": ttest.one_proportion_z,
        "references": [
            "10.1080/01621459.1927.10502953",  # Wilson (1927)
            "10.1214/ss/1009213286",  # Brown, Cai & DasGupta (2001)
        ],
        "verification": "published",
    },
    "general.ttest.two_proportions_z": {
        "function": ttest.two_proportions_z,
        "references": [
            "10.1214/ss/1009213286",  # Brown, Cai & DasGupta (2001)
        ],
        "verification": "published",
    },
    "general.ttest.exact_binomial_test": {
        "function": ttest.exact_binomial,
        "references": [
            "10.1093/biomet/26.4.404",  # Clopper & Pearson (1934)
        ],
        "verification": "published",
    },
    "general.ttest.variance_ratio_f": {
        "function": ttest.variance_ratio_f,
        "references": [
            "10.1093/biomet/40.3-4.318",  # Box (1953)
        ],
        "verification": "reference_impl",
    },
    "general.ttest.hotelling_t2": {
        "function": ttest.hotelling_t2,
        "references": [
            "10.1214/aoms/1177732979",  # Hotelling (1931)
            "10.1002/9781118391686",  # Rencher & Christensen (2012)
        ],
        "verification": "reference_impl",
    },
    "general.anova.welch_oneway": {
        "function": anova.welch_oneway,
        "references": [
            "10.1093/biomet/38.3-4.330",  # Welch (1951)
            "10.5334/irsp.198",  # Delacre et al. (2019)
        ],
        "verification": "reference_impl",
    },
    "general.anova.repeated_measures": {
        "function": anova.repeated_measures,
        "references": [
            "10.1007/BF02289823",  # Greenhouse & Geisser (1959)
            "10.3102/10769986001001069",  # Huynh & Feldt (1970)
        ],
        "verification": "published",
    },
    "general.anova.mixed_design": {
        "function": anova.mixed_design,
        "references": [
            "10.1007/BF02289823",  # Greenhouse & Geisser (1959)
            "10.3102/10769986001001069",  # Huynh & Feldt (1970)
        ],
        "verification": "reference_impl",
    },
    "general.anova.nway_factorial": {
        "function": anova.nway_factorial,
        "references": [
            "10.1023/A:1023260610025",  # Langsrud (2003)
        ],
        "verification": "published",
    },
    "general.anova.planned_contrasts": {
        "function": anova.planned_contrast,
        "references": [
            "10.1214/aoms/1177703869",  # Abelson & Tukey (1963)
            "10.2307/2289419",  # Rosenthal & Rosnow (1987)
        ],
        "verification": "published",
    },
    "general.anova.polynomial_trend_contrasts": {
        "function": anova.polynomial_trend,
        "references": [
            "10.2307/2289419",  # Rosenthal & Rosnow (1987)
        ],
        "verification": "reference_impl",
    },
}


def get(method_id):
    """The registry entry for `method_id` (KeyError with the known IDs)."""
    try:
        return METHODS[method_id]
    except KeyError:
        raise KeyError(
            f"unknown method {method_id!r}; known: {', '.join(sorted(METHODS))}"
        ) from None
