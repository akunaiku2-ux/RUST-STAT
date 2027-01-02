# STATUS proyek Nalar

Dihasilkan `cargo xtask status` (workflow `autofix`). Jangan diedit dengan tangan.

## Tugas per ledger

| Ledger | TODO | IN_PROGRESS | DONE | BLOCKED_EXTERNAL | DELEGATED:AGEN-2 |
|---|---|---|---|---|---|
| AGEN-1 | 76 | 0 | 36 | 0 | 182 |
| AGEN-2 | 120 | 0 | 61 | 1 | 0 |

## Tugas AGEN-1 per topi

| Topi | DONE | Belum |
|---|---|---|
| PLATFORM | 18 | 23 |
| MIGRASI | 1 | 0 |
| RISET | 1 | 0 |
| CORE | 6 | 5 |
| APP | 10 | 42 |
| GABUNGAN | 0 | 6 |

## Aktif dan berikutnya

| Agen | Aktif | Berikutnya |
|---|---|---|
| AGEN-1 | - | A-009 Gerbang kelayakan kerangka UI; A-010 `app-engine-api` dan `app-platform-api`; A-011 `app-designsystem` |
| AGEN-2 | - | P-201 Data referensi independen: C-201 sampai C-208; C-210 Metode `general.corr` [P2]: 8 ID; C-211 Metode `general.reliability` [P2]: 2 ID |

## Jurnal terakhir

- AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2026-12-31 UTC), closeout P-006.1
- AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2026-12-31 UTC), P-006.1 mulai
- AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2026-12-31 UTC), merged-main dan publikasi Nightly P-041
- AGEN-2: 2026-12-25 09:22 UTC, C-107: `general.nonpar` [P1] selesai
- AGEN-2: 2026-12-25 08:14 UTC, C-106: `general.posthoc` [P1] selesai
- AGEN-2: 2026-12-24 12:30 UTC, C-105: `general.anova` [P1] selesai

## Mutu

| Ukuran | Nilai |
|---|---|
| `purity src` | lulus |
| `purity deps` | lulus |
| Verifikasi referensi | belum ada (P-011, P-012) |
| Ukuran/hash biner x86_64-pc-windows-msvc (debug) | 1800704 bytes; SHA-256 `278dd4daf75f408480354257deac910c7ed613fb0c55fde5511ed41571897bce` |
| Waktu mulai x86_64-pc-windows-msvc (debug) | 61.982 ms; metric `WaitForInputIdle`; P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264704; intentional portable product change; supersedes P-010-DEBUG-X64-BASELINE-003 |
| Ukuran/hash biner aarch64-pc-windows-msvc (debug) | 1446400 bytes; SHA-256 `b79ee0b52ce6bac5f1147ac9e1eefe76375c3424557734b5777f40a674e9679a` |
| Waktu mulai aarch64-pc-windows-msvc (debug) | 215.573 ms; metric `WaitForInputIdle`; P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264712; intentional portable product change; supersedes P-010-DEBUG-ARM64-BASELINE-003 |
| Ukuran/hash biner x86_64-pc-windows-msvc (release) | 833536 bytes; SHA-256 `ab78537d0a32e0f573f7fd739acfdd91a87844cf6ea5b0c24bd478058c993014` |
| Waktu mulai x86_64-pc-windows-msvc (release) | 52.206 ms; metric `WaitForInputIdle`; P-041 hosted release e4da6cb: dev 52977830620/job/164029363868; development identity; reference only; supersedes P-041-RELEASE-X64-REFERENCE-001 |
| Ukuran/hash biner aarch64-pc-windows-msvc (release) | 699392 bytes; SHA-256 `8482408c99e31a78ffc50c29e66557dcf406974fca5b59ae07917e7326ed2f02` |
| Waktu mulai aarch64-pc-windows-msvc (release) | 302.383 ms; metric `WaitForInputIdle`; P-041 hosted release e4da6cb: dev 52977129023/job/164027048537; development identity; reference only; supersedes P-041-RELEASE-ARM64-REFERENCE-001 |

## Katalog metode

<!-- method-catalog:begin -->
`implemented` berarti metode ada dalam registrasi mesin (C-002); `planned` berarti belum ada.
Ini status katalog, bukan klaim seluruh DoI B.8 atau release readiness.

| Cakupan | implemented | planned | Total |
|---|---|---|---|
| A.8 | 194 | 688 | 882 |
| Additions AGEN-2 | 0 | 0 | 0 |
| Katalog total | 194 | 688 | 882 |

| Prioritas | A.8 implemented | A.8 planned | Additions implemented | Additions planned | Total |
|---|---|---|---|---|---|
| P1 | 143 | 0 | 0 | 0 | 143 |
| P2 | 51 | 262 | 0 | 0 | 313 |
| P3 | 0 | 426 | 0 | 0 | 426 |
| Total | 194 | 688 | 0 | 0 | 882 |

