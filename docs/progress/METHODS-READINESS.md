# Kesiapan metode (AGEN-2)

Ringkasan manusiawi menurut P.10 protokol. Pemeriksaan otomatis tetap milik `xtask release-readiness`.

| Batch | Status | ID terdaftar | ID dengan data referensi | ID dalam batch |
|---|---|---|---|---|
| P1 | `not_ready` | 143 | 0 | 143 |
| P2 | `not_ready` | 0 | 0 | 313 |
| P3 | `not_ready` | 0 | 0 | 426 |

"Terdaftar" berarti: riset, halaman metode, implementasi, tes di CI, dan entri katalog ada. Butir 6 B.8 (data
referensi independen yang dijalankan harness) belum dipenuhi satu ID pun, karena menunggu G3 (P-011 dan P-012).

## Metode terdaftar

| ID | Tingkat yang diklaim | Diperiksa di tes crate | Data referensi |
|---|---|---|---|
| `general.descriptives.summary` | T1 | NIST StRD (6 set), Stata `summarize` | belum |
| `general.descriptives.explore` | T2 | SPSS Explore, SAS `UNIVARIATE` | belum |
| `general.descriptives.frequencies` | T2 | SPSS Frequencies, SAS `UNIVARIATE` | belum |
| `general.descriptives.proportion_confidence_intervals` | T2 | Stata `ci`, Brown dkk. (2001), NIST 7.2.4.1 | belum |
| `general.crosstabs.association` | T2 | NIST 7.4.5, Stata `tabulate twoway`, SAS `FREQ`, manual R | belum |
| `general.crosstabs.risk_odds_ratio` | T2 | Newcombe (1998), Stata `epitab`, SAS `FREQ`, Fagerland dkk. | belum |
| `general.assumptions.shapiro_wilk` | T2 | Shapiro dan Wilk (1965) dan R lewat SciPy, Stata `swilk`; diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.assumptions.ks_lilliefors` | T2 | Abdi dan Molin (2007), R `nortest` lewat statsmodels | belum |
| `general.assumptions.levene` | T2 | NIST GEAR (nilai eksak dari data); diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.assumptions.bartlett` | T2 | NIST GEAR (nilai eksak dari data); diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.ttest.one_sample` | T2 | Stata `ttest`, SPSS (Peter 2024) | belum |
| `general.ttest.independent` | T2 | Stata `ttest` dan `esize`, R `t.test`, SPSS (Peter 2024) | belum |
| `general.ttest.paired` | T2 | Stata `ttest`, R `t.test`, SPSS (Peter 2024) | belum |
| `general.anova.oneway` | T1 | NIST StRD (4 set), Stata `esizei`, SPSS (Newsom), R `PlantGrowth`; diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.anova.twoway` | T2 | Manual SAS dan Stata (58 pasien; jenis I, II, III) | belum |
| `general.anova.ancova` | T2 | SPSS (Field) | belum |
| `general.anova.manova` | T2 | Stata `manova` (kain), SAS (tembikar) | belum |
| `general.posthoc.tukey` | T2 | NIST 7.4.7.1, Stata `pwcompare` | belum |
| `general.posthoc.bonferroni` | T2 | SPSS (handout Purdue) | belum |
| `general.posthoc.games_howell` | T2 | Dokumentasi `rstatix` (`ToothGrowth`) | belum |
| `general.nonpar.mann_whitney` | T2 | SciPy `mannwhitneyu`, Stata `ranksum`, Hollander & Wolfe (rank-sum); diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.nonpar.wilcoxon` | T2 | SciPy `wilcoxon`, Stata `signrank`, Hollander & Wolfe (assembly) | belum |
| `general.nonpar.chi_square_goodness_of_fit` | T2 | R `chisq.test`, NIST StRD (SmLs02) | belum |
| `general.nonpar.kruskal_wallis` | T2 | NIST StRD (Chrysler), data Hollander & Wolfe (rank-sum), SAS `NPAR1WAY` | belum |
| `general.nonpar.friedman` | T2 | Hollander & Wolfe (tuna), Stata `friedman`, SciPy `friedmanchisquare`; diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.corr.pearson` | T2 | Stata `correlate` dan `pcorr` pada dataset `auto`, data tuna Hollander & Wolfe | belum |
| `general.corr.spearman` | T2 | Stata `spearman` (beta momen), manual SciPy `spearmanr`, data tuna Hollander & Wolfe; diverifikasi silang SciPy 1.17.1 (P-101) | belum |
| `general.corr.kendall_tau_b` | T2 | Manual Stata `ktau`, manual SciPy `kendalltau`, data tuna Hollander & Wolfe | belum |
| `general.corr.partial` | T2 | Stata `pcorr` pada dataset `auto` | belum |
| `general.reliability.cronbach_alpha` | T2 | MBESS pada data `attitude` R (alpha dan interval Feldt); diverifikasi silang pingouin 0.7.0 (P-102) | belum |
| `general.reliability.mcdonald_omega` | T2 | MBESS pada data `attitude` R (omega satu faktor ML) | belum |
| `general.dimred.pca` | T2 | R `prcomp` pada data `USArrests` (terstandar dan tak terstandar); diverifikasi silang numpy 2.4.6 (P-102) | belum |
| `general.dimred.efa` | T4 | invariansi rotasi dan pemulihan struktur sederhana; fixture replikasi algoritma PAF/varimax | belum |
| `general.cluster.kmeans` | T2 | R `kmeans` pada `USArrests` terstandardisasi (ukuran dan pusat tercetak Datanovia) | belum |
| `general.cluster.hierarchical` | T2 | contoh Ward enam titik terhitung tangan (tinggi `ward.D2` eksak) | belum |
| `general.discriminant.lda` | T2 | MASS `lda` pada `iris` (rata-rata kelompok dan koefisien scaling tercetak); diverifikasi silang numpy 2.4.6 (P-102) | belum |
| `general.reg.ols` | T2 | R `lm` pada `mtcars` (ringkasan tercetak); diverifikasi silang statsmodels 0.15.0 (P-102) | belum |
| `general.reg.logit_binary` | T2 | R `glm` pada `mtcars` (ringkasan tercetak); diverifikasi silang statsmodels 0.15.0 (P-102) | belum |
| `general.reg.logit_multinomial` | T3 | statsmodels `MNLogit` pada fixture tiga kelas tercatat | belum |
| `general.reg.ordinal` | T3 | fit Newton independen melawan statsmodels `OrderedModel` pada fixture tiga kelas | belum |
| `general.reg.influence_diagnostics` | T3 | statsmodels `OLSInfluence` pada fit `mtcars` | belum |
| `general.reg.multicollinearity_diagnostics` | T3 | regresi bantu dan eigenanalisis Belsley pada prediktor `mtcars` | belum |
| `general.glm.poisson` | T2 | R `glm` Poisson pada `InsectSprays` (ringkasan tercetak); diverifikasi silang statsmodels 0.15.0 (P-102) | belum |
| `general.glm.negbin` | T2 | R `glm.nb` pada `InsectSprays` (ringkasan tercetak) | belum |
| `general.mixed.lmm` | T2 | lme4 `lmer` pada `sleepstudy` (ringkasan tercetak) | belum |
| `general.survival.kaplan_meier` | T2 | R `survfit` pada `ovarian` (ringkasan tercetak); diverifikasi silang lifelines 0.30.3 (P-102) | belum |
| `general.survival.cox` | T2 | R `coxph` pada `lung` NCCTG (ringkasan tercetak); diverifikasi silang lifelines 0.30.3 (P-102) | belum |
| `general.diag.roc_auc` | T2 | pROC pada `aSAH` (AUC dan interval DeLong tercetak); diverifikasi silang scikit-learn 1.9.1 (P-103) | belum |
| `general.diag.confusion_metrics` | T2 | contoh terdokumentasi caret `confusionMatrix` (nilai tercetak); diverifikasi silang scikit-learn 1.9.1 (P-103) | belum |
| `general.missing.pattern_analysis` | T2 | naniar `miss_var_summary` pada `airquality` R (nilai tercetak); diverifikasi silang numpy 2.4.6 (P-103) | belum |
| `econ.ts.unitroot_adf` | T2 | statsmodels `adfuller` pada sunspots dan macrodata (nilai tercetak); diverifikasi silang statsmodels 0.15.0 (P-104) | belum |
| `econ.ts.unitroot_pp` | T2 | arch `PhillipsPerron` pada inflasi macrodata (nilai tercetak) | belum |
| `econ.ts.unitroot_kpss` | T2 | statsmodels `kpss` pada unemp macrodata (nilai tercetak) | belum |
| `econ.ts.unitroot_zivot_andrews` | T2 | arch `ZivotAndrews` dan urca pada data Zivot-Andrews (nilai tercetak) | belum |
| `econ.ts.filter_hp` | T2 | filter HP statsmodels pada realgdp macrodata (nilai tercetak) | belum |
| `econ.ts.stl` | T2 | statsmodels `STL` pada deret fixture (nilai tercetak) | belum |
| `econ.ts.lag_selection` | T2 | statsmodels VAR `select_order` pada macrodata diff-log (urutan terpilih) | belum |
| `econ.ts.var` | T2 | statsmodels VAR pada macrodata diff-log (nilai tercetak) | belum |
| `econ.ts.arima` | T2 | statsmodels SARIMAX ML pada WPI dan AirPassengers (nilai tercetak) | belum |
| `econ.ts.sarimax` | T2 | statsmodels SARIMAX ML pada AirPassengers (nilai tercetak) | belum |
| `econ.ts.ardl_bounds` | T2 | statsmodels ARDL bounds pada data Denmark (nilai tercetak) | belum |
| `econ.ts.coint_engle_granger` | T2 | statsmodels `coint` pada macrodata (nilai tercetak) | belum |
| `econ.ts.coint_johansen` | T2 | statsmodels `coint_johansen` pada log macrodata (nilai tercetak) | belum |
| `econ.ts.svar` | T2 | statsmodels VAR/SVAR Cholesky pada macrodata diff-log (nilai tercetak) | belum |
| `econ.ts.vecm` | T2 | statsmodels VECM (ML) pada log macrodata (nilai tercetak) | belum |
| `econ.ts.granger` | T2 | statsmodels `grangercausalitytests` pada macrodata diff-log (nilai tercetak) | belum |
| `econ.ts.garch` | T2 | arch GARCH pada 100*diff-log realgdp (nilai tercetak) | belum |
| `econ.ts.egarch` | T2 | arch EGARCH pada 100*diff-log realgdp (nilai tercetak) | belum |
| `econ.ts.gjr_garch` | T2 | arch GJR-GARCH pada 100*diff-log realgdp (nilai tercetak) | belum |
| `econ.ts.forecast_eval` | T2 | statsmodels `diebold_mariano_test` pada diff-log realcons (nilai tercetak) | belum |
| `econ.ts.acf_pacf` | T2 | statsmodels `acf`/`pacf` pada unemp macrodata (nilai tercetak); diverifikasi silang statsmodels 0.15.0 (P-104) | belum |
| `econ.diag.breusch_godfrey` | T2 | statsmodels `acorr_breusch_godfrey` pada residual regresi diff-log macrodata (nilai tercetak) | belum |
| `econ.diag.arch_lm` | T2 | statsmodels `het_arch` pada residual regresi diff-log macrodata (nilai tercetak) | belum |
| `econ.diag.breusch_pagan` | T2 | statsmodels `het_breuschpagan` pada regresi diff-log macrodata (nilai tercetak) | belum |
| `econ.diag.jarque_bera` | T2 | statsmodels `jarque_bera` pada residual regresi diff-log macrodata (nilai tercetak) | belum |
| `econ.diag.durbin_watson` | T2 | statsmodels `durbin_watson` pada residual regresi diff-log macrodata (nilai tercetak); diverifikasi silang statsmodels 0.15.0 (P-104) | belum |
| `econ.diag.ljung_box` | T2 | statsmodels `acorr_ljungbox` pada residual regresi diff-log macrodata (nilai tercetak); diverifikasi silang statsmodels 0.15.0 (P-104) | belum |
| `econ.diag.chow` | T2 | hitungan langsung rumus Chow pada regresi diff-log macrodata | belum |
| `econ.diag.quandt_andrews` | T2 | hitungan langsung supF pada regresi diff-log macrodata; tabel kritis simulasi proses Andrews (1993) | belum |
| `econ.diag.bai_perron` | T2 | program dinamis Bai-Perron pada regresi diff-log macrodata dan seri sintetik dua patahan | belum |
| `econ.diag.cusum` | T2 | residual rekursif langsung pada regresi diff-log macrodata (sesuai `recursive_olsresiduals` statsmodels) | belum |
| `econ.diag.cusumsq` | T2 | residual rekursif langsung pada regresi diff-log macrodata; distribusi jembatan Brownian Kolmogorov | belum |
| `econ.panel.pooled_ols` | T2 | linearmodels `PooledOLS` pada panel seimbang (50x8) | belum |
| `econ.panel.fixed_effects` | T2 | linearmodels `PanelOLS` satu arah dan dua arah pada panel seimbang | belum |
| `econ.panel.first_difference` | T2 | linearmodels `FirstDifferenceOLS` pada panel seimbang dan tak seimbang | belum |
| `econ.panel.random_effects` | T2 | linearmodels `RandomEffects` (Swamy-Arora) pada panel seimbang | belum |
| `econ.panel.specification_tests` | T2 | uji Hausman linearmodels pada panel tak seimbang | belum |
| `econ.panel.hdfe` | T2 | linearmodels `PanelOLS` entity+time dua arah pada panel seimbang | belum |
| `econ.panel.iv_2sls` | T2 | identitas linearmodels `IV2SLS` sama dengan pooled OLS | belum |
| `econ.panel.gmm_ab_diff` | T2 | hitungan langsung rumus Arellano-Bond pada panel dinamis sintetik | belum |
| `econ.panel.gmm_ab_sys` | T2 | hitungan langsung rumus Blundell-Bond pada panel dinamis sintetik | belum |
| `econ.micro.margins` | T2 | statsmodels `get_margeff` logit dan Poisson pada data sintetik (n=400) | belum |
| `econ.micro.tobit` | T2 | likelihood Tobit BFGS langsung pada data tersensor sintetik (n=300) | belum |
| `econ.micro.heckman_two_step` | T2 | statsmodels `Probit` tahap pertama dan OLS manual dengan lambda (n=300) | belum |
| `econ.micro.quantile_regression` | T2 | statsmodels `QuantReg` pada noise heteroskedastik (n=300); diverifikasi silang statsmodels 0.15.0 (P-104) | belum |
| `econ.post.wald_test` | T2 | statsmodels `wald_test` pada data sintetik (n=400); diverifikasi silang statsmodels 0.15.0 (P-104) | belum |
| `econ.post.lincom` | T2 | kombinasi linear manual dari kovarians statsmodels (n=400) | belum |
| `econ.post.nlcom` | T2 | metode delta manual pada kovarians statsmodels (n=400) | belum |
| `econ.post.likelihood_ratio_test` | T2 | 2(llf-llr) dan n log RSS pada data sintetik (n=400) | belum |
| `econ.post.information_criteria` | T2 | AIC/BIC statsmodels pada data sintetik (n=400) | belum |
| `causal.did.twfe_classic` | T2 | dummy-OLS langsung/numpy pada panel bertahap sintetik (48x6); diverifikasi silang statsmodels 0.15.0 (P-105) | belum |
| `causal.did.event_study` | T2 | dummy-OLS langsung/numpy pada panel bertahap sintetik (48x6) | belum |
| `causal.did.parallel_trends_pretest` | T2 | uji Wald langsung pada koefisien dummy-OLS (48x6) | belum |
| `causal.did.callaway_santanna` | T2 | rumus ATT(g,t) dan fungsi pengaruh langsung (48x6) | belum |
| `causal.did.sun_abraham` | T2 | regresi jenuh dummy-OLS langsung/numpy (48x6) | belum |
| `causal.did.imputation_borusyak` | T2 | proyeksi bergantian langsung/numpy (48x6) | belum |
| `causal.did.lp_did` | T2 | dummy-OLS proyeksi lokal langsung/numpy (48x6) | belum |
| `causal.did.honest_did` | T2 | hitungan langsung dari koefisien studi peristiwa (48x6) | belum |
| `causal.sdid.synthetic_did` | T2 | implementasi SLSQP langsung masalah bobot pada panel sintetik (48x6) | belum |
| `causal.matching.psm` | T2 | logit statsmodels + matching NN langsung pada data sintetik (n=300) | belum |
| `causal.matching.aipw` | T2 | pseudo-outcome langsung dari logit/OLS statsmodels (n=300); diverifikasi silang statsmodels 0.15.0 (P-105) | belum |
| `causal.matching.balance_diagnostics` | T2 | SMD langsung/numpy sebelum-sesudah matching (n=300) | belum |
| `causal.rdd.sharp` | T2 | regresi linear lokal numpy langsung pada data sintetik (n=400); diverifikasi silang rdrobust (P-105) | belum |
| `causal.rdd.fuzzy` | T2 | rasio Wald lompatan linear lokal numpy langsung (n=400) | belum |
| `causal.experiment.difference_in_means` | T2 | selisih rerata numpy langsung pada eksperimen sintetik (n=200); diverifikasi silang numpy 2.4.6 (P-105) | belum |
| `sem.pls.pls_sem` | T2 | implementasi numpy langsung algoritma PLS berbobot jalur pada model sintetik (n=300) | belum |
| `sem.pls.plsc` | T2 | implementasi numpy langsung PLSc melalui rho_A pada model sintetik (n=300) | belum |
| `sem.pls.bootstrap` | T2 | bootstrap numpy langsung 200 ulangan pada model sintetik (n=300) | belum |
| `sem.pls.mediation` | T2 | enumerasi jalur numpy langsung pada model sintetik (n=300) | belum |
| `sem.pls.moderation` | T2 | implementasi numpy langsung dua tahap dan produk-indikator pada model sintetik (n=300) | belum |
| `sem.pls.quadratic` | T2 | implementasi numpy langsung dua tahap skor kuadrat pada model sintetik (n=300) | belum |
| `sem.pls.higher_order` | T2 | implementasi numpy langsung indikator berulang dan dua tahap pada model sintetik (n=250) | belum |
| `sem.pls.mga` | T2 | uji permutasi numpy langsung 200 ulangan pada model sintetik (n=300) | belum |
| `sem.pls.micom` | T2 | uji permutasi MICOM numpy langsung 200 ulangan pada model sintetik (n=300) | belum |
| `sem.pls.fimix` | T2 | EM campuran hingga numpy langsung pada model sintetik (n=300) | belum |
| `sem.pls.copula_endogeneity` | T2 | koreksi kopula Gaussian numpy langsung pada model sintetik (n=300) | belum |
| `sem.pls.plspredict` | T2 | PLSpredict numpy langsung 5 lipatan pada model sintetik (n=300) | belum |
| `sem.pls.cvpat` | T2 | CVPAT numpy langsung 5 lipatan pada model sintetik (n=300) | belum |
| `sem.pls.ipma` | T2 | IPMA numpy langsung pada model sintetik (n=300) | belum |
| `sem.pls.nca` | T2 | implementasi numpy langsung efek CE-FDH/CR-FDH, uji permutasi 200 ulangan, dan bottleneck pada model sintetik (n=300) | belum |
| `sem.eval.htmt` | T2 | implementasi numpy langsung HTMT pada model sintetik (n=300) | belum |
| `sem.eval.fornell_larcker` | T2 | implementasi numpy langsung kriteria Fornell-Larcker pada model sintetik (n=300) | belum |
| `sem.eval.blindfolding_q2` | T2 | implementasi numpy langsung blindfolding redundansi D=7 pada model sintetik (n=300) | belum |
| `sem.eval.cross_loadings` | T2 | implementasi numpy langsung cross-loading indikator pada model sintetik (n=300) | belum |
| `sem.eval.composite_reliability` | T2 | implementasi numpy langsung rho_c pada model sintetik (n=300) | belum |
| `sem.eval.ave` | T2 | implementasi numpy langsung AVE pada model sintetik (n=300) | belum |
| `sem.eval.f_squared` | T2 | implementasi numpy langsung f2 Cohen pada model sintetik (n=300) | belum |
| `sem.cb.cbsem_ml` | T2 | implementasi numpy/scipy langsung ML faktor reflektif BFGS (n=300, seed 777); diverifikasi silang semopy 2.3.11 | belum |
| `sem.cb.cbsem_mlm` | T2 | implementasi numpy/scipy langsung skala Satorra-Bentler sandwich (n=300, seed 777) | belum |
| `sem.cb.fit_indices_report` | T2 | implementasi numpy/scipy langsung indeks fit ML + CI RMSEA noncentral (n=300, seed 777); diverifikasi silang semopy 2.3.11 | belum |
| `script.run.stata` | T2 | parser subset Stata dan interpreter `stat-lang` pada anchor sintetis (n=12); regresi dan uji-t pooled diverifikasi silang statsmodels 0.15.0 dan SciPy (C-034) | belum |
| `script.run.spss` | T2 | parser subset SPSS dan interpreter `stat-lang` pada anchor sintetis (n=12); regresi dan uji-t pooled diverifikasi silang statsmodels 0.15.0 dan SciPy (C-034) | belum |
| `script.run.eviews` | T2 | parser subset EViews dan interpreter `stat-lang` pada anchor sintetis (n=12); regresi pada baris sampel diverifikasi silang statsmodels 0.15.0 (C-034) | belum |

