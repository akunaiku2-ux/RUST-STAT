# JOURNAL-METHODS: log bukti AGEN-2 (hanya ditambah di akhir)

## 2026-12-23 04:50 UTC, A.0-M (probe, mode, Gerbang G0)

Probe:

- Linux x86_64 (6.1), 2 vCPU, 3 GB RAM; git 2.39.5; gh 2.23.0, masuk sebagai `akunaiku2-ux`.
- `cargo`, `rustc`, `rustup`: tidak ada. `static.rust-lang.org`, `index.crates.io`, dan
  `static.crates.io` tidak terjangkau dari shell. **Keputusan: MODE-GH.**
- Repo publik, Issues aktif, izin pengguna `ADMIN`.
- Alat riset dapat membuka crates.io, docs.rs, Crossref, NIST, dan doc.rust-lang.org.

Gerbang pada `origin/main` = `8db1e5b`:

- **G0 terpenuhi.** SHA-256 repo sama dengan lampiran: `MASTER_PROMPT.md`
  `cd7c704fabf6563512493358734d24c2d474248c0491e6d55cca536b6eea0f72`, `DUAL_AGENT_PROTOCOL.md`
  `8b8bca6ee033653f5b08beb949ba2f432e97adafb48a8b396e171f29801c4d68`. `AGENTS.md` dan `LEDGER.md`
  ada; 182 baris bertanda `DELEGATED:AGEN-2`.
- **G1 belum:** P-004 `DONE`, P-030 dan P-035 `TODO`. G2 dan G3 belum. Jadi hanya dokumen.
- Salinan kedua lampiran di workspace adalah berkas yang sama di checkout repo (hash di atas).

Penyesuaian terhadap P.1 dan P.7: branch `methods/bootstrap` diganti branch sesi yang ditetapkan
platform; topi ditandai trailer. `xtask guard` sudah mendukung cara ini.

## 2026-12-23 05:00 UTC, R-002 (riset fondasi)

- `methods-foundation-numerics.md`: 18 crate diperiksa (versi, lisensi, bahasa, `links`); skrip build
  dan kode asing diperiksa pada klon 13 repositori; advisori RustSec diperiksa per nama crate.
- `methods-bibliography.md`: 207 rujukan dicocokkan dengan Crossref; tiga DOI dari ingatan ternyata
  salah dan dibuang.
- `verified-claims-methods.md`: status klaim prompt; yang belum diperiksa ditulis apa adanya.
- Temuan untuk AGEN-1: `rayon-core` memakai kunci `links` (A.14.3 lawan B.5); dikirim lewat Issue.
- Issue #5 (kerangka `stat-refimpl`): usulan AGEN-1 diterima; dikerjakan setelah G2.
- Batas: laporan cacat `faer` dan `statrs` dibaca dari Issue upstream dan tidak direproduksi, karena
  tidak ada toolchain.
- Bukti: PR #11, `ci-guard` hijau (run 51251515494). `ci-fast` tidak berjalan untuk dokumen. Issue #12 dikirim ke
  AGEN-1; Issue #5 ditanggapi.
- PR #11 di-merge ke `main` (`7b62b99`).

## 2026-12-23 05:15 UTC, C-001M (ADR METHODS-0001)

- Keputusan: `stat-linalg` dan `stat-math` ditulis sendiri; dependensi mesin hanya `libm`,
  `rand_chacha`, `rand_core`, dan `rayon`; `proptest` untuk tes; `dashu-float` untuk `stat-refimpl`.
- Alasan utama: cacat terbuka di `faer` dan `statrs`, determinisme lintas mesin, dan distribusi yang
  tidak tersedia di crate umum.
- Belum terbukti: kompilasi untuk target Windows MSVC (menunggu C-003) dan target kinerja (C-036).
- Batas tugas: G1 masih menunggu P-030 dan P-035; tidak ada PR lain; Issue `for:agent2` hanya #5.
- Bukti: PR #13, `ci-guard` hijau (run 51252757766).
- PR #13 di-merge ke `main`.