| ID | Tier | Famili | Prioritas | Status katalog | Sumber |
|---|---|---|---|---|---|
| `general.descriptives.summary` | general | descriptives | P1 | `implemented` | A.8 |
| `general.descriptives.explore` | general | descriptives | P1 | `implemented` | A.8 |
| `general.descriptives.frequencies` | general | descriptives | P1 | `implemented` | A.8 |
| `general.descriptives.proportion_confidence_intervals` | general | descriptives | P1 | `implemented` | A.8 |
| `general.descriptives.robust_location` | general | descriptives | P2 | `implemented` | A.8 |
| `general.descriptives.outlier_screening` | general | descriptives | P2 | `implemented` | A.8 |
| `general.descriptives.kernel_density` | general | descriptives | P2 | `implemented` | A.8 |
| `general.descriptives.weighted_statistics` | general | descriptives | P2 | `implemented` | A.8 |
| `general.descriptives.ratio_statistics` | general | descriptives | P3 | `planned` | A.8 |
| `general.crosstabs.association` | general | crosstabs | P1 | `implemented` | A.8 |
| `general.crosstabs.risk_odds_ratio` | general | crosstabs | P1 | `implemented` | A.8 |
| `general.crosstabs.mcnemar` | general | crosstabs | P2 | `implemented` | A.8 |
| `general.crosstabs.cochran_q` | general | crosstabs | P2 | `implemented` | A.8 |
| `general.crosstabs.mantel_haenszel` | general | crosstabs | P2 | `implemented` | A.8 |
| `general.crosstabs.cohens_kappa` | general | crosstabs | P2 | `implemented` | A.8 |
| `general.crosstabs.weighted_kappa` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.fleiss_kappa` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.breslow_day` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.cochran_armitage_trend` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.linear_by_linear` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.fisher_freeman_halton` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.goodman_kruskal_lambda_tau` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.uncertainty_coefficient` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.bowker_symmetry` | general | crosstabs | P3 | `planned` | A.8 |
| `general.crosstabs.stuart_maxwell_homogeneity` | general | crosstabs | P3 | `planned` | A.8 |
| `general.assumptions.shapiro_wilk` | general | assumptions | P1 | `implemented` | A.8 |
| `general.assumptions.ks_lilliefors` | general | assumptions | P1 | `implemented` | A.8 |
| `general.assumptions.levene` | general | assumptions | P1 | `implemented` | A.8 |
| `general.assumptions.bartlett` | general | assumptions | P1 | `implemented` | A.8 |
| `general.assumptions.anderson_darling` | general | assumptions | P2 | `implemented` | A.8 |
| `general.assumptions.brown_forsythe` | general | assumptions | P2 | `implemented` | A.8 |
| `general.assumptions.mauchly_sphericity` | general | assumptions | P2 | `implemented` | A.8 |
| `general.assumptions.box_m` | general | assumptions | P2 | `implemented` | A.8 |
| `general.assumptions.mahalanobis_outliers` | general | assumptions | P2 | `implemented` | A.8 |
| `general.assumptions.little_mcar` | general | assumptions | P2 | `implemented` | A.8 |
| `general.assumptions.cramer_von_mises` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.shapiro_francia` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.dagostino_pearson` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.mardia_multivariate_normality` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.henze_zirkler` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.fligner_killeen` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.grubbs_test` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.dixon_q_test` | general | assumptions | P3 | `planned` | A.8 |
| `general.assumptions.rosner_esd` | general | assumptions | P3 | `planned` | A.8 |
| `general.ttest.one_sample` | general | ttest | P1 | `implemented` | A.8 |
| `general.ttest.independent` | general | ttest | P1 | `implemented` | A.8 |
| `general.ttest.paired` | general | ttest | P1 | `implemented` | A.8 |
| `general.ttest.equivalence_tost` | general | ttest | P2 | `implemented` | A.8 |
| `general.ttest.one_proportion_z` | general | ttest | P2 | `implemented` | A.8 |
| `general.ttest.two_proportions_z` | general | ttest | P2 | `implemented` | A.8 |
| `general.ttest.exact_binomial_test` | general | ttest | P2 | `implemented` | A.8 |
| `general.ttest.variance_ratio_f` | general | ttest | P2 | `implemented` | A.8 |
| `general.ttest.hotelling_t2` | general | ttest | P2 | `implemented` | A.8 |
| `general.ttest.yuen_trimmed` | general | ttest | P3 | `planned` | A.8 |
| `general.ttest.bayesian_ttest` | general | ttest | P3 | `planned` | A.8 |
| `general.anova.oneway` | general | anova | P1 | `implemented` | A.8 |
| `general.anova.twoway` | general | anova | P1 | `implemented` | A.8 |
| `general.anova.ancova` | general | anova | P1 | `implemented` | A.8 |
| `general.anova.manova` | general | anova | P1 | `implemented` | A.8 |
| `general.anova.welch_oneway` | general | anova | P2 | `implemented` | A.8 |
| `general.anova.repeated_measures` | general | anova | P2 | `implemented` | A.8 |
| `general.anova.mixed_design` | general | anova | P2 | `implemented` | A.8 |
| `general.anova.nway_factorial` | general | anova | P2 | `implemented` | A.8 |
| `general.anova.planned_contrasts` | general | anova | P2 | `implemented` | A.8 |
| `general.anova.polynomial_trend_contrasts` | general | anova | P2 | `implemented` | A.8 |
| `general.anova.latin_square` | general | anova | P3 | `planned` | A.8 |
| `general.anova.nested_anova` | general | anova | P3 | `planned` | A.8 |
| `general.anova.randomized_block` | general | anova | P3 | `planned` | A.8 |
| `general.anova.variance_components` | general | anova | P3 | `planned` | A.8 |
| `general.anova.mancova` | general | anova | P3 | `planned` | A.8 |
| `general.anova.manova_discriminant_followup` | general | anova | P3 | `planned` | A.8 |
| `general.posthoc.tukey` | general | posthoc | P1 | `implemented` | A.8 |
| `general.posthoc.bonferroni` | general | posthoc | P1 | `implemented` | A.8 |
| `general.posthoc.games_howell` | general | posthoc | P1 | `implemented` | A.8 |
| `general.posthoc.scheffe` | general | posthoc | P2 | `implemented` | A.8 |
| `general.posthoc.dunnett` | general | posthoc | P2 | `implemented` | A.8 |
| `general.posthoc.dunn` | general | posthoc | P2 | `implemented` | A.8 |
| `general.posthoc.holm` | general | posthoc | P2 | `implemented` | A.8 |
| `general.posthoc.benjamini_hochberg` | general | posthoc | P2 | `implemented` | A.8 |
| `general.posthoc.sidak` | general | posthoc | P2 | `implemented` | A.8 |
| `general.posthoc.regwq` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.duncan` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.student_newman_keuls` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.hochberg` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.benjamini_yekutieli` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.tamhane_t2` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.dunnett_t3` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.conover_iman` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.nemenyi` | general | posthoc | P3 | `planned` | A.8 |
| `general.posthoc.steel_dwass` | general | posthoc | P3 | `planned` | A.8 |
| `general.effect_size.cohens_d` | general | effect_size | P2 | `implemented` | A.8 |
| `general.effect_size.hedges_g` | general | effect_size | P2 | `implemented` | A.8 |
| `general.effect_size.eta_squared` | general | effect_size | P2 | `implemented` | A.8 |
| `general.effect_size.partial_eta_squared` | general | effect_size | P2 | `implemented` | A.8 |
| `general.effect_size.omega_squared` | general | effect_size | P2 | `implemented` | A.8 |
| `general.effect_size.glass_delta` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.cohens_f` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.cliffs_delta` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.rank_biserial` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.vargha_delaney_a` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.common_language_effect` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.cohens_h` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.epsilon_squared` | general | effect_size | P3 | `planned` | A.8 |
| `general.effect_size.kendalls_w` | general | effect_size | P3 | `planned` | A.8 |
| `general.power.sample_size` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_analysis` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_ttest` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_anova` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_proportions` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_correlation` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_regression` | general | power | P2 | `implemented` | A.8 |
| `general.power.sample_size_survey` | general | power | P2 | `implemented` | A.8 |
| `general.power.power_chisq` | general | power | P3 | `planned` | A.8 |
| `general.power.power_survival` | general | power | P3 | `planned` | A.8 |
| `general.power.power_cluster_randomized` | general | power | P3 | `planned` | A.8 |
| `general.power.power_did` | general | power | P3 | `planned` | A.8 |
| `general.power.power_sem_monte_carlo` | general | power | P3 | `planned` | A.8 |
| `general.power.precision_sample_size` | general | power | P3 | `planned` | A.8 |
| `general.nonpar.mann_whitney` | general | nonpar | P1 | `implemented` | A.8 |
| `general.nonpar.wilcoxon` | general | nonpar | P1 | `implemented` | A.8 |
| `general.nonpar.kruskal_wallis` | general | nonpar | P1 | `implemented` | A.8 |
| `general.nonpar.friedman` | general | nonpar | P1 | `implemented` | A.8 |
| `general.nonpar.chi_square_goodness_of_fit` | general | nonpar | P1 | `implemented` | A.8 |
| `general.nonpar.sign_test` | general | nonpar | P2 | `implemented` | A.8 |
| `general.nonpar.mood_median` | general | nonpar | P2 | `implemented` | A.8 |
| `general.nonpar.jonckheere_terpstra` | general | nonpar | P2 | `implemented` | A.8 |
| `general.nonpar.runs_test` | general | nonpar | P2 | `implemented` | A.8 |
| `general.nonpar.ks_two_sample` | general | nonpar | P2 | `implemented` | A.8 |
| `general.nonpar.ks_one_sample` | general | nonpar | P2 | `implemented` | A.8 |
| `general.nonpar.ansari_bradley` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.mood_scale` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.fligner_policello` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.brunner_munzel` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.page_trend` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.quade` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.wald_wolfowitz` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.siegel_tukey` | general | nonpar | P3 | `planned` | A.8 |
| `general.nonpar.hodges_lehmann` | general | nonpar | P3 | `planned` | A.8 |
| `general.corr.pearson` | general | corr | P1 | `implemented` | A.8 |
| `general.corr.spearman` | general | corr | P1 | `implemented` | A.8 |
| `general.corr.kendall_tau_b` | general | corr | P1 | `implemented` | A.8 |
| `general.corr.partial` | general | corr | P1 | `implemented` | A.8 |
| `general.corr.semipartial` | general | corr | P2 | `planned` | A.8 |
| `general.corr.polychoric` | general | corr | P2 | `planned` | A.8 |
| `general.corr.tetrachoric` | general | corr | P2 | `planned` | A.8 |
| `general.corr.point_biserial` | general | corr | P2 | `planned` | A.8 |
| `general.corr.icc` | general | corr | P2 | `planned` | A.8 |
| `general.corr.bland_altman` | general | corr | P2 | `planned` | A.8 |
| `general.corr.correlation_matrix_tests` | general | corr | P2 | `planned` | A.8 |
| `general.corr.compare_correlations` | general | corr | P2 | `planned` | A.8 |
| `general.corr.kendall_tau_c` | general | corr | P3 | `planned` | A.8 |
| `general.corr.biserial` | general | corr | P3 | `planned` | A.8 |
| `general.corr.polyserial` | general | corr | P3 | `planned` | A.8 |
| `general.corr.distance_correlation` | general | corr | P3 | `planned` | A.8 |
| `general.corr.mutual_information` | general | corr | P3 | `planned` | A.8 |
| `general.corr.hoeffding_d` | general | corr | P3 | `planned` | A.8 |
| `general.corr.repeated_measures_corr` | general | corr | P3 | `planned` | A.8 |
| `general.corr.lins_concordance` | general | corr | P3 | `planned` | A.8 |
| `general.reliability.cronbach_alpha` | general | reliability | P1 | `implemented` | A.8 |
| `general.reliability.mcdonald_omega` | general | reliability | P1 | `implemented` | A.8 |
| `general.reliability.split_half` | general | reliability | P2 | `planned` | A.8 |
| `general.reliability.item_analysis` | general | reliability | P2 | `planned` | A.8 |
| `general.reliability.kuder_richardson_20` | general | reliability | P3 | `planned` | A.8 |
| `general.reliability.guttman_lambda` | general | reliability | P3 | `planned` | A.8 |
| `general.reliability.omega_hierarchical` | general | reliability | P3 | `planned` | A.8 |
| `general.reliability.spearman_brown` | general | reliability | P3 | `planned` | A.8 |
| `general.reliability.krippendorff_alpha` | general | reliability | P3 | `planned` | A.8 |
| `general.reliability.gwet_ac1` | general | reliability | P3 | `planned` | A.8 |
| `general.reliability.test_retest` | general | reliability | P3 | `planned` | A.8 |
| `general.dimred.efa` | general | dimred | P1 | `implemented` | A.8 |
| `general.dimred.pca` | general | dimred | P1 | `implemented` | A.8 |
| `general.dimred.cca` | general | dimred | P2 | `planned` | A.8 |
| `general.dimred.correspondence` | general | dimred | P2 | `planned` | A.8 |
| `general.dimred.mds` | general | dimred | P2 | `planned` | A.8 |
| `general.dimred.parallel_analysis` | general | dimred | P2 | `planned` | A.8 |
| `general.dimred.multiple_correspondence` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.procrustes` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.sparse_pca` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.kernel_pca` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.nmf` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.ica` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.catpca` | general | dimred | P3 | `planned` | A.8 |
| `general.dimred.variable_clustering` | general | dimred | P3 | `planned` | A.8 |
| `general.cluster.kmeans` | general | cluster | P1 | `implemented` | A.8 |
| `general.cluster.hierarchical` | general | cluster | P1 | `implemented` | A.8 |
| `general.cluster.gmm` | general | cluster | P2 | `planned` | A.8 |
| `general.cluster.dbscan` | general | cluster | P2 | `planned` | A.8 |
| `general.cluster.kmedoids_pam` | general | cluster | P2 | `planned` | A.8 |
| `general.cluster.silhouette_validation` | general | cluster | P2 | `planned` | A.8 |
| `general.cluster.two_step` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.fuzzy_cmeans` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.optics` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.hdbscan` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.spectral` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.gap_statistic` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.stability_bootstrap` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.kmodes` | general | cluster | P3 | `planned` | A.8 |
| `general.cluster.gower_clustering` | general | cluster | P3 | `planned` | A.8 |
| `general.discriminant.lda` | general | discriminant | P1 | `implemented` | A.8 |
| `general.discriminant.qda` | general | discriminant | P2 | `planned` | A.8 |
| `general.discriminant.stepwise_discriminant` | general | discriminant | P3 | `planned` | A.8 |
| `general.discriminant.mahalanobis_classification` | general | discriminant | P3 | `planned` | A.8 |
| `general.irt.rasch` | general | irt | P2 | `planned` | A.8 |
| `general.irt.two_pl` | general | irt | P2 | `planned` | A.8 |
| `general.irt.graded_response` | general | irt | P2 | `planned` | A.8 |
| `general.irt.three_pl` | general | irt | P3 | `planned` | A.8 |
| `general.irt.partial_credit` | general | irt | P3 | `planned` | A.8 |
| `general.irt.generalized_partial_credit` | general | irt | P3 | `planned` | A.8 |
| `general.irt.rating_scale` | general | irt | P3 | `planned` | A.8 |
| `general.irt.dif_mantel_haenszel` | general | irt | P3 | `planned` | A.8 |
| `general.irt.dif_logistic` | general | irt | P3 | `planned` | A.8 |
| `general.irt.test_information` | general | irt | P3 | `planned` | A.8 |
| `general.irt.mokken_scaling` | general | irt | P3 | `planned` | A.8 |
| `general.irt.nominal_response` | general | irt | P3 | `planned` | A.8 |
| `general.irt.multidimensional` | general | irt | P3 | `planned` | A.8 |
| `general.lca.latent_class` | general | lca | P2 | `planned` | A.8 |
| `general.lca.latent_profile` | general | lca | P3 | `planned` | A.8 |
| `general.lca.latent_transition` | general | lca | P3 | `planned` | A.8 |
| `general.reg.ols` | general | reg | P1 | `implemented` | A.8 |
| `general.reg.logit_binary` | general | reg | P1 | `implemented` | A.8 |
| `general.reg.logit_multinomial` | general | reg | P1 | `implemented` | A.8 |
| `general.reg.ordinal` | general | reg | P1 | `implemented` | A.8 |
| `general.reg.influence_diagnostics` | general | reg | P1 | `implemented` | A.8 |
| `general.reg.multicollinearity_diagnostics` | general | reg | P1 | `implemented` | A.8 |
| `general.reg.probit` | general | reg | P2 | `planned` | A.8 |
| `general.reg.cloglog` | general | reg | P2 | `planned` | A.8 |
| `general.reg.robust_mm` | general | reg | P2 | `planned` | A.8 |
| `general.reg.wls` | general | reg | P2 | `planned` | A.8 |
| `general.reg.gls_ar1` | general | reg | P2 | `planned` | A.8 |
| `general.reg.beta` | general | reg | P2 | `planned` | A.8 |
| `general.reg.stepwise` | general | reg | P2 | `planned` | A.8 |
| `general.reg.ridge` | general | reg | P2 | `planned` | A.8 |
| `general.reg.lasso` | general | reg | P2 | `planned` | A.8 |
| `general.reg.elastic_net` | general | reg | P2 | `planned` | A.8 |
| `general.reg.nonlinear_least_squares` | general | reg | P2 | `planned` | A.8 |
| `general.reg.curve_estimation` | general | reg | P2 | `planned` | A.8 |
| `general.reg.firth_logistic` | general | reg | P2 | `planned` | A.8 |
| `general.reg.ordered_probit` | general | reg | P2 | `planned` | A.8 |
| `general.reg.fractional_response` | general | reg | P2 | `planned` | A.8 |
| `general.reg.model_comparison_ic` | general | reg | P2 | `planned` | A.8 |
| `general.reg.cross_validation` | general | reg | P2 | `planned` | A.8 |
| `general.reg.isotonic` | general | reg | P3 | `planned` | A.8 |
| `general.reg.theil_sen` | general | reg | P3 | `planned` | A.8 |
| `general.reg.huber` | general | reg | P3 | `planned` | A.8 |
| `general.reg.least_trimmed_squares` | general | reg | P3 | `planned` | A.8 |
| `general.reg.adaptive_lasso` | general | reg | P3 | `planned` | A.8 |
| `general.reg.scad_mcp` | general | reg | P3 | `planned` | A.8 |
| `general.reg.group_lasso` | general | reg | P3 | `planned` | A.8 |
| `general.reg.best_subset` | general | reg | P3 | `planned` | A.8 |
| `general.reg.pls_regression` | general | reg | P3 | `planned` | A.8 |
| `general.reg.pcr` | general | reg | P3 | `planned` | A.8 |
| `general.reg.multinomial_probit` | general | reg | P3 | `planned` | A.8 |
| `general.reg.exact_logistic` | general | reg | P3 | `planned` | A.8 |
| `general.reg.generalized_ordinal_logit` | general | reg | P3 | `planned` | A.8 |
| `general.reg.partial_proportional_odds` | general | reg | P3 | `planned` | A.8 |
| `general.reg.stereotype_logit` | general | reg | P3 | `planned` | A.8 |
| `general.reg.zero_one_inflated_beta` | general | reg | P3 | `planned` | A.8 |
| `general.reg.multivariate_regression` | general | reg | P3 | `planned` | A.8 |
| `general.reg.gam_additive` | general | reg | P3 | `planned` | A.8 |
| `general.reg.loess` | general | reg | P3 | `planned` | A.8 |
| `general.reg.spline_regression` | general | reg | P3 | `planned` | A.8 |
| `general.reg.box_cox` | general | reg | P3 | `planned` | A.8 |
| `general.glm.poisson` | general | glm | P1 | `implemented` | A.8 |
| `general.glm.negbin` | general | glm | P1 | `implemented` | A.8 |
| `general.glm.zip` | general | glm | P2 | `planned` | A.8 |
| `general.glm.zinb` | general | glm | P2 | `planned` | A.8 |
| `general.glm.hurdle` | general | glm | P2 | `planned` | A.8 |
| `general.glm.gamma` | general | glm | P2 | `planned` | A.8 |
| `general.glm.quasi` | general | glm | P2 | `planned` | A.8 |
| `general.glm.modified_poisson_robust` | general | glm | P2 | `planned` | A.8 |
| `general.glm.dispersion_tests` | general | glm | P2 | `planned` | A.8 |
| `general.glm.inverse_gaussian` | general | glm | P3 | `planned` | A.8 |
| `general.glm.tweedie` | general | glm | P3 | `planned` | A.8 |
| `general.glm.truncated_poisson` | general | glm | P3 | `planned` | A.8 |
| `general.glm.truncated_negbin` | general | glm | P3 | `planned` | A.8 |
| `general.glm.log_binomial` | general | glm | P3 | `planned` | A.8 |
| `general.glm.vuong_test` | general | glm | P3 | `planned` | A.8 |
| `general.mixed.lmm` | general | mixed | P1 | `implemented` | A.8 |
| `general.mixed.glmm` | general | mixed | P2 | `planned` | A.8 |
| `general.mixed.gee` | general | mixed | P2 | `planned` | A.8 |
| `general.mixed.three_level_hlm` | general | mixed | P2 | `planned` | A.8 |
| `general.mixed.icc_multilevel` | general | mixed | P2 | `planned` | A.8 |
| `general.mixed.growth_curve` | general | mixed | P3 | `planned` | A.8 |
| `general.mixed.cross_classified` | general | mixed | P3 | `planned` | A.8 |
| `general.mixed.ordinal_mixed` | general | mixed | P3 | `planned` | A.8 |
| `general.survival.kaplan_meier` | general | survival | P1 | `implemented` | A.8 |
| `general.survival.cox` | general | survival | P1 | `implemented` | A.8 |
| `general.survival.log_rank` | general | survival | P2 | `planned` | A.8 |
| `general.survival.cox_time_varying` | general | survival | P2 | `planned` | A.8 |
| `general.survival.aft_weibull` | general | survival | P2 | `planned` | A.8 |
| `general.survival.fine_gray` | general | survival | P2 | `planned` | A.8 |
| `general.survival.competing_risks_cif` | general | survival | P2 | `planned` | A.8 |
| `general.survival.cox_stratified` | general | survival | P2 | `planned` | A.8 |
| `general.survival.proportional_hazards_tests` | general | survival | P2 | `planned` | A.8 |
| `general.survival.life_table_actuarial` | general | survival | P2 | `planned` | A.8 |
| `general.survival.nelson_aalen` | general | survival | P2 | `planned` | A.8 |
| `general.survival.aft_lognormal` | general | survival | P3 | `planned` | A.8 |
| `general.survival.aft_loglogistic` | general | survival | P3 | `planned` | A.8 |
| `general.survival.aft_exponential` | general | survival | P3 | `planned` | A.8 |
| `general.survival.cox_frailty` | general | survival | P3 | `planned` | A.8 |
| `general.survival.restricted_mean_survival_time` | general | survival | P3 | `planned` | A.8 |
| `general.survival.landmark_analysis` | general | survival | P3 | `planned` | A.8 |
| `general.survival.gehan_tarone_ware` | general | survival | P3 | `planned` | A.8 |
| `general.survival.peto_peto` | general | survival | P3 | `planned` | A.8 |
| `general.survival.flexible_parametric` | general | survival | P3 | `planned` | A.8 |
| `general.survival.recurrent_events` | general | survival | P3 | `planned` | A.8 |
| `general.survival.cure_models` | general | survival | P3 | `planned` | A.8 |
| `general.survival.interval_censoring` | general | survival | P3 | `planned` | A.8 |
| `general.diag.roc_auc` | general | diag | P1 | `implemented` | A.8 |
| `general.diag.confusion_metrics` | general | diag | P1 | `implemented` | A.8 |
| `general.diag.calibration` | general | diag | P2 | `planned` | A.8 |
| `general.diag.hosmer_lemeshow` | general | diag | P2 | `planned` | A.8 |
| `general.diag.precision_recall` | general | diag | P2 | `planned` | A.8 |
| `general.diag.youden_cutoff` | general | diag | P2 | `planned` | A.8 |
| `general.diag.sensitivity_specificity_ci` | general | diag | P2 | `planned` | A.8 |
| `general.diag.decision_curve` | general | diag | P3 | `planned` | A.8 |
| `general.diag.delong_auc_comparison` | general | diag | P3 | `planned` | A.8 |
| `general.diag.net_reclassification` | general | diag | P3 | `planned` | A.8 |
| `general.diag.likelihood_ratios` | general | diag | P3 | `planned` | A.8 |
| `general.diag.brier_score` | general | diag | P3 | `planned` | A.8 |
| `general.missing.pattern_analysis` | general | missing | P1 | `implemented` | A.8 |
| `general.missing.mice` | general | missing | P2 | `planned` | A.8 |
| `general.missing.em` | general | missing | P2 | `planned` | A.8 |
| `general.missing.rubin_pooling` | general | missing | P2 | `planned` | A.8 |
| `general.missing.knn_imputation` | general | missing | P3 | `planned` | A.8 |
| `general.missing.hot_deck` | general | missing | P3 | `planned` | A.8 |
| `general.missing.regression_imputation` | general | missing | P3 | `planned` | A.8 |
| `general.missing.pattern_mixture_sensitivity` | general | missing | P3 | `planned` | A.8 |
| `general.meta.random_effects` | general | meta | P2 | `planned` | A.8 |
| `general.meta.meta_regression` | general | meta | P2 | `planned` | A.8 |
| `general.meta.publication_bias` | general | meta | P2 | `planned` | A.8 |
| `general.meta.fixed_effect` | general | meta | P2 | `planned` | A.8 |
| `general.meta.heterogeneity` | general | meta | P2 | `planned` | A.8 |
| `general.meta.egger_test` | general | meta | P2 | `planned` | A.8 |
| `general.meta.trim_and_fill` | general | meta | P3 | `planned` | A.8 |
| `general.meta.begg_test` | general | meta | P3 | `planned` | A.8 |
| `general.meta.p_curve` | general | meta | P3 | `planned` | A.8 |
| `general.meta.pet_peese` | general | meta | P3 | `planned` | A.8 |
| `general.meta.selection_models` | general | meta | P3 | `planned` | A.8 |
| `general.meta.cumulative` | general | meta | P3 | `planned` | A.8 |
| `general.meta.leave_one_out` | general | meta | P3 | `planned` | A.8 |
| `general.meta.network_meta` | general | meta | P3 | `planned` | A.8 |
| `general.meta.bivariate_diagnostic` | general | meta | P3 | `planned` | A.8 |
| `general.meta.three_level` | general | meta | P3 | `planned` | A.8 |
| `general.meta.proportions_meta` | general | meta | P3 | `planned` | A.8 |
| `general.meta.correlations_meta` | general | meta | P3 | `planned` | A.8 |
| `general.resampling.bootstrap_ci` | general | resampling | P2 | `planned` | A.8 |
| `general.resampling.permutation_test` | general | resampling | P2 | `planned` | A.8 |
| `general.resampling.cross_validation_kfold` | general | resampling | P2 | `planned` | A.8 |
| `general.resampling.jackknife` | general | resampling | P3 | `planned` | A.8 |
| `general.resampling.wild_bootstrap` | general | resampling | P3 | `planned` | A.8 |
| `general.resampling.block_bootstrap` | general | resampling | P3 | `planned` | A.8 |
| `general.resampling.bootstrap_hypothesis` | general | resampling | P3 | `planned` | A.8 |
| `general.resampling.monte_carlo_simulation` | general | resampling | P3 | `planned` | A.8 |
| `general.resampling.randomization_paired` | general | resampling | P3 | `planned` | A.8 |
| `general.mediation.process_models` | general | mediation | P2 | `planned` | A.8 |
| `general.mediation.simple_mediation` | general | mediation | P2 | `planned` | A.8 |
| `general.mediation.parallel_serial_mediation` | general | mediation | P2 | `planned` | A.8 |
| `general.mediation.moderated_mediation` | general | mediation | P2 | `planned` | A.8 |
| `general.mediation.simple_slopes` | general | mediation | P2 | `planned` | A.8 |
| `general.mediation.johnson_neyman` | general | mediation | P3 | `planned` | A.8 |
| `general.mediation.sobel_test` | general | mediation | P3 | `planned` | A.8 |
| `general.survey.design_declaration` | general | survey | P2 | `planned` | A.8 |
| `general.survey.weighted_means_totals` | general | survey | P2 | `planned` | A.8 |
| `general.survey.weighted_proportions` | general | survey | P2 | `planned` | A.8 |
| `general.survey.rao_scott_crosstabs` | general | survey | P2 | `planned` | A.8 |
| `general.survey.weighted_ols` | general | survey | P2 | `planned` | A.8 |
| `general.survey.weighted_logit` | general | survey | P2 | `planned` | A.8 |
| `general.survey.domain_estimation` | general | survey | P2 | `planned` | A.8 |
| `general.survey.taylor_linearization` | general | survey | P2 | `planned` | A.8 |
| `general.survey.design_effect` | general | survey | P2 | `planned` | A.8 |
| `general.survey.replicate_weights` | general | survey | P3 | `planned` | A.8 |
| `general.survey.post_stratification_raking` | general | survey | P3 | `planned` | A.8 |
| `general.survey.weight_construction` | general | survey | P3 | `planned` | A.8 |
| `general.loglinear.hierarchical` | general | loglinear | P2 | `planned` | A.8 |
| `general.loglinear.poisson_loglinear` | general | loglinear | P2 | `planned` | A.8 |
| `general.loglinear.logit_loglinear` | general | loglinear | P3 | `planned` | A.8 |
| `general.loglinear.backward_selection` | general | loglinear | P3 | `planned` | A.8 |
| `general.bayes.ttest_bayes_factor` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.linear_regression` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.logistic_regression` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.hierarchical_model` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.credible_intervals` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.anova` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.mcmc_diagnostics` | general | bayes | P3 | `planned` | A.8 |
| `general.bayes.proportion` | general | bayes | P3 | `planned` | A.8 |
| `general.ml.random_forest` | general | ml | P3 | `planned` | A.8 |
| `general.ml.gradient_boosting` | general | ml | P3 | `planned` | A.8 |
| `general.ml.knn` | general | ml | P3 | `planned` | A.8 |
| `general.ml.decision_tree_cart` | general | ml | P3 | `planned` | A.8 |
| `general.ml.chaid_tree` | general | ml | P3 | `planned` | A.8 |
| `general.ml.svm` | general | ml | P3 | `planned` | A.8 |
| `general.ml.naive_bayes` | general | ml | P3 | `planned` | A.8 |
| `general.ml.mlp` | general | ml | P3 | `planned` | A.8 |
| `general.ml.permutation_importance` | general | ml | P3 | `planned` | A.8 |
| `general.ml.partial_dependence` | general | ml | P3 | `planned` | A.8 |
| `general.ml.shap_tree` | general | ml | P3 | `planned` | A.8 |
| `general.ml.cv_model_selection` | general | ml | P3 | `planned` | A.8 |
| `general.ml.isolation_forest` | general | ml | P3 | `planned` | A.8 |
| `general.doe.fractional_factorial` | general | doe | P3 | `planned` | A.8 |
| `general.doe.response_surface` | general | doe | P3 | `planned` | A.8 |
| `general.doe.optimal_design` | general | doe | P3 | `planned` | A.8 |
| `general.sampling.simple_systematic_stratified` | general | sampling | P2 | `planned` | A.8 |
| `general.sampling.randomization_lists` | general | sampling | P3 | `planned` | A.8 |
| `econ.ts.unitroot_adf` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.unitroot_pp` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.unitroot_kpss` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.unitroot_zivot_andrews` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.filter_hp` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.stl` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.lag_selection` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.arima` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.sarimax` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.ardl_bounds` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.coint_engle_granger` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.coint_johansen` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.var` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.svar` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.vecm` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.granger` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.garch` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.egarch` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.gjr_garch` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.forecast_eval` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.acf_pacf` | econ | ts | P1 | `implemented` | A.8 |
| `econ.ts.unitroot_dfgls` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.unitroot_lee_strazicich` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.filter_hamilton` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.filter_baxter_king` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.filter_christiano_fitzgerald` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.ets` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.holt_winters` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.structural_kalman` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.nardl` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.coint_gregory_hansen` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.bvar_minnesota` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.toda_yamamoto` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.local_projections` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.garch_m` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.dcc_garch` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.markov_switching` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.threshold_setar` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.diebold_mariano` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.auto_arima` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.ecm_single_equation` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.coint_fmols` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.coint_dols` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.coint_ccr` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.decomposition_classical` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.moving_average_smoothing` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.rolling_origin_cv` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.cross_correlation_function` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.mann_kendall_trend` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.sen_slope` | econ | ts | P2 | `planned` | A.8 |
| `econ.ts.unitroot_ers_point_optimal` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.unitroot_ng_perron` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.unitroot_hegy_seasonal` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.unitroot_clemente_montanes_reyes` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.unitroot_variance_ratio` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.unitroot_kss_nonlinear` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.filter_kalman_trend_cycle` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.seasonal_adjustment_x11_like` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.arfima` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.tbats` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.theta_method` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.croston_intermittent` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.intervention_analysis` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.transfer_function` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.coint_phillips_ouliaris` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.coint_boswijk` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.coint_threshold_enders_siklos` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.coint_johansen_breaks` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.var_historical_decomposition` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.svar_long_run_bq` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.svar_sign_restrictions` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.svar_proxy_iv` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.favar` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.tvp_var` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.threshold_var` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.granger_frequency_domain` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.igarch` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.aparch` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.figarch` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.component_garch` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.realized_volatility` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.stochastic_volatility` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.bekk_garch` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.ccc_garch` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.star_smooth_transition` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.msvar` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.garch_midas` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.forecast_encompassing` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.giacomini_white` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.model_confidence_set` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.forecast_combination` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.density_forecast_pit` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.forecast_intervals_bootstrap` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.spectral_periodogram` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.wavelet_decomposition` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.change_point_pelt` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.boosted_hp` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.dynamic_factor_model` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.midas_regression` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.mixed_frequency_var` | econ | ts | P3 | `planned` | A.8 |
| `econ.ts.nowcasting_dfm` | econ | ts | P3 | `planned` | A.8 |
| `econ.diag.breusch_godfrey` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.arch_lm` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.jarque_bera` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.chow` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.quandt_andrews` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.bai_perron` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.cusum` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.cusumsq` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.breusch_pagan` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.durbin_watson` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.ljung_box` | econ | diag | P1 | `implemented` | A.8 |
| `econ.diag.ramsey_reset` | econ | diag | P2 | `planned` | A.8 |
| `econ.diag.white_heteroskedasticity` | econ | diag | P2 | `planned` | A.8 |
| `econ.diag.goldfeld_quandt` | econ | diag | P2 | `planned` | A.8 |
| `econ.diag.recursive_residuals` | econ | diag | P2 | `planned` | A.8 |
| `econ.diag.omitted_variables_lm` | econ | diag | P2 | `planned` | A.8 |
| `econ.diag.glejser` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.harvey` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.box_pierce` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.rolling_regression_stability` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.hansen_instability` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.redundant_variables_lm` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.chow_forecast` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.doornik_hansen_normality` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.koenker_heteroskedasticity` | econ | diag | P3 | `planned` | A.8 |
| `econ.diag.andrews_ploberger` | econ | diag | P3 | `planned` | A.8 |
| `econ.panel.pooled_ols` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.fixed_effects` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.random_effects` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.first_difference` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.specification_tests` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.hdfe` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.iv_2sls` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.gmm_ab_diff` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.gmm_ab_sys` | econ | panel | P1 | `implemented` | A.8 |
| `econ.panel.between` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.hausman_taylor` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.fgls_ar1` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.driscoll_kraay` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.ppml` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.unitroot_llc` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.unitroot_ips` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.unitroot_fisher` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.unitroot_cips` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.coint_pedroni` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.coint_kao` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.coint_westerlund` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.pmg_mg` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.ccemg` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.dumitrescu_hurlin` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.pcse` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.gls_cross_section_weights` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.poisson_fe_re` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.logit_fe_re` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.probit_re` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.cd_test_pesaran` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.wooldridge_serial_correlation` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.modified_wald_groupwise` | econ | panel | P2 | `planned` | A.8 |
| `econ.panel.tobit_re` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.negbin_panel` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.ordered_logit_panel` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.quantile_panel` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.threshold_hansen` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.panel_var` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.coint_fmols_dols` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.unitroot_hadri` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.unitroot_breitung` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.slope_homogeneity_pesaran_yamagata` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.mundlak_cre` | econ | panel | P3 | `planned` | A.8 |
| `econ.panel.wild_cluster_bootstrap` | econ | panel | P3 | `planned` | A.8 |
| `econ.micro.margins` | econ | micro | P1 | `implemented` | A.8 |
| `econ.micro.tobit` | econ | micro | P1 | `implemented` | A.8 |
| `econ.micro.heckman_two_step` | econ | micro | P1 | `implemented` | A.8 |
| `econ.micro.quantile_regression` | econ | micro | P1 | `implemented` | A.8 |
| `econ.micro.conditional_logit` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.ivprobit` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.oaxaca_blinder` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.sfa` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.dea` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.heckman_mle` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.truncated_regression` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.two_part_model` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.bivariate_probit` | econ | micro | P2 | `planned` | A.8 |
| `econ.micro.heckprobit` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.censored_quantile` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.double_hurdle` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.selection_ordered_logit` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.mixed_logit` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.nested_logit` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.rank_ordered_logit` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.endogenous_switching` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.etregress` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.interval_regression` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.heteroskedastic_tobit` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.rif_unconditional_quantile` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.distribution_regression` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.dfl_decomposition` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.machado_mata` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.aids_demand` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.production_function_olley_pakes` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.true_fe_sfa` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.meta_frontier` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.dea_super_efficiency` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.dea_malmquist` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.dea_bootstrap` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.dea_window` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.dea_sbm` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.fdh` | econ | micro | P3 | `planned` | A.8 |
| `econ.micro.tfp_growth_accounting` | econ | micro | P3 | `planned` | A.8 |
| `econ.post.wald_test` | econ | post | P1 | `implemented` | A.8 |
| `econ.post.lincom` | econ | post | P1 | `implemented` | A.8 |
| `econ.post.nlcom` | econ | post | P1 | `implemented` | A.8 |
| `econ.post.likelihood_ratio_test` | econ | post | P1 | `implemented` | A.8 |
| `econ.post.information_criteria` | econ | post | P1 | `implemented` | A.8 |
| `econ.post.margins_contrasts` | econ | post | P2 | `planned` | A.8 |
| `econ.post.predictive_margins` | econ | post | P2 | `planned` | A.8 |
| `econ.post.hausman_generic` | econ | post | P2 | `planned` | A.8 |
| `econ.post.multiple_testing_adjustment` | econ | post | P2 | `planned` | A.8 |
| `econ.post.wild_bootstrap_inference` | econ | post | P2 | `planned` | A.8 |
| `econ.post.score_lm_test` | econ | post | P3 | `planned` | A.8 |
| `econ.post.delta_method_bootstrap` | econ | post | P3 | `planned` | A.8 |
| `econ.iv.liml` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.gmm_two_step` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.weak_instrument_diagnostics` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.overidentification_tests` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.endogeneity_test` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.sur` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.system_2sls` | econ | iv | P2 | `planned` | A.8 |
| `econ.iv.fuller_k` | econ | iv | P3 | `planned` | A.8 |
| `econ.iv.gmm_iterated` | econ | iv | P3 | `planned` | A.8 |
| `econ.iv.gmm_cue` | econ | iv | P3 | `planned` | A.8 |
| `econ.iv.jive` | econ | iv | P3 | `planned` | A.8 |
| `econ.iv.control_function` | econ | iv | P3 | `planned` | A.8 |
| `econ.iv.nonlinear_gmm` | econ | iv | P3 | `planned` | A.8 |
| `econ.iv.three_stage_ls` | econ | iv | P3 | `planned` | A.8 |
| `econ.spatial.weights_builder` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.moran_i` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.lisa` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.sar` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.sem_error` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.sdm` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.spatial_panel` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.spatial_impacts` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.spatial_lm_diagnostics` | econ | spatial | P2 | `planned` | A.8 |
| `econ.spatial.gearys_c` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.getis_ord` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.sac_sarar` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.sdem` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.slx` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.spatial_gmm` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.spatial_hac_conley` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.spatial_probit` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.gwr` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.eigenvector_filtering` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.semivariogram` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.spatial_kde` | econ | spatial | P3 | `planned` | A.8 |
| `econ.spatial.spatial_scan` | econ | spatial | P3 | `planned` | A.8 |
| `econ.regional.location_quotient` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.klassen_typology` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.williamson_index` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.gini_theil_atkinson` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.shift_share` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.convergence_sigma_beta` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.inequality_decomposition` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.lorenz_curve` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.fgt_poverty` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.hdi_composite` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.pca_composite` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.herfindahl_hirschman` | econ | regional | P2 | `planned` | A.8 |
| `econ.regional.sen_poverty` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.entropy_weighting` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.critic_weighting` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.topsis` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.ahp` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.input_output_multipliers` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.employment_multiplier` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.krugman_specialization` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.osgood_typology` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.mrw_growth_regression` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.spatial_beta_convergence` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.dynamic_shift_share` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.dynamic_location_quotient` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.basic_nonbasic` | econ | regional | P3 | `planned` | A.8 |
| `econ.regional.fiscal_decentralization` | econ | regional | P3 | `planned` | A.8 |
| `econ.finance.event_study_market_model` | econ | finance | P3 | `planned` | A.8 |
| `econ.finance.capm_fama_french` | econ | finance | P3 | `planned` | A.8 |
| `econ.finance.portfolio_var_cvar` | econ | finance | P3 | `planned` | A.8 |
| `econ.finance.fama_macbeth` | econ | finance | P3 | `planned` | A.8 |
| `causal.did.callaway_santanna` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.sun_abraham` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.imputation_borusyak` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.lp_did` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.honest_did` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.event_study` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.twfe_classic` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.parallel_trends_pretest` | causal | did | P1 | `implemented` | A.8 |
| `causal.did.continuous_cgs` | causal | did | P2 | `planned` | A.8 |
| `causal.did.dechaisemartin_dhaultfoeuille` | causal | did | P2 | `planned` | A.8 |
| `causal.did.etwfe_wooldridge` | causal | did | P2 | `planned` | A.8 |
| `causal.did.gardner_did2s` | causal | did | P2 | `planned` | A.8 |
| `causal.did.bacon_decomposition` | causal | did | P2 | `planned` | A.8 |
| `causal.did.triple_diff` | causal | did | P2 | `planned` | A.8 |
| `causal.did.stacked_did` | causal | did | P2 | `planned` | A.8 |
| `causal.did.dr_did_santanna_zhao` | causal | did | P2 | `planned` | A.8 |
| `causal.did.repeated_cross_section` | causal | did | P2 | `planned` | A.8 |
| `causal.did.event_study_aggregation` | causal | did | P2 | `planned` | A.8 |
| `causal.did.roth_pretest_power` | causal | did | P2 | `planned` | A.8 |
| `causal.did.changes_in_changes` | causal | did | P3 | `planned` | A.8 |
| `causal.did.dose_response` | causal | did | P3 | `planned` | A.8 |
| `causal.did.spillover_did` | causal | did | P3 | `planned` | A.8 |
| `causal.did.wild_cluster_did` | causal | did | P3 | `planned` | A.8 |
| `causal.did.randomization_inference_did` | causal | did | P3 | `planned` | A.8 |
| `causal.did.did_multiplegt_dyn` | causal | did | P3 | `planned` | A.8 |
| `causal.sdid.synthetic_did` | causal | sdid | P1 | `implemented` | A.8 |
| `causal.synth.synthetic_control` | causal | synth | P2 | `planned` | A.8 |
| `causal.synth.augmented_synth` | causal | synth | P2 | `planned` | A.8 |
| `causal.synth.conformal_synth` | causal | synth | P2 | `planned` | A.8 |
| `causal.synth.placebo_inference` | causal | synth | P2 | `planned` | A.8 |
| `causal.synth.gsynth` | causal | synth | P3 | `planned` | A.8 |
| `causal.synth.matrix_completion` | causal | synth | P3 | `planned` | A.8 |
| `causal.synth.penalized_synth` | causal | synth | P3 | `planned` | A.8 |
| `causal.synth.multiple_units` | causal | synth | P3 | `planned` | A.8 |
| `causal.synth.bayesian_synth` | causal | synth | P3 | `planned` | A.8 |
| `causal.synth.interactive_fixed_effects` | causal | synth | P3 | `planned` | A.8 |
| `causal.matching.psm` | causal | matching | P1 | `implemented` | A.8 |
| `causal.matching.aipw` | causal | matching | P1 | `implemented` | A.8 |
| `causal.matching.balance_diagnostics` | causal | matching | P1 | `implemented` | A.8 |
| `causal.matching.ipw` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.cem` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.entropy_balancing` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.overlap_diagnostics` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.nearest_neighbor` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.mahalanobis_matching` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.stratification` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.regression_adjustment` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.abadie_imbens_se` | causal | matching | P2 | `planned` | A.8 |
| `causal.matching.kernel_matching` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.full_matching` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.optimal_matching` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.genetic_matching` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.cbps` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.tmle` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.generalized_ps` | causal | matching | P3 | `planned` | A.8 |
| `causal.matching.marginal_structural` | causal | matching | P3 | `planned` | A.8 |
| `causal.rdd.sharp` | causal | rdd | P1 | `implemented` | A.8 |
| `causal.rdd.fuzzy` | causal | rdd | P1 | `implemented` | A.8 |
| `causal.rdd.density_test` | causal | rdd | P2 | `planned` | A.8 |
| `causal.rdd.kink` | causal | rdd | P2 | `planned` | A.8 |
| `causal.rdd.covariate_balance` | causal | rdd | P2 | `planned` | A.8 |
| `causal.rdd.placebo_cutoffs` | causal | rdd | P2 | `planned` | A.8 |
| `causal.rdd.donut_hole` | causal | rdd | P3 | `planned` | A.8 |
| `causal.rdd.geographic_rdd` | causal | rdd | P3 | `planned` | A.8 |
| `causal.rdd.multi_cutoff` | causal | rdd | P3 | `planned` | A.8 |
| `causal.rdd.local_randomization` | causal | rdd | P3 | `planned` | A.8 |
| `causal.rdd.heterogeneity` | causal | rdd | P3 | `planned` | A.8 |
| `causal.rdd.extrapolation` | causal | rdd | P3 | `planned` | A.8 |
| `causal.rdd.discrete_running` | causal | rdd | P3 | `planned` | A.8 |
| `causal.iv.late` | causal | iv | P2 | `planned` | A.8 |
| `causal.iv.anderson_rubin` | causal | iv | P2 | `planned` | A.8 |
| `causal.iv.shift_share_iv` | causal | iv | P2 | `planned` | A.8 |
| `causal.iv.effective_f` | causal | iv | P2 | `planned` | A.8 |
| `causal.iv.compliers_analysis` | causal | iv | P3 | `planned` | A.8 |
| `causal.iv.judge_design` | causal | iv | P3 | `planned` | A.8 |
| `causal.iv.marginal_treatment_effects` | causal | iv | P3 | `planned` | A.8 |
| `causal.iv.iv_quantile` | causal | iv | P3 | `planned` | A.8 |
| `causal.iv.plausibly_exogenous` | causal | iv | P3 | `planned` | A.8 |
| `causal.iv.lasso_iv` | causal | iv | P3 | `planned` | A.8 |
| `causal.dml.dml` | causal | dml | P2 | `planned` | A.8 |
| `causal.dml.plr` | causal | dml | P2 | `planned` | A.8 |
| `causal.dml.causal_forest` | causal | dml | P2 | `planned` | A.8 |
| `causal.dml.double_lasso` | causal | dml | P2 | `planned` | A.8 |
| `causal.dml.irm` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.pliv` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.iivm` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.dml_did` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.meta_learners` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.bart_causal` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.gates_clan` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.policy_learning` | causal | dml | P3 | `planned` | A.8 |
| `causal.dml.blp_cate` | causal | dml | P3 | `planned` | A.8 |
| `causal.sensitivity.oster` | causal | sensitivity | P2 | `planned` | A.8 |
| `causal.sensitivity.e_value` | causal | sensitivity | P2 | `planned` | A.8 |
| `causal.sensitivity.cinelli_hazlett` | causal | sensitivity | P2 | `planned` | A.8 |
| `causal.sensitivity.rosenbaum_bounds` | causal | sensitivity | P2 | `planned` | A.8 |
| `causal.sensitivity.placebo_falsification` | causal | sensitivity | P2 | `planned` | A.8 |
| `causal.sensitivity.lee_bounds` | causal | sensitivity | P3 | `planned` | A.8 |
| `causal.sensitivity.manski_bounds` | causal | sensitivity | P3 | `planned` | A.8 |
| `causal.sensitivity.negative_controls` | causal | sensitivity | P3 | `planned` | A.8 |
| `causal.sensitivity.altonji_stability` | causal | sensitivity | P3 | `planned` | A.8 |
| `causal.sensitivity.leave_one_out` | causal | sensitivity | P3 | `planned` | A.8 |
| `causal.mediation.imai_causal` | causal | mediation | P3 | `planned` | A.8 |
| `causal.mediation.sequential_g` | causal | mediation | P3 | `planned` | A.8 |
| `causal.mediation.interventional_effects` | causal | mediation | P3 | `planned` | A.8 |
| `causal.experiment.difference_in_means` | causal | experiment | P1 | `implemented` | A.8 |
| `causal.experiment.lin_regression_adjusted` | causal | experiment | P2 | `planned` | A.8 |
| `causal.experiment.randomization_inference` | causal | experiment | P2 | `planned` | A.8 |
| `causal.experiment.cluster_randomized` | causal | experiment | P2 | `planned` | A.8 |
| `causal.experiment.noncompliance_itt_cace` | causal | experiment | P2 | `planned` | A.8 |
| `causal.experiment.blocked_design` | causal | experiment | P3 | `planned` | A.8 |
| `causal.experiment.subgroup_effects` | causal | experiment | P3 | `planned` | A.8 |
| `causal.experiment.multiple_outcomes_fdr` | causal | experiment | P3 | `planned` | A.8 |
| `causal.experiment.attrition_bounds` | causal | experiment | P3 | `planned` | A.8 |
| `causal.experiment.stepped_wedge` | causal | experiment | P3 | `planned` | A.8 |
| `causal.experiment.factorial` | causal | experiment | P3 | `planned` | A.8 |
| `causal.experiment.survey_experiment` | causal | experiment | P3 | `planned` | A.8 |
| `causal.ts.interrupted_time_series` | causal | ts | P2 | `planned` | A.8 |
| `causal.ts.causal_impact_bsts` | causal | ts | P3 | `planned` | A.8 |
| `causal.ts.controlled_its` | causal | ts | P3 | `planned` | A.8 |
| `causal.policy.cost_effectiveness_icer` | causal | policy | P3 | `planned` | A.8 |
| `causal.policy.social_return_on_investment` | causal | policy | P3 | `planned` | A.8 |
| `causal.policy.benefit_cost_npv` | causal | policy | P3 | `planned` | A.8 |
| `sem.pls.pls_sem` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.plsc` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.bootstrap` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.mediation` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.moderation` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.quadratic` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.higher_order` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.mga` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.micom` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.fimix` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.copula_endogeneity` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.plspredict` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.cvpat` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.ipma` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.nca` | sem | pls | P1 | `implemented` | A.8 |
| `sem.pls.pls_pos` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.cta_pls` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.model_comparison_bic` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.cipma` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.confirmatory_composite_analysis` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.sample_size_inverse_sqrt` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.redundancy_analysis` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.common_method_bias` | sem | pls | P2 | `planned` | A.8 |
| `sem.pls.gsca` | sem | pls | P3 | `planned` | A.8 |
| `sem.pls.ordinal_pls` | sem | pls | P3 | `planned` | A.8 |
| `sem.pls.pls_logistic` | sem | pls | P3 | `planned` | A.8 |
| `sem.eval.htmt` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.fornell_larcker` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.blindfolding_q2` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.cross_loadings` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.composite_reliability` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.ave` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.f_squared` | sem | eval | P1 | `implemented` | A.8 |
| `sem.eval.srmr_nfi_fit` | sem | eval | P2 | `planned` | A.8 |
| `sem.eval.d_uls_d_g_fit` | sem | eval | P2 | `planned` | A.8 |
| `sem.eval.rms_theta` | sem | eval | P3 | `planned` | A.8 |
| `sem.eval.standardized_residuals` | sem | eval | P3 | `planned` | A.8 |
| `sem.cb.cbsem_ml` | sem | cb | P1 | `implemented` | A.8 |
| `sem.cb.cbsem_mlm` | sem | cb | P1 | `implemented` | A.8 |
| `sem.cb.fit_indices_report` | sem | cb | P1 | `implemented` | A.8 |
| `sem.cb.cfa` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.cbsem_wlsmv` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.mg_cfa_invariance` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.path_analysis` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.latent_growth` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.second_order_cfa` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.mediation_bootstrap` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.fiml_missing` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.robust_ml_mlr` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.modification_indices` | sem | cb | P2 | `planned` | A.8 |
| `sem.cb.bifactor_cfa` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.esem` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.mimic` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.latent_interaction` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.bayesian_sem` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.multilevel_sem` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.partial_invariance` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.riclpm` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.growth_mixture` | sem | cb | P3 | `planned` | A.8 |
| `sem.cb.network_psychometrics` | sem | cb | P3 | `planned` | A.8 |
| `script.run.stata` | script | run | P1 | `implemented` | A.8 |
| `script.run.spss` | script | run | P1 | `implemented` | A.8 |
| `script.run.eviews` | script | run | P1 | `implemented` | A.8 |
| `script.run.native` | script | run | P2 | `planned` | A.8 |
| `script.run.syntax_check` | script | run | P2 | `planned` | A.8 |
| `script.run.history_replay` | script | run | P2 | `planned` | A.8 |
<!-- method-catalog:end -->

