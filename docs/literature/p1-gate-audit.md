# Gerbang P1 (C-036): hasil audit sisi metode

Tanggal: 2026-12-23. Tugas C-036 menuntut bukti performa, fuzz/proptest, `cargo deny`
dan `purity deps`, rustdoc, audit literatur, konsistensi x64 vs ARM64, dan semua metode
P1 `implemented`. Seluruh item yang menjadi milik workstream metode diselesaikan pada
tugas ini; dua item menyisakan tindak lanjut platform. Status akhir tugas:
`BLOCKED_EXTERNAL`, karena butir 6 Definition of Implemented (data referensi independen
pada harness `ci-reference`) menunggu G3, yaitu P-011 dan P-012 milik platform
(`docs/progress/LEDGER.md`, Issue #5).

## Bukti per kriteria

| Kriteria | Bukti | Status |
|---|---|---|
| Performa 100k x 30 | `tests/suite/perf.rs::ols_100k_by_30_recovers_coefficients` berjalan di setiap lulus uji CI: OLS 100.000 baris, 30 prediktor, semua koefisien pulih dalam 0,01 | lulus |
| Performa 1M x 50 | `perf.rs::summary_1m_by_50` ditandai `#[ignore]` (menit dalam build debug); ikut terkompilasi dan terverifikasi di CI, dijalankan manual dengan `cargo test -- --ignored perf` | tersedia, manual |
| Bootstrap 5.000x | `perf.rs::pls_bootstrap_5000_reps` (`sem.pls.bootstrap`, reps 5000) dengan status yang sama | tersedia, manual |
| Fuzz/proptest diperluas | `stat-math/tests/properties.rs`: prop kuantil distribusi elementer (Normal, LogNormal, Logistic, Cauchy, Weibull) ditambahkan pada 9 prop yang ada. `stat-methods-basics/tests/suite/properties.rs`: invariansi OLS terhadap urutan baris dan prediktor, serta Pearson terhadap lokasi dan skala. Belum ada harness cargo-fuzz; fuzzing saat ini berbentuk strategi proptest | lulus (proptest) |
| `cargo deny` | `deny.toml` ada (A.16/D.4: advisories, lisensi, bans; target x64/ARM64/Linux), tetapi langkah `cargo deny` belum ada di lane cepat `ci.rs`; penyediaan binernya milik platform/xtask | belum terhubung |
| `purity deps` | Langkah tetap di `ci-guard`: 0 temuan pada audit terakhir (219 paket) | lulus |
| Rustdoc | `cargo doc --no-deps` dengan `-D warnings` di `ci-fast`. Lint `missing_docs` belum diaktifkan per crate; pada C-036 ini 23 item publik `stat-math` yang belum terdokumentasi (konstruktor distribusi, `Integral`) dilengkapi komentar dokumentasi | lulus sebagian |
| Audit literatur | Sapuan skrip 2026-12-23 atas 143 ID P1: halaman `docs/methods/<id>.md` lengkap 143/143 (juga ditegakkan tes halaman), setiap famili mempunyai berkas `docs/literature/`, 65 situs `Reference::new` dengan 61 rantai terverifikasi. Empat yang belum terverifikasi, masing-masing disengaja: tiga manual `script.run` (tidak ada DOI) dan `abdi_molin_2007` (URL PDF pengarang, tanpa DOI) | lulus |
| Konsistensi x64 vs ARM64 | Audit determinism: tiga situs akumulasi `HashMap` yang urutan iterasinya dapat membocorkan urutan penjumlahan float diganti `BTreeMap` (DP eksak Friedman, skor klaster BJS pada imputasi DiD, pasangan residu uji Arellano-Bond). Pemakaian `HashMap`/`HashSet` yang tersisa hanya lookup/keanggotaan. Lane Windows x64 dan ARM64 ada (`purity exe` keduanya di CI) | lulus |
| Semua metode P1 implemented | 143/143 ID terdaftar (riset, halaman, implementasi, tes CI, katalog) menurut `METHODS-READINESS.md`. Butir 6 DoI (data referensi independen oleh harness) bernilai 0 untuk semua ID karena menunggu G3 (P-011/P-012) | terdaftar penuh; butir 6 menunggu G3 |

## Tindak lanjut yang diserahkan

1. Platform: sambungkan `cargo deny check` ke lane cepat (penyediaan biner di CI) dan
   selesaikan P-011/P-012 agar butir 6 DoI dapat dipenuhi per ID.
2. Metode (sesudah G3): jalankan harness referensi per ID; nyalakan `missing_docs`
   per crate seiring penambahan dokumentasi; pertimbangkan harness fuzz biner di
   samping proptest.

Ketika G3 terbuka, C-036 dapat ditutup menjadi `DONE` tanpa pekerjaan metode baru,
kecuali menjalankan bukti 1M x 50 dan bootstrap 5.000x pada profil release.