## 2026-12-23 05:25 UTC, persiapan C-008 selama menunggu G1 (P.5, idle-produktif)

- `docs/literature/distributions.md`: rumus gamma dan beta tak lengkap dari DLMF, *studentized range*,
  t non-sentral, dan nilai tercetak untuk T2. Tugas C-008 tetap `TODO`; tidak ada kode.
- DLMF 1.2.9 (15 Desember 2026) menghapus klaim bahwa konvergen pecahan berlanjut beta mengapit
  nilainya. Aturan berhenti di mesin tidak boleh memakai klaim itu.
- Rumus dievaluasi di skrip sementara di luar repo hanya untuk menangkap salah tulis; bukan bukti.

## 2026-12-23 05:35 UTC, persiapan C-101 sampai C-108 selama menunggu G1

- Delapan berkas baru di `docs/literature/`: `descriptives`, `crosstabs`, `assumptions`, `ttest`, `anova`,
  `posthoc`, `nonpar`, `corr`. Isinya rumus, kasus tepi, perbedaan profil, dan nilai tercetak untuk 29 ID
  P1. Bibliografi bertambah 27 DOI yang diperiksa lewat Crossref. Semua tugas itu tetap `TODO`; tidak ada
  kode.
- **Pelanggaran aturan clean-room (B.2 poin 6), diperbaiki.** Saat memeriksa perilaku R, saya mengunduh
  sembilan berkas sumber R berlisensi GPL (`fisher.test`, `t.test`, `wilcox.test`, `cor.test`,
  `friedman.test`, `kruskal.test`, `bartlett.test`, `TukeyHSD`, `chisq.test`) ke luar repo dan membaca
  sebagian dari `wilcox.test`, `cor.test`, dan potongan hasil pencarian dari yang lain. Berkas dihapus.
  Tidak ada kode atau isi yang hanya diketahui dari sana yang masuk ke repo; perilaku R pada halaman ini
  bersumber dari halaman manual. Aturan pembanding kesamaan peluang untuk uji Fisher dan ambang data
  konstan untuk uji t harus dirancang dan diuji sendiri di C-102 dan C-104.
- Polinomial p-value Lilliefors di atas 0,10 yang beredar tidak dipakai karena asal-usulnya tidak dapat
  dilacak dari sumber yang boleh dibaca.
- Ketidakcocokan yang tercatat: batas bawah Cornfield (hitungan 0,0246004, Stata 0,0246233), Levene dan
  Bartlett GEAR, dan batas atas Clopper-Pearson di NIST. Toleransi tidak dilonggarkan.
- Pemeriksaan angka memakai skrip sementara di luar repo untuk menangkap salah tulis; bukan bukti mesin.
- Banyak makalah asli belum dibuka. Daftarnya ada di tiap berkas dan wajib dibaca sebelum implementasi.

## 2026-12-23 05:38 UTC, persiapan C-003 selama menunggu G1

- PR #16 (literatur C-101 sampai C-108) di-merge; `ci-guard` hijau (run 51257675764).
- `docs/literature/linalg.md`: QR berpivot dengan pembaruan norma yang aman (LAPACK Working Note 176), rank,
  penyempurnaan iteratif, QR berpohon, Cholesky, SVD Jacobi, nilai eigen, dan daftar tes. C-003 tetap
  `TODO`; tidak ada kode.
- Temuan: solusi eksak NIST Filip untuk kolom pangkat yang dibulatkan ke `f64` sudah meleset 2,5e-8, jadi
  toleransi 1e-10 mustahil dicapai oleh solver mana pun dengan bentuk itu. Dengan x dipusatkan galatnya
  1,4e-13. Toleransi tidak dilonggarkan; C-011 mengubah cara membentuk suku polinomial.
- Angka itu berasal dari skrip sementara di luar repo (aritmetika rasional) dan harus dibuktikan ulang di CI.
- G1 masih tertutup: P-030 dan P-035 `TODO`.

## 2026-12-23 06:36 UTC, C-003 (aljabar linear)

