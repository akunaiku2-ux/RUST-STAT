# CONTEXT: memori kerja ringkas AGEN-1 (diperbarui di setiap batas tugas)

## Proyek dan dua agen

- Saya AGEN-1 ("Nalar Platform dan Aplikasi"). AGEN-2 ("Nalar Metode") mengerjakan seluruh 882 ID
  metode, pustaka numerik, `stat-lang`, data referensi, dan dokumen metode.
- Protokol: `docs/agent/DUAL_AGENT_PROTOCOL.md` (salinan byte-per-byte, hash di JOURNAL).
- Kepemilikan jalur P.3 dan label P.8: lihat `AGENTS.md`. Hanya AGEN-1 yang merilis.
- Instruksi pemilik: AGEN-1 tidak pernah menulis kode metode statistik.

## Lingkungan

- MODE-GH: tanpa Rust di sandbox; semua kompilasi/tes di GitHub Actions.
- Satu branch sesi dari platform (nama ada di instruksi sesi); topi ditandai trailer
  `Workstream:` plus `Agent: 1`.
- Shell hanya menjangkau github.com, api.github.com, codeload, npm, PyPI. Log run Actions berada
  di blob storage yang tidak terjangkau; umpan balik CI dibaca dari anotasi check-run.
- Token: tanpa izin Administration/Secrets (403 pada endpoint tersebut).
- Pra-pemeriksaan format lokal (opsional, bukan bukti): rustfmt WASM `@dprint/formatter` +
  `@dprint/rustfmt` dari npm, dipasang di luar repo.

## Fase dan tugas

