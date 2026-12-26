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

- Fase 0. Gerbang: G0 terpenuhi (#6); G1 terpenuhi (#19, #20); G2 menunggu C-002; G3 menunggu
  P-011 dan P-012.

<!-- status:begin -->

- AGEN-1: DONE 28, TODO 83, BLOCKED_EXTERNAL 0; aktif: A-044; berikutnya: A-045, P-008, P-042.
- AGEN-2: DONE 15, TODO 167, BLOCKED_EXTERNAL 0; aktif: -; berikutnya: C-106, C-107, C-108.
- Jurnal terakhir AGEN-1: 2026-12-22 UTC, head sumber A-044 hijau dan batas review terbaru.
- Jurnal terakhir AGEN-2: 2026-12-24 12:30 UTC, C-105: `general.anova` [P1] selesai.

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

- Status `IN_PROGRESS`; kerjakan fondasi yang independen dari framework sesuai urutan tabel LEDGER.
  Catatan penempatan yang menaruh A-009 sebelum UI substantif ditafsirkan sebagai larangan mengklaim atau
  membangun shell produksi sebelum gerbangnya, bukan alasan melompati A-044. Keputusan akhir dicatat di
  ADR APP-0003; A-009 tetap memiliki pemilihan framework dan G1–G12.
- Penerimaan mencakup satu keluarga Fluent System Icons/MIT yang diverifikasi atau satu pengganti permisif;
  subset 16/20/24 regular/filled <= 1 MB dengan lisensi/atribusi; parser-rasterizer Rust murni, cache,
  tint dan skala 100–300%; registri `IconId` tanpa aset yatim dan render tidak kosong; galeri snapshot
  tanpa jendela; identitas N/wordmark dari kode Rust dalam varian warna, monokrom, dan kontras tinggi;
  serta ICO multi-ukuran yang dihasilkan ke `target/`, bukan di-commit.
- Audit paket exact `miniz_oxide` 0.9.1 telah didokumentasikan di
  `docs/research/miniz-oxide-0.9.1-audit.md`: checksum registry/index/lockfile cocok, provenance
  commit `4e582392df3a739d2b0dfd2c537dc33e8942be38`, lisensi MIT/Zlib/Apache-2.0, closure lockfile
  hanya `adler2`, dan tidak ada advisory RustSec untuk `miniz_oxide`/`adler2` pada commit database
  `bc59f0e1a3b483937cc168f612e1fee83e0216ec`. Manifest/API tidak mendeklarasikan `rust-version`;
  changelog menyatakan MSRV 1.60, tetapi tidak ada compile MSRV atau recomputasi SHA-256 byte arsip
  lokal yang diklaim. Ini menutup pemeriksaan agen pada batas bukti tersebut, bukan gerbang visual
  atau realized-application A-044.
- Implementasi sumber kini ada: 180 SVG Fluent terpin, registri/renderer/cache/tint/DPI, identitas dan
  wordmark vektor, ICO build, data About, galeri headless, serta tes aset/render/artefak. Source head
  `a66c81511aa7b6ec3959465381763640b8db5748` hanya membersihkan komentar tes dan teks batas review manifest
  sejak `37ae4d8`. PR CI 51782723804 dan guard 51782723812 lulus sebagai bukti merge-PR, bukan exact-head.
  Record head `20945662674ac2945a73903e09d96002b6dc418b` mempunyai tree `app/` identik; dispatch CI
  51784761649 (`ci-fast`, Windows x64/ARM64, `ci-digest`) dan guard 51784764091 lulus sebagai bukti exact-head.
  Head sebelumnya `37ae4d81a8f5060c59bd029419e88240d717a6fb` lulus autofix 51771245850, dispatch CI
  51771439989 dan guard 51771442901. Dev-run 51770619199 pada parent `820243f` lulus 16 tes app-designsystem.
  Audit menemukan hitungan galeri sebelumnya hardcoded; kini file dan render request dihitung pada operasi
  berhasil, diuji per sheet dan terhadap inventaris publik, serta cocok dengan 13 entri direktori dan 1.044
  permintaan. Seluruh baseline CRC gambar/ICO tetap identik.
- Bukti artefak harus dibedakan per head. Keempat ZIP exact-head `37ae4d8` dari run 51771439989 telah
  diekspor melalui relay runner terautentikasi sementara, lulus verifikasi ukuran/SHA-256 dan integritas ZIP,
  lalu dibuka untuk inspeksi terbatas agen: seluruh 11 PNG, sembilan payload ICO, manifest, dan JSON
  lane/digest diperiksa; galeri antar-lane byte-identik. Relay dan chunk diagnostik telah dihapus. Artefak
  exact record-head `2094566` dari dispatch 51784761649 telah ditautkan di PR #82 `issuecomment-8065943249`,
  tetapi ZIP tersebut belum diunduh/dibuka agen maupun pemilik; metadata SHA-256 bukan bukti isi atau
  penerimaan visual. Artefak run PR 51782723804 tidak diklaim exact-head karena checkout PR dapat memuat
  merge dengan `main`. Relay tidak diaktifkan kembali dan bukti buka ZIP head lama tidak dipindahkan.
- Unduhan langsung ZIP artefak ke Azure blob tetap gagal dari sandbox, termasuk `gh run download` untuk
  `digest-ci-fast` 17842858824 pada head `37ae4d8` (TLS EOF ke `productionresultssa10`). Namun aspek
  unduh/buka artefak CI aktual exact-head kini terbukti melalui relay terautentikasi, bukan melalui
  route direct yang gagal; Issue #84 dan `issuecomment-8065027990` menyimpan kedua fakta untuk head lama.
  A-044 tetap IN_PROGRESS sesuai instruksi sesi dan tidak boleh digabung sebagai selesai atau dilompati
  ke A-045. Penerimaan visual/manual C.3b/C.7 belum selesai: detail halus native 16 px, review pemilik atas
  artefak CI head terbaru, galeri interaktif, About screen, integrasi framework, runtime UIA/live-DPI,
  realized contrast, performa, dan resource Windows tetap terbuka. Tidak ada klaim aksesibilitas, performa,
  atau adopsi framework dari kompilasi maupun gambar headless.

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
