# Matriks persyaratan ke bukti

Status: `belum`, `sebagian`, `terbukti` (hanya dengan bukti dari `main`). Diperluas pada setiap
tugas; diaudit penuh pada U-001 dan U-002.

| Persyaratan (prompt) | Berkas/modul | Bukti | Status |
|---|---|---|---|
| A.0 prompt disimpan byte demi byte | `docs/agent/MASTER_PROMPT.md` | SHA-256 cocok di `main` (PR #1) | terbukti |
| A.0 memori kerja di repo | `AGENTS.md`, `docs/agent/CONTEXT.md`, `docs/progress/*` | PR #1 di `main` | terbukti |
| Ringkasan 1: hanya Rust (A.14) | `platform/xtask/src/purity`, `ci-fast`, `ci-guard` | PR #18; pelanggaran PR #15 ditolak; `exe`/`pkg` menunggu P-010, P-036 | sebagian |
| Ringkasan 2: verifikasi hanya di GitHub (A.3.3) | `.github/workflows/ci.yml`, `ci-guard.yml`, `autofix.yml` | run 51265006012 (`main`) | sebagian |
| A.3.3 poin 4 sampai 8 (P-035) | `platform/xtask`, `.github/workflows/` | PR #19, #20; check wajib belum diuji | sebagian |
| A.3.3 poin 9 (P-006) | `platform/xtask/src/dev.rs`, `dev-rust.yml`, `dev-windows.yml` | run 51267724420, 51267728346 (`main`); `dev-oracle` menunggu P-012 | sebagian |
| D.3, D.9, A.12 (P-007) | `platform/xtask/src/quality/`, `ci-guard.yml`, ADR `PLATFORM-0008` | run 51272585960 (`main`); temuan di jalur AGEN-2: Issue #26 (selesai) | terbukti |
| D.9, D.12, A.0 langkah 5, A.18, P.4 (P-034) | `platform/xtask/src/derived.rs`, `docs/{STATUS,CHARTER,TESTING}.md`, `README.md`, `AGENTS.md` | `autofix` run 51275738047; run 51276664193 (`main`) | terbukti |
| P.5 gerbang G1 | `LEDGER.md` (P-002, P-004, P-030, P-035) | run 51265006012 (`main`) | terbukti |
| Ringkasan 3: serial satu tugas (A.3.2) | `docs/progress/LEDGER.md` | LEDGER | sebagian |
| Ringkasan 7: nol UI mati (C.3e) | `app/*` | belum ada | belum |
| Ringkasan 9: portabel-pertama (A.18) | `platform/nalar-windows`, nightly | belum ada | belum |
| A.8: 882 ID metode | `contracts/v1/method-registry.json`, `xtask registry-check`; metode di `rust-core/stat-methods` | PR #40; run 51299593196 (`main`) | sebagian |
| D.3 optimasi CI/CD (P-002) | `.github/workflows/ci.yml`, `platform/xtask`, `docs/ci/README.md` | run 50982662007 (`main`) | terbukti |
| Protokol dua agen disimpan byte demi byte (G0) | `docs/agent/DUAL_AGENT_PROTOCOL.md`, `LEDGER.md` | SHA-256 di JOURNAL 2026-12-23 | sebagian |
| A.3.6 poin 18 sampai 23 (R-001) | `docs/research/`, ADR `PLATFORM-0009` | PR #33; run 51284280870 (`main`) | terbukti |
| A.9 bahasa dokumen teknis (P-007.1) | `docs/adr/`, `.github/pull_request_template.md` | run 51286842738 (`main`) | sebagian |
| B.6, A.14.3: pustaka data murni Rust (C-001) | `rust-core/stat-data`, ADR `CORE-0001` | PR #37; run 51294639207 (`main`) | sebagian |
| A.7 tipe kontrak mesin v1 (C-002.1) | `rust-core/stat-contract` | PR #41; run 51307444216 (`main`) | sebagian |
| A.7.3 data dan P.6 antarmuka metode (C-002.2) | `rust-core/stat-data` | PR #42; run 51311537941 (`main`) | sebagian |
| P.5 gerbang G2 dan walking skeleton (C-002) | `rust-core/stat-{contract,data,api,methods}`, `docs/agent/INTERFACE_METHODS.md`, ADR `CORE-0002` | PR #44; run 51321211745 dan 51321211595 (`main`); Issue #45 | terbukti |
| C.2 audit lingkungan dan kandidat UI (A-001) | `docs/adr/APP-0001-ui-environment-and-framework-candidates.md` | PR #47; run 51527494927 dan 51527495008 (`main`); indeks crate dan `gh` diperiksa 2026-12-24 | terbukti |
| Studi Fluent 2: token, tipografi, warna, gerak, dan tata letak (A-002) | `docs/design/references/fluent2.md` | PR #50 (`77af53e`); run 51534004592 dan 51534004569 (`main`); sumber resmi serta paket npm dipin pada 2026-12-24 | terbukti |
| Studi Windows 11: layout, Segoe UI Variable, Mica/Acrylic, ikonografi, geometri, commanding/navigation, data padat, dan kontras tinggi (A-003) | `docs/design/references/windows11-guidelines.md` | PR #53 (`1158430`); run 51537356812 dan 51537356864 (`main`); 28 sumber Microsoft terpin serta FAQ font Learn diakses 2026-12-24 | terbukti |
| Studi WinUI 3 Gallery dan Fluent UI: perilaku serta ukuran kontrol dengan kelas bukti terpisah (A-004) | `docs/design/references/winui-gallery-fluentui.md` | PR #56 (`6a01b8c`); SHA final `f7c5012`, dispatch 51541190987 dan 51541195485; run `main` 51541627850 dan 51541627824; probe 679 assertion serta 106 URL GitHub terpin | terbukti |
| P.6 kontrak aditif hasil dwibahasa, anotasi grafik, dan kolom terbatas (C-002.3) | `rust-core/stat-contract/src/result.rs`, `docs/agent/INTERFACE_METHODS.md` | PR #60 (`052881c`); SHA final `b966d22`, dispatch 51546350139 dan 51546354285; run `main` 51547239946 dan 51547240039; Issue #57 ditutup, adopsi builder pada Issue #61 | terbukti |
| Studi JASP dan jamovi: alur data/analisis/hasil, metadata, transform/filter, project/syntax, aksesibilitas dan lokalisasi (A-005) | `docs/design/references/jasp-jamovi.md` | PR #63 (`96f7103`); SHA final `dfbdded`, dispatch 51551432783 dan 51551436566; run `main` 51551879833 dan 51551879904; probe 361 assertion, 14 blob SHA-1 dihitung ulang, 31 URL kanonik; sinkronisasi `a9086af` delta kosong | terbukti |
| P.6 kontrak aditif untuk terjemahan posisi kategori grafik (C-002.4) | `rust-core/stat-contract/src/result.rs`, `docs/agent/INTERFACE_METHODS.md` | PR #69 (`9e0bd56`); SHA final `a735792`, check PR 51565066266 dan 51565066360; run `main` 51566545589 dan 51566545487 pada `7e4a666`; Issue #66 ditutup, adopsi producer dan tes alignment pada Issue #71; sinkronisasi `7fbb802` delta kosong | terbukti |
| C.2 G1-G12 dan pilihan kerangka UI (A-009) | `app/*`, ADR `APP-0002` | prototipe dan run Windows belum ada | belum |
| Studi SmartPLS 4, EViews, Stata, dan SPSS: alur kerja, istilah, dan tata letak jendela dari dokumentasi publik (A-006) | `docs/design/references/stat-suites-workflow.md`, `docs/research/stat-suites-workflow.md` | PR #74 (`8da5aa9`); SHA final `27141fe`, autofix 51572250383, dispatch 51572436122/51572439831 dan PR guard 51572989316; run `main` 51580863236/51580863373 pada `8da5aa9`; probe 558 assertion, enam schematic ASCII, `rumdl` 0.4.3; sinkronisasi `6bcf41b` delta kosong | terbukti |
| Studi aplikasi desktop Rust modern: arsitektur, komposisi layar, densitas, dock/tab, teks besar, state asinkron, pola kinerja, dan lisensi (A-007) | `docs/design/references/rust-desktop-apps.md`, `docs/research/rust-desktop-apps.md` | PR #78 (`5d0cb87`); SHA final `1b9c4ba`, autofix 51746007171, dispatch 51746158966/51746162071; run `main` 51746539590/51746539439 pada `5d0cb87`; probe 1.618 assertion pada SHA final, pemeriksaan sebelumnya 2.617 assertion dan 179/179 blob SHA-1, 132 sitasi, `rumdl` 0.4.3; sinkronisasi `813cddd` delta kosong. Closeout PR #79 (`de7ed66`), sinkronisasi `ddd10d9` delta kosong, penerimaan 8059815637. AnovaCraft inventaris/lisensi saja dan `variance` tidak diteliti | terbukti |
| C.3 sintesis bahasa desain: tipografi dan fallback OFL tabular, palet sistem/akademik/WCAG AA dan kontras tinggi, bentuk, elevasi/material, dua kerapatan, gerak, komponen, alasan, serta peta implementasi Rust (A-008) | `docs/design/design-language.md`, `docs/research/design-language.md`, ADR `APP-0004` | PR #80 (`38dadcf`); SHA final `9109bf3`, autofix 51750056174, dispatch 51750187658/51750190256; run `main` 51750515881/51750515896 pada `38dadcf`; probe artefak 1.820 assertion termasuk 148 kontras dan audit font terpin, `rumdl` 0.4.3; sinkronisasi `22dd156` delta kosong. Terbukti hanya untuk spesifikasi, log, ADR, dan record dokumentasi; tidak ada klaim implementasi, rendering, aksesibilitas, numerik, usability, performa, adopsi framework, atau redistribusi font | terbukti |