- Fase 0. Gerbang: G0 terpenuhi (#6); G1 terpenuhi (#19, #20); G2 terbuka sejak C-002 PR #44
  `7906048` DONE; G3 menunggu P-011 dan P-012.

<!-- status:begin -->

- AGEN-1: DONE 36, TODO 75, BLOCKED_EXTERNAL 0; aktif: A-009; berikutnya: A-010, A-011, A-012.
- AGEN-2: DONE 52, TODO 129, BLOCKED_EXTERNAL 1; aktif: -; berikutnya: C-201, C-202, C-203.
- Jurnal terakhir AGEN-1: 2026-12-22 UTC (session date; observed GitHub 2027-01-02 UTC), A-009 pembanding Winsafe.
- Jurnal terakhir AGEN-2: 2026-12-25 09:22 UTC, C-107: `general.nonpar` [P1] selesai.

<!-- status:end -->

## Keputusan yang berlaku

- Merge dengan `gh pr merge <n> --squash` (protokol P.7); badan commit memuat trailer. Lalu
  `git fetch origin && git merge origin/main` di branch sesi (ADR PLATFORM-0001, amandemen).
- `ci.yml`: `ci-fast` (lint-workflows, purity, fmt, clippy Linux + target Windows, test, doc,
  lockfile), lalu `ci-windows-x64`/`arm64` (dilewati untuk perubahan dokumen), lalu `ci-digest`
  (komentar PR sticky saat gagal). Panduan: `docs/ci/README.md`, ADR PLATFORM-0007.
- `gh workflow run autofix.yml --ref <branch>` untuk format/`Cargo.lock`, lalu fetch dan fast-forward.
  Bila autofix membuat bot commit, `cargo xtask autofix` otomatis men-dispatch `ci.yml` dan
  `ci-guard.yml`; pakai run itu tanpa dispatch manual duplikat. Bila tidak ada perubahan, dispatch
  manual pada SHA final. Run `pull_request` yang menunggu persetujuan bukan bukti penerimaan akhir.
- Percobaan tanpa PR: `dev-rust.yml` dan `dev-windows.yml` (`docs/ci/README.md`).
- `docs/STATUS.md`, `METHODS-STATUS.md`, `CHARTER.md`, dan blok status di bawah dihasilkan
  `cargo xtask status` (dijalankan `autofix`); jangan diedit tangan.
- `ci-guard` menjalankan `cargo xtask quality`; sebelum commit, tulis `\|` untuk `|` di code span tabel.
- `purity deps` menolak `cc` dkk.; `links` hanya untuk `windows-rs` dan `rayon-core` (ADR
  PLATFORM-0006).
- `ci-guard` menjalankan `cargo xtask ci guard` di semua PR dan push `main` (jalur
  `.github/ownership.toml`, trailer, subjek dan judul PR, ledger). Jalur atau crate baru harus
  didaftarkan di `ownership.toml`.
- P-008 DONE untuk scope schema: CORE PR #103 `6070c02` dan PLATFORM PR #105 `d766d39`. Merged-main CI
  `51992586845` (fast `160754029932`, ARM64 `160755748600`, X64 `160755749198`; digest skipped sesuai
  aturan push) dan guard `51992586756` hijau dengan nol failure annotation. Generator boon offline
  memeriksa 10 root/20 fixture, metaschema/instance/serde dan byte-drift selalu-on; probe `future_field`
  menjaga field aditif tanpa `deny_unknown_fields`. Exception hanya `borrow-or-share@0.2.4` lulus
  `cargo deny check licenses` `51989993576`. Full audit tidak diklaim hijau: chrono lama tetap di Issue
  #104 dan Issue #93 tetap OPEN tanpa root-cause claim. Tugas berikutnya ialah P-042.
- P-042 DONE untuk katalog/status registrasi C-002: PR #108 merge sebagai `80c8f18c88d0aeabcef8daee5824a2465425ed21`
  dengan tree identik head `b42f8eb`; merged-main CI `52097859170` (fast `161091620865`, X64
  `161093201830`, ARM64 `161093201834`; digest `161096003494` skipped sesuai aturan push) dan guard
  `52097859227` (`161091621532`) hijau. `registry-check` membandingkan A.8/additions, registrasi
  independen dan aktual `list_methods`: 882 ID, 50 implemented/832 planned, additions 0; blok status per ID
  di STATUS/METHODS-STATUS diperiksa drift-nya. Sinkronisasi `09de8d861f6e87571ab25e496150e0285b0075c4`
  tree-identik. Status implemented berarti teregistrasi, bukan seluruh DoI B.8, data referensi P-011/P-012,
  UI A-037 atau release readiness. Issue #93 tetap OPEN dengan counterexample attempt 1 pada komentar
  `8118356466` tanpa root-cause/unrelatedness claim; Issue #104 tetap terpisah.
- P-042 closeout PR #109 merge sebagai `0ee772ffb2dc2d89511707501c289368a3f57b6b`, tree
  `c01cc9accea198809e7190e63bbb604513ead2a7` identik dengan head tervalidasi
  `28ec6415e1338ea8faf9a6b94373771eed86ebae`. Merged-main CI `52101487484` (fast `161103218626`;
  Windows x64 `161104722832`, ARM64 `161104722972`, dan digest `161104723277` skipped untuk perubahan
  dokumentasi/sesuai aturan push, bukan dieksekusi atau gagal) dan guard `52101487412` (`161103218232`)
  hijau dengan nol finding; guard melaporkan AGEN-1 DONE 32/IN_PROGRESS 0/TODO 80. Sinkronisasi normal
  `82c37616586cabf9562fec0d86cfb1fc209fc65c` mempunyai tree yang sama dan sudah didorong tanpa force-push.
  P-009 kemudian ditandai IN_PROGRESS pada `d1545c8db8db39b12312edd6cffcedb01a1f5f3e`.
- P-009 **DONE hanya untuk scope halo Windows**: PR #110/`a2d4eb1` dan PR #114/`4c500ba` menyimpan
  implementasi serta koreksi turunan. Head `5ab25fb` lulus exact CI/guard `52125161011`/`52125164044`,
  PR CI/guard `52124987773`/`52124987808`, dan metadata `52127987691`; capture nyata x64/ARM64 pada
  kedua event ber-agreement 1.000 dengan gate 0.90 utuh. Head turunan `21dd1cc` lulus exact
  `52130260002`/`52130262268`, PR `52130334264`/`52130335918`, dan metadata `52131924448`. Merged-main
  `4c500ba` CI `52132096976` dan guard `52132096896` hijau dengan 307 tes serta registry-check nol
  finding pada 71/811. CI merah `52128172687` pada `a2d4eb1` tetap dicatat; Issue #113 ditutup dengan
  bukti hijau berikutnya. Sinkronisasi `617e02f3b1f885b618fe168f3ea8f8fc14e26224` tree-identik.
  Closeout final PR **#115**/head `17fc551cdd7dd3e1cb4983ec7f03ddfe11ebb14a` lulus PR CI/guard
  `52136704070`/`52136704072` dan digest `161224942051`; exact bot `01577a8` lulus
  `52133939851`/`52133942456`. Squash `bf3d17d527110b4ecae189e8497d9ff13cd9adbe` lulus merged-main
  CI `52139973134` (fast `161226389407`, x64 `161229415066`, ARM64 `161229415077`) dan guard
  `52139972984`/`161226388832`; digest `161234553094` skipped sesuai aturan. Bukti akhir
  `issuecomment-8125876926` terverifikasi dan sinkronisasi
  `ba543eeaaa6c82f6198f5ead99ef7d403c5774c7` tree-identik. ADR PLATFORM-0003 mengoreksi klaim
  Z-order dan memuat batas bukti. Tidak ada klaim review visual/ZIP, hardware/live-DPI,
  accessibility/UIA, performa, framework produksi, P-010 atau P-041. Status DONE efektif di main
  setelah PR #115 sendiri hijau, merge, dan merged-main hijau.
- KIM v1 aditif Issue #57 (PR #60): `text_id` memakai pointer RFC 6901 dengan string dasar Inggris;
  anotasi kanonik `hline`/`vline`/`note`; `TableColumn.bounded` bawaan `false` untuk abs(nilai) ≤ 1.
  Adopsi `stat-report` dilacak di Issue #61; kontrak ini tidak otomatis mengubah builder, UI, renderer,
  atau formatter.
- KIM v1 aditif Issue #66 (PR #69): `text_id` dapat menarget `/series/{i}/x/{j}` hanya untuk string
  kategori buatan metode; data pengguna, koordinat numerik, dan null tetap apa adanya. Label sumber yang
  sama memakai terjemahan yang sama dan alignment kategori terjadi setelah override. Adopsi producer serta
  tes alignment dilacak di Issue #71; kontrak tidak otomatis mengubah builder, UI, renderer, atau formatter.

## Riset desain statistik (A-005)

- JASP dan jamovi sama-sama menempatkan data, opsi analisis, dan hasil dalam satu alur dengan update
  langsung; memilih hasil membuka kembali opsi. Transformasi/filter bersifat non-destructive dan project
  menyimpan data, analisis, hasil, serta anotasi bersama. Ini pola riset, belum keputusan shell Nalar.
- Bedakan data type dari measure type, tampilkan inferensi/konversi dan missing sentinel, serta jangan
  menerjemahkan nama variabel atau anotasi pengguna. Pergantian bahasa tidak boleh menjalankan ulang metode.
- Manual spreadsheet dan halaman filtering jamovi bertentangan tentang V-functions dalam filter;
  kronologi halamannya tidak dibuktikan, dan panduan shortcut-nya juga konflik. Nalar memerlukan graf
  dependensi/sirkular yang eksplisit dan satu registri perintah dengan tes shortcut unik, bukan menyalin
  salah satu versi secara diam-diam.
- VPAT/roadmap vendor adalah self-report, bukan audit independen atau conformance Nalar. Update langsung
  tetap memerlukan keyboard alternatif, fokus/status/error yang dapat diakses, alternatif teks untuk plot,
  dan ekspor yang diuji. Kode AGPL/GPL dan aset JASP/jamovi tidak disalin.

## Riset desain statistik (A-006)

- Draft referensi: `docs/design/references/stat-suites-workflow.md`; log sumber dan kueri:
  `docs/research/stat-suites-workflow.md`. SmartPLS memakai workspace/project dan lima bentuk area kerja;
  EViews memakai workfile/page/object dengan mode jendela bertumpuk atau pane/tab; Stata memisahkan five
  main window dan editor khusus; SPSS memisahkan Data Editor, syntax, Viewer/Workbook, dan editor output.
  Ini adalah terminologi sumber, belum pilihan shell Nalar.
- State yang harus tetap dibedakan dalam pertanyaan turunan: data versus dictionary/metadata, tampilan
  versus mutasi, model specification versus layout, skrip versus hasil, hasil live versus editorial/frozen
  copy, serta focused frame versus current working frame. Import preview, konfirmasi destruktif,
  Undo/Redo, alternatif papan ketik untuk drag/drop, dan status capture/freshness masih pertanyaan terbuka.
- Konflik tidak dinormalisasi: badan halaman workspace SmartPLS versus snippet `Switch Workspace`;
  placeholder dan nama penulis yang tidak konsisten pada halaman missing-value; Command Capture EViews
  yang memiliki celah versus klaim command Stata; log SPSS yang opt-in dan transformasi pending; serta
  Data/Variable/Over View SPSS yang harus dibedakan menurut versi 28/30/32.
- Tidak ada runtime, rendering, numerik, usability, aksesibilitas, atau verifikasi performa. Lisensi hanya
  dicatat dari klausul yang benar-benar di-fetch; tidak ada izin reuse yang disimpulkan. Sumber PR #74
  merge sebagai `8da5aa9`; SHA final `27141fe` dan run merged-`main` 51580863236/51580863373 hijau,
  dengan sinkronisasi `6bcf41b` delta kosong. Closeout menandai DONE/`terbukti` hanya untuk studi
  dokumentasi, bukan adopsi producer, renderer, formatter, UI, atau perilaku Nalar. A-007 berikutnya;
  A-025 dan AGEN-2 Issue #71 tetap terpisah.

## Riset aplikasi desktop Rust (A-007)

- Referensi: `docs/design/references/rust-desktop-apps.md`; log Q01–Q08,
  cakupan 179 sumber, pin/tree, konflik, koreksi, dan keyakinan:
  `docs/research/rust-desktop-apps.md`. Sembilan studi substantif: Rerun, Halloy,
  libcosmic, COSMIC Files, Zed, GPUI, Lapce, Floem, dan GridCraft. AnovaCraft hanya
  inventaris/lisensi akar; `variance` tidak diteliti. Pin libcosmic untuk studi API
  dan yang dikunci COSMIC Files tidak disamakan.
- Bedakan state windowing (dock/panel/tab/split), display (font/wrap/geometri), dan
  query/cache (baris yang diminta, generasi, invalidasi). Render visible-range,
  query data, retensi history, dan memori proses bukan klaim yang sama. Rerun
  penuh-cache, Tabel libcosmic masih PLACEHOLDER, UniformList mengukur satu item
  yang ditunjuk, dan line breaking GPUI dibatasi untuk skrip non-kompleks.
- Konflik dipertahankan: label lisensi shortlist, dukungan non-Latin/readiness
  GridCraft, serta `wrap-column = 80` pada default Lapce versus varian/field yang
  dikomentari. Tidak ada runtime, rendering, numerik, usability, aksesibilitas,
  atau verifikasi performa; kode dan aset pihak ketiga tidak disalin.
- Probe head final lulus 1.618 assertion untuk 179 sumber, 132 sitasi, sepuluh tree,
  struktur, konflik X01–X14, serta pertanyaan N01–N12; pemeriksaan sebelumnya mencatat
  2.617 assertion dan 179/179 blob SHA-1 lokal. `rumdl` 0.4.3 dan `typos` CI hijau.
  Sumber PR #78 merge sebagai `5d0cb87`; SHA final `1b9c4ba`, autofix 51746007171,
  dispatch 51746158966/51746162071, dan run merged-`main` 51746539590/51746539439 hijau.
  Sinkronisasi `813cddd` mempunyai tree identik dan delta kosong. Closeout PR #79 merge sebagai
  `de7ed660789c15268aa06e49e196419d10be9ebc`; dispatch head final 51747167611/51747170065 lulus.
  Run merged-`main` guard 51747537248 lulus; ci 51747537173 attempt 1 gagal pada property test
  numerik yang sudah ada dan attempt 2 lulus pada SHA tanpa perubahan kode. Kegagalan awal dan batas
  klaim dicatat di PR, bukan dianggap bukti korektnya numerik. Sinkronisasi akhir `ddd10d9512b6b18d9e9f53203ad5b3e4da2391d3`
  mempunyai tree identik dan delta kosong; probe penerimaan lulus 1.654 assertion. Penerimaan akhir
  `issuecomment-8059815637` hanya untuk studi dokumentasi dan record, bukan runtime, rendering,
  numerik, usability, aksesibilitas, performa, atau adopsi framework. A-025 dan AGEN-2 Issue #71
  tetap terpisah.

## Sintesis bahasa desain (A-008)

- Artefak sumber: `docs/design/design-language.md`, `docs/research/design-language.md`, indeks riset,
  dan ADR `APP-0004`. Spesifikasi memuat D01–D15, X01–X18, token C.3, komponen, state asinkron,
  persistensi, dan peta Rust. A-009 tetap memilih framework; A-045 tetap memiliki katalog/tes animasi.
- Keputusan desain: ramp native Windows; Segoe hanya terpasang; fallback OFL Inter dan JetBrains Mono;
  `tnum` eksplisit; palet semantic Light/Dark dengan fallback aksen; radius 0/2/4/8; material opsional
  dengan fallback solid; breakpoint `<=640`, `640 < w < 1008`, `>=1008`; minimum window 500×360 lp dan
  central 360×160 lp; tepat dua densitas (data 40/24 lp, kontrol 32/28 lp, compact awal); gerak maksimum
  400 ms dan reduced-motion 0 ms; grid/chart/Model Canvas menjadi kanvas kustom Nalar.
- Audit Inter pada commit `353b61b9f4430d5f420d56605a6e7993e0941470`: lisensi OFL-1.1, blob font
  `4ab79e0102bbe0ffa1ed879b13e52ac8c6487833`, SHA-256
  `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf`. fontTools 4.60.1 menemukan
  `tnum`; uharfbuzz 0.57.0 memberi advance 1.328 unit untuk setiap digit dengan `tnum`, sedangkan
  default proporsional. Audit JetBrains Mono pada commit
  `19371302b95d218af43299bce79ddbddd0bc364d`: OFL-1.1, blob
  `711830ede02a366f8b99f88e52f3148405e67eaf`, SHA-256
  `e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1`; digit 0–9 masing-masing 600
  unit pada 1000 unit/em. Font hanya diaudit di `/tmp`, tidak disalin; tidak ada klaim renderer Nalar,
  DPI, cakupan menyeluruh, atau skrip kompleks.
- Palet akhir memakai tertiary Light `#52616C` dan Dark `#ADBEC9` setelah kandidat awal gagal ambang
  pada pressed/selected surface. Audit independen lulus 148 assertion kontras. Probe artefak sumber
  lulus 1.820 assertion; `rumdl` 0.4.3 serta pemeriksaan link/tabel/whitespace lulus. Ini bukti statis,
  bukan konformansi aksesibilitas atau pengukuran rendering.
- Sumber PR #80 merge squash sebagai `38dadcf487ad3da6f61157c59a60f5cb2e273cff`; SHA final `9109bf3`
  lulus autofix 51750056174 dan dispatch 51750187658/51750190256. Run merged-`main` 51750515881 dan
  51750515896 lulus pada `38dadcf`. Sinkronisasi `22dd1569b5dd003d5820d1297350db45aee42dec` mempunyai
  parent head sumber dan merged-`main`, tree identik, serta delta kosong.
- Record closeout menandai DONE/`terbukti` hanya untuk sintesis dokumentasi C.3 dan recordnya, bukan
  implementasi, runtime, rendering, numerik, accessibility, usability, performa, adopsi framework, atau
  redistribusi font. Closeout PR #81 merge sebagai `7cc41f7774b6ba45595f7937dcd9f31aa6cc5faa`; run
  merged-`main` 51751861683/51751861596 lulus. Sinkronisasi akhir
  `de4d0f15ec8d7dcc9bcbbcce7f0b7163d3687208` mempunyai tree identik dan delta kosong; probe penerimaan
  lulus 1.878 assertion dan komentar akhirnya adalah `issuecomment-8060556530`. A-044 berikutnya menurut
  LEDGER; A-009 belum dipilih, sedangkan A-045, A-025, dan pekerjaan AGEN-2 tetap terpisah.

## Sistem ikon dan identitas visual (A-044)

- Status sumber **DONE** untuk fondasi independen framework C.3b: PR #82 merge squash sebagai
  `59cf92c8cf1c9d6de5db19b0169ed2082bf2939a`; integrated head `20c08c6` dan merged tree identik
  (`850674f54f21087b6560cb2c9d1f2b0cd9337e2d`). Dispatch CI/guard `51941075316`/`51941077867`,
  PR CI `51941080044` attempt 2 dan guard `51941080058`, serta merged-`main` CI/guard
  `51943214172`/`51943214183` hijau. Record closeout ini masih memerlukan PR/CI/merged-`main` sendiri.
- Implementasi mencakup 180 SVG Fluent System Icons terpin (30 ikon × tiga ukuran × dua gaya; 132.085
  byte), MIT/provenance/atribusi/notice, parser dan tessellator Rust murni, raster/cache/tint/state/
  tema/aksen/kontras tinggi/DPI 100–300%, registri `IconId`, kontrak penggunaan, galeri 13 file/1.044
  render, identitas N/wordmark dari geometri Rust, koreksi optik native 16 px, dan ICO sembilan entri
  ke output build. Tidak ada PNG/ICO/font hasil generate yang di-commit.
- Empat ZIP aktual head visual `2b71294` (fast `17908370395`, X64 `17907539157`, ARM64
  `17907569981`, digest `17907533291`) cocok identitas/SHA-256/ZIP/dekode. Agen membuka 11 PNG galeri,
  sembilan payload ICO, crop native, dan sheet identitas X64/ARM64; seluruh baseline encoded/pixel CRC
  cocok dan 13 file galeri byte-identik antar lane. Tree `app/` head inspeksi dan integrated head sama
  (`14657f4850f0c0ef669b091e98c0ff30bef2ac35`). Ini memenuhi inspeksi artefak C.7 pada scope fondasi,
  bukan owner approval atau pengujian aplikasi nyata.
- Instruksi pemilik terbaru meminta kelanjutan otonom dan memberi agen tanggung jawab merge hanya bila
  kerja genuinely complete. Gate review visual manusia sebelumnya adalah pembatasan sesi yang
  self-imposed, bukan syarat teks C.7; gate itu dihapus tanpa menghapus batas bukti teknis. Tidak ada
  persetujuan visual pemilik yang diklaim.
- Kegagalan property acak Shapiro–Wilk pada attempt 1 dan counterexample minimal X64/ARM64 tetap
  terdokumentasi di **Issue #93** (`for:agent2`/`bug`). Rerun hijau tidak menghapus bukti itu; tidak ada
  root cause atau A-044 unrelatedness yang diklaim dan tidak ada file AGEN-2 yang diedit. Route direct
  Azure tetap EOF; relay hanya transport, dengan workflow/commit/komentar sementara dibersihkan.
- Batas tetap eksplisit: About presentation A-013; root notices P-014; accessibility/live-DPI/UIA/
  realized contrast A-032/A-033/A-035; performa A-034; resource/real-window P-009; enforcement luas
  A-046; framework/G1–G12 A-009. A-045 belum dimulai oleh closeout ini.

## Sistem animasi dan jam deterministik (A-045)

- PR #96/#97/#99 merged sebagai `caca346`, `dd6196d`, dan `d62207c`. Exact-head final `d9b1d95`
  lulus motion 35/35 (`51964815939`), testkit 11/11 (`51964818068`), CI fast/X64/ARM64/digest
  `51964686769`, dan ready guard `51965283346`; merged-main `d62207c` lulus CI/guard
  `51966028199`/`51966028172`. Sync `49212ce` tree-identik dengan merged commit.
- Katalog normatif `docs/design/motion.md` dan ADR `APP-0005` mengunci 41 ID, termasuk ring/bar untuk
  kedua mode progres. Token/kurva/pegas, stagger kartu hasil <=200 ms, direct drag, release velocity,
  damage region, serta recovery bertahap diuji secara deterministik. Runtime budget menurunkan/mematikan
  motion tanpa mengubah token; empat fast frame memulihkan satu level.
- Binding berlangganan sebelum initial read, re-query pada event, menolak notifikasi stale dengan
  ticket, dan melepas registrasi eksplisit/best-effort. Subscription/query failure tidak boleh dianggap
  enabled: subscription mengembalikan `Err` dan host wajib fail-closed ke reduced motion. Adapter
  Windows memakai `UISettings.AnimationsEnabled` + `AnimationsEnabledChanged`, bukan SPI yang keliru
  atau controller IoT ber-capability.
- Bukti Windows runner terbatas pada query/registrasi/token removal dan `Unsupported` non-Windows;
  real user preference-change delivery memerlukan tes OS-session reversibel dengan restorasi.
  `IdleEvidence.cpu_percent` sengaja `None`: counter membuktikan no-deadline/no-redraw, bukan CPU
  proses. CPU <=1% dan frame <=16 ms tetap pengukuran named-hardware A-034.
- DONE hanya mencakup fondasi framework-independent/deterministik/dokumen dan smoke evidence di atas.
  Owner approval, accessibility/UIA, hardware/live-DPI, real-window/resource, adopsi framework,
  rendering komponen, dan enforcement luas tidak diklaim. Issue #93 tetap OPEN; counterexample
  keempat pada merged-main `dd6196d` dicatat di komentar `8095206584` tanpa root-cause claim.

## JSON Schema kontrak (P-008, DONE terbatas)

- Tujuan: turunan deterministik A.7.3–A.7.6 untuk dataset/rows/request/result/katalog/validasi/galat,
  dengan definisi bersama dan fixture valid/invalid. Sumber kebenaran tetap tipe `stat-contract` dan
  prompt; berkas schema tidak boleh diedit tangan sebagai sumber independen.
- Start-record PLATFORM PR #101 merged sebagai `bef1d19`; exact-head `ec4ff95` lulus guard
  `51969217599` dan CI `51969220340`. Sync merge mempertahankan 23 commit lama dalam range guard,
  sehingga branch direset force-with-lease ke main dengan tree sama dan backup lokal; range kini nol.
- Ownership dipisahkan: CORE PR #103 `6070c02` menyiapkan derive `schemars` dan tes arah serde; PLATFORM
  PR #105 `d766d39` menambahkan generator, validator, schema, fixture dan drift-check. Compile/purity,
  10 root/20 fixture, serta CI/guard merged-main `51992586845`/`51992586756` sudah terbukti; bukti rinci
  dan batas non-claim tercatat di LEDGER, TRACEABILITY, JOURNAL, serta ADR `PLATFORM-0010`.
- A-045 sudah accepted terbatas pada fondasi motion/deterministik/dokumen; Issue #93 tetap OPEN dan
  tidak diubah oleh P-008.

## Gerbang framework UI (A-009)

- A-009 adalah tugas aktif; belum ada framework terpilih atau ADR `APP-0002`. APP-0001 menetapkan
  `eframe`/`egui` 0.38.1 sebagai prototype pertama, kemudian xilem/masonry 0.5.0 dan winsafe 0.0.29;
  toolkit sendiri tetap fallback. Candidate hold/reject tidak diaktifkan kembali tanpa bukti baru.
- Bukti Winsafe terbaru ada pada code head `a54eb08d7e2a24141e14c5ed219e7d617a6b0344`: Linux
  `53314700636` SUCCESS (4 test); x64 `53314703692` SUCCESS (6 unit + 1 integrasi binary produksi)
  dengan empat aksi Increment/Decrement/Increment/Reset, fokus/Invoke/snapshot baru, capture kanvas
  GDI aktual, final `Count: 0`, dan external clean close. EXE SHA-256
  `ff4ea04914e87dee978894199293dc35aff7daf480f809fe05243f25c5e148e4`; compact JSON hasil
  rekonstruksi 10 chunk SHA-256 `88df64c2cd537a12612099b06dded12677b224636f1dcac24d0ab030c33b83d8`.
- ARM64 pada head yang sama tetap FAIL: run pertama `53314706429` berhenti pada aktivasi karena
  Search; satu retry diagnostik `53315138224` mencapai initial capture lalu FAIL pada fokus Increment.
  `GetFocusedElement` independen menunjukkan hosted XAML `SearchTextBox` PID 8384 `focused=true`,
  sedangkan root/seluruh kontrol prototype `focused=false`. Tidak ada Invoke/capture akhir ARM64;
  retry dihentikan dan occluder tidak diperluas.
- Transport x64 hanya terverifikasi setelah download hosted untuk `smoke.png` (artefak
  `18472782302`, ukuran/SHA-256 manifest cocok; general `18472693539`). `increment.png` ditulis di
  `target/dist` tetapi verifier existing tidak memeriksa hash hasil download-nya; download lokal
  ZIP/log tetap EOF pada blob. Jangan klaim readback `increment.png` atau audit ZIP lokal.
  Collector/workflow P-006.1 tidak diubah untuk menutupi gap ini.
- Attempt `009198b`, `23dc1cf`, dan compile `7195fc9` tetap tercatat sebagai hasil merah terpisah;
  eksperimen topmost `6e95251` dan hide Search `5e3cab6` juga FAIL lalu direvert
  (`82953a5`/`35a8c9b`). Tidak ada close/hide generik, force-push, atau history rewrite. Detail hash,
  E0061/lima Clippy antara, rekonstruksi JSON, dan batas non-claim ada di research/JOURNAL serta
  `target/a009-winsafe-uia-{009198b,23dc1cf,7195fc9,a54eb08}/`.
- Guard `53314709632` pada code head `a54eb08` FINAL FAIL dengan himpunan 39 temuan subjek/trailer
  history yang sama seperti attempt `23dc1cf`; `purity deps` terpisah melaporkan `libloading 0.8.9`
  (`tests/nagisa64.dll`, `tests/nagisa32.dll`). Tidak ada exception, feature trimming, atau pelemahan
  guard.
- CI `53315494187` pada code head yang sama FINAL FAIL hanya pada finding `purity deps` `libloading`;
  rustfmt, Clippy Linux/Windows, workspace test, doc, lockfile, lint workflow, registry, schema, dan
  purity src PASS; `ci-digest` SUCCESS sedangkan kedua job Windows penuh SKIPPED. Ini memisahkan
  blocker dependency dari lint/test yang kini hijau, bukan klaim CI hijau. Ketiga dispatch Windows
  memakai `upload_screenshot=true`.
- Issue #146/#147 tetap OPEN milik PLATFORM. Lane `purity all` mengabaikan package dan `exe --smoke`
  hardcode Nalar, sehingga tidak ada lane existing yang dapat diklaim sebagai structural `purity exe`
  Winsafe atau `cargo deny`. Jangan mengubah guard/dependency untuk menyembunyikan blocker; belum ada
  acceptance atau DONE.
- Source exact-tag 0.38.1 menunjukkan `App::ui`, `wgpu_no_default_features`, re-export
  `egui_wgpu`/`wgpu`, dan `egui_kittest` AccessKit tanpa jendela. Feature `__screenshot` tidak dapat
  dipakai untuk wgpu karena `EFRAME_SCREENSHOT_TO` sengaja ditolak; bukti pixel harus datang dari
  callback screenshot aktual. Backend prototype direncanakan DX12+Vulkan tanpa glow/OpenGL, dengan
  seleksi adaptor dan fallback CPU/WARP yang identitasnya dicatat.
- Setiap G1–G12 memerlukan bukti sendiri pada Windows x64/ARM64. Compile atau event sintetis bukan
  bukti input Explorer/pinch fisik, UIA klien nyata, multi-monitor, GPU 60 fps, atau ambang performa.
  P-006.1 DONE tetap terbatas pada input/artefak screenshot `dev-windows`; closeout main `20e93ea`
  mempunyai guard hijau dan CI attempt 2 hijau setelah attempt 1 merah pada Issue #93. Counterexample
  dan attempt merah tetap disimpan tanpa klaim root cause; sinkronisasi akhir `d4c104d` tree-identik.

## Riset fondasi (R-001): keputusan dan jebakan

Rincian di `docs/research/` (indeks di `README.md`); klaim prompt di `verified-claims.md`;
penyimpangan dari prompt di ADR `PLATFORM-0009`.

- Data: tanpa Polars dan `polars-readstat-rs` (mengompilasi C lewat `cc`); Parquet tanpa `zstd`;
  CSV `csv`, XLSX `calamine` dan `rust_xlsxwriter`, `.dta` `dta`, `.sav` `ambers` (membawa `arrow`
  57, `parquet` memakai 60) atau pembaca sendiri. Diputuskan di C-001.
- UI: prototipe `eframe` 0.38 lebih dulu (AccessKit bawaan); backend DX12 dengan WARP, jangan
  aktifkan OpenGL; beri ID tetap pada live region. GPUI gagal kemurnian (`vswhom-sys`), `iced`
  tanpa aksesibilitas, Slint lisensi.
- Paket: manifes lewat `embed-manifest` atau opsi linker `/MANIFEST:EMBED`; ikon dan versi lewat
  `editpe` atau penulis sendiri
  (`PLATFORM-0003`); installer Rust sendiri.
- Tanda tangan: bawaan tanpa tanda tangan; SignPath setelah rilis pertama; Microsoft Store (MSIX)
  gratis tanpa peringatan SmartScreen, pilihan pemilik.
- Uji GUI: runner x64 punya desktop interaktif (1024x768, 96 DPI, elevated, tanpa audio); ARM64
  gagal `SetForegroundWindow`; pakai `IUIAutomation` COM, bukan klien .NET.
- Rilis: nightly bergulir butuh *release immutability* mati.

## Jebakan yang sudah ditemukan

- `gh` 2.23: tanpa field `visibility` (pakai `isPrivate`); `gh pr edit` gagal karena deprecation
  Projects classic, pakai `gh api -X PATCH repos/<o>/<r>/pulls/<n>`.
- Cargo 1.100 memperingatkan field `workspace.package` yang tak diwarisi anggota; CI menolak
  peringatan.
- Variabel `RUSTFLAGS` menimpa rustflags di `.cargo/config.toml`; action toolchain tidak
  menyetelnya (input `rustflags` kosong), tetapi menyetel `CARGO_BUILD_WARNINGS=deny`: dependensi
  tak terpakai menggagalkan build.
- Hook `commit-msg` sandbox menambah paragraf `Co-authored-by`, sehingga `git %(trailers)` tidak
  melihat `Workstream:`; guard membaca semua paragraf akhir yang berisi trailer. Jangan ubah hook.
- Sesudah PR branch sesi di-merge, platform dapat memblokir akses GitHub jarak jauh untuk branch
  itu (terjadi setelah PR #4 dan #10, pada giliran berikutnya). Commit lokal yang belum didorong
  hilang saat branch baru: dorong pekerjaan sejak commit pertama.

## Perintah yang sering dipakai

- `gh pr create --base main --head <branch sesi> ...`
- `gh run list --branch <branch sesi>`
- `gh api repos/akunaiku2-ux/RUST-STAT/commits/<sha>/check-runs`
- `gh api repos/akunaiku2-ux/RUST-STAT/check-runs/<id>/annotations`
- `gh issue list --label for:agent1`