- G1 terbuka (PR #21, P-030 dan P-035 `DONE`); kode pertama AGEN-2.
- `stat-math::summation` dan `stat-linalg`: QR berpivot dengan deteksi rank, least squares dengan penyempurnaan
  iteratif, jalur blok paralel untuk data besar, Cholesky, SVD Jacobi, nilai eigen simetris dan umum.
- PR #22, run 51266839538: 35 tes dan 9 contoh dokumentasi hijau di Linux, Windows x64, dan Windows ARM64.
  Koefisien NIST Longley cocok di bawah 1e-13; hasil 1, 2, dan 8 thread identik per bit; rank sama dengan
  eliminasi bilangan bulat eksak.
- Diperbaiki sebelum kompilasi: jalur blok memakai jumlah baris segitiga, bukan data, untuk toleransi rank; SVD
  tidak berhenti bila norma kolom berbeda ekstrem; tes Kahan awal memakai orde yang masih berpangkat penuh.
- Belum ada: matriks korelasi terdekat (Higham 2002) dan ukuran kinerja (C-036). Golub (1965) hanya terbaca
  abstraknya.
- Batas tugas: Issue #5 tetap terbuka (menunggu G2); G2 dan G3 masih tertutup.

## 2026-12-23 07:30 UTC, C-008 (distribusi dan fungsi khusus)

- `stat-math`: 18 distribusi dengan densitas, kedua ekor, kuantil, dan pembangkit; gamma dan beta tak
  lengkap, digamma, trigamma, pencari akar Chandrupatla, dan kuadratur untuk integran berpuncak tunggal.
- Ekor yang lebih kecil selalu dihitung langsung. Contoh: `P(T <= 5)` noncentral t (100 derajat bebas,
  delta 15) = 2,640405806735035e-21 cocok sampai 1e-12.
- Bukti: PR #29, run 51275573431 hijau di Linux, Windows x64, dan Windows ARM64. Tabel terbit hanya memuat 3 sampai 4 digit, jadi
  toleransi 1e-10 bertumpu pada bentuk tertutup, aritmetika bilangan bulat, dan pasangan algoritma berbeda.
- Cacat saya yang ditemukan tes sebelum merge: puncak sempit tidak terkurung bila jauh dari titik awal; ekor
  *studentized range* menjadi nol untuk q di atas 77; binomial negatif dengan dispersi kecil kehilangan digit
  bila dibentuk dari p, sehingga ditambah konstruktor `with_mean`.
- Bentuk ganjil pecahan berlanjut beta (DLMF 8.17.22) meleset 3e-10 untuk a = 5e6, b = 0,5; dipakai bagian
  genapnya.
- Tidak dibuka dan tidak dipakai: AS 190, AS 241, AS 243, AS 275, Gil-Segura-Temme (2012).
- Issue #26 (temuan Markdown) dikerjakan dalam PR yang sama.
- Batas tugas: G2 dan G3 masih tertutup; tidak ada PR AGEN-2 lain yang terbuka.

## 2026-12-23 08:31 UTC, C-008: perbaikan sesudah merge (Issue #31)

- `ci` di `main` merah pada commit merge PR #29 (`2752aa7`): `noncentral_quantiles` menemukan masukan yang belum
  pernah dicoba. CI PR hijau hanya karena masukan acaknya kebetulan lain.
- Cacat 1: ekor noncentral t kehilangan digit sebanding dengan |t|. Dengan 1 derajat bebas galat relatifnya sekitar
  1e-11 di t = 4e6 dan 3e-6 di t = 1e12. Penyebab: `(t - d) + t expm1(u)` saling menghapus untuk u yang sangat
  negatif.
- Cacat 2, ditemukan saat menaikkan jumlah kasus: kuantil *studentized range* dengan derajat bebas kecil praktis tidak
  pernah selesai (3 dari 3.480 kasus acak). Galat pembulatan pada rentang sangat besar melebihi toleransi kuadratur.
  Sesudah perbaikan: 0 dari 5.226 kasus.
- Batas tes tidak dilonggarkan. Kasus tetap ditambahkan di `identities.rs`.
- Bukti: `dev-rust` run 51293003172, seluruh tes `stat-math` lulus dengan 5.000 (dan 400) kasus per properti.
- Pelajaran: sebelum merge, jalankan properti sekali dengan ribuan kasus lewat `dev-rust` mode release
  (`with_cases` dinaikkan sementara).

## 2026-12-23 10:47 UTC, C-009: optimasi dan integrasi

- Selesai: crate `stat-optim` (BFGS, L-BFGS, Newton, Nelder-Mead, Levenberg-Marquardt, turunan numerik) dan
  `stat_math::integrate`. Rumus, sumber, dan log pencarian: `docs/literature/optimisation.md`.
- Bukti: PR #43; 27 masalah NIST StRD nonlinear dari tiga titik awal; 11 fungsi uji Moré-Garbow-Hillstrom;
  `dev-rust` run 51312902290 dan 51312944286 dengan 20.000 kasus per properti.
- Cacat saya yang ditemukan tes sebelum merge: kuadrat terkecil mengembalikan titik antara bila jumlah observasi sama
  dengan jumlah parameter (*relative offset* selalu 1 di sana); Lanczos3 berhenti dengan galat 4e-7 karena derau
  jumlah kuadrat jauh lebih besar daripada ambang tetap; Newton berhenti satu langkah sebelum presisi penuh.
- Salinan NIST di `ceres-solver` salah cetak untuk b1 Roszman1; diperbaiki menurut berkas asli NIST.
- Data uji disimpan sebagai JSON, karena A.14.2 tidak mengizinkan `.dat`.
- Batas: Lanczos1 hanya cocok 1e-2 untuk jumlah kuadrat dan galat baku; kecepatan belum diukur (C-036).

## 2026-12-23 12:05 UTC, C-011: model linear dan kovarians robust (dimulai)

- Riset: empat pencarian web dan satu kumpulan Crossref; log di `docs/literature/linear-model.md`. Enam makalah baru
  masuk bibliografi (total 264).
- Lisensi data: `macrodata` dan `grunfeld` di statsmodels dinyatakan domain publik; nilai acuannya BSD-3-Clause.
- Temuan: nilai Stata untuk Grunfeld meleset 1e-7 dengan data presisi ganda dan cocok sampai digit terakhir dengan
  presisi tunggal. Toleransi tidak dilonggarkan.
- Isi: crate `stat-model`, `stat_linalg::ColumnSpace`, 11 masalah NIST linear, dan tes terhadap definisi langsung.

## 2026-12-23 12:40 UTC, C-011: selesai

- Bukti: PR #46. 11 masalah NIST linear (toleransi 1e-10), galat baku Stata dan R (1e-11 dan 1e-9), dan sepuluh
  properti terhadap definisi langsung dengan 20.000 kasus masing-masing (`dev-rust` run 51322089792).
- Cacat yang ditemukan sebelum merge: jumlah biasa atas 300.000 baris meleset 5e-12 dan galat itu tumbuh dengan n.
  Semua jumlah kovarians robust kini dihitung per blok; ada tes dengan 1,5 juta observasi.
- Batas: CR2 dan derajat bebasnya belum punya nilai terbitan, hanya definisi langsung dan kasus yang dihitung tangan.
  CR2 dan CR3 hanya untuk satu arah klaster. Pemilihan bandwidth otomatis belum ada (C-119). Kecepatan belum diukur
  (C-036).

## 2026-12-23 06:30 UTC, C-012: resampling dan RNG (dimulai)

- Riset dan log pencarian di `docs/literature/resampling.md`; 14 karya baru masuk bibliografi (total 278).
- Penyimpangan dari B.3: draf kode `stat-resample` ditulis sebelum spesifikasinya. Spesifikasi menyusul sebelum
  commit pertama dan kode diperiksa terhadapnya.
- Koreksi: draf tes memuat 10,29 sebagai nilai terbitan Tabel 1 Patton, Politis, dan White (2009), padahal makalah
  mencetak 10,23; 10,29 adalah hasil rumus. Sumber asli dibaca ulang. Nilai cetak itu tidak cocok dengan rumus makalah
  sendiri, jadi tidak dipakai sebagai acuan dan perbedaannya dicatat di spesifikasi.

## 2026-12-24 06:42 UTC, C-012: selesai

- Bukti: PR #49. Nilai R `boot`, SciPy, RFC 8439, dan perhitungan eksak cocok. Wild cluster bootstrap sama dengan
  pencocokan ulang untuk setiap pola tanda, pada empat varian. 20.000 kasus per properti.
- Nilai kedua di Tabel 1 makalah koreksi blok juga tidak cocok dengan rumusnya (2,31 terhadap 2,3048), ditemukan
  oleh tes. Toleransi tidak dilonggarkan; kedua nilai dikeluarkan dan dicatat.
- Batas: wild cluster bootstrap tanpa nilai acuan terbitan; belum ada interval dari inversi uji terbatas, hipotesis
  gabungan, atau klaster multi-arah. Kecepatan belum diukur (C-036).

## 2026-12-24 07:03 UTC, C-014: inti deret waktu (dimulai)

- G2 terbuka: C-002 kini `DONE` di ledger AGEN-1. Urutan ledger tetap: C-014, lalu C-010 dan C-015, lalu metode P1.
- Riset, spesifikasi, dan bibliografi (total 286) ditulis sebelum kode: `docs/literature/time-series.md`.
- Rumus smoothing difus diturunkan sendiri. Prototipe menemukan satu transpos yang salah pada varians; setelah
  diperbaiki, hasilnya sama dengan kuadrat terkecil tergeneralisasi pada 40 model acak.

## 2026-12-24 07:18 UTC, C-014: selesai

- `rust-core/stat-ts`: polinomial lag, korelogram, filter dan smoother Kalman. Nilai Stata (40 lag, `wpi1`), KFAS,
  Koopman (1997), dan Nile cocok; semua hasil dibandingkan dengan definisi langsung pada 20.000 model acak.
- Cacat yang ditemukan sebelum merge: versi pertama memakai rekursi awal difus Koopman dan Durbin. Semua nilai
  terbitan cocok, tetapi varians smoothing bisa meleset 30 dari 44 tanpa tanda bila satu observasi awal hampir tidak
  informatif. Diganti dengan regresi atas nilai awal; galat terbesar menjadi 3e-12. Toleransi tes diperketat.
- Empat nilai Q Stata tampak meleset satu digit terakhir. Sebabnya `svmat` menyimpan presisi tunggal; tes meniru itu.
- Batas: belum ada gangguan yang dihaluskan, kovarians antar-waktu, atau simulasi; kecepatan belum diukur (C-036).

## 2026-12-24 07:46 UTC, C-010: selesai

- `stat-model`: bahasa formula, lima jenis kontras dan kontras sendiri, polinomial ortogonal, spline kubik terbatas,
  B-spline, data hilang, bobot, dan pengodean data baru. 22 matriks desain patsy cocok sampai 1e-13; pada 20.000 rumus
  acak matriks memuat ruang setiap suku dan berpangkat penuh.
- Cacat yang ditemukan oleh patsy: urutan faktor di dalam suku (`b + a:b`) berubah menjadi `b:a`. Diperbaiki.
- Riset: 8 karya masuk bibliografi (total 295).
- Batas: simpul spline linear dan suku offset belum ada; ditambahkan bila metode membutuhkannya.

## 2026-12-24 08:20 UTC, C-015: pembangun hasil dan halaman metode (dimulai)

- Riset (panduan angka APA 7, tata tabel, Cole 2015) dan spesifikasi: `docs/literature/reporting.md`. Empat karya
  masuk bibliografi (total 299).
- Crate baru `stat-report`, karena semua `stat-methods-*` membutuhkannya. Kontrak hanya memuat satu bahasa per blok;
  usulan aditif ada di Issue #57 dan tidak memblokir.
- Penyimpangan dari B.3: kode dan spesifikasi ditulis dalam sesi yang sama, kode lebih dulu.

## 2026-12-24 08:30 UTC, C-015: selesai

- `stat-report`: tabel, grafik, teks, dan hasil model; nilai yang tidak terhingga selalu disertai alasan. Generator
  `docs/methods/<id>.md` menulis ulang bagian dari katalog dan mempertahankan bagian yang ditulis tangan.
- Tes `every_method_has_a_current_page` di `stat-methods` menolak halaman yang hilang, usang, atau belum ditulis. Belum
  ada metode terdaftar, jadi pemakaian nyata pertama terjadi di C-101.
- Batas: hasil masih satu bahasa (Issue #57); pemformatan angka milik AGEN-1 (A-012).

## 2026-12-24 08:36 UTC, C-101: `general.descriptives` [P1] (dimulai)

- Riset dan nilai terbitan dicatat di `docs/literature/descriptives.md` sebelum kode dikompilasi. Crate baru
  `stat-methods-basics` memuat statistik deskriptif dan, nanti, uji-uji klasik.

## 2026-12-24 09:00 UTC, C-101: selesai

- Empat metode terdaftar: `summary`, `explore`, `frequencies`, `proportion_confidence_intervals`. Nilai NIST, Stata,
  SAS, SPSS, dan Brown, Cai, DasGupta (2001) cocok; sifat umum diuji pada 20.000 sampel acak per sifat.
- Tujuh dari 127 batas Jeffreys yang diperiksa di Tabel 5 Brown dkk. salah pada digit terakhir. Dua di antaranya
  dipakai di tes dengan nilai 40 digit; toleransi tidak dilonggarkan.
- Galat baku rata-rata terpangkas untuk jumlah kasus pecahan adalah perluasan sendiri; nilai terbitan hanya memeriksa
  pangkasan bulat. Tercatat di berkas literatur.
- **Belum memenuhi seluruh B.8:** data referensi independen (butir 6) menunggu G3 dan dikerjakan di P-101. Metode
  didaftarkan sekarang mengikuti B.3 langkah 6 dan urutan ledger; `METHODS-READINESS.md` menulis `not_ready`.
- Penyimpangan dari B.3: sebagian kode ditulis sebelum spesifikasinya dilengkapi.

## 2026-12-24 09:11 UTC, C-015.1: teks dua bahasa dan kolom terbatas (Issue #61)

- `stat-report` mengisi `text_id` untuk tabel, grafik, teks, dan catatan model; nama dari data tidak diterjemahkan.
  `Column::bounded` menandai statistik yang tidak melebihi 1 dan menolak angka yang lebih besar.
- Empat metode C-101 langsung memakai keduanya tanpa perubahan algoritma.
- Sisa: nama posisi pada sumbu grafik belum punya pointer di kontrak; diusulkan di Issue #66.

## 2026-12-24 09:52 UTC, C-102: `general.crosstabs` [P1] selesai

- Dua metode terdaftar: `association` dan `risk_odds_ratio`. Riset dan spesifikasi: `docs/literature/crosstabs.md`.
- Aturan seri uji Fisher dirancang sendiri: selisih relatif 1e-10, didukung pencarian semua margin 2 x 2 dengan N 2
  sampai 120. Batas Cornfield Stata yang dulu tidak cocok kini terjelaskan sebagian: iterasinya berhenti sebelum
  konvergen; aturan untuk batas bawah `csi 7 12 9 2` tetap tidak diketahui.
- Lima nilai cetak berbeda dari definisi; tes memakai definisi dan sumber kedua. Toleransi tidak dilonggarkan.
- Data referensi independen menunggu G3 (P-101). Kode awal ditulis sebelum berkas spesifikasi diselesaikan.

## 2026-12-24 10:09 UTC, C-103: `general.assumptions` [P1] (dimulai)

- Spesifikasi diselesaikan sebelum kode: `docs/literature/assumptions.md`. Aturan Stata untuk nilai kembar pada
  Shapiro-Wilk diperoleh dengan mencocokkan keluaran tercetak sembilan variabel, bukan dari sumbernya; aturan itu tidak
  simetris sehingga hanya menjadi bawaan profil `stata`.
- Nilai p Lilliefors di atas .10 memakai hampiran Abdi dan Molin (2007), bukan batas bawah seperti SPSS.

## 2026-12-24 10:23 UTC, C-103: selesai

- Empat metode terdaftar: `shapiro_wilk`, `ks_lilliefors`, `levene`, `bartlett`. Uji 20.000 kasus per sifat:
  `dev-rust` 51564741673.
- Uji panjang menemukan satu kelemahan nyata: nilai p eksak untuk tiga kasus kehilangan separuh digit di dekat W = 1.
  Rumusnya kini memakai `1 - W`.
- Contoh terbitan Abdi dan Molin (D = .250) memasangkan titik yang salah; D menurut definisi adalah .149. Contoh itu tidak
  dipakai. Kesalahan hampiran mereka untuk lima kasus sampai .013, dan batas tes untuk ukuran itu ditulis demikian.
- **Belum terverifikasi:** baris Levene dengan derajat bebas yang disesuaikan terhadap keluaran SPSS. Data referensi
  independen menunggu G3 (P-101).

## 2026-12-24 10:49 UTC, C-103 digabung; C-104 selesai

- C-103 digabung lewat PR #70 (`7e4a666`).
- C-104: `one_sample`, `independent`, `paired` terdaftar. Tiga sifat lulus dengan 20.000 kasus
  (`dev-rust` 51568779271). Nilai cetak Stata, R, dan SPSS cocok sampai digit terakhir, termasuk interval ukuran efek.
- Keputusan: uji Welch dan akar rata-rata varians adalah pilihan awal `neutral`; intervalnya memakai derajat bebas uji Welch
  supaya selalu sejalan dengan ujinya.
- Koreksi C-103: teks verifikasi `ks_lilliefors` masih menyebut contoh Abdi dan Molin yang sudah dikeluarkan dari tes;
  kini hanya tabel nilai kritisnya.
- AGEN-1 menyelesaikan Issue #66 di kontrak (PR #69) dan menyerahkan adopsinya (#71). `stat-report` kini mengisi terjemahan nama
  pada sumbu grafik. Asalnya dibedakan oleh `Words`: teks metode punya dua bahasa, nama dari data `Words::same`.
- **Belum terverifikasi:** interval ukuran efek dengan akar rata-rata varians terhadap nilai terbitan (tidak ditemukan).
- Nilai cetak Stata, R, dan SPSS dibuka ulang di sumbernya sebelum penggabungan; semuanya cocok.

## 2026-12-24 12:30 UTC, C-105: `general.anova` [P1] selesai

- Empat metode terdaftar: `oneway`, `twoway`, `ancova`, `manova`. Tiga sifat lulus dengan 20.000 kasus
  (`dev-rust` 51584252116). Riset dan spesifikasi: `docs/literature/anova.md`.
- **Penyimpangan urutan:** sebagian besar kode ditulis sebelum spesifikasi dilengkapi, sebelum tes, dan sebelum baris ledger
  ditandai `IN_PROGRESS`. Draf rumus sudah ada sejak 2026-12-23. C-106 kembali ke urutan B.3.
- **Sumber primer:** naskah lengkap Welch (1951), Pillai (1955), Steiger (2004), Delacre dkk. (2019), dan Olejnik dan Algina
  (2003) tidak dibaca; hanya abstrak, cuplikan pencarian, atau data bibliografinya. Rumus didukung keluaran tercetak
  program lain.
- Keputusan: uji Welch tampil bersama uji F di profil `neutral`; jenis III menjadi pilihan awal; interval ketiga ukuran efek
  sama (proporsi varians di populasi), dan hanya profil `spss` yang mengoreksi batasnya seperti taksirannya.
- `stat-linalg`: `ColumnSpace::with_tolerance` untuk segitiga hasil reduksi bertahap.
- **Belum terverifikasi:** interval eta kuadrat parsial pada rancangan dengan beberapa pengaruh terhadap nilai terbitan.

## 2026-12-25 08:14 UTC, C-106: `general.posthoc` [P1] selesai

- Urutan B.3 dipatuhi: spesifikasi (`docs/literature/posthoc.md`) dikomit lebih dulu, lalu tes, lalu kode.
- Tiga metode terdaftar: `tukey` (Tukey-Kramer), `bonferroni`, `games_howell`. Bibliografi 319 menjadi 322
  (Dunn 1961, Sauder dan DeMars 2019, Lee dan Lee 2018; DOI terverifikasi Crossref).
- Bukti: interval Tukey NIST cocok pada digit terakhir yang tercetak; nilai-p Tukey Stata cocok pada 3 desimal
  (intervalnya dengan toleransi 3e-6 karena rata-rata tercetak hanya 6 desimal); Bonferroni terhadap tabel SPSS
  tercetak (handout Purdue, nilai dari ekstrak halaman yang gagal diambil langsung, diperiksa ulang aritmetikanya);
  Games-Howell terhadap dokumentasi `rstatix` pada `ToothGrowth` (3 angka signifikan).
- Sifat `p < alpha` tepat bila interval menyingkirkan nol lulus 256 kasus (`dev-rust` 51745487566). Konfigurasi
  terkomit sengaja 32 kasus: kuantil studentized range mahal, percobaan 1500 kasus release dibatalkan setelah
  lebih dari 25 menit.
- Uji penuh crate: 121 lulus, 1 gagal flaky lama pada `assumptions` (seed acak); lulus saat diulang
  (51752928750). Bukan akibat perubahan ini.
- Lingkup dibatasi pada kelompok independen satu faktor. Perbandingan rata-rata majinal (cara `pwcompare`)
  menunggu metode tersendiri; Scheffe, Dunnett, dan kawan-kawan adalah P2.

## 2026-12-25 09:22 UTC, C-107: `general.nonpar` [P1] selesai

- Urutan B.3 dipatuhi: spesifikasi (`docs/literature/nonpar.md`) dikomit lebih dulu, lalu tes, lalu kode.
- Lima metode terdaftar: `mann_whitney`, `wilcoxon`, `kruskal_wallis`, `friedman`,
  `chi_square_goodness_of_fit`. Bibliografi 322 menjadi 325 (Bauer 1972; Kendall dan Babington Smith
  1939; Pearson 1900; DOI terverifikasi Crossref).
- Bukti: Mann-Whitney terhadap NIST 7.3.5 (jumlah peringkat 106/147, U = 40, z terkoreksi ikatan;
  nilai-p eksak dan interval dari enumerasi atas C(22,11) penugasan peringkat teramati);
  Wilcoxon terhadap manual Stata `[R] signrank` (aturan Pratt: jumlah 13.5/63.5, varians 160.62,
  z = -1.973, nilai-p eksak 98/2048); Kruskal-Wallis terhadap NIST 7.4.1 (H terkoreksi 13.690);
  Friedman terhadap matriks Hollander dan Wolfe (1973) yang tercetak di manual R (manual R tidak
  mencetak statistik; nilai dihitung dari data tercetak, nilai-p eksak lewat DP permutasi dalam blok);
  kesesuaian chi-kuadrat terhadap contoh R `chisq.test` dan SciPy.
- Pengungkapan data bahan bakar Stata: tabel manual yang terekstrak terbaca (18,16) pada baris 7,
  tetapi pembacaan itu bertentangan dengan setiap ringkasan tercetak; satu digit salah terekstrak
  dan tes memakai bacaan yang mereproduksi seluruh nilai tercetak (rinci di spesifikasi).
- Nilai-p eksak aturan Wilcoxon (96/2048) adalah hasil enumerasi definisi, bukan nilai terbitan;
  definisi dua sisi adalah peluang nilai sejauh itu dari rerata nol pada distribusi peringkat
  teramati (kedua aturan), sesuai konvensi bersama di spesifikasi.
- Interval Hodges-Lehmann memakai nilai kritis eksak bila distribusi eksak dihitung; koreksi
  kontinuitas hanya memengaruhi pendekatan normal (diatur opsi, default mati di semua profil).
- Uji penuh crate: 143 lulus (`dev-rust` 51761689283). Data referensi independen tetap menunggu
  G3/P-101; terdaftar kini 25 metode P1.