## Kata kunci `unsafe` per crate

| Crate | Jumlah |
|---|---|
| `app/app-designsystem` | 0 |
| `app/app-testkit` | 0 |
| `app/nalar-graphics` | 0 |
| `app/nalar-identity` | 0 |
| `platform/nalar-windows` | 0 |
| `platform/windows-services` | 53 |
| `platform/xtask` | 29 |
| `rust-core/stat-api` | 0 |
| `rust-core/stat-contract` | 0 |
| `rust-core/stat-data` | 0 |
| `rust-core/stat-lang` | 0 |
| `rust-core/stat-linalg` | 3 |
| `rust-core/stat-math` | 0 |
| `rust-core/stat-methods` | 0 |
| `rust-core/stat-methods-basics` | 0 |
| `rust-core/stat-model` | 0 |
| `rust-core/stat-optim` | 0 |
| `rust-core/stat-report` | 0 |
| `rust-core/stat-resample` | 0 |
| `rust-core/stat-ts` | 0 |

## Issue terbuka per label

| Label | Issue |
|---|---|
| `agent:2` | 1 |
| `blocked-by-agent2` | 1 |
| `blocker` | 3 |
| `bug` | 2 |
| `for:agent2` | 3 |
| `for:platform` | 3 |
| `protocol-gap` | 1 |
| `purity` | 2 |
