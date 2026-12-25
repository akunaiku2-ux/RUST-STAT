# CONTEXT-METHODS: memori kerja ringkas AGEN-2 (diperbarui di setiap batas tugas)

## Peran

- Saya AGEN-2 ("Nalar Metode"): 882 ID metode, pustaka numerik, `stat-lang`, data referensi,
  literatur, dan halaman metode. Jalur yang boleh ditulis: P.3 dan `[workstream.methods]` di
  `.github/ownership.toml`. Tidak merilis dan tidak mengedit berkas AGEN-1.
- Trailer commit: `Workstream: methods` dan `Agent: 2`. Scope: `methods` atau `methods/<famili>`.
  Label PR: `agent:2`.

## Lingkungan

- **MODE-GH.** Tidak ada `cargo`, `rustc`, atau `rustup` di sandbox; kompilasi dan tes hanya di
  GitHub Actions.
- Platform hanya mengizinkan satu branch sesi (`arena/...`), jadi prefix `methods/` tidak dipakai.
  `xtask guard` mengenali topi dari trailer. AGEN-1 bekerja dengan cara yang sama (ADR PLATFORM-0001).
- Shell hanya menjangkau github.com, api.github.com, codeload, npm, dan PyPI. crates.io, docs.rs,
  Crossref, dan NIST terjangkau lewat alat riset.
- `gh` 2.23: `gh pr edit` dan `gh issue view` tanpa `--json` bermasalah; pakai `gh api`.

## Gerbang (2026-12-23)