## Keterbatasan

- `explore`: tanpa penaksir M; galat baku rata-rata terpangkas dengan jumlah kasus pecahan belum punya acuan terbitan.
- `association`: tanpa uji *linear-by-linear*, gamma, dan kappa; uji eksak tabel besar lewat simulasi Monte Carlo.
- `risk_odds_ratio`: tanpa stratum (Mantel-Haenszel) dan pasangan; interval Baptista-Pike eksak punya acuan terbitan yang
  meleset 1,5e-5, sehingga diperiksa terhadap penjumlahan semua tabel.
- `shapiro_wilk`: aturan Stata untuk nilai kembar disimpulkan dari keluaran tercetak; satu nilai p (`rep78`) berbeda pada
  digit kelima.
- `ks_lilliefors`: nilai p di atas .10 hanya teliti sekitar dua desimal, dan di atas .90 tidak ditampilkan.
- `levene`: baris derajat bebas yang disesuaikan belum pernah dibandingkan dengan nilai cetak SPSS.
- `independent`: interval ukuran efek dengan akar rata-rata varians (pilihan awal) belum punya nilai terbitan; diperiksa
  terhadap uji Welch dan ekor distribusinya.
- `paired`: ukuran efek dengan akar rata-rata varians tidak diberi interval.
- `oneway`: data NIST `SmLs07` tidak dapat disimpan tepat dalam presisi ganda, sehingga diperiksa terhadap hasil eksak dari
  angka yang tersimpan, bukan nilai sertifikat.
- `twoway`, `ancova`, `manova`: interval eta kuadrat parsial hanya diturunkan untuk rancangan seimbang dan belum punya nilai
  terbitan di sini. Sel kosong ditolak bila ada interaksi (tanpa jenis IV).
- `manova`: tanpa kovariat, uji Box M, dan F McKeon untuk Hotelling-Lawley.
- `posthoc` ketiga metode: hanya untuk kelompok independen satu faktor; perbandingan rata-rata majinal dari model
  faktorial atau kovariat belum ada.
- `tukey`: interval Stata dibandingkan dengan toleransi 3e-6 karena rata-rata yang tercetak hanya enam desimal.
- `bonferroni`: nilai acuan berasal dari ringkasan tercetak SPSS (selisih, MSE, db), bukan data mentah; halaman
  aslinya gagal diambil (500) sehingga angka diambil dari ekstrak halaman yang sama dan diverifikasi ulang secara
  aritmetika.
- `games_howell`: nilai acuan tercetak tiga angka signifikan.
- `nonpar` keempat metode: nilai p eksak untuk sampel berukuran sedang menggunakan distribusi rantai-Fisher secara
  langsung (bila tidak ada ties), dan seluruh metode `corr` berbobot ditolak; ukuran efek khusus `wilcoxon` dan
  `friedman` belum ada.