- G0, G1, dan G2 terbuka (C-002 `DONE`, PR #44). Kode metode boleh ditulis menurut `docs/agent/INTERFACE_METHODS.md`.
- G3 menunggu P-011 dan P-012: belum ada `.json` di `qa/reference-data`.

## Fakta yang mudah dilupakan

- `rayon-core` sudah masuk daftar putih penjaga kemurnian (Issue #12, PR #18).
- Periksa Markdown sebelum push: `rumdl check <berkas>` (paket PyPI `rumdl`); `ci-guard` menolak temuan pada
  berkas yang diubah.
- Setelah mengubah dependensi atau format: `gh workflow run autofix.yml --ref <branch>`, lalu `git pull`. Hasil CI
  ada di komentar "CI Digest" pada PR.
- `f64::exp`, `f64::ln`, dan sejenisnya tidak deterministik antar-platform menurut dokumentasi std.
- `qtukey` di R hanya akurat sampai desimal keempat; jangan dipakai sebagai acuan ketat.
- Pecahan berlanjut beta tidak mengapit nilainya (koreksi DLMF 1.2.9); lihat `docs/literature/distributions.md`.
- Satu panggilan Crossref dengan banyak `filter=doi:` memverifikasi banyak DOI sekaligus.
- **Jangan membuka kode sumber R atau paket GPL** (B.2 poin 6), juga lewat `gh api`. Untuk R pakai
  halaman manual di stat.ethz.ch.
- R 4.7 (pengembangan) mengubah `wilcox.test`: nol dipertahankan dan p eksak berlaku dengan seri. Profil
  "R" harus menyebut versi.
- Nilai yang belum cocok: digit terakhir NIST untuk GEAR. Batas Cornfield dan batas eksak Stata berhenti sebelum
  konvergen; lihat `docs/literature/crosstabs.md`.
- NIST Filip tidak dapat mencapai 1e-10 bila pangkat x disimpan sebagai kolom `f64` (batasnya 2,5e-8, apa
  pun solvernya). C-011 harus memakai polinomial terpusat; lihat `docs/literature/linalg.md`.

## Berikutnya

- `C-008` selesai (PR #29): distribusi ada di `stat_math::distribution`, bilangan acak di
  `stat_math::random::RandomBits`. Pakai `upper_quantile(q)` untuk nilai kritis dan `sf` untuk p-value;
  jangan menulis `1.0 - cdf`.
- Tes properti hijau di PR belum cukup (Issue #31). Sebelum merge crate numerik, naikkan `with_cases` sementara
  dan jalankan `dev-rust` mode release.
- `C-009` selesai (PR #43): `stat_optim::{bfgs, lbfgs, newton, nelder_mead, nonlinear_least_squares, derivative}` dan
  `stat_math::integrate::integrate`. Minimum yang dikembalikan adalah minimum lokal; laporkan `rank` dan `offset` pada
  model nonlinear. Data uji harus `.json`, bukan `.dat` atau `.txt` (A.14.2).
- `C-011` selesai (PR #46): `stat_model::{LinearModel, Sandwich, PolynomialFit, wald}`. `Sandwich` memuat HC0-HC4,
  klaster, HAC, Driscoll-Kraay, dan derajat bebas `satterthwaite`. Metode wajib memperingatkan bila `saturated > 0`
  atau `truncated`. Polinomial selalu lewat `PolynomialFit`.
- Jumlah atas banyak baris: pakai `stat_math::summation` atau jumlah per blok, bukan `iter().sum()`.
- `C-012` selesai (PR #49): `stat_resample::{Streams, replicate, Scheme, Bootstrap, permutation_test, block_length}` dan
  `stat_model::WildCluster`. Satu aliran per replikasi, `for_step` untuk tiap langkah acak dalam satu metode.
  Laporkan `limited`, `failed`, `undefined`, dan `ties` bila tidak nol.
- Nilai cetak yang tidak cocok dengan rumus dicatat dan dikeluarkan dari tes, tidak pernah diganti.
- `C-014` selesai: `stat_ts::{LagPolynomial, autocorrelation, partial_autocorrelation, ljung_box, StateSpace, Initial}`.
  Metode wajib melaporkan `undetermined` dan `redundant` bila tidak nol. Nilai awal difus ditaksir sebagai regresi,
  bukan dengan rekursi Koopman-Durbin, karena varians rekursi itu bisa salah besar tanpa tanda.
- Nilai Stata yang lewat `svmat` atau `gen` tersimpan dalam presisi tunggal; bulatkan ke `f32` sebelum membandingkan.
- `C-010` selesai: `stat_model::{Formula, Data, DesignBuilder, Design, Contrast}`. Faktor penuh dikodekan sebagai indikator
  per level. Uji Tipe III butuh `Contrast::Sum` dan `empty_cells == 0`. Laporkan `missing`, `without_weight`, dan
  `unused_categories` bila tidak nol. `matrix_for` mengodekan data baru dengan simpul dan level yang sama.
- CI hanya menampilkan stdout tes: untuk mencari sebab kegagalan, cetak sementara dengan awalan `error:`.
- `C-015` selesai: `stat_report::{TableBuilder, Column, Cell, ChartBuilder, ModelBuilder, Words, decimals_for}`. Teks
  selalu diberikan dalam dua bahasa; blok memuat Inggris, dan `text_id` memuat Indonesia. Alasan sel kosong lewat
  `Cell::or(nilai, &alasan)`; jangan membulatkan angka.
- Halaman metode: tulis bagian "When to use it", "Assumptions", dan "Output" di `docs/methods/<id>.md`, lalu jalankan
  `dev-rust` dengan `package=stat-methods` dan `filter=current_page`; tes mencetak halaman yang benar.
- `C-101` selesai (PR #64): crate `stat-methods-basics`. `sample::Sample` (persentil, engsel, momen, pangkasan, bobot)
  dan `frame` (kelompok *split*, bobot, data hilang, tabel) dipakai ulang oleh metode berikutnya. Tes memakai
  pembantu di `tests/suite/main.rs`.
- Metode terdaftar tanpa data referensi tetap `not_ready` di `METHODS-READINESS.md` sampai `P-1nn` selesai.
- Setiap angka acuan di tes harus bisa ditelusuri ke sumber yang dibuka; periksa ulang sebelum commit.
- `Words` mengisi `text_id` sendiri; pakai `Column::bounded()` untuk r, R², dan proporsi.
- Kata Indonesia di sumber Rust: tambahkan ke `_typos.toml` crate itu, lalu periksa dengan `typos` (paket PyPI).
- `C-102` selesai: `effects` (interval selisih risiko, rasio risiko, rasio odds) dan `exact` (uji Fisher) di
  `stat_methods_basics`. Tes memakai `crosstab()` untuk tabel berbobot. Dokumentasi paket `contingencytables` memuat
  nilai cetak untuk banyak interval tabel 2 x 2; baca dokumentasinya saja, bukan sumbernya.
- Batas 1.024 penolakan `prop_assume!` menggagalkan uji 20.000 kasus; naikkan `max_global_rejects` untuk uji itu.
- `C-103` selesai: `shapiro_wilk`, `lilliefors`, `variances` di `stat_methods_basics`. `descriptives::explore::group_units`
  membuat baris per variabel dan kelompok; `comparison` menyiapkan perbandingan kelompok (kasus, statistik,
  diagram kotak) dan dapat dipakai uji t dan ANOVA.
- Nilai p di dekat batas: hitung dari komplemen (`1 - W`), bukan dari W; uji 20.000 kasus menemukan ini.
- `C-104` selesai: `stat_methods_basics::{means, standardized}`. `comparison` pindah ke akar crate; `Plan` di `ttest` memuat
  hipotesis alternatif, tingkat kepercayaan, dan kolom uji, dapat dipakai uji berikutnya. `standardized::noncentrality`
  membalik distribusi t nonsentral.
- Nama pada sumbu grafik kini diterjemahkan lewat `/series/{i}/x/{j}` (Issue #66, kontrak PR #69).
- `dev.sh` hanya mencetak `OK` bila lulus; periksa anotasi untuk memastikan jumlah tes yang berjalan.
- `C-105` selesai: `stat_methods_basics::{variation, crossed}`. `variation` memuat tabel satu arah, uji Welch, dan interval
  proporsi varians (F nonsentral). `crossed::Model` memuat satu atau dua faktor, kovariat, beberapa respons, bobot frekuensi,
  jenis I sampai III, rata-rata disesuaikan, dan uji multivariat; dapat dipakai `posthoc` (galat gabungan, `level_mean`).
- `crosstabs::check_different` hanya membandingkan nama pertama dari kedua daftar; panggil per pasangan bila ada banyak.
- `pip download` dari sumber (`--no-binary`) dapat macet; ambil *wheel* saja.
- `C-106` selesai: `stat_methods_basics::posthoc` (`tukey`, `bonferroni`, `games_howell`) untuk kelompok independen
  satu faktor, di atas `comparison`. Inti murni menerima `ttest::means::Group` dan, untuk dua prosedur pertama,
  `mse` dan `df` dari `variation::one_way`. Kolom `statistic` berisi `q` (Tukey, Games-Howell) atau `t` (Bonferroni).
- Kuantil studentized range mahal: properti posthoc hanya 32 kasus di CI (lulus 256 kasus di run 51745487566);
  percobaan release 1500 kasus dibatalkan karena >25 menit. Jangan menaikkan tanpa mengukur.
- Ada flaky lama `assumptions::normality_does_not_depend_on_scale_shift_or_direction` (seed proptest acak):
  gagal di run penuh 51752515169, lulus saat diulang 51752928750.
- Berikutnya: `C-107`.