- `corr.pearson`: koefisien selalu tercetak; uji t dan internal Fisher memerlukan setidaknya empat pasangan lengkap.
- `corr.spearman`: nilai p eksak dihitung hingga 12 pasangan; di luar itu digunakan aproksimasi t atau aproksimasi beta
  momen Stata, dan metode yang digunakan disebutkan dalam output.
- `corr.kendall_tau_b`: distribusi eksak hanya dihitung tanpa ties dan hingga 50 pasangan; dengan ties digunakan
  aproksimasi normal dengan koreksi varians ties.
- `corr.partial`: hanya kasus lengkap untuk semua variabel yang terlibat; kovariat kolinear saling menghilangkan dan
  derajat bebas efektif dinyatakan dalam output.
- `reliability.cronbach_alpha`: butir yang berbalik skornya tidak dibalik otomatis; interval Feldt mengasumsikan
  tau-ekuivalensi esensial dan tidak tersedia bila alpha mencapai 1.
- `reliability.mcdonald_omega`: model satu faktor kongenerik diestimasi dengan likelihood maksimum (Nelder-Mead
  deterministik dari awal sumbu-prinsipal); omega memerlukan sedikitnya tiga butir dan intervalnya bootstrap
  persentil 500 resample.
- `dimred.pca`: hanya komponen tanpa skor; tanda loadings mengikuti konvensi eigensolver (unsur terbesar mutlak positif).
- `dimred.efa`: faktorisasi poros utama dengan rotasi ortogonal saja (tanpa oblimin/promax dan tanpa skor faktor); tanpa jangkar
  tercetak yang dapat direproduksi, verifikasi hanya T4.
- `cluster.kmeans`: mulai deterministik multi-start (bukan acak seperti `nstart` R); optimum lokal terbaik dari start terdaftar, bukan optimum global terbukti.
- `cluster.hierarchical`: hanya tautan ward/complete/single/average dengan jarak euclidean/manhattan; tanpa centroid/median (pola balik) dan tanpa potongan pada tinggi tertentu.
- `discriminant.lda`: hanya diskriminan linear dengan kovariansi gabungan; tanpa QDA, tanpa validasi silang leave-one-out, dan tanpa skor diskriminan per kasus. Tanda koefisien mengikuti konvensi unsur terbesar mutlak positif (tanda LD1 berbeda dari cetakan MASS).
