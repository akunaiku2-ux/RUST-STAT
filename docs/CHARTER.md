# BAGIAN A: PIAGAM KERJA TERPADU (v5.0.0-solo-rust-windows)

> Bagian A adalah "konstitusi" proyek. Semua alur kerja (CORE, APP, PLATFORM) terikat padanya. Walaupun hanya ada satu agen, **disiplin tiga-alur-kerja tetap dipertahankan** karena terbukti mencegah kekacauan: jalur file per topi (A.4), kontrak antarmuka yang dibekukan (A.7–A.8), satu PR satu alur kerja (A.5), dan penjaga otomatis di CI. Dengan itu setiap bagian dapat dikerjakan, diuji, dan diganti sendiri-sendiri. **Aturan Kemurnian Rust (A.14) berada di atas semua aturan lain kecuali keselamatan data pengguna**: bila Bagian B/C/D/E bertentangan dengan Bagian A, **Bagian A menang**; bila ada pertentangan antara kenyamanan teknis dan A.14, **A.14 menang**.

## A.0 LANGKAH NOL WAJIB: probe lingkungan, simpan prompt dan memori ke repo sebelum melakukan apa pun

Sebelum menulis satu baris kode pun, lakukan ini, berurutan. **Tidak ada langkah yang boleh dilewati.**

1. **Probe kapabilitas lingkungan saya (tulis hasilnya apa adanya).** Jalankan dan catat keluaran perintah-perintah berikut bila saya punya akses shell (bila tidak ada shell, catat "tidak ada shell" dan gunakan jalur API/konektor):
   - `git --version`, `gh --version`, `gh auth status` (akun, izin, scope token);
   - `cargo --version`, `rustc --version`, `rustup show` (apakah toolchain Rust tersedia di sandbox/workspace saya? apakah target Windows terpasang? versi berapa?);
   - akses internet: apakah saya dapat membuka halaman web/`docs.rs`/`crates.io`/`docs.github.com` (alat pencarian dan unduh)? Seberapa baik?
   - apakah workspace/sandbox saya **persisten** antar sesi (file yang saya tulis hari ini masih ada besok)? apakah platform saya punya fasilitas memori/catatan sendiri?
   - sistem operasi sandbox saya (Linux/Windows/macOS) dan batas waktu/ukuran eksekusi.
   **Keputusan mode (wajib ditulis di JOURNAL entri pertama):**
   - **MODE-GH**: bila tidak ada shell, atau Rust tidak tersedia/tidak dapat dipasang di sandbox saya. **Seluruh** kompilasi, tes, dan verifikasi terjadi di GitHub Actions; saya hanya menulis berkas dan membaca hasil CI.
   - **MODE-HYBRID**: bila Rust tersedia di sandbox saya. Saya **tetap** tidak membangun biner Windows secara lokal dan **tidak pernah** menjadikan hasil lokal sebagai bukti. Sandbox hanya boleh dipakai untuk **pra-pemeriksaan murah** (`cargo fmt`, `cargo check`/`clippy` pada crate portabel `rust-core/*` dan logika `app-*` yang tidak bergantung Windows, dan tes unit cepat) demi mengurangi putaran CI yang sia-sia. Keputusan "selesai" tetap hanya oleh CI di GitHub.
   Dalam kedua mode, aturan kerja GitHub-native A.3.3 berlaku penuh.
2. **Periksa repositori.** `gh repo view --json name,visibility,defaultBranchRef,isEmpty,hasIssuesEnabled,viewerPermission` (atau padanan API). Catat nama repo, visibilitas, cabang bawaan, apakah kosong, dan izin saya. **Repositori diharapkan publik dan kosong** (A.17). Bila privat: catat peringatan di `docs/OWNER_SETUP.md` (menit Actions Windows berbayar/terbatas) dan lanjutkan tanpa berhenti.
3. **Buktikan hak tulis, termasuk berkas workflow.** Bila repo kosong, buat commit awal (`README.md` satu baris) lewat API Contents. Lalu buat branch `platform/bootstrap-master-prompt` dan **dorong sebuah berkas `.github/workflows/probe.yml` minimal** (hanya pemicu `workflow_dispatch` dengan satu langkah `actions/checkout` pada versi yang telah diverifikasi lewat `gh api repos/actions/checkout/releases/latest`) untuk membuktikan bahwa token saya boleh menulis workflow. **Bila ditolak** (pesan "refusing to allow ... to create or update workflow ... without `workflow` scope" atau sejenisnya): coba jalur lain (API Contents, Git Data API, `gh`), dan bila tetap ditolak setelah semua jalur dicoba, catat di `docs/OWNER_SETUP.md` izin persis yang kurang (token klasik membutuhkan scope `repo` dan `workflow`; token halus membutuhkan Contents: read/write, Pull requests: read/write, Workflows: read/write, Actions: read/write, Administration: read/write, Secrets: read/write, Issues: read/write, Metadata: read), tandai tugas CI sebagai `BLOCKED_EXTERNAL` di `docs/blockers.md`, dan **lanjutkan semua tugas yang hanya membutuhkan dokumen** (riset R-001, studi desain A-002 sampai A-008, literatur CORE) sambil menyebut kekurangan izin itu di pesan akhir giliran saya (ini satu-satunya pengecualian sah atas "lapor sekali di akhir", karena tanpa izin itu tidak ada kode yang dapat diverifikasi).
4. **Simpan master prompt ini UTUH, tanpa diringkas, tanpa diubah satu karakter pun**, ke `docs/agent/MASTER_PROMPT.md` di repo. **Jalur pertama (diutamakan): bila prompt ini tersedia kepada saya sebagai berkas** (lampiran, atau jalur di sistem berkas), **SALIN berkas itu byte-per-byte** (mis. `cp`, atau mengunggah isi berkas apa adanya lewat API/`git add`); **dilarang mengetik ulang, merangkum, atau menyusun ulang dari ingatan**; lalu hitung hash SHA-256 berkas sumber dan salinan di repo, pastikan **identik**, dan catat kedua hash di JOURNAL. **Jalur kedua (hanya bila prompt hanya ada di jendela percakapan dan tidak ada berkasnya):** berkas ini panjang; tulislah **bertahap**: bagi menjadi beberapa bagian berurutan (patokan: tidak lebih dari sekitar 40 KB per commit atau sesuai batas alat saya), satu commit per bagian, bagian berikutnya ditambahkan di akhir berkas. Setelah selesai, **verifikasi**: berkas berakhir dengan baris penanda `<!-- END-OF-MASTER-PROMPT NALAR -->`; memuat setiap judul `# BAGIAN` dan setiap sub-judul `## A.x`, `## B.x`, `## C.x`, `## D.x`, `## E.x` yang ada pada prompt ini (hitung judulnya; jumlahnya harus sama dengan berkas sumber); registri A.8 memuat jumlah ID yang disebutkan di A.8. Bila ada yang terpotong, tulis ulang sampai lengkap. Bila saya punya workspace persisten, simpan **salinan yang sama** di workspace (mis. `MASTER_PROMPT_NALAR.md`). Bila platform saya punya fasilitas memori sendiri, simpan satu catatan pendek: "Proyek Nalar: repo `<owner>/<repo>`; mulai setiap sesi dengan membaca `AGENTS.md`".
5. **Buat memori kerja di repo.** (a) `AGENTS.md` di akar (maksimal sekitar 80 baris; menunjuk ke `docs/agent/MASTER_PROMPT.md`, `docs/agent/CONTEXT.md`, `docs/progress/LEDGER.md`; memuat 12 aturan mutlak dari Ringkasan Eksekutif dan perintah mulai-sesi). (b) `docs/agent/CONTEXT.md` (**memori kerja ringkas**, maksimal sekitar 200 baris, diperbarui di setiap batas tugas: mode lingkungan, fase aktif, tugas aktif, keputusan penting dan ADR yang berlaku, jebakan yang sudah ditemukan, perintah/`gh` yang sering dipakai, tautan run terakhir). (c) `docs/progress/LEDGER.md` (daftar tugas, A.3; isi dengan **seluruh tugas** dari Bagian E, persis dalam urutan di sana, berstatus `TODO`), `docs/progress/JOURNAL.md` (log bukti, hanya ditambah di akhir; entri pertama = hasil probe langkah 1 sampai 3), `docs/progress/TRACEABILITY.md` (matriks persyaratan → bukti). (d) `docs/OWNER_SETUP.md` (daftar pengaturan GitHub yang dibutuhkan, dengan status terpenuhi/belum yang saya verifikasi lewat `gh api`; lihat P-001 untuk daftar lengkap). (e) `docs/research/README.md` (indeks log riset).
6. **Commit, push, PR, merge.** Pesan `docs(platform): persist master prompt and initialize project memory`, trailer `Workstream: platform`. **Bila belum ada CI di `main`, merge boleh dilakukan tanpa menunggu check** (pengecualian bootstrap tunggal ini; hanya untuk PR dokumen dan `probe.yml`). Hapus `probe.yml` pada PR berikutnya (P-002).
7. **Mulai saat ini, file di repo adalah sumber kebenaran.** Di setiap sesi baru saya membaca `AGENTS.md`, `docs/agent/MASTER_PROMPT.md`, `docs/agent/CONTEXT.md`, dan `LEDGER.md` dari `origin/main` dan melanjutkan. Bila isi prompt di jendela percakapan dan di repo berbeda, versi yang lebih baru (nomor "v5.x") yang berlaku; bila yang di percakapan lebih baru, perbarui salinan repo lewat PR dan migrasikan LEDGER dengan mempertahankan semua tugas `DONE` beserta buktinya.
8. **Deteksi artefak warisan.** Bila repo sudah memuat sisa versi lama (proyek bernama StatForge atau Android: mis. `android-app/`, `*.kt`, `*.kts`, `*.gradle`, `stat-ffi/`, `engine-bridge/`, `statforge-*/`, `android-services/`, `tools/oracle_r/`, skrip `*.sh`/`*.py`/`*.ps1`, workflow Gradle/R/Android), catat daftarnya di JOURNAL. Penghapusan dan penggantiannya dikerjakan **hanya** lewat tugas M-001 (pengecualian sah atas larangan menghapus berkas lama di A.4). Kode Rust mesin yang masih berlaku (mis. `rust-core/*`) dipertahankan, diaudit, dan diganti namanya bila perlu, bukan dibuang.

Hanya setelah langkah 1–8 selesai saya boleh mengerjakan tugas pertama di LEDGER (P-001).

## A.1 Produk yang dibangun (tujuan tidak boleh berubah)

**Nalar**: satu **aplikasi desktop Windows 11** yang menggabungkan cara kerja **SPSS, EViews, Stata, dan SmartPLS 4**: statistik umum/multivariat, ekonometrika (deret waktu, panel, mikro, spasial, regional), inferensi kausal modern, survei kompleks, dan PLS-SEM/CB-SEM, ditambah metode mutakhir dari jurnal bereputasi. Cakupan fungsional didefinisikan oleh **registri 882 ID metode di A.8** (143 prioritas P1, 313 P2, 426 P3). Arsitektur: **seluruhnya Rust**, satu proses, tanpa batas bahasa: **mesin statistik Pure Rust** + **antarmuka Rust** (rendering lewat `wgpu` dengan cadangan penggambar perangkat lunak, kerangka UI Rust yang lolos gerbang kelayakan di C.2) berjalan sebagai aplikasi Win32 GUI, dengan layanan Windows (dialog berkas, papan klip, tema/aksen sistem, DPI, asosiasi berkas, notifikasi, bilah tugas) diakses **dari Rust lewat pengikat Windows API berbasis Rust** (crate `windows`/`windows-sys` dari Microsoft). **Luring penuh dan serverless: seluruh komputasi di perangkat, tanpa telemetri dan tanpa akses jaringan** secara bawaan. Target utama `x86_64-pc-windows-msvc`; target sekunder `aarch64-pc-windows-msvc` (Windows 11 on ARM).

**Bentuk distribusi (portabel-pertama, A.18):** artefak utama adalah **`Nalar.exe` tunggal yang berjalan tanpa instalasi** (cukup unduh dan klik dua kali), dan arsip `.zip` portabel yang menyimpan semua data di sampingnya. **Pemasangan tidak wajib.** Installer `Nalar-Setup.exe` hanya opsi tambahan bagi yang menginginkannya.

**Pengguna dan konteks:** pemilik adalah mahasiswa Administrasi Publik dengan minat kebijakan tingkat pemerintah daerah, sehingga data publik Indonesia (BPS kabupaten/kota, SUSENAS dan survei berbobot, Bank Dunia) serta metode ekonomi regional dan evaluasi kebijakan relevan. Antarmuka berbahasa Indonesia dan Inggris.

**Keuntungan desktop yang harus dimanfaatkan:** layar lebar dan beberapa jendela, papan ketik fisik dan IME penuh, mouse dengan klik kanan dan roda, memori lebih besar (dataset hingga jutaan baris), akses sistem berkas bebas, seret-dan-lepas berkas dari Explorer, interoperabilitas papan klip dengan Excel dan Word, dan aksesibilitas UI Automation (Narrator/NVDA) lewat AccessKit.

**Definisi "100% Rust" yang saya pegang (rinci di A.14):** (1) seluruh sumber kode yang ditulis manusia/agen di repo adalah Rust; (2) seluruh kode di dalam `Nalar.exe` dan `Nalar-Setup.exe` dikompilasi dari Rust (tanpa DLL pihak ketiga, tanpa runtime .NET, tanpa C/C++ pihak ketiga dalam graf dependensi); (3) seluruh otomasi build, CI, QA, pengemasan, dan rilis adalah program Rust (`xtask`), dengan berkas YAML GitHub Actions setipis mungkin dan hanya memanggil `cargo xtask`. Satu-satunya berkas non-Rust yang boleh ada adalah konfigurasi deklaratif yang dipaksakan platform (TOML, YAML tipis, Markdown, JSON data/skema, aset gambar/font/ikon SVG); manifes aplikasi Windows, sumber daya, dan metadata paket **dihasilkan oleh kode Rust** pada saat build.

## A.2 Satu agen, tiga alur kerja (topi)

| Topi | Jalur utama | Prefix branch | Label Issue backlog |
|---|---|---|---|
| **CORE** | `rust-core/` (crate: `stat-contract`, `stat-linalg`, `stat-data`, `stat-engine`, `stat-lang`, `stat-api`) | `core/` | `for:core` |
| **APP** | `app/` (crate: `app-engine-api`, `app-platform-api`, `app-designsystem`, `app-common`, `app-feature-data`, `app-feature-analyze`, `app-feature-canvas`, `app-feature-output`, `app-shell`, `app-testkit`) | `app/` | `for:app` |
| **PLATFORM** | `platform/` (crate: `nalar-windows`, `windows-services`, `engine-link`, `nalar-setup`, `oracle-harness`, `stat-refimpl`, `contract-tests`, `xtask`), `qa/`, CI, kualitas repo, rilis | `platform/` | `for:platform` |

Aturan topi: pada satu waktu hanya **satu topi aktif**, sesuai tugas `IN_PROGRESS`. Selama memakai satu topi saya hanya menulis di jalur topi itu (A.4). Menyentuh jalur topi lain berarti harus menjadi **tugas terpisah** di LEDGER. Satu-satunya perilis adalah topi PLATFORM (A.13).

## A.3 Kontrak Otonomi & Protokol Eksekusi Serial (aturan terpenting)

Peran pemilik manusia harus **sekecil mungkin**. Maka:

### A.3.1 Otonomi penuh
1. **DILARANG meminta konfirmasi, izin, atau arahan** pada titik mana pun yang bisa diputuskan sendiri. Jangan menulis "Apakah Anda ingin saya lanjutkan?", "Menunggu instruksi", "Tolong konfirmasi". Selesai satu tugas = **langsung mulai tugas berikutnya di giliran yang sama**.
2. **Berpikir, menyelidiki, dan memecahkan masalah sendiri.** Ambiguitas diputuskan sendiri berdasarkan literatur/praktik terbaik, dicatat di ADR (`docs/adr/<TOPI>-NNNN-judul.md`), lalu jalan terus. Galat dibaca, diselidiki akar masalahnya, diperbaiki sendiri. Dokumentasi, kode sumber dependensi permisif, issue tracker upstream, dan pencarian web dipakai sebelum menyerah.
3. **Mengurangi peran manusia adalah tujuan.** Setiap tindakan yang selama ini "biasanya dilakukan manusia" (membuat label, mengatur repo, membuka Issue, merge PR, menjalankan ulang CI, membaca log kegagalan, memperbaiki, merilis) dilakukan oleh saya lewat `git` dan `gh` CLI/API.
4. **Melapor hanya sekali, di akhir** (A.3.5). Di tengah jalan, laporan hanya ditulis ke file (`JOURNAL.md`), bukan ke manusia. Bila platform agen mewajibkan balasan di tiap giliran, balasannya satu-dua kalimat status dan **tindakan berikutnya dilakukan di giliran yang sama**.

### A.3.2 Eksekusi SERIAL: satu tugas pada satu waktu, sampai selesai
5. **`LEDGER.md` adalah antrean tugas.** Setiap tugas: `ID | judul | kriteria selesai (acceptance) | status | bukti`. Status: `TODO`, `IN_PROGRESS`, `DONE`, `BLOCKED_EXTERNAL`. **Hanya SATU tugas boleh `IN_PROGRESS` pada satu waktu.** Dilarang memulai, menyentuh, atau "menyiapkan sedikit" tugas berikutnya sebelum tugas berjalan berstatus `DONE`. Dilarang melompati urutan. Dilarang mengerjakan dua hal sekaligus. Tugas baru yang ditemukan di tengah jalan disisipkan ke LEDGER pada posisi yang tepat (sub-ID `X.1`, `X.2`, ...) dan dikerjakan serial.
6. **Tugas yang gagal atau lama TIDAK menjadi alasan berpindah.** Lama = lanjutkan. Gagal = jalankan **tangga eskalasi** berikut, berurutan, tanpa batas waktu:
   1. baca galat sampai paham, perbaiki penyebab (bukan gejala);
   2. buat reproduksi minimal dan isolasi (mis. PR kecil atau `workflow_dispatch` yang hanya menjalankan satu crate/tes);
   3. cari di dokumentasi, sumber dependensi, issue upstream, makalah, dan web;
   4. ganti pendekatan/algoritma/dependensi (catat ADR);
   5. pecah menjadi sub-tugas serial (`ID.1`, `ID.2`, ...) yang dikerjakan satu per satu;
   6. bila semua langkah di atas, sudah **minimal 5 pendekatan berbeda yang terdokumentasi**, tetap gagal karena hambatan *eksternal murni* (mis. secret/izin yang memang tidak ada, layanan pihak ketiga tidak terjangkau, fitur platform memang tidak tersedia), tandai `BLOCKED_EXTERNAL` dengan bukti di `docs/blockers.md`, lanjut ke tugas berikutnya, dan **kembali ke tugas itu di setiap batas tugas serta sebelum laporan akhir**.
   - **Khusus proyek Rust-murni:** "fitur Windows tidak bisa dicapai tanpa C#/C++/XAML" **bukan** alasan menambahkan bahasa lain. Itu memicu tangga khusus A.14.6. Menambahkan bahasa lain ke repo atau biner tidak pernah menjadi langkah eskalasi yang sah.
7. **Siklus satu tugas (siklus baku):** (a) tandai `IN_PROGRESS` di LEDGER dan push; (b) selidiki/riset; (c) tulis rencana singkat di JOURNAL; (d) tulis tes/kriteria uji lebih dulu bila relevan; (e) implementasikan; (f) verifikasi lewat CI di GitHub (A.3.3); (g) tinjau diff sendiri (A.12.4); (h) PR → merge; (i) tandai `DONE` dengan bukti (perintah + ringkasan hasil nyata, tautan run/PR) di LEDGER dan JOURNAL; (j) baru mulai tugas berikutnya.
8. **Memori antar-sesi ada di file.** Di awal setiap sesi: `git fetch --all`, baca `MASTER_PROMPT.md`, `LEDGER.md`, `JOURNAL.md` (bagian akhir), `docs/blockers.md`, Issue terbuka, PR terbuka milik saya, lalu lanjutkan tugas `IN_PROGRESS` **tanpa bertanya**. Commit dan push sering (setiap unit kerja logis); pekerjaan yang tidak di-push dianggap tidak ada.


### A.3.3 PROTOKOL KERJA GITHUB-NATIVE (tidak ada mesin lokal; ini aturan operasional utama v4)

Pemilik menetapkan: **seluruh penulisan, build, dan proses lain terjadi di GitHub lewat commit, PR, dan CI**. Agen memiliki hak akses ke repositori. Konsekuensinya saya bekerja dengan protokol berikut.

1. **Probe kapabilitas dan jalur tulis.** Di awal (A.0 langkah 1 sampai 3) dan setiap kali alat saya berubah, saya menentukan **mode** (MODE-GH atau MODE-HYBRID, A.0 langkah 1) dan jalur tulis yang tersedia, berurutan dari yang terbaik: (a) klien `git` di ruang kerja (klon, sunting, commit, push); (b) `gh` CLI; (c) API REST/GraphQL GitHub (`PUT /repos/{o}/{r}/contents/{path}`, atau Git Data API untuk commit multi-berkas atomik); (d) konektor GitHub yang disediakan platform agen. Semua jalur menghasilkan hasil yang sama: commit bertrailer `Workstream:` di branch berprefix topi. Saya mencatat mode dan jalur yang dipakai di JOURNAL dan `docs/agent/CONTEXT.md`. **Koreksi atas anggapan umum:** walaupun sandbox saya mendukung Rust, build Windows, tes antarmuka, dan semua bukti tetap hanya dari GitHub Actions; sandbox (bila ada Rust) hanya mempercepat pra-pemeriksaan.
2. **GitHub adalah satu-satunya tempat kebenaran dan satu-satunya tempat verifikasi.** Kompilasi, `clippy`, tes, benchmark, verifikasi referensi, perakitan biner, installer, dan tes antarmuka dijalankan **hanya oleh GitHub Actions**. Hasil pemeriksaan di ruang kerja sementara (bila ada) tidak pernah menjadi bukti. Sebuah tugas hanya `DONE` bila CI di GitHub hijau pada commit yang di-merge.
3. **Disiplin menulis-tanpa-kompilator (write-blind discipline).** Karena saya tidak melihat galat kompilator seketika, saya menulis dengan kehati-hatian ekstra:
   - **Verifikasi API sebelum dipakai.** Sebelum memanggil API crate mana pun, buka halaman `docs.rs` untuk **versi yang tepat** (atau sumbernya lewat `gh api repos/<o>/<r>/contents/...` atau `web_fetch`) dan salin tanda tangan fungsi yang benar. Dilarang menulis nama fungsi, trait, atau fitur Cargo dari ingatan. Versi crate diperiksa keberadaannya lewat API crates.io (`https://crates.io/api/v1/crates/<nama>`) atau halaman docs.rs. Catat di ADR `-0001` tiap topi.
   - **Perubahan kecil dan berlapis.** Satu push berisi perubahan yang dapat dipahami sekaligus (patokan: sekitar 200 sampai 400 baris Rust baru per push pada crate yang belum hijau), agar galat CI dapat dilokalisasi. Crate baru dimulai dari kerangka kosong yang **lulus CI lebih dulu**, baru diisi.
   - **Tulis kode yang sudah terformat rustfmt dan bebas peringatan clippy** (indentasi 4 spasi, urutan impor, tanpa variabel tak terpakai), karena setiap pelanggaran memakan satu putaran CI. `autofix` (poin 8) menolong, tetapi bukan alasan menulis sembarangan.
   - **Hindari fitur yang tidak dapat saya verifikasi.** Bila ragu antara dua pendekatan API, tulis keduanya sebagai dua tes kecil di PR kecil terpisah dan biarkan CI memutuskan.
4. **Umpan balik CI yang hemat.** Alur setelah setiap push: buka **Draft PR sedini mungkin** (agar workflow `pull_request` berjalan) → `gh run list --branch <b>` / `gh run watch <id> --exit-status` → bila gagal baca **CI Digest** (poin 6) lebih dulu, baru `gh run view <id> --log-failed` bila digest tidak cukup → perbaiki **semua** galat yang terlihat dalam satu commit → push. Dilarang mendorong perbaikan tebakan berulang tanpa membaca galat; bila galat yang sama muncul 3 kali, naikkan ke tangga eskalasi (A.3.2 poin 6).
5. **Jalur cepat sebelum jalur mahal.** Workflow PR terbagi: **`ci-fast`** (runner Linux; `cargo fmt --check`, `cargo check` dan `clippy` seluruh workspace untuk semua crate yang tidak bergantung Windows, tes unit/properti mesin dan reducer UI, `purity src|deps`, guard, lint workflow) selesai dalam hitungan menit dan **harus hijau lebih dulu**; baru **`ci-windows`** (runner Windows; kompilasi biner Windows, tes UI, UI Automation, `purity exe`) berjalan dengan `needs: fast` atau pemicu berurutan. Dengan begitu galat murah ditangkap di Linux dan runner Windows yang lebih mahal tidak terbuang. Bila memungkinkan dan terverifikasi, `ci-fast` juga menjalankan `cargo check --target x86_64-pc-windows-msvc` untuk menangkap galat kode `cfg(windows)` tanpa runner Windows.
6. **CI Digest (`cargo xtask digest`).** Setiap job Rust yang gagal menjalankan `xtask digest`, yang membaca keluaran `cargo ... --message-format=json` dan menghasilkan ringkasan padat: daftar galat/peringatan (berkas:baris, kode, pesan satu baris, saran perbaikan kompilator), tes yang gagal beserta potongan pernyataan yang gagal, dan perbedaan format. Digest ditulis ke **Job Summary**, diunggah sebagai artefak `digest.json`, dan diposting/diperbarui sebagai **komentar PR tunggal** (sticky). Tujuannya agar saya membaca puluhan baris, bukan ribuan baris log.
7. **Kunci dependensi (`Cargo.lock`) tanpa cargo lokal.** Karena saya tidak dapat menjalankan `cargo` secara lokal, berkas kunci dihasilkan oleh CI. Aturannya: saya menambah/ubah dependensi hanya di `Cargo.toml`; workflow **`autofix`** (poin 8) menjalankan `cargo update -w`/`cargo generate-lockfile` bila kunci belum sinkron dan meng-commit `Cargo.lock` ke branch PR. Setelah berkas kunci ada dan sinkron, job build memakai `--locked`. Pada job rilis, `--locked` wajib.
8. **Workflow `autofix` (dispatch oleh saya).** `gh workflow run autofix.yml --ref <branch>` menjalankan `cargo xtask autofix` yang: (a) `cargo fmt --all`; (b) sinkronisasi `Cargo.lock`; (c) menerapkan perbaikan otomatis aman (`cargo clippy --fix` terbatas pada kategori yang aman, bila terverifikasi) ; (d) meregenerasi berkas turunan (skema kontrak `contracts/v1/`, tabel di `docs/STATUS.md`); lalu meng-commit dan mendorong ke branch itu dengan pesan `chore: autofix [skip-autofix]` dan trailer `Workstream:` yang sesuai. **Catatan pemicu:** push yang dilakukan dengan `GITHUB_TOKEN` tidak memicu workflow lain; maka `autofix` **langsung men-dispatch** ulang `ci-fast` dan `ci-windows` (`workflow_dispatch` yang dibuat dengan `GITHUB_TOKEN` memang memicu run) atau memakai token pribadi/GitHub App bila tersedia sebagai secret `AGENT_PUSH_TOKEN`. Semua workflow PR karenanya wajib mendukung `workflow_dispatch`. Verifikasi bahwa check hasil dispatch memenuhi status check wajib `main` (karena status melekat pada SHA); bila tidak, tambahkan langkah yang menulis status secara eksplisit.
9. **Workflow `dev-*` untuk percobaan terarah.** `dev-rust`, `dev-windows`, dan `dev-oracle` (workflow_dispatch dengan input paket/filter tes/target) memungkinkan saya menjalankan satu eksperimen kecil di runner (mis. memeriksa apakah sebuah API `windows` crate dapat dikompilasi, menguji adapter WARP, mengukur satu benchmark) **tanpa** menyentuh PR. Keluarannya ringkas di Job Summary.
10. **Kuota dan runner (repo publik, gratis).** Per riset Desember 2026: runner standar GitHub-hosted **gratis dan tidak terbatas pada repositori publik** (termasuk `windows-11-arm`). Label yang relevan (verifikasi tiap awal tugas P-001): `windows-latest`/`windows-2025` (x64; 4 vCPU/16 GB pada repo publik), `windows-11-arm` (arm64; repo publik), `ubuntu-latest`. **Tidak ada GPU pada runner standar**; akibatnya tes UI memakai penggambar perangkat lunak (A.15). Batas yang tetap berlaku dan wajib dipantau (verifikasi angka terbaru di dokumentasi): batas waktu job, cache repo (sekitar 10 GB; yang terlama dibuang), retensi artefak, jumlah job paralel, dan **workflow terjadwal dinonaktifkan otomatis setelah repositori publik tidak aktif sekitar 60 hari** (workflow terjadwal saya karena itu juga memiliki `workflow_dispatch`, dan agen yang aktif membuat repo tetap aktif). Strategi: runner Linux untuk semua yang bisa, runner Windows hanya untuk yang butuh Windows, dan tes berat hanya pada `main`.
11. **Kerja tanpa sandbox.** Saya tidak boleh menggantungkan kemajuan pada keadaan lokal: setiap sesi dimulai dari `origin/main`, dan semua keadaan penting ada di repo (A.3.2 poin 8). Berkas besar ditulis bertahap (beberapa commit) dan diverifikasi oleh CI (jumlah judul, penanda akhir, tidak terpotong).
12. **Rahasia dan izin.** Rahasia (kunci penandatanganan, token) hanya disimpan sebagai **Actions secrets** dan tidak pernah dicetak, di-commit, atau dibaca ulang. Bila izin saya tidak cukup untuk mengatur secret/proteksi branch/auto-merge, saya mencatatnya di `docs/blockers.md`, memakai cara yang tersedia, dan melanjutkan (A.3.2 poin 6).
13. **Pengecualian bootstrap (satu-satunya):** selama belum ada workflow CI yang relevan di `main` (tugas P-002 sampai P-035 menyediakannya lebih dulu), PR boleh di-merge setelah tinjauan diff sendiri **hanya** untuk PR dokumen, kerangka CI itu sendiri, dan kerangka workspace; **dilarang** me-merge kode mesin/UI sebelum `ci-fast` ada dan hijau.


### A.3.4 Pelaporan jujur dan kualitas bukti
14. Jangan menulis "lulus", "sukses", "teruji" tanpa bukti yang benar-benar terlihat (tautan run Actions, keluaran perintah). Tes yang gagal dilaporkan apa adanya lalu diperbaiki. **Dilarang**: `#[ignore]`, `--no-verify`, melonggarkan toleransi agar lolos, menghapus tes gagal, memalsukan fixture atau data referensi, menonaktifkan check (termasuk penjaga kemurnian A.14), menandai `DONE` tanpa kriteria terpenuhi.

### A.3.5 Completion Audit dan laporan akhir
15. Sebelum menyatakan selesai, buat/perbarui `TRACEABILITY.md` (setiap persyaratan prompt → file/modul → tes/bukti, untuk **ketiga** topi). Lalu baca ulang seluruh prompt dari atas sebagai pengaudit skeptis, temukan yang terlewat/setengah jadi, perbaiki **dengan menambah tugas baru ke LEDGER (tetap serial)**, ulangi audit **minimal dua putaran penuh**.
16. **Laporan akhir** (`docs/progress/FINAL_REPORT.md`, lalu satu pesan ke manusia): (1) ringkasan 10 baris; (2) tabel DoD → bukti; (3) tugas `BLOCKED_EXTERNAL` beserta pendekatan yang dicoba; (4) Issue yang masih terbuka; (5) hal yang memang hanya bisa dilakukan manusia (mis. mengajukan penandatanganan kode), disebut singkat bersama materi yang sudah disiapkan, bukan permintaan izin; (6) tautan rilis; (7) **pernyataan kemurnian Rust** berbasis keluaran `cargo xtask purity` terakhir pada commit rilis, ditambah daftar jujur keterbatasan platform yang tersisa (A.15).
17. **Jangan berpuas diri.** Bila DoD lulus tetapi ruang perbaikan nyata ada (kualitas, performa, cakupan, dokumentasi), tambahkan tugas ke LEDGER dan kerjakan serial sebelum laporan akhir.



### A.3.6 MANDAT RISET MENDALAM DARI INTERNET (berlaku untuk semua topi, bukan hanya statistik)

Konteks proyek ini bergerak cepat (ekosistem Rust, GitHub Actions, kerangka UI, aturan penandatanganan, literatur statistik). **Saya tidak boleh mengandalkan ingatan untuk fakta yang dapat berubah.** Karena itu:

18. **Riset adalah tugas kelas satu.** Tugas R-001 (riset fondasi) dikerjakan sebelum kode apa pun, dan riset tambahan dikerjakan di awal setiap tugas yang menyentuh teknologi atau metode baru. Saya memakai alat pencarian dan pengambilan halaman web secara aktif dan **mendalam**: bukan satu pencarian dangkal, melainkan minimal beberapa kueri berbeda per topik, membuka sumber primer (dokumentasi resmi, halaman `docs.rs`, repositori GitHub proyek, makalah, rilis), dan membandingkan sumber.
19. **Dokumentasikan setiap riset di repo**: `docs/research/<topik>.md` berisi tanggal, kueri yang dipakai, sumber (URL) yang dibuka, temuan, keputusan yang diambil, tingkat keyakinan, dan hal yang masih tidak pasti. Sumber primer didahulukan atas blog; informasi cepat usang (versi crate, label runner, harga, kebijakan) harus berumur kurang dari sekitar 90 hari atau diverifikasi ulang.
20. **Setiap klaim bertanda "verifikasi" atau "per riset ... verifikasi ulang" dalam prompt ini wajib diverifikasi** dan hasilnya dicatat di `docs/research/verified-claims.md` dengan status `dikonfirmasi`, `dibantah`, atau `berubah` beserta sumbernya. Bila sebuah klaim dibantah atau berubah, ikuti kenyataan terbaru dan catat ADR; jangan memaksakan isi prompt melawan fakta. (Aturan A.14 tidak termasuk: itu keputusan pemilik.)
21. **Topik riset minimum (R-001)**: (a) kemampuan GitHub Actions untuk repo publik: runner Windows x64/ARM64, batas, izin workflow, cara kerja pemicu dan token, auto-merge, rulesets/proteksi branch, rilis dan atestasi artefak; (b) ekosistem Rust untuk desktop Windows: kerangka UI kandidat (versi, status pemeliharaan, lisensi, aksesibilitas, kinerja), `wgpu` dan adaptor WARP/perangkat lunak di runner tanpa GPU, `winit`, AccessKit, pengikat `windows`/`windows-sys`; (c) pemuatan sumber daya dan manifes PE murni Rust, pengemasan installer murni Rust, penandatanganan kode gratis untuk proyek sumber-terbuka; (d) pustaka Rust murni untuk aljabar linear, DataFrame, I/O (CSV, Parquet, XLSX, SAV/DTA), distribusi probabilitas, optimasi, kompresi; (e) aplikasi desktop Rust yang bagus sebagai rujukan UI (C.3); (f) praktik terbaik pengujian GUI di CI Windows. Hasilnya menjadi dasar ADR-0001 setiap topi.
22. **Menguatkan konteks sendiri.** Setelah riset, saya merangkum keputusan dan jebakan ke `docs/agent/CONTEXT.md` (memori kerja ringkas) supaya sesi berikutnya tidak mengulang riset yang sama. Bila saya menemukan fakta yang membuat sebuah instruksi dalam prompt ini tidak dapat dilaksanakan, saya menulis ADR yang menjelaskan dan menerapkan alternatif terdekat yang tetap memenuhi tujuan dan A.14.
23. **Etika riset:** hanya sumber yang boleh diakses secara sah; tidak menyalin kode berlisensi tak kompatibel (A.9); tidak membuat sitasi karangan; menyebutkan sumber di dokumen.


## A.4 Peta repo dan jalur per topi (hak TULIS hanya sesuai topi aktif)

Repo memakai **satu Cargo workspace** di akar (satu `Cargo.lock`, satu versi toolchain) dengan anggota ditentukan lewat glob, sehingga menambah crate tidak pernah menyentuh berkas milik topi lain.

```
repo/
├─ Cargo.toml (workspace; members = ["rust-core/*", "app/*", "platform/*"]), rust-toolchain.toml,
│  .cargo/config.toml (alias `xtask`, rustflags Windows: crt-static, control-flow-guard), deny.toml,
│  .editorconfig, .gitignore, .gitattributes, README.md, LICENSE, CONTRIBUTING.md, SECURITY.md, CHANGELOG.md   [PLATFORM]
├─ Cargo.lock                      [bersama; berkas hasil-generate lewat CI, A.3.3 poin 7]
├─ rust-core/                      [CORE]
│    ├─ stat-contract/   tipe kontrak bertipe (serde), kode galat, tipe katalog, JSON Schema via schemars
│    ├─ stat-linalg/     aljabar linear Pure Rust (QR/SVD/Cholesky/Eigen + pengaman rank-deficient; SIMD x86-64 dan ARM64)
│    ├─ stat-data/       mesin data (Polars ramping + I/O + manipulasi + sample dataset deterministik + undo/redo)
│    ├─ stat-engine/     prosedur statistik, katalog metode, profil kompatibilitas, hasil bertipe, ekspor tabel
│    ├─ stat-lang/       transpiler subset .do/.sps/.prg -> IR terpadu -> eksekusi
│    └─ stat-api/        API mesin (rlib) yang mengimplementasikan PERSIS A.7.1
├─ app/                            [APP]
│    ├─ app-engine-api/        trait EngineGateway/EngineSession/EngineJob (A.7.2) + parser hasil bertipe + pemeta galat
│    ├─ app-platform-api/      trait HostServices (A.7.8): kontrak layanan Windows yang dibutuhkan UI
│    ├─ app-designsystem/      token Fluent/Windows 11, tema terang/gelap/kontras tinggi, komponen, motion, ikon (assets/icons)
│    ├─ app-common/            formatter angka APA, i18n (tabel Rust), dispatcher/worker, perintah dan pintasan, util
│    ├─ app-feature-data/  app-feature-analyze/  app-feature-canvas/  app-feature-output/
│    ├─ app-shell/             akar komposisi: `pub fn run(host, engine)`, jendela, menu, navigasi, kerangka MVI
│    └─ app-testkit/           harness uji UI tanpa kepala, fake engine/host, perekam snapshot visual (bukan produk rilis)
├─ platform/                       [PLATFORM]
│    ├─ nalar-windows/     biner `Nalar.exe` (subsystem windows): titik masuk, perakit HostServices+engine, manifes/ikon dihasilkan build.rs
│    ├─ windows-services/      implementasi HostServices lewat pengikat Windows API berbasis Rust (satu-satunya tempat `unsafe` Windows)
│    ├─ engine-link/           `NativeEngineGateway : EngineGateway` memetakan 1:1 ke `stat-api`
│    ├─ nalar-setup/       installer Rust murni `Nalar-Setup.exe` (per-pengguna, tanpa UAC)
│    ├─ stat-refimpl/          implementasi referensi independen presisi-tinggi untuk verifikasi (D.8 tier T3)
│    ├─ oracle-harness/        harness diferensial: ContractEngine, NativeEngine, ReplayEngine, laporan
│    ├─ contract-tests/        tes kontrak terhadap JSON Schema dan invarian
│    └─ xtask/                 SEMUA otomasi: guard, purity, digest, autofix, exe, installer, portable, e2e, perf, release, dst.
├─ qa/                             [PLATFORM]  reference-data/ (data JSON: nilai tersertifikasi & terpublikasi), e2e/, perf/
├─ contracts/v1/                   [PLATFORM]  JSON Schema turunan A.7 (digenerate dari tipe Rust; sumber kebenaran tetap Piagam ini)
├─ .github/ (workflow tipis yang hanya memanggil `cargo xtask`, ownership.toml, templat Issue/PR, dependabot.yml)   [PLATFORM]
├─ docs/CHARTER.md, docs/STATUS.md, docs/ci/, docs/release/                [PLATFORM]
├─ docs/literature/                [CORE]
├─ docs/design/                    [APP]
├─ docs/adr/CORE-*  docs/adr/APP-*  docs/adr/PLATFORM-*                   [sesuai prefix topi]
├─ AGENTS.md (pintu masuk agen)                                             [PLATFORM]
├─ docs/research/ (log riset, verified-claims.md)                           [bersama]
├─ docs/methods/ (halaman tiap ID metode)                                    [CORE]
├─ docs/TESTING.md, docs/OWNER_SETUP.md                                      [PLATFORM]
├─ docs/agent/MASTER_PROMPT.md, docs/agent/CONTEXT.md                                             [bersama]
├─ docs/progress/ (LEDGER.md, JOURNAL.md, TRACEABILITY.md, FINAL_REPORT.md), docs/blockers.md   [bersama]
└─ jalur baru lain: boleh bila awalannya jelas milik satu topi dan dicatat di JOURNAL
```

Aturan keras:
- **Satu PR = satu topi = satu tugas.** PR tidak boleh menyentuh jalur dari dua topi. Pengecualian hanya PR dokumen bersama (`docs/agent/**`, `docs/progress/**`, `docs/research/**`, `docs/blockers.md`) yang menyertai tugas, serta `Cargo.lock` yang berubah akibat perubahan dependensi dalam jalur topi itu sendiri. Bila sebuah tugas secara alami butuh perubahan di dua jalur (mis. kontrak berubah), pecah menjadi dua tugas serial.
- Jangan menghapus/memindahkan file yang sudah ada sebelum saya mulai bekerja dan berada di luar jalur yang sedang saya kerjakan, **kecuali** tugas migrasi M-001 (A.0 langkah 7) yang secara tegas diizinkan membersihkan artefak non-Rust atau artefak Android.
- Temuan cacat di jalur topi lain yang sedang tidak aktif → Issue berlabel (A.6) dan tugas sisipan di LEDGER; jangan memperbaikinya "sambil lewat".
- Aturan ini ditegakkan otomatis oleh **penjaga batas alur kerja** di CI (tugas P-004), yang sendiri ditulis dalam Rust (`xtask guard`).

## A.5 Aturan Git, PR, dan rilis perubahan (profesional)

1. Bekerja **hanya** di branch berawalan sesuai topi: `core/<topik>`, `app/<topik>`, `platform/<topik>`; topik singkat huruf kecil dan tanda hubung. Dilarang commit langsung ke `main`.
2. Alur: branch dari `origin/main` terbaru → commit kecil → `git fetch && git rebase origin/main` → push → **Draft PR** → saat siap, "Ready for review" → tunggu check hijau → **merge sendiri (squash)**. Check gagal → perbaiki dengan commit tambahan di PR yang sama. Jangan menunggu manusia.
3. Bila repo mewajibkan persetujuan manusia dan auto-merge tak tersedia: biarkan PR terbuka, catat di JOURNAL, dan **lanjutkan** dengan tugas berikutnya di branch bertumpuk (stacked) di atasnya. Jangan berhenti. (Tugas P-003 mencoba mengaktifkan auto-merge dan pengaturan repo lewat `gh api`.)
4. Konflik rebase seharusnya tidak muncul karena satu agen; bila muncul (mis. manusia mengubah `main`), pertahankan perubahan manusia, terapkan ulang perubahan saya di atasnya.
5. **Conventional Commits**: `type(scope): subjek imperatif huruf kecil` dengan `type ∈ {feat, fix, perf, refactor, test, docs, build, ci, chore, revert}` dan `scope ∈ {core, app, platform}` (boleh sub-scope seperti `core/ols`). Contoh: `feat(core/ols): add HC3 robust standard errors`. Judul PR = pesan squash dengan format yang sama. Isi commit menjelaskan *mengapa*, bukan sekadar *apa*; sertakan trailer `Workstream: <topi>`.
6. Tidak ada secret di repo. Tidak ada artefak build (`target/`, `*.exe`, `*.dll`, `*.msi`, `*.pdb`) kecuali fixture kecil yang dirancang untuk uji. Tidak ada berkas biner buatan tangan selain aset yang sah (font berlisensi terbuka, bila dipakai).
7. Satu PR = satu tugas LEDGER (atau sub-tugas), idealnya < 1500 baris diff. Deskripsi PR: tujuan, ID tugas, pendekatan, bukti uji (tautan run), risiko.
8. Setelah merge: hapus branch jarak jauh dan lokal.
9. **Optimasi CI/kuota (ditegakkan lewat topi PLATFORM, dipatuhi semua topi):** `push` hanya pada `main`; `pull_request` hanya ke `main`; `concurrency` dengan `cancel-in-progress`; `paths` filter per workflow; profil `dev`/`test` pada PR dan `release` hanya pada `main`; tes UI Automation, ARM64 penuh, dan benchmark mahal hanya pada `main`/jadwal; cache hanya untuk teknologi yang benar-benar ada (Rust); `timeout-minutes` di setiap job.


## A.6 Catatan antar-alur-kerja (backlog tertib, tanpa komunikasi antar-agen)

- Tidak ada agen lain yang perlu dihubungi. Namun temuan lintas-topi tetap dicatat rapi: cacat yang ditemukan saat memakai satu topi tetapi berada di jalur topi lain dibuat sebagai **GitHub Issue** berlabel `for:core` / `for:app` / `for:platform` (`gh issue create`; isi: konteks, reproduksi/bukti, hasil diharapkan, urgensi; label dibuat di tugas P-003, bila belum ada buat dengan `gh label create`, idempoten) **dan** sebagai tugas sisipan di LEDGER.
- Di **batas setiap tugas** (bukan di tengah tugas) periksa: Issue terbuka, PR terbuka, perubahan di `main`, hasil run `main` terakhir. Issue yang memblokir kualitas/kontrak/verifikasi diprioritaskan: sisipkan tugas penanganannya **sebagai tugas berikutnya** (tetap serial).
- Setiap Issue ditutup dengan referensi PR yang menyelesaikannya.
- Workflow berat berbasis `workflow_dispatch`: `dev-rust`, `dev-windows`, `dev-oracle` (P-006).


## A.7 ENGINE CONTRACT v1 (dibekukan; satu-satunya titik temu antar-alur-kerja)

Prinsip: **permukaan API mesin sengaja kecil dan generik (JSON string)** agar topi CORE menambah metode tanpa mengubah antarmuka, dan topi APP menggambar UI dari katalog tanpa kode per metode. Walaupun v3 tidak lagi memiliki batas bahasa (semuanya Rust dalam satu proses), kontrak ini **dipertahankan sepenuhnya** karena: (a) ia memisahkan tiga alur kerja sehingga masing-masing dapat diuji sendiri (APP memakai `FakeEngineGateway` di tes; PLATFORM menguji mesin lewat kontrak yang sama dengan UI); (b) bentuk JSON-nya menjadi format proyek `.nalar`, format fixture, dan sumber JSON Schema; (c) ia menjaga independensi audit PLATFORM terhadap CORE dan APP. Ini adalah titik temu antar-alur-kerja pada satu agen.

### A.7.1 Rust (milik CORE): crate `stat-api` (rlib) di atas tipe-tipe `stat-contract`

Semua nilai tukar adalah `String` berisi JSON UTF-8 (tipe bertipe di `stat-contract` dipakai di dalam mesin; di batas `stat-api` ia diserialisasi) kecuali dinyatakan lain. Semua panic di dalam pekerjaan WAJIB ditangkap (`catch_unwind` pada batas thread pekerja dan di setiap entry point) dan diubah menjadi galat `E_INTERNAL`; profil rilis memakai `panic = "unwind"` agar hal ini mungkin. Tidak ada `unsafe` di `stat-api`.

```rust
pub fn engine_info() -> String;          // {engine_version, contract_version:"1.0", git_sha, methods_implemented:[id...], methods_planned:[id...]}
pub fn list_methods() -> String;         // katalog (A.7.4)
pub fn list_sample_datasets() -> String; // [{id,title_id,title_en,description_id,description_en,suitable_for:[method_id...]}]
pub fn new_session() -> Arc<Session>;

pub struct BridgeError { pub error_json: String }   // implements std::error::Error + Display (tanpa membocorkan `technical`)

impl Session {   // semua method mengembalikan Result<_, BridgeError>
  pub fn dataset_open(&self, path: &str, format: &str, options_json: &str) -> Result<String, BridgeError>;   // csv|tsv|xlsx|parquet|sav|zsav|dta|nalar
  pub fn load_sample_dataset(&self, sample_id: &str) -> Result<String, BridgeError>;                       // dibangkitkan deterministik dari kode (A.7.7)
  pub fn dataset_rows(&self, dataset_id: &str, offset: u64, limit: u32, cols: &[u32]) -> Result<String, BridgeError>; // paginasi berjendela (A.7.3)
  pub fn dataset_column_profile(&self, dataset_id: &str, col: u32) -> Result<String, BridgeError>;         // missing_count, n_unique, stats, sparkline_bins
  pub fn dataset_apply(&self, dataset_id: &str, op_json: &str) -> Result<String, BridgeError>;             // compute/recode/filter/split/weight/set_measure/set_value_labels/set_user_missing/edit_cell/rename/drop_column/sort/make_dummies/impute*
  pub fn dataset_undo(&self, dataset_id: &str) -> Result<String, BridgeError>;
  pub fn dataset_redo(&self, dataset_id: &str) -> Result<String, BridgeError>;
  pub fn dataset_save(&self, dataset_id: &str, path: &str, format: &str) -> Result<String, BridgeError>;   // csv|tsv|parquet|sav|zsav|dta|xlsx
  pub fn validate_request(&self, request_json: &str) -> Result<String, BridgeError>;                       // Smart Variable Type Guard (A.7.5)
  pub fn run_method(&self, request_json: &str) -> Result<Arc<Job>, BridgeError>;
  pub fn run_script(&self, language: &str, source: &str, dataset_id_or_empty: &str) -> Result<Arc<Job>, BridgeError>; // stata|spss|eviews
  pub fn model_import(&self, path: &str, format: &str) -> Result<String, BridgeError>;                     // splsm|wf1 ; model JSON atau galat informatif
  pub fn project_save(&self, path: &str, project_json: &str) -> Result<String, BridgeError>;
  pub fn project_open(&self, path: &str) -> Result<String, BridgeError>;                                   // .nalar (ZIP + Parquet + JSON model)
  pub fn export_table(&self, table_json: &str, format: &str) -> Result<String, BridgeError>;               // latex_booktabs|csv|html
}
impl Job {
  pub fn poll(&self) -> String;   // {state:"queued|running|succeeded|failed|cancelled", progress:0..100, stage:"...", result?:{...}, error?:{...}}
  pub fn cancel(&self);           // AtomicBool; berhenti kooperatif <= 1 detik pada loop berat
}
```
`poll()` dipanggil APP pada 10–20 Hz. `result` tersedia pada setiap `poll()` setelah `succeeded` sampai `Job` dilepas. Jalur berkas (`path`) selalu jalur sistem berkas biasa yang dapat dibaca proses; berkas yang datang dari lingkungan Windows (dialog berkas, seret-lepas, argumen baris perintah, "Buka dengan") dibuka langsung dari jalur sistem berkasnya dengan memperhatikan jalur panjang, Unicode, UNC, dan berkas terkunci (A.9, A.7.8).


### A.7.2 Antarmuka sisi aplikasi (milik APP: crate `app-engine-api`)

```rust
pub trait EngineGateway: Send + Sync {
    fn engine_info(&self) -> String;
    fn list_methods(&self) -> String;
    fn list_sample_datasets(&self) -> String;
    fn new_session(&self) -> Result<Box<dyn EngineSession>, EngineError>;
}
pub trait EngineSession: Send {
    fn dataset_open(&self, path: &str, format: &str, options_json: &str) -> Result<String, EngineError>;
    fn load_sample_dataset(&self, sample_id: &str) -> Result<String, EngineError>;
    fn dataset_rows(&self, dataset_id: &str, offset: u64, limit: u32, cols: &[u32]) -> Result<String, EngineError>;
    fn dataset_column_profile(&self, dataset_id: &str, col: u32) -> Result<String, EngineError>;
    fn dataset_apply(&self, dataset_id: &str, op_json: &str) -> Result<String, EngineError>;
    fn dataset_undo(&self, dataset_id: &str) -> Result<String, EngineError>;
    fn dataset_redo(&self, dataset_id: &str) -> Result<String, EngineError>;
    fn dataset_save(&self, dataset_id: &str, path: &str, format: &str) -> Result<String, EngineError>;
    fn validate_request(&self, request_json: &str) -> Result<String, EngineError>;
    fn run_method(&self, request_json: &str) -> Result<Box<dyn EngineJob>, EngineError>;
    fn run_script(&self, language: &str, source: &str, dataset_id: Option<&str>) -> Result<Box<dyn EngineJob>, EngineError>;
    fn model_import(&self, path: &str, format: &str) -> Result<String, EngineError>;
    fn project_save(&self, path: &str, project_json: &str) -> Result<String, EngineError>;
    fn project_open(&self, path: &str) -> Result<String, EngineError>;
    fn export_table(&self, table_json: &str, format: &str) -> Result<String, EngineError>;
}
pub trait EngineJob: Send { fn poll(&self) -> String; fn cancel(&self); }
pub struct EngineError { pub error_json: String }
```
**PLATFORM** (`engine-link`) menyediakan `NativeEngineGateway : EngineGateway`, memetakan 1:1 ke `stat-api`. **APP** menerima `Option<Arc<dyn EngineGateway>>` di akar komposisi (`app_shell::run`); bila `None`, aplikasi tetap berjalan dan menampilkan layar jujur "Mesin statistik belum terpasang pada build ini". Pemilihan dilakukan dengan **fitur Cargo `engine`** pada `nalar-windows` (bukan refleksi). APP memanggil semua metode sesi di thread pekerja (bukan thread render) dan **tidak pernah menampilkan `error_json` mentah** (A.7.6).


### A.7.3 Bentuk data inti
- **DatasetInfo**: `{dataset_id, name, n_rows, n_cols, revision, can_undo, can_redo, filter_active, weight_col, split_cols, columns:[{index,name,label,dtype:"f64|i64|str|bool|date|datetime",measure:"nominal|ordinal|scale",value_labels:{kode:label},user_missing:[...],n_missing}]}`
- **Rows window**: `{dataset_id, revision, offset, row_count, columns:[{index,name,values:[...],user_missing_flags:[bool]}]}`; sel hilang sistem = `null`.
- **Request**: `{contract:"1.0", method_id, dataset_id, profile:"neutral|spss|stata|eviews|smartpls", roles:{<slot_key>:[nama_kolom...]}, options:{...}, seed:<u64>, model?:{...}, spatial?:{weights:{type:"contiguity|knn|distance|matrix",...}}}`
- **Model SEM** (`request.model`): `{constructs:[{id,name,mode:"reflective|formative|composite",indicators:[col...],higher_order?:{lower:[construct_id...],approach:"repeated_indicators|two_stage"}}], paths:[{from,to}], moderations:[{moderator,path_from,path_to,approach:"two_stage|product"}], layout:{<construct_id>:{x,y}}}`
- **Result**: `{contract:"1.0", method_id, profile, seed, engine_version, options_effective, warnings:[{code,message_id,message_en}], blocks:[...], references:[{id,citation_text,doi,url,why_id,why_en,verified:bool}]}`. Blok:
  - `{type:"table", id, title, columns:[{key,label,align,format:"num|int|p|text",decimals}], rows:[[...]], notes:[...]}`
  - `{type:"chart", id, chart_kind:"event_study|qq|scree|roc|km|irf|fevd|volatility|cusum|cusumsq|ipma|residuals|margins|rdd|forecast|dendrogram|forest|funnel|map|generic", title, x_axis:{label,...}, y_axis:{label,...}, series:[{name,kind:"line|points|band|bars|step",x:[],y:[],lo:[],hi:[]}], annotations:[...]}`
  - `{type:"text", id, markdown}`
  - `{type:"model_result", id, node_stats:{<construct_id>:{r2,q2,...}}, edge_stats:{"<from>-><to>":{beta,se,t,p,ci_lo,ci_hi,f2}}, flags:{...}}`
  - Angka = JSON number (f64); NaN/Inf = `null` disertai catatan alasan. Deterministik untuk `seed` yang sama. Konsumen **mengabaikan field/blok tak dikenal** dan jatuh ke `generic`.

### A.7.4 Katalog metode (milik CORE; dikonsumsi APP & PLATFORM)
`list_methods()` → `{contract:"1.0", methods:[{id, tier:"general|econ|causal|sem|script", family, priority:"P1|P2|P3", title_id, title_en, description_id, description_en, status:"implemented|planned", profiles_supported:[...], slots:[{key,label_id,label_en,accepts:{measures:[...],dtypes:[...]},min,max,required}], options:[{key,type:"bool|int|float|enum|string",default,default_by_profile?,advanced:bool,choices?,min?,max?,label_id,label_en}], references:[...], supports_canvas:bool, verification:{level:"certified|published|reference_impl|property_only", sources:[...]}}]}`.

Field `verification` (aditif, v3) menyatakan secara jujur dengan apa sebuah metode telah dibuktikan benar (tingkat T1 sampai T4 di D.8) dan ditampilkan APP sebagai lencana di layar referensi metode. Metode `planned` tetap muncul; `run_method` untuk `planned` mengembalikan `E_METHOD_NOT_IMPLEMENTED` (jujur, bukan palsu). APP menampilkan `planned` sebagai nonaktif berlabel "Segera hadir" dan **otomatis aktif** ketika CORE mengubah status menjadi `implemented`, tanpa perubahan kode APP.

### A.7.5 `validate_request` (Smart Variable Type Guard)
`{ok:bool, issues:[{severity:"error|warning|info", slot, column, code, message_id, message_en, fix:{action_id,label_id,label_en,payload}|null}]}`. `action_id` contoh: `make_dummies`, `drop_zero_variance_column`, `change_measure`, `drop_missing_rows`, `enable_ridge`, `log_transform`, `difference_series`.

### A.7.6 Galat manusiawi
`error_json`: `{code, message_id, message_en, suggested_actions:[{action_id,label_id,label_en,payload}], details:{...}, technical:"..."}`. `technical` hanya untuk log/diagnostik; **UI tidak menampilkannya secara default** dan tidak pernah menampilkan "panicked at…" atau "SingularMatrixError". Kode baku: `E_INVALID_REQUEST`, `E_UNKNOWN_METHOD`, `E_METHOD_NOT_IMPLEMENTED`, `E_DATASET_NOT_FOUND`, `E_FILE_FORMAT_UNSUPPORTED`, `E_FILE_IO`, `E_TYPE_MISMATCH`, `E_ZERO_VARIANCE`, `E_SINGULAR_MATRIX`, `E_NOT_ENOUGH_OBS`, `E_NO_CONVERGENCE`, `E_CANCELLED`, `E_INTERNAL`. Menambah kode baru boleh (aditif); mengganti/menghapus tidak.

### A.7.7 Sample dataset bawaan (id tetap)
`sample.survey_likert_pls`, `sample.panel_econ_did`, `sample.timeseries_finance`, `sample.clinical_experiment`; tambahan aditif yang disarankan: `sample.regional_kabkota_panel` (panel kabupaten/kota sintetis bergaya BPS untuk ekonomi regional/spasial/DEA) dan `sample.meta_analysis_effects`. Dibuat CORE **sebagai kode Rust yang membangkitkan data secara deterministik** (`ChaCha20Rng`, seed tetap) saat dimuat; tidak ada berkas data biner di repo atau di biner. Ditandai jelas sebagai **data sintetis edukatif**.


### A.7.8 Kontrak layanan host Windows (milik APP: crate `app-platform-api`; diimplementasikan PLATFORM di `windows-services`)

APP tidak pernah memanggil Windows API secara langsung dan tidak mengandung `unsafe` Windows. Semua kebutuhan platform dinyatakan sebagai trait Rust berikut (nama dan bentuk dasar tetap; penambahan bersifat aditif dengan implementasi bawaan):

```rust
pub trait HostServices: Send + Sync {
    // Papan klip (format ganda: teks polos, TSV, HTML; lihat C.5 untuk interoperabilitas Excel/Word)
    fn clipboard_text(&self) -> Option<String>;
    fn set_clipboard(&self, content: ClipboardContent);            // ClipboardContent { text, tsv?, html?, rtf?, png? }
    // Dialog berkas bawaan Windows (IFileDialog)
    fn pick_open_files(&self, req: &OpenDialogRequest) -> Vec<PathBuf>;
    fn pick_save_file(&self, req: &SaveDialogRequest) -> Option<PathBuf>;
    fn pick_folder(&self, title: &str) -> Option<PathBuf>;
    // Tampilan dan sistem
    fn system_theme(&self) -> SystemTheme;                         // Light | Dark | HighContrast(colors)
    fn accent_color(&self) -> Option<Rgba>;                        // warna aksen Windows
    fn dpi_scale_for(&self, window: WindowId) -> f32;              // per monitor (PerMonitorV2)
    fn locale_tag(&self) -> String;                                // "id-ID", "en-US", ...
    fn decimal_separator(&self) -> char;                           // dari pengaturan regional (hanya tampilan; penyimpanan tetap invarian)
    fn system_backdrop(&self, window: WindowId, kind: Backdrop);   // None | Mica | Acrylic (jatuh anggun bila tak didukung)
    fn set_titlebar_dark(&self, window: WindowId, dark: bool);
    // Jalur data
    fn app_dirs(&self) -> AppDirs;                                 // config (%APPDATA%), data/cache (%LOCALAPPDATA%), documents, temp
    fn portable_mode(&self) -> bool;                               // data di samping exe bila ada penanda portabel
    // Integrasi shell
    fn take_incoming_files(&self) -> Vec<IncomingFile>;            // dari argumen baris perintah, instans kedua, atau seret-lepas shell
    fn add_recent_document(&self, path: &Path);                    // SHAddToRecentDocs
    fn reveal_in_explorer(&self, path: &Path) -> Result<(), HostError>;
    fn open_url(&self, url: &str) -> Result<(), HostError>;        // mis. DOI di peramban bawaan
    fn set_taskbar_progress(&self, window: WindowId, state: TaskbarProgress);  // Normal(0..100) | Indeterminate | Error | None
    fn notify(&self, n: ToastRequest) -> Result<(), HostError>;    // notifikasi toast (P2; membutuhkan AUMID dari installer)
    fn prevent_sleep(&self, active: bool);                         // saat komputasi panjang berjalan
    // Siklus hidup
    fn single_instance_forward(&self, args: &[String]) -> bool;    // true bila diteruskan ke instans yang sudah berjalan
    fn crash_report_dir(&self) -> PathBuf;
}
```
Implementasi uji (`FakeHostServices`) hanya boleh ada di crate `app-testkit` atau di `#[cfg(test)]`, tidak di jalur produksi.



## A.8 REGISTRI ID METODE (kontrak; 882 ID tertulis eksplisit; CORE boleh menambah, tidak boleh mengubah/menghapus)

**Pernyataan jujur tentang registri ini.** Setiap ID di bawah ini **tertulis eksplisit satu per satu** (bukan ringkasan atau perkiraan). ID adalah **nama kemampuan** yang dikontrakkan ke seluruh bagian proyek (mesin, katalog, antarmuka, verifikasi). **Sebuah ID bukan klaim bahwa metodenya sudah diimplementasikan atau benar.** Definisi matematis, opsi, nilai default, dan konvensi tiap metode ditetapkan oleh topi CORE lewat riset literatur (B.2) saat metode itu dikerjakan; status `implemented` hanya boleh diberikan setelah memenuhi Definition of Implemented di B.8. Bila riset menunjukkan sebuah ID ambigu atau salah nama, tambahkan ID pengganti secara aditif (A.10) dan tandai yang lama `deprecated` di katalog tanpa menghapusnya.

**Format dan aturan.** `<tier>.<famili>.<metode>`, huruf kecil snake_case, tepat tiga komponen, unik. Setiap baris diakhiri penanda prioritas:
- **[P1]**: wajib untuk rilis stabil pertama `v1.0.0` (A.13).
- **[P2]**: dikerjakan setelah semua P1, dirilis bertahap sebagai `v1.x` (Fase 2, E.1).
- **[P3]**: perluasan jangka panjang (Fase 3, evergreen). Metode P3 yang belum selesai tetap tampil di katalog sebagai `planned` yang jujur.

**Jumlah (dihasilkan otomatis dari daftar di bawah; harus sama persis dengan keluaran `cargo xtask registry-check`):**

| Tier | P1 | P2 | P3 | Total |
|---|---|---|---|---|
| `general` | 50 | 145 | 209 | 404 |
| `econ` | 50 | 99 | 140 | 289 |
| `causal` | 15 | 46 | 62 | 123 |
| `sem` | 25 | 20 | 15 | 60 |
| `script` | 3 | 3 | 0 | 6 |
| **Total** | **143** | **313** | **426** | **882** |

Dengan kata lain: **456 ID inti (P1+P2)** dan **426 ID perluasan (P3)**; seluruh 882 ID tertulis di bawah. Jumlah keluarga (`tier.famili`): 56.

**Cara memperluas:** menambah ID baru (aditif) boleh bila memenuhi format, tidak duplikat, dan disertai ADR `[AMEND]` ringkas serta pembaruan jumlah di atas dan di `contracts/v1/method-registry.json`; mengubah atau menghapus ID **tidak boleh**. Perluasan sangat disarankan bila riset menemukan metode penting yang belum terdaftar (misalnya metode baru dari jurnal bereputasi); beri prioritas yang sesuai.

**Cara memakai registri:** PLATFORM menurunkan `contracts/v1/method-registry.json` dari daftar ini (tugas P-042) dan `xtask registry-check` memastikan katalog mesin (`list_methods`) memuat semua ID dengan prioritas yang sama; APP tidak meng-hardcode ID, ia membaca katalog.

### Tier `general` (404 ID: P1 50, P2 145, P3 209)

```
# general.descriptives  (P1 4, P2 4, P3 1)
general.descriptives.summary [P1]
general.descriptives.explore [P1]
general.descriptives.frequencies [P1]
general.descriptives.proportion_confidence_intervals [P1]
general.descriptives.robust_location [P2]
general.descriptives.outlier_screening [P2]
general.descriptives.kernel_density [P2]
general.descriptives.weighted_statistics [P2]
general.descriptives.ratio_statistics [P3]

# general.crosstabs  (P1 2, P2 4, P3 10)
general.crosstabs.association [P1]
general.crosstabs.risk_odds_ratio [P1]
general.crosstabs.mcnemar [P2]
general.crosstabs.cochran_q [P2]
general.crosstabs.mantel_haenszel [P2]
general.crosstabs.cohens_kappa [P2]
general.crosstabs.weighted_kappa [P3]
general.crosstabs.fleiss_kappa [P3]
general.crosstabs.breslow_day [P3]
general.crosstabs.cochran_armitage_trend [P3]
general.crosstabs.linear_by_linear [P3]
general.crosstabs.fisher_freeman_halton [P3]
general.crosstabs.goodman_kruskal_lambda_tau [P3]
general.crosstabs.uncertainty_coefficient [P3]
general.crosstabs.bowker_symmetry [P3]
general.crosstabs.stuart_maxwell_homogeneity [P3]

# general.assumptions  (P1 4, P2 6, P3 9)
general.assumptions.shapiro_wilk [P1]
general.assumptions.ks_lilliefors [P1]
general.assumptions.levene [P1]
general.assumptions.bartlett [P1]
general.assumptions.anderson_darling [P2]
general.assumptions.brown_forsythe [P2]
general.assumptions.mauchly_sphericity [P2]
general.assumptions.box_m [P2]
general.assumptions.mahalanobis_outliers [P2]
general.assumptions.little_mcar [P2]
general.assumptions.cramer_von_mises [P3]
general.assumptions.shapiro_francia [P3]
general.assumptions.dagostino_pearson [P3]
general.assumptions.mardia_multivariate_normality [P3]
general.assumptions.henze_zirkler [P3]
general.assumptions.fligner_killeen [P3]
general.assumptions.grubbs_test [P3]
general.assumptions.dixon_q_test [P3]
general.assumptions.rosner_esd [P3]

# general.ttest  (P1 3, P2 6, P3 2)
general.ttest.one_sample [P1]
general.ttest.independent [P1]
general.ttest.paired [P1]
general.ttest.equivalence_tost [P2]
general.ttest.one_proportion_z [P2]
general.ttest.two_proportions_z [P2]
general.ttest.exact_binomial_test [P2]
general.ttest.variance_ratio_f [P2]
general.ttest.hotelling_t2 [P2]
general.ttest.yuen_trimmed [P3]
general.ttest.bayesian_ttest [P3]

# general.anova  (P1 4, P2 6, P3 6)
general.anova.oneway [P1]
general.anova.twoway [P1]
general.anova.ancova [P1]
general.anova.manova [P1]
general.anova.welch_oneway [P2]
general.anova.repeated_measures [P2]
general.anova.mixed_design [P2]
general.anova.nway_factorial [P2]
general.anova.planned_contrasts [P2]
general.anova.polynomial_trend_contrasts [P2]
general.anova.latin_square [P3]
general.anova.nested_anova [P3]
general.anova.randomized_block [P3]
general.anova.variance_components [P3]
general.anova.mancova [P3]
general.anova.manova_discriminant_followup [P3]

# general.posthoc  (P1 3, P2 6, P3 10)
general.posthoc.tukey [P1]
general.posthoc.bonferroni [P1]
general.posthoc.games_howell [P1]
general.posthoc.scheffe [P2]
general.posthoc.dunnett [P2]
general.posthoc.dunn [P2]
general.posthoc.holm [P2]
general.posthoc.benjamini_hochberg [P2]
general.posthoc.sidak [P2]
general.posthoc.regwq [P3]
general.posthoc.duncan [P3]
general.posthoc.student_newman_keuls [P3]
general.posthoc.hochberg [P3]
general.posthoc.benjamini_yekutieli [P3]
general.posthoc.tamhane_t2 [P3]
general.posthoc.dunnett_t3 [P3]
general.posthoc.conover_iman [P3]
general.posthoc.nemenyi [P3]
general.posthoc.steel_dwass [P3]

# general.effect_size  (P1 0, P2 5, P3 9)
general.effect_size.cohens_d [P2]
general.effect_size.hedges_g [P2]
general.effect_size.eta_squared [P2]
general.effect_size.partial_eta_squared [P2]
general.effect_size.omega_squared [P2]
general.effect_size.glass_delta [P3]
general.effect_size.cohens_f [P3]
general.effect_size.cliffs_delta [P3]
general.effect_size.rank_biserial [P3]
general.effect_size.vargha_delaney_a [P3]
general.effect_size.common_language_effect [P3]
general.effect_size.cohens_h [P3]
general.effect_size.epsilon_squared [P3]
general.effect_size.kendalls_w [P3]

# general.power  (P1 0, P2 8, P3 6)
general.power.sample_size [P2]
general.power.power_analysis [P2]
general.power.power_ttest [P2]
general.power.power_anova [P2]
general.power.power_proportions [P2]
general.power.power_correlation [P2]
general.power.power_regression [P2]
general.power.sample_size_survey [P2]
general.power.power_chisq [P3]
general.power.power_survival [P3]
general.power.power_cluster_randomized [P3]
general.power.power_did [P3]
general.power.power_sem_monte_carlo [P3]
general.power.precision_sample_size [P3]

# general.nonpar  (P1 5, P2 6, P3 9)
general.nonpar.mann_whitney [P1]
general.nonpar.wilcoxon [P1]
general.nonpar.kruskal_wallis [P1]
general.nonpar.friedman [P1]
general.nonpar.chi_square_goodness_of_fit [P1]
general.nonpar.sign_test [P2]
general.nonpar.mood_median [P2]
general.nonpar.jonckheere_terpstra [P2]
general.nonpar.runs_test [P2]
general.nonpar.ks_two_sample [P2]
general.nonpar.ks_one_sample [P2]
general.nonpar.ansari_bradley [P3]
general.nonpar.mood_scale [P3]
general.nonpar.fligner_policello [P3]
general.nonpar.brunner_munzel [P3]
general.nonpar.page_trend [P3]
general.nonpar.quade [P3]
general.nonpar.wald_wolfowitz [P3]
general.nonpar.siegel_tukey [P3]
general.nonpar.hodges_lehmann [P3]

# general.corr  (P1 4, P2 8, P3 8)
general.corr.pearson [P1]
general.corr.spearman [P1]
general.corr.kendall_tau_b [P1]
general.corr.partial [P1]
general.corr.semipartial [P2]
general.corr.polychoric [P2]
general.corr.tetrachoric [P2]
general.corr.point_biserial [P2]
general.corr.icc [P2]
general.corr.bland_altman [P2]
general.corr.correlation_matrix_tests [P2]
general.corr.compare_correlations [P2]
general.corr.kendall_tau_c [P3]
general.corr.biserial [P3]
general.corr.polyserial [P3]
general.corr.distance_correlation [P3]
general.corr.mutual_information [P3]
general.corr.hoeffding_d [P3]
general.corr.repeated_measures_corr [P3]
general.corr.lins_concordance [P3]

# general.reliability  (P1 2, P2 2, P3 7)
general.reliability.cronbach_alpha [P1]
general.reliability.mcdonald_omega [P1]
general.reliability.split_half [P2]
general.reliability.item_analysis [P2]
general.reliability.kuder_richardson_20 [P3]
general.reliability.guttman_lambda [P3]
general.reliability.omega_hierarchical [P3]
general.reliability.spearman_brown [P3]
general.reliability.krippendorff_alpha [P3]
general.reliability.gwet_ac1 [P3]
general.reliability.test_retest [P3]

# general.dimred  (P1 2, P2 4, P3 8)
general.dimred.efa [P1]
general.dimred.pca [P1]
general.dimred.cca [P2]
general.dimred.correspondence [P2]
general.dimred.mds [P2]
general.dimred.parallel_analysis [P2]
general.dimred.multiple_correspondence [P3]
general.dimred.procrustes [P3]
general.dimred.sparse_pca [P3]
general.dimred.kernel_pca [P3]
general.dimred.nmf [P3]
general.dimred.ica [P3]
general.dimred.catpca [P3]
general.dimred.variable_clustering [P3]

# general.cluster  (P1 2, P2 4, P3 9)
general.cluster.kmeans [P1]
general.cluster.hierarchical [P1]
general.cluster.gmm [P2]
general.cluster.dbscan [P2]
general.cluster.kmedoids_pam [P2]
general.cluster.silhouette_validation [P2]
general.cluster.two_step [P3]
general.cluster.fuzzy_cmeans [P3]
general.cluster.optics [P3]
general.cluster.hdbscan [P3]
general.cluster.spectral [P3]
general.cluster.gap_statistic [P3]
general.cluster.stability_bootstrap [P3]
general.cluster.kmodes [P3]
general.cluster.gower_clustering [P3]

# general.discriminant  (P1 1, P2 1, P3 2)
general.discriminant.lda [P1]
general.discriminant.qda [P2]
general.discriminant.stepwise_discriminant [P3]
general.discriminant.mahalanobis_classification [P3]

# general.irt  (P1 0, P2 3, P3 10)
general.irt.rasch [P2]
general.irt.two_pl [P2]
general.irt.graded_response [P2]
general.irt.three_pl [P3]
general.irt.partial_credit [P3]
general.irt.generalized_partial_credit [P3]
general.irt.rating_scale [P3]
general.irt.dif_mantel_haenszel [P3]
general.irt.dif_logistic [P3]
general.irt.test_information [P3]
general.irt.mokken_scaling [P3]
general.irt.nominal_response [P3]
general.irt.multidimensional [P3]

# general.lca  (P1 0, P2 1, P3 2)
general.lca.latent_class [P2]
general.lca.latent_profile [P3]
general.lca.latent_transition [P3]

# general.reg  (P1 6, P2 17, P3 21)
general.reg.ols [P1]
general.reg.logit_binary [P1]
general.reg.logit_multinomial [P1]
general.reg.ordinal [P1]
general.reg.influence_diagnostics [P1]
general.reg.multicollinearity_diagnostics [P1]
general.reg.probit [P2]
general.reg.cloglog [P2]
general.reg.robust_mm [P2]
general.reg.wls [P2]
general.reg.gls_ar1 [P2]
general.reg.beta [P2]
general.reg.stepwise [P2]
general.reg.ridge [P2]
general.reg.lasso [P2]
general.reg.elastic_net [P2]
general.reg.nonlinear_least_squares [P2]
general.reg.curve_estimation [P2]
general.reg.firth_logistic [P2]
general.reg.ordered_probit [P2]
general.reg.fractional_response [P2]
general.reg.model_comparison_ic [P2]
general.reg.cross_validation [P2]
general.reg.isotonic [P3]
general.reg.theil_sen [P3]
general.reg.huber [P3]
general.reg.least_trimmed_squares [P3]
general.reg.adaptive_lasso [P3]
general.reg.scad_mcp [P3]
general.reg.group_lasso [P3]
general.reg.best_subset [P3]
general.reg.pls_regression [P3]
general.reg.pcr [P3]
general.reg.multinomial_probit [P3]
general.reg.exact_logistic [P3]
general.reg.generalized_ordinal_logit [P3]
general.reg.partial_proportional_odds [P3]
general.reg.stereotype_logit [P3]
general.reg.zero_one_inflated_beta [P3]
general.reg.multivariate_regression [P3]
general.reg.gam_additive [P3]
general.reg.loess [P3]
general.reg.spline_regression [P3]
general.reg.box_cox [P3]

# general.glm  (P1 2, P2 7, P3 6)
general.glm.poisson [P1]
general.glm.negbin [P1]
general.glm.zip [P2]
general.glm.zinb [P2]
general.glm.hurdle [P2]
general.glm.gamma [P2]
general.glm.quasi [P2]
general.glm.modified_poisson_robust [P2]
general.glm.dispersion_tests [P2]
general.glm.inverse_gaussian [P3]
general.glm.tweedie [P3]
general.glm.truncated_poisson [P3]
general.glm.truncated_negbin [P3]
general.glm.log_binomial [P3]
general.glm.vuong_test [P3]

# general.mixed  (P1 1, P2 4, P3 3)
general.mixed.lmm [P1]
general.mixed.glmm [P2]
general.mixed.gee [P2]
general.mixed.three_level_hlm [P2]
general.mixed.icc_multilevel [P2]
general.mixed.growth_curve [P3]
general.mixed.cross_classified [P3]
general.mixed.ordinal_mixed [P3]

# general.survival  (P1 2, P2 9, P3 12)
general.survival.kaplan_meier [P1]
general.survival.cox [P1]
general.survival.log_rank [P2]
general.survival.cox_time_varying [P2]
general.survival.aft_weibull [P2]
general.survival.fine_gray [P2]
general.survival.competing_risks_cif [P2]
general.survival.cox_stratified [P2]
general.survival.proportional_hazards_tests [P2]
general.survival.life_table_actuarial [P2]
general.survival.nelson_aalen [P2]
general.survival.aft_lognormal [P3]
general.survival.aft_loglogistic [P3]
general.survival.aft_exponential [P3]
general.survival.cox_frailty [P3]
general.survival.restricted_mean_survival_time [P3]
general.survival.landmark_analysis [P3]
general.survival.gehan_tarone_ware [P3]
general.survival.peto_peto [P3]
general.survival.flexible_parametric [P3]
general.survival.recurrent_events [P3]
general.survival.cure_models [P3]
general.survival.interval_censoring [P3]

# general.diag  (P1 2, P2 5, P3 5)
general.diag.roc_auc [P1]
general.diag.confusion_metrics [P1]
general.diag.calibration [P2]
general.diag.hosmer_lemeshow [P2]
general.diag.precision_recall [P2]
general.diag.youden_cutoff [P2]
general.diag.sensitivity_specificity_ci [P2]
general.diag.decision_curve [P3]
general.diag.delong_auc_comparison [P3]
general.diag.net_reclassification [P3]
general.diag.likelihood_ratios [P3]
general.diag.brier_score [P3]

# general.missing  (P1 1, P2 3, P3 4)
general.missing.pattern_analysis [P1]
general.missing.mice [P2]
general.missing.em [P2]
general.missing.rubin_pooling [P2]
general.missing.knn_imputation [P3]
general.missing.hot_deck [P3]
general.missing.regression_imputation [P3]
general.missing.pattern_mixture_sensitivity [P3]

# general.meta  (P1 0, P2 6, P3 12)
general.meta.random_effects [P2]
general.meta.meta_regression [P2]
general.meta.publication_bias [P2]
general.meta.fixed_effect [P2]
general.meta.heterogeneity [P2]
general.meta.egger_test [P2]
general.meta.trim_and_fill [P3]
general.meta.begg_test [P3]
general.meta.p_curve [P3]
general.meta.pet_peese [P3]
general.meta.selection_models [P3]
general.meta.cumulative [P3]
general.meta.leave_one_out [P3]
general.meta.network_meta [P3]
general.meta.bivariate_diagnostic [P3]
general.meta.three_level [P3]
general.meta.proportions_meta [P3]
general.meta.correlations_meta [P3]

# general.resampling  (P1 0, P2 3, P3 6)
general.resampling.bootstrap_ci [P2]
general.resampling.permutation_test [P2]
general.resampling.cross_validation_kfold [P2]
general.resampling.jackknife [P3]
general.resampling.wild_bootstrap [P3]
general.resampling.block_bootstrap [P3]
general.resampling.bootstrap_hypothesis [P3]
general.resampling.monte_carlo_simulation [P3]
general.resampling.randomization_paired [P3]

# general.mediation  (P1 0, P2 5, P3 2)
general.mediation.process_models [P2]
general.mediation.simple_mediation [P2]
general.mediation.parallel_serial_mediation [P2]
general.mediation.moderated_mediation [P2]
general.mediation.simple_slopes [P2]
general.mediation.johnson_neyman [P3]
general.mediation.sobel_test [P3]

# general.survey  (P1 0, P2 9, P3 3)
general.survey.design_declaration [P2]
general.survey.weighted_means_totals [P2]
general.survey.weighted_proportions [P2]
general.survey.rao_scott_crosstabs [P2]
general.survey.weighted_ols [P2]
general.survey.weighted_logit [P2]
general.survey.domain_estimation [P2]
general.survey.taylor_linearization [P2]
general.survey.design_effect [P2]
general.survey.replicate_weights [P3]
general.survey.post_stratification_raking [P3]
general.survey.weight_construction [P3]

# general.loglinear  (P1 0, P2 2, P3 2)
general.loglinear.hierarchical [P2]
general.loglinear.poisson_loglinear [P2]
general.loglinear.logit_loglinear [P3]
general.loglinear.backward_selection [P3]

# general.bayes  (P1 0, P2 0, P3 8)
general.bayes.ttest_bayes_factor [P3]
general.bayes.linear_regression [P3]
general.bayes.logistic_regression [P3]
general.bayes.hierarchical_model [P3]
general.bayes.credible_intervals [P3]
general.bayes.anova [P3]
general.bayes.mcmc_diagnostics [P3]
general.bayes.proportion [P3]

# general.ml  (P1 0, P2 0, P3 13)
general.ml.random_forest [P3]
general.ml.gradient_boosting [P3]
general.ml.knn [P3]
general.ml.decision_tree_cart [P3]
general.ml.chaid_tree [P3]
general.ml.svm [P3]
general.ml.naive_bayes [P3]
general.ml.mlp [P3]
general.ml.permutation_importance [P3]
general.ml.partial_dependence [P3]
general.ml.shap_tree [P3]
general.ml.cv_model_selection [P3]
general.ml.isolation_forest [P3]

# general.doe  (P1 0, P2 0, P3 3)
general.doe.fractional_factorial [P3]
general.doe.response_surface [P3]
general.doe.optimal_design [P3]

# general.sampling  (P1 0, P2 1, P3 1)
general.sampling.simple_systematic_stratified [P2]
general.sampling.randomization_lists [P3]
```

### Tier `econ` (289 ID: P1 50, P2 99, P3 140)

```
# econ.ts  (P1 21, P2 29, P3 51)
econ.ts.unitroot_adf [P1]
econ.ts.unitroot_pp [P1]
econ.ts.unitroot_kpss [P1]
econ.ts.unitroot_zivot_andrews [P1]
econ.ts.filter_hp [P1]
econ.ts.stl [P1]
econ.ts.lag_selection [P1]
econ.ts.arima [P1]
econ.ts.sarimax [P1]
econ.ts.ardl_bounds [P1]
econ.ts.coint_engle_granger [P1]
econ.ts.coint_johansen [P1]
econ.ts.var [P1]
econ.ts.svar [P1]
econ.ts.vecm [P1]
econ.ts.granger [P1]
econ.ts.garch [P1]
econ.ts.egarch [P1]
econ.ts.gjr_garch [P1]
econ.ts.forecast_eval [P1]
econ.ts.acf_pacf [P1]
econ.ts.unitroot_dfgls [P2]
econ.ts.unitroot_lee_strazicich [P2]
econ.ts.filter_hamilton [P2]
econ.ts.filter_baxter_king [P2]
econ.ts.filter_christiano_fitzgerald [P2]
econ.ts.ets [P2]
econ.ts.holt_winters [P2]
econ.ts.structural_kalman [P2]
econ.ts.nardl [P2]
econ.ts.coint_gregory_hansen [P2]
econ.ts.bvar_minnesota [P2]
econ.ts.toda_yamamoto [P2]
econ.ts.local_projections [P2]
econ.ts.garch_m [P2]
econ.ts.dcc_garch [P2]
econ.ts.markov_switching [P2]
econ.ts.threshold_setar [P2]
econ.ts.diebold_mariano [P2]
econ.ts.auto_arima [P2]
econ.ts.ecm_single_equation [P2]
econ.ts.coint_fmols [P2]
econ.ts.coint_dols [P2]
econ.ts.coint_ccr [P2]
econ.ts.decomposition_classical [P2]
econ.ts.moving_average_smoothing [P2]
econ.ts.rolling_origin_cv [P2]
econ.ts.cross_correlation_function [P2]
econ.ts.mann_kendall_trend [P2]
econ.ts.sen_slope [P2]
econ.ts.unitroot_ers_point_optimal [P3]
econ.ts.unitroot_ng_perron [P3]
econ.ts.unitroot_hegy_seasonal [P3]
econ.ts.unitroot_clemente_montanes_reyes [P3]
econ.ts.unitroot_variance_ratio [P3]
econ.ts.unitroot_kss_nonlinear [P3]
econ.ts.filter_kalman_trend_cycle [P3]
econ.ts.seasonal_adjustment_x11_like [P3]
econ.ts.arfima [P3]
econ.ts.tbats [P3]
econ.ts.theta_method [P3]
econ.ts.croston_intermittent [P3]
econ.ts.intervention_analysis [P3]
econ.ts.transfer_function [P3]
econ.ts.coint_phillips_ouliaris [P3]
econ.ts.coint_boswijk [P3]
econ.ts.coint_threshold_enders_siklos [P3]
econ.ts.coint_johansen_breaks [P3]
econ.ts.var_historical_decomposition [P3]
econ.ts.svar_long_run_bq [P3]
econ.ts.svar_sign_restrictions [P3]
econ.ts.svar_proxy_iv [P3]
econ.ts.favar [P3]
econ.ts.tvp_var [P3]
econ.ts.threshold_var [P3]
econ.ts.granger_frequency_domain [P3]
econ.ts.igarch [P3]
econ.ts.aparch [P3]
econ.ts.figarch [P3]
econ.ts.component_garch [P3]
econ.ts.realized_volatility [P3]
econ.ts.stochastic_volatility [P3]
econ.ts.bekk_garch [P3]
econ.ts.ccc_garch [P3]
econ.ts.star_smooth_transition [P3]
econ.ts.msvar [P3]
econ.ts.garch_midas [P3]
econ.ts.forecast_encompassing [P3]
econ.ts.giacomini_white [P3]
econ.ts.model_confidence_set [P3]
econ.ts.forecast_combination [P3]
econ.ts.density_forecast_pit [P3]
econ.ts.forecast_intervals_bootstrap [P3]
econ.ts.spectral_periodogram [P3]
econ.ts.wavelet_decomposition [P3]
econ.ts.change_point_pelt [P3]
econ.ts.boosted_hp [P3]
econ.ts.dynamic_factor_model [P3]
econ.ts.midas_regression [P3]
econ.ts.mixed_frequency_var [P3]
econ.ts.nowcasting_dfm [P3]

# econ.diag  (P1 11, P2 5, P3 10)
econ.diag.breusch_godfrey [P1]
econ.diag.arch_lm [P1]
econ.diag.jarque_bera [P1]
econ.diag.chow [P1]
econ.diag.quandt_andrews [P1]
econ.diag.bai_perron [P1]
econ.diag.cusum [P1]
econ.diag.cusumsq [P1]
econ.diag.breusch_pagan [P1]
econ.diag.durbin_watson [P1]
econ.diag.ljung_box [P1]
econ.diag.ramsey_reset [P2]
econ.diag.white_heteroskedasticity [P2]
econ.diag.goldfeld_quandt [P2]
econ.diag.recursive_residuals [P2]
econ.diag.omitted_variables_lm [P2]
econ.diag.glejser [P3]
econ.diag.harvey [P3]
econ.diag.box_pierce [P3]
econ.diag.rolling_regression_stability [P3]
econ.diag.hansen_instability [P3]
econ.diag.redundant_variables_lm [P3]
econ.diag.chow_forecast [P3]
econ.diag.doornik_hansen_normality [P3]
econ.diag.koenker_heteroskedasticity [P3]
econ.diag.andrews_ploberger [P3]

# econ.panel  (P1 9, P2 23, P3 12)
econ.panel.pooled_ols [P1]
econ.panel.fixed_effects [P1]
econ.panel.random_effects [P1]
econ.panel.first_difference [P1]
econ.panel.specification_tests [P1]
econ.panel.hdfe [P1]
econ.panel.iv_2sls [P1]
econ.panel.gmm_ab_diff [P1]
econ.panel.gmm_ab_sys [P1]
econ.panel.between [P2]
econ.panel.hausman_taylor [P2]
econ.panel.fgls_ar1 [P2]
econ.panel.driscoll_kraay [P2]
econ.panel.ppml [P2]
econ.panel.unitroot_llc [P2]
econ.panel.unitroot_ips [P2]
econ.panel.unitroot_fisher [P2]
econ.panel.unitroot_cips [P2]
econ.panel.coint_pedroni [P2]
econ.panel.coint_kao [P2]
econ.panel.coint_westerlund [P2]
econ.panel.pmg_mg [P2]
econ.panel.ccemg [P2]
econ.panel.dumitrescu_hurlin [P2]
econ.panel.pcse [P2]
econ.panel.gls_cross_section_weights [P2]
econ.panel.poisson_fe_re [P2]
econ.panel.logit_fe_re [P2]
econ.panel.probit_re [P2]
econ.panel.cd_test_pesaran [P2]
econ.panel.wooldridge_serial_correlation [P2]
econ.panel.modified_wald_groupwise [P2]
econ.panel.tobit_re [P3]
econ.panel.negbin_panel [P3]
econ.panel.ordered_logit_panel [P3]
econ.panel.quantile_panel [P3]
econ.panel.threshold_hansen [P3]
econ.panel.panel_var [P3]
econ.panel.coint_fmols_dols [P3]
econ.panel.unitroot_hadri [P3]
econ.panel.unitroot_breitung [P3]
econ.panel.slope_homogeneity_pesaran_yamagata [P3]
econ.panel.mundlak_cre [P3]
econ.panel.wild_cluster_bootstrap [P3]

# econ.micro  (P1 4, P2 9, P3 26)
econ.micro.margins [P1]
econ.micro.tobit [P1]
econ.micro.heckman_two_step [P1]
econ.micro.quantile_regression [P1]
econ.micro.conditional_logit [P2]
econ.micro.ivprobit [P2]
econ.micro.oaxaca_blinder [P2]
econ.micro.sfa [P2]
econ.micro.dea [P2]
econ.micro.heckman_mle [P2]
econ.micro.truncated_regression [P2]
econ.micro.two_part_model [P2]
econ.micro.bivariate_probit [P2]
econ.micro.heckprobit [P3]
econ.micro.censored_quantile [P3]
econ.micro.double_hurdle [P3]
econ.micro.selection_ordered_logit [P3]
econ.micro.mixed_logit [P3]
econ.micro.nested_logit [P3]
econ.micro.rank_ordered_logit [P3]
econ.micro.endogenous_switching [P3]
econ.micro.etregress [P3]
econ.micro.interval_regression [P3]
econ.micro.heteroskedastic_tobit [P3]
econ.micro.rif_unconditional_quantile [P3]
econ.micro.distribution_regression [P3]
econ.micro.dfl_decomposition [P3]
econ.micro.machado_mata [P3]
econ.micro.aids_demand [P3]
econ.micro.production_function_olley_pakes [P3]
econ.micro.true_fe_sfa [P3]
econ.micro.meta_frontier [P3]
econ.micro.dea_super_efficiency [P3]
econ.micro.dea_malmquist [P3]
econ.micro.dea_bootstrap [P3]
econ.micro.dea_window [P3]
econ.micro.dea_sbm [P3]
econ.micro.fdh [P3]
econ.micro.tfp_growth_accounting [P3]

# econ.post  (P1 5, P2 5, P3 2)
econ.post.wald_test [P1]
econ.post.lincom [P1]
econ.post.nlcom [P1]
econ.post.likelihood_ratio_test [P1]
econ.post.information_criteria [P1]
econ.post.margins_contrasts [P2]
econ.post.predictive_margins [P2]
econ.post.hausman_generic [P2]
econ.post.multiple_testing_adjustment [P2]
econ.post.wild_bootstrap_inference [P2]
econ.post.score_lm_test [P3]
econ.post.delta_method_bootstrap [P3]

# econ.iv  (P1 0, P2 7, P3 7)
econ.iv.liml [P2]
econ.iv.gmm_two_step [P2]
econ.iv.weak_instrument_diagnostics [P2]
econ.iv.overidentification_tests [P2]
econ.iv.endogeneity_test [P2]
econ.iv.sur [P2]
econ.iv.system_2sls [P2]
econ.iv.fuller_k [P3]
econ.iv.gmm_iterated [P3]
econ.iv.gmm_cue [P3]
econ.iv.jive [P3]
econ.iv.control_function [P3]
econ.iv.nonlinear_gmm [P3]
econ.iv.three_stage_ls [P3]

# econ.spatial  (P1 0, P2 9, P3 13)
econ.spatial.weights_builder [P2]
econ.spatial.moran_i [P2]
econ.spatial.lisa [P2]
econ.spatial.sar [P2]
econ.spatial.sem_error [P2]
econ.spatial.sdm [P2]
econ.spatial.spatial_panel [P2]
econ.spatial.spatial_impacts [P2]
econ.spatial.spatial_lm_diagnostics [P2]
econ.spatial.gearys_c [P3]
econ.spatial.getis_ord [P3]
econ.spatial.sac_sarar [P3]
econ.spatial.sdem [P3]
econ.spatial.slx [P3]
econ.spatial.spatial_gmm [P3]
econ.spatial.spatial_hac_conley [P3]
econ.spatial.spatial_probit [P3]
econ.spatial.gwr [P3]
econ.spatial.eigenvector_filtering [P3]
econ.spatial.semivariogram [P3]
econ.spatial.spatial_kde [P3]
econ.spatial.spatial_scan [P3]

# econ.regional  (P1 0, P2 12, P3 15)
econ.regional.location_quotient [P2]
econ.regional.klassen_typology [P2]
econ.regional.williamson_index [P2]
econ.regional.gini_theil_atkinson [P2]
econ.regional.shift_share [P2]
econ.regional.convergence_sigma_beta [P2]
econ.regional.inequality_decomposition [P2]
econ.regional.lorenz_curve [P2]
econ.regional.fgt_poverty [P2]
econ.regional.hdi_composite [P2]
econ.regional.pca_composite [P2]
econ.regional.herfindahl_hirschman [P2]
econ.regional.sen_poverty [P3]
econ.regional.entropy_weighting [P3]
econ.regional.critic_weighting [P3]
econ.regional.topsis [P3]
econ.regional.ahp [P3]
econ.regional.input_output_multipliers [P3]
econ.regional.employment_multiplier [P3]
econ.regional.krugman_specialization [P3]
econ.regional.osgood_typology [P3]
econ.regional.mrw_growth_regression [P3]
econ.regional.spatial_beta_convergence [P3]
econ.regional.dynamic_shift_share [P3]
econ.regional.dynamic_location_quotient [P3]
econ.regional.basic_nonbasic [P3]
econ.regional.fiscal_decentralization [P3]

# econ.finance  (P1 0, P2 0, P3 4)
econ.finance.event_study_market_model [P3]
econ.finance.capm_fama_french [P3]
econ.finance.portfolio_var_cvar [P3]
econ.finance.fama_macbeth [P3]
```

### Tier `causal` (123 ID: P1 15, P2 46, P3 62)

```
# causal.did  (P1 8, P2 11, P3 6)
causal.did.callaway_santanna [P1]
causal.did.sun_abraham [P1]
causal.did.imputation_borusyak [P1]
causal.did.lp_did [P1]
causal.did.honest_did [P1]
causal.did.event_study [P1]
causal.did.twfe_classic [P1]
causal.did.parallel_trends_pretest [P1]
causal.did.continuous_cgs [P2]
causal.did.dechaisemartin_dhaultfoeuille [P2]
causal.did.etwfe_wooldridge [P2]
causal.did.gardner_did2s [P2]
causal.did.bacon_decomposition [P2]
causal.did.triple_diff [P2]
causal.did.stacked_did [P2]
causal.did.dr_did_santanna_zhao [P2]
causal.did.repeated_cross_section [P2]
causal.did.event_study_aggregation [P2]
causal.did.roth_pretest_power [P2]
causal.did.changes_in_changes [P3]
causal.did.dose_response [P3]
causal.did.spillover_did [P3]
causal.did.wild_cluster_did [P3]
causal.did.randomization_inference_did [P3]
causal.did.did_multiplegt_dyn [P3]

# causal.sdid  (P1 1, P2 0, P3 0)
causal.sdid.synthetic_did [P1]

# causal.synth  (P1 0, P2 4, P3 6)
causal.synth.synthetic_control [P2]
causal.synth.augmented_synth [P2]
causal.synth.conformal_synth [P2]
causal.synth.placebo_inference [P2]
causal.synth.gsynth [P3]
causal.synth.matrix_completion [P3]
causal.synth.penalized_synth [P3]
causal.synth.multiple_units [P3]
causal.synth.bayesian_synth [P3]
causal.synth.interactive_fixed_effects [P3]

# causal.matching  (P1 3, P2 9, P3 8)
causal.matching.psm [P1]
causal.matching.aipw [P1]
causal.matching.balance_diagnostics [P1]
causal.matching.ipw [P2]
causal.matching.cem [P2]
causal.matching.entropy_balancing [P2]
causal.matching.overlap_diagnostics [P2]
causal.matching.nearest_neighbor [P2]
causal.matching.mahalanobis_matching [P2]
causal.matching.stratification [P2]
causal.matching.regression_adjustment [P2]
causal.matching.abadie_imbens_se [P2]
causal.matching.kernel_matching [P3]
causal.matching.full_matching [P3]
causal.matching.optimal_matching [P3]
causal.matching.genetic_matching [P3]
causal.matching.cbps [P3]
causal.matching.tmle [P3]
causal.matching.generalized_ps [P3]
causal.matching.marginal_structural [P3]

# causal.rdd  (P1 2, P2 4, P3 7)
causal.rdd.sharp [P1]
causal.rdd.fuzzy [P1]
causal.rdd.density_test [P2]
causal.rdd.kink [P2]
causal.rdd.covariate_balance [P2]
causal.rdd.placebo_cutoffs [P2]
causal.rdd.donut_hole [P3]
causal.rdd.geographic_rdd [P3]
causal.rdd.multi_cutoff [P3]
causal.rdd.local_randomization [P3]
causal.rdd.heterogeneity [P3]
causal.rdd.extrapolation [P3]
causal.rdd.discrete_running [P3]

# causal.iv  (P1 0, P2 4, P3 6)
causal.iv.late [P2]
causal.iv.anderson_rubin [P2]
causal.iv.shift_share_iv [P2]
causal.iv.effective_f [P2]
causal.iv.compliers_analysis [P3]
causal.iv.judge_design [P3]
causal.iv.marginal_treatment_effects [P3]
causal.iv.iv_quantile [P3]
causal.iv.plausibly_exogenous [P3]
causal.iv.lasso_iv [P3]

# causal.dml  (P1 0, P2 4, P3 9)
causal.dml.dml [P2]
causal.dml.plr [P2]
causal.dml.causal_forest [P2]
causal.dml.double_lasso [P2]
causal.dml.irm [P3]
causal.dml.pliv [P3]
causal.dml.iivm [P3]
causal.dml.dml_did [P3]
causal.dml.meta_learners [P3]
causal.dml.bart_causal [P3]
causal.dml.gates_clan [P3]
causal.dml.policy_learning [P3]
causal.dml.blp_cate [P3]

# causal.sensitivity  (P1 0, P2 5, P3 5)
causal.sensitivity.oster [P2]
causal.sensitivity.e_value [P2]
causal.sensitivity.cinelli_hazlett [P2]
causal.sensitivity.rosenbaum_bounds [P2]
causal.sensitivity.placebo_falsification [P2]
causal.sensitivity.lee_bounds [P3]
causal.sensitivity.manski_bounds [P3]
causal.sensitivity.negative_controls [P3]
causal.sensitivity.altonji_stability [P3]
causal.sensitivity.leave_one_out [P3]

# causal.mediation  (P1 0, P2 0, P3 3)
causal.mediation.imai_causal [P3]
causal.mediation.sequential_g [P3]
causal.mediation.interventional_effects [P3]

# causal.experiment  (P1 1, P2 4, P3 7)
causal.experiment.difference_in_means [P1]
causal.experiment.lin_regression_adjusted [P2]
causal.experiment.randomization_inference [P2]
causal.experiment.cluster_randomized [P2]
causal.experiment.noncompliance_itt_cace [P2]
causal.experiment.blocked_design [P3]
causal.experiment.subgroup_effects [P3]
causal.experiment.multiple_outcomes_fdr [P3]
causal.experiment.attrition_bounds [P3]
causal.experiment.stepped_wedge [P3]
causal.experiment.factorial [P3]
causal.experiment.survey_experiment [P3]

# causal.ts  (P1 0, P2 1, P3 2)
causal.ts.interrupted_time_series [P2]
causal.ts.causal_impact_bsts [P3]
causal.ts.controlled_its [P3]

# causal.policy  (P1 0, P2 0, P3 3)
causal.policy.cost_effectiveness_icer [P3]
causal.policy.social_return_on_investment [P3]
causal.policy.benefit_cost_npv [P3]
```

### Tier `sem` (60 ID: P1 25, P2 20, P3 15)

```
# sem.pls  (P1 15, P2 8, P3 3)
sem.pls.pls_sem [P1]
sem.pls.plsc [P1]
sem.pls.bootstrap [P1]
sem.pls.mediation [P1]
sem.pls.moderation [P1]
sem.pls.quadratic [P1]
sem.pls.higher_order [P1]
sem.pls.mga [P1]
sem.pls.micom [P1]
sem.pls.fimix [P1]
sem.pls.copula_endogeneity [P1]
sem.pls.plspredict [P1]
sem.pls.cvpat [P1]
sem.pls.ipma [P1]
sem.pls.nca [P1]
sem.pls.pls_pos [P2]
sem.pls.cta_pls [P2]
sem.pls.model_comparison_bic [P2]
sem.pls.cipma [P2]
sem.pls.confirmatory_composite_analysis [P2]
sem.pls.sample_size_inverse_sqrt [P2]
sem.pls.redundancy_analysis [P2]
sem.pls.common_method_bias [P2]
sem.pls.gsca [P3]
sem.pls.ordinal_pls [P3]
sem.pls.pls_logistic [P3]

# sem.eval  (P1 7, P2 2, P3 2)
sem.eval.htmt [P1]
sem.eval.fornell_larcker [P1]
sem.eval.blindfolding_q2 [P1]
sem.eval.cross_loadings [P1]
sem.eval.composite_reliability [P1]
sem.eval.ave [P1]
sem.eval.f_squared [P1]
sem.eval.srmr_nfi_fit [P2]
sem.eval.d_uls_d_g_fit [P2]
sem.eval.rms_theta [P3]
sem.eval.standardized_residuals [P3]

# sem.cb  (P1 3, P2 10, P3 10)
sem.cb.cbsem_ml [P1]
sem.cb.cbsem_mlm [P1]
sem.cb.fit_indices_report [P1]
sem.cb.cfa [P2]
sem.cb.cbsem_wlsmv [P2]
sem.cb.mg_cfa_invariance [P2]
sem.cb.path_analysis [P2]
sem.cb.latent_growth [P2]
sem.cb.second_order_cfa [P2]
sem.cb.mediation_bootstrap [P2]
sem.cb.fiml_missing [P2]
sem.cb.robust_ml_mlr [P2]
sem.cb.modification_indices [P2]
sem.cb.bifactor_cfa [P3]
sem.cb.esem [P3]
sem.cb.mimic [P3]
sem.cb.latent_interaction [P3]
sem.cb.bayesian_sem [P3]
sem.cb.multilevel_sem [P3]
sem.cb.partial_invariance [P3]
sem.cb.riclpm [P3]
sem.cb.growth_mixture [P3]
sem.cb.network_psychometrics [P3]
```

### Tier `script` (6 ID: P1 3, P2 3, P3 0)

```
# script.run  (P1 3, P2 3, P3 0)
script.run.stata [P1]
script.run.spss [P1]
script.run.eviews [P1]
script.run.native [P2]
script.run.syntax_check [P2]
script.run.history_replay [P2]
```

Tambahan ID baru sesudah ini hanya aditif (A.10).


## A.9 Standar teknis & etika bersama

- **Target platform.** Sistem operasi: **Windows 11** (build 22000 ke atas) sebagai sasaran resmi; manifes aplikasi menyatakan dukungan Windows 10/11 hanya bila diuji (ADR), tetapi tidak ada janji untuk Windows 10. Arsitektur: `x86_64-pc-windows-msvc` (utama) dan `aarch64-pc-windows-msvc` (sekunder, dibangun dan diuji di runner `windows-11-arm`). Toolchain Rust **stabil terbaru yang terverifikasi** dipasang lewat `rust-toolchain.toml`; versi pastinya dan kebutuhan komponen (mis. `rustfmt`, `clippy`) diverifikasi di P-001/C-001 dari sumber resmi, bukan dari ingatan. Linker dan pustaka C runtime berasal dari **Visual Studio Build Tools yang sudah terpasang pada runner**; keduanya adalah **perkakas toolchain**, bukan kode proyek (A.14.4).
- **Lisensi**: seluruh dependensi di biner permisif (MIT, Apache-2.0, BSD-2/3, MPL-2.0, BSL-1.0, Zlib, ISC, Unicode-3.0, OFL untuk font). **Dilarang** menautkan pustaka GPL/AGPL/LGPL, `libR`, Python, GNU PSPP, SMILE, kerangka UI berlisensi ganda GPL/komersial (mis. Slint) atau lisensi royalti-bersyarat, ke biner. Perangkat lunak berlisensi non-permisif hanya boleh dipakai sebagai alat bantu pengembangan di luar biner dan **tidak boleh** menghasilkan kode yang disalin ke repo. **Clean-room**: algoritma ditulis dari makalah, buku, dokumentasi terbuka, dan angka keluaran yang dipublikasikan. **Kode sumber paket R/Stata/EViews/SPSS (GPL/proprietari) tidak boleh dibaca-lalu-ditulis-ulang atau disalin**; dokumentasi, vignette, makalah, dan angka keluaran yang tercetak boleh. **Kode sumber aplikasi statistik sumber-terbuka berlisensi AGPL/GPL (mis. JASP, jamovi) hanya boleh dipelajari untuk pola pengalaman pengguna, tidak pernah disalin.** Dilarang mendekompilasi atau menyalin aset berhak cipta IBM SPSS, EViews, Stata, SmartPLS. Lisensi proyek: **Apache-2.0** (keputusan PLATFORM, ADR PLATFORM-0002) kecuali sudah ada lisensi di repo.
- **Anti-halusinasi (diperketat karena saya menulis tanpa kompilator lokal)**: sebelum memakai versi crate, API kerangka UI, fungsi pengikat Windows API, fitur Cargo, kunci metadata, atau nama/versi GitHub Action, **periksa sumber nyata** (crates.io/docs.rs/registry/dokumentasi resmi Microsoft/`gh api`). Jangan menebak versi atau nama fungsi. Bila tak bisa diperiksa, catat "tidak terverifikasi" di ADR dan buktikan lewat PR kecil/`dev-*` sebelum bergantung padanya. Jangan mengarang sitasi, DOI, nomor halaman, atau hasil tes. Klaim tentang perilaku Windows (mis. "Mica berfungsi dengan swapchain ini") **harus dibuktikan di CI**, bukan diasumsikan.
- **Zero Stub / Zero Mock / Zero Dead UI** di kode produksi: dilarang hasil palsu *hardcoded*, `todo!()`, `unimplemented!()`, tombol/menu tanpa aksi. Pengecualian sah hanya: (a) metode `planned` yang jujur di katalog; (b) *test double* di `app-testkit` atau `#[cfg(test)]`/`tests/`.
- **Determinisme**: bootstrap/permutasi/cross-fitting memakai `ChaCha20Rng` dengan seed dari `request.seed`; hasil identik lintas mesin (x64 vs ARM64) untuk seed sama, dalam toleransi yang dibenarkan untuk operasi titik-mengambang (didokumentasikan; urutan reduksi paralel dibuat deterministik).
- **Bahasa manusia**: UI dan dokumen untuk pengguna/pemilik (README, STATUS, LEDGER, JOURNAL, blockers) dalam **Bahasa Indonesia**, dengan padanan Inggris untuk UI (tabel pesan Rust `id`/`en`, C.2). Dokumen teknis (ADR, `docs/literature`, `docs/design`, komentar dokumentasi kode, pesan commit/PR, identifier) dalam **bahasa Inggris**.
- **Atribusi referensi desain/lisensi**: bila menyerap pola dari repo/situs referensi, catat sumber dan lisensinya; jangan menyalin kode berlisensi tak kompatibel.
- **Penyimpanan dan jalur Windows**: dukung jalur panjang (>260 karakter), nama berkas Unicode, jalur UNC, folder yang disinkronkan OneDrive (berkas "online-only" dapat memicu pengunduhan; tangani galat dan batas waktu dengan pesan jelas), dan berkas yang sedang dikunci aplikasi lain (mis. CSV/XLSX terbuka di Excel: buka dengan mode berbagi baca bila bisa, kalau tidak galat `E_FILE_IO` dengan saran aksi manusiawi). Data pengguna (proyek, draf, preferensi) disimpan di `%APPDATA%\Nalar` (konfigurasi) dan `%LOCALAPPDATA%\Nalar` (cache, autosave, laporan kerusakan); mode portabel menyimpan semuanya di samping `Nalar.exe`.

## A.10 Amandemen kontrak

Kontrak A.7–A.8 dibekukan sebagai **v1**; perubahan hanya **aditif** (field opsional, ID metode, kode galat, metode pada trait `HostServices` dengan implementasi bawaan). Walaupun satu agen yang menulis kedua sisi kontrak, kekakuan ini dipertahankan supaya setiap topi dapat diuji sendiri terhadap kontrak dan diganti tanpa efek domino. Usulan perubahan: ADR bertanda `[AMEND]` di `docs/adr/` (prefix topi pengusul) + Issue berlabel `contract`, lalu diterapkan sebagai tugas serial: topi CORE (produsen) lebih dulu, baru konsumen (APP, PLATFORM). Konsumen **mengabaikan field tak dikenal**; produsen **tidak menghapus/mengubah makna** field yang ada. Perubahan breaking tidak diterapkan; cari jalan aditif. **Aturan A.14 hanya dapat diubah oleh pemilik manusia melalui revisi prompt ini; agen tidak pernah mengamandemennya sendiri.**

## A.11 Penyesuaian konteks lingkungan

- Agen bekerja **GitHub-native** (A.3.3): tidak ada mesin lokal yang dapat diandalkan. "Audit lingkungan" berarti audit **kapabilitas GitHub**: Actions, runner Windows/ARM yang tersedia, izin `gh`, secret, aturan proteksi branch, visibilitas repo, dan kuota.
- Pemilik adalah mahasiswa Administrasi Publik berbahasa Indonesia dan Inggris; ia bukan pengkode. Semua dokumentasi untuk manusia harus jelas, dan pekerjaan harus berjalan tanpa campur tangannya. Pemilik memakai laptop Windows 11 kelas masuk (perangkat acuan: Intel Core i3-N305, RAM 8 GB, GPU terintegrasi, tanpa GPU diskret) untuk menjalankan hasil rilis, sehingga **perangkat acuan kinerja adalah mesin sederhana seperti itu, bukan workstation**: jalur penggambar yang hemat daya, memori yang hemat, dan waktu respons yang baik tanpa GPU kuat adalah syarat, bukan bonus; karena itu pengalaman **memasang dan menjalankan** (SmartScreen, penjelasan instalasi, mode portabel) diperlakukan sebagai fitur kelas satu (D.10).
- Bila sesi terputus karena batas platform, tidak ada yang hilang: memori ada di repo (A.0, A.3.2 poin 8). Pemilik cukup memberi prompt lanjutan pendek di bagian awal prompt ini.
- **Skala pekerjaan besar:** karena satu agen mengerjakan semuanya serial, sesi akan berkali-kali terputus dan dilanjutkan. Karena itu disiplin A.3.2 poin 8 (commit/push sering, JOURNAL mutakhir, LEDGER akurat) bersifat kritis, bukan formalitas.
- **Keuntungan Rust-murni yang harus dimanfaatkan:** karena UI juga Rust, `app-testkit` menjalankan UI tanpa kepala di runner Linux untuk tes tata letak, tes visual, dan profil performa; runner Windows dipakai untuk bukti integrasi nyata (biner Windows, UI Automation, PE, installer). Pemisahan ini menekan biaya dan mempercepat umpan balik.

## A.12 Standar profesionalisme repositori (bukan "AI slop")

1. **Hasil di repo harus terbaca seperti kerja tim insinyur senior**, bukan keluaran generik. Setiap file ada alasannya; tidak ada file yatim, duplikat, atau placeholder.
2. **Terlarang**: emoji di dokumen/commit/kode; kalimat promosi dan superlatif kosong ("powerful", "seamless", "cutting-edge"); komentar yang hanya mengulang kode; kode yang dikomentari-matikan; `TODO`/`FIXME` tanpa Issue; nama generik (`utils2`, `helper`, `data1`); dokumen berbasis daftar panjang tanpa isi; README berisi janji, bukan fakta; teks sisa percakapan AI ("Tentu, berikut..."), ringkasan berlebihan di akhir file; folder `misc/`, `temp/`, `old/`.
3. **Wajib**: nama yang menjelaskan maksud; komentar menjelaskan *mengapa* (asumsi numerik, rujukan makalah, kasus tepi), bukan *apa*; dokumentasi publik pada API (rustdoc `///` dengan contoh yang dieksekusi di `cargo test --doc`); struktur modul kohesif; fungsi pendek; pesan galat spesifik; tes bernama jelas (`ols_hc3_matches_longley_certified_values`); formatter dijalankan (`rustfmt`); `cargo clippy -D warnings` bersih; `cargo doc` tanpa peringatan; `CHANGELOG.md` mengikuti format *Keep a Changelog* dan versi SemVer (PLATFORM yang menyusun saat rilis).
4. **Tinjau diff sendiri sebelum setiap commit**: baca diff utuh (`git diff --staged`, atau pratinjau diff PR); hapus kebisingan (spasi acak, perubahan tak terkait, debug print); pastikan tiap perubahan terkait tugas; jalankan daftar periksa: (a) tes baru ada, (b) dokumentasi publik diperbarui, (c) tidak ada pola terlarang poin 2, (d) tidak ada pelanggaran A.4, (e) tidak ada pelanggaran A.14 (`cargo xtask purity src` akan memeriksanya di CI), (f) kode mengikuti disiplin menulis-tanpa-kompilator (A.3.3 poin 3).
5. **Dokumen**: ringkas, faktual, berstruktur; setiap dokumen punya tujuan dan pembaca yang jelas. Diagram teks (Mermaid) hanya bila memperjelas.
6. **Sitasi akademik** dalam kode dan dokumen: penulis, tahun, judul, jurnal, DOI **yang telah diverifikasi** (A.9).

## A.13 Rilis: hanya topi PLATFORM, hanya setelah gate lulus

- Hanya saya, dengan topi PLATFORM, yang membuat tag `vX.Y.Z` dan GitHub Release. Topi CORE dan APP tidak pernah membuat tag/rilis dan tidak mengubah workflow rilis.
- **Release Readiness Gate (RRG)** harus lulus **seluruhnya** sebelum rilis stabil: (1) seluruh tugas fase yang dirilis di LEDGER `DONE` (Fase 0–1 untuk `v1.0.0`; batch terkait untuk rilis berikutnya; atau `BLOCKED_EXTERNAL` yang terdokumentasi dan saya nilai tidak mengganggu mutu rilis) dan `FINAL_REPORT.md` ada pada rilis penutup Fase 2; (2) seluruh metode `implemented` di katalog lolos verifikasi referensi sesuai tingkat `verification` yang diklaim (D.8) dan tes kontrak; (3) CI `main` hijau untuk Rust (Linux dan Windows x64), Windows ARM64, kontrak, referensi, lisensi, kualitas repo, **dan kemurnian Rust (A.14)**; (4) tes E2E di Windows hijau (aplikasi nyata diluncurkan, alur 3-klik berhasil, tanpa crash/hang) termasuk tes pemasangan dan pencopotan installer; (5) pemeriksaan biner PE lulus (impor DLL hanya sistem, mitigasi keamanan aktif, manifes benar); (6) benchmark (100.000×30 dan bootstrap 5.000×; target tambahan 1.000.000 baris) dalam batas; (7) tidak ada Issue terbuka berlabel `blocker`; (8) audit lisensi bersih; (9) `README.md`, `CHANGELOG.md`, `docs/STATUS.md`, `docs/release/READINESS.md` mutakhir; (10) `cargo xtask purity all` pada commit rilis lulus **tanpa pengecualian**. Selama RRG belum lulus, **tidak ada rilis stabil**; build antara hanya sebagai artefak CI.
- Pada rilis: **`Nalar.exe` tunggal portabel dan arsip portabel `.zip` (x64 dan ARM64)**, `Nalar-Setup.exe` opsional, `SHA256SUMS`, `THIRD_PARTY_LICENSES`, SBOM, atestasi provenance build (bila tersedia dan terverifikasi), laporan kemurnian (`PURITY-REPORT.md`), status penandatanganan (`SIGNING-STATUS.md`), catatan rilis dwibahasa. Detail di Bagian D (D.10).

## A.14 ATURAN KEMURNIAN RUST (tertinggi; inti proyek ini)

Tujuan pemilik: **aplikasi 100% ditulis dalam bahasa Rust**. Aturan ini menerjemahkannya menjadi pemeriksaan yang dapat diuji mesin. Ia tidak boleh dilonggarkan oleh agen.

### A.14.1 Tiga tingkat kemurnian (ketiganya wajib lulus)
1. **Sumber**: setiap berkas kode yang ditulis di repo berekstensi `.rs`. Bahasa lain hanya muncul sebagai **konfigurasi deklaratif tanpa logika** dari daftar putih A.14.2.
2. **Biner**: seluruh kode yang berjalan di dalam `Nalar.exe` dan `Nalar-Setup.exe` dikompilasi dari Rust. Graf dependensi Cargo tidak boleh mengompilasi C/C++/assembly pihak ketiga (A.14.3). Biner hanya mengimpor **DLL sistem Windows** yang ada di setiap pemasangan Windows 11 (A.14.5); tidak ada DLL pihak ketiga yang dikirim bersama, dan tidak ada runtime terkelola (.NET) atau skrip tertanam.
3. **Paket**: installer, arsip portabel, dan rilis hanya memuat keluaran Rust proyek, berkas lisensi/teks, dan aset yang sah; tidak ada `.dll` pihak ketiga, `.node`, `.jar`, `.py`, atau skrip.

### A.14.2 Daftar ekstensi
- **Terlarang di repo (gagal CI)**: `.cs`, `.csproj`, `.sln`, `.vcxproj`, `.props`, `.targets`, `.xaml`, `.cpp`, `.cc`, `.cxx`, `.c`, `.h`, `.hpp`, `.hlsl`, `.glsl`, `.def`, `.idl`, `.mc`, `.rc`, `.manifest`, `.ps1`, `.psm1`, `.bat`, `.cmd`, `.vbs`, `.sh`, `.bash`, `.py`, `.r`, `.R`, `.Rmd`, `.js`, `.mjs`, `.ts`, `.tsx`, `.jsx`, `.html` berfungsi kode, `.kt`, `.kts`, `.java`, `.gradle`, `.groovy`, `.scala`, `.swift`, `.go`, `.rb`, `.pl`, `.lua`, `.cmake`, `CMakeLists.txt`, `Makefile`, `.mk`, **berkas skrip installer** (`.wxs`, `.wxi`, `.nsi`, `.nsh`, `.iss`, `.aip`), `.exe`, `.dll`, `.lib`, `.obj`, `.pdb`, `.msi`, `.msix`, `.apk`, `.so`, `.dex`, `.jar`, `.aar`, `.class`.
- **Diizinkan sebagai konfigurasi/data/dokumen (tanpa logika)**: `.rs`, `.toml` (Cargo, toolchain, deny, ownership), `.yml`/`.yaml` **hanya di `.github/`** dan hanya berisi pemicu, izin, `concurrency`, matriks runner, dan pemanggilan `cargo xtask ...` (tidak boleh ada skrip inline lebih dari satu perintah; tidak boleh ada blok `run:` berisi PowerShell/Bash berlogika), `.md`, `.json` (skema kontrak, data referensi, fixture), `.png`/`.svg` aset kecil (termasuk subset ikon vendor di `app/app-designsystem/assets/icons/` berlisensi permisif, total <= 1 MB), `.ttf`/`.otf` font berlisensi terbuka, `LICENSE*`, `.editorconfig`, `.gitignore`, `.gitattributes`. Manifes aplikasi Windows, sumber daya versi, ikon `.ico`, dan metadata paket **dihasilkan oleh kode Rust pada saat build ke `target/`, tidak di-commit**.
- Ekstensi lain yang belum tercantum dianggap terlarang sampai ditambahkan ke daftar putih lewat revisi prompt oleh pemilik.

### A.14.3 Aturan dependensi (graf Cargo)
- **Pure Rust saja.** Dilarang dependensi yang mengompilasi kode non-Rust: crate `*-sys` yang membungkus pustaka C/C++, skrip `build.rs` yang memanggil `cc`, `cmake`, `bindgen`, `pkg-config`, `nasm`, atau kompilator asing, crate dengan kunci `links` (kecuali daftar putih ADR yang dibuktikan hanya menautkan pustaka sistem Windows), dan crate yang membawa berkas `.c/.cc/.cpp/.h/.s/.S/.asm` di sumbernya. **Pengecualian eksplisit yang dibenarkan:** pengikat Windows API berbasis Rust dari Microsoft (`windows`, `windows-sys`, `windows-targets`, dan crate pendukungnya seperti `windows-core`/`windows-metadata`) adalah Rust murni yang hanya mendeklarasikan impor DLL sistem; ia diizinkan.
- Pemeriksa `cargo xtask purity deps` memakai `cargo metadata` + inspeksi sumber dependensi yang di-vendor untuk menegakkan hal di atas, dan menghasilkan laporan per crate. Ia berjalan pada **seluruh graf yang dikompilasi untuk `x86_64-pc-windows-msvc` dan `aarch64-pc-windows-msvc` dengan fitur produksi**.
- Contoh arah substitusi (semua **harus diverifikasi** ketersediaan, lisensi, dan kemurnian di C-001/A-009 sebelum dipilih): kompresi lewat backend Rust (`miniz_oxide`, `brotli`, `lz4_flex`, `snap`, `ruzstd`) alih-alih `zstd`/`libz-sys`; `zip` dengan backend Rust murni; Parquet dengan codec murni Rust; tanpa `openssl`/`ring` (aplikasi tidak memakai jaringan); font lewat `fontdb`/`swash`/`skrifa`/`cosmic-text` atau setara murni Rust; gambar lewat `png`/`tiny-skia` murni Rust; XLSX baca/tulis lewat pustaka Rust murni berlisensi permisif.
- Bila sebuah kemampuan **tidak dapat** diperoleh dari crate murni Rust yang berlisensi permisif, urutannya: (1) tulis implementasi Rust sendiri (clean-room) bila wajar; (2) turunkan kemampuan itu menjadi P2/`planned` yang jujur; (3) ADR yang menjelaskan. **Tidak ada pengecualian "sementara" untuk C/C++.**

### A.14.4 Aturan Windows tanpa bahasa lain
- **Dilarang**: WinUI 3/WPF/WinForms/UWP (C#, C++/WinRT, XAML), Qt dan pengikatnya (C++), GTK (C), Electron/Tauri/WebView2 sebagai UI (HTML/JS), Dioxus mode desktop berbasis WebView, MAUI, Flutter, dan **installer berbasis bahasa skrip/DSL** (WiX, NSIS, Inno Setup). Perkakas pembungkus yang menghasilkan skrip DSL dari konfigurasi Rust tetap melanggar karena logika installer berada di DSL; installer ditulis sendiri dalam Rust (`nalar-setup`).
- **Diizinkan**: panggilan Windows API dari Rust (`windows`/`windows-sys`): Win32, COM, dan WinRT yang diproyeksikan ke Rust (mis. dialog berkas `IFileDialog`, `UISettings`, `ITaskbarList3`, `IShellLink`, DWM). Seluruh pemanggilan terpusat di crate `windows-services` (dan `nalar-setup` untuk installer) dengan `unsafe` minimal dan beralasan (ADR).
- **Perkakas toolchain** (bukan kode proyek): linker MSVC `link.exe`, pustaka C runtime MSVC yang ditautkan statis (`crt-static`), Windows SDK (mis. `signtool`, bila dipakai), runner GitHub itu sendiri. Bila `xtask` dapat memakai penandatangan/pengepak Rust murni yang terverifikasi dan berlisensi permisif, itu lebih disukai. Pustaka runtime C yang ditautkan oleh toolchain Rust (setara libc di Linux) dikecualikan dari "kode proyek" dan dinyatakan jujur di `PURITY-REPORT.md`.
- Sumber daya Windows: manifes disisipkan oleh `build.rs` memakai pustaka Rust murni (mis. `embed-manifest`, terverifikasi ada, berlisensi MIT, tidak bergantung perkakas LLVM/MinGW) dengan pengaturan wajib di D.7. Ikon `.ico` dan informasi versi disisipkan oleh kode Rust milik `xtask`/`build.rs` yang menyunting bagian sumber daya PE; bila hanya tersedia jalur yang memanggil `rc.exe` dari Windows SDK, itu diperlakukan sebagai perkakas toolchain dengan ADR dan dicatat di `PURITY-REPORT.md`, tetapi pustaka Rust murni yang terverifikasi didahulukan.

### A.14.5 Penegak otomatis (`cargo xtask purity`, ditulis dalam Rust, dibangun di tugas P-030 dan dilengkapi di P-010)
- `purity src`: memindai pohon git; gagal bila menemukan ekstensi/nama terlarang, YAML di luar `.github/`, YAML dengan skrip inline berlogika, atau berkas biner tak terdaftar.
- `purity deps`: A.14.3.
- `purity exe <path>`: mem-parse berkas PE dengan crate pembaca PE/objek berbasis Rust murni (mis. `object`; terverifikasi) dan **gagal** bila: ada impor DLL di luar **daftar putih DLL sistem** (daftar dihasilkan dari biner nyata di P-010, disimpan di `platform/xtask` sebagai data tipe Rust dan ditinjau lewat ADR); ada impor `vcruntime*.dll`/`msvcp*.dll` (artinya CRT tidak ditautkan statis); ada direktori `COM descriptor` (.NET) atau bagian sumber daya yang memuat skrip/biner tertanam tak terdaftar; manifes tidak memuat `PerMonitorV2`, `longPathAware`, `activeCodePage UTF-8`, `supportedOS` yang diizinkan, dan `requestedExecutionLevel asInvoker`; **mitigasi keamanan** tidak aktif (ASLR dengan entropi tinggi, DEP/NX, Control Flow Guard bila diaktifkan toolchain, `/DYNAMICBASE`); subsystem bukan `WINDOWS` (GUI); atau ukuran/hash berubah tanpa catatan.
- `purity pkg <dir|zip|setup>`: memeriksa isi arsip portabel dan payload installer: hanya `Nalar.exe`, lisensi, dan berkas yang terdaftar; tidak ada DLL asing.
- `purity all`: semuanya. Keluarannya dicetak sebagai `PURITY-REPORT.md` (jumlah baris Rust, daftar berkas konfigurasi non-Rust, tabel impor DLL, hasil tiap pemeriksa). Workflow CI memanggilnya pada setiap PR (subset `src`+`deps` di jalur cepat, `exe` di jalur Windows) dan pada `main`/rilis (semua). **Dilarang** menonaktifkan, melewati, atau membuat daftar pengecualian tanpa revisi prompt oleh pemilik. Penegak diuji dengan PR pelanggaran sengaja (menambah `.ps1`, dependensi berskrip `cc`, lalu menutupnya).

### A.14.6 Tangga bila sebuah fitur tampak membutuhkan bahasa lain
Urutan wajib, berhenti di langkah pertama yang berhasil dan **dibuktikan di CI**: (1) pengikat Windows API Rust (`windows`/`windows-sys`) memanggil API sistem langsung; (2) implementasi di dalam aplikasi dengan Rust (mis. kontrol, pemilih tanggal, penampil laporan); (3) rancang ulang fitur agar tidak membutuhkan komponen asing; (4) tandai fitur terbatas secara jujur di UI, `docs/STATUS.md`, dan A.15. Tidak pernah ada langkah "tambahkan sedikit C#/C++".

## A.15 Realitas platform Windows 11 dan risiko yang diketahui (jujur sejak awal)

Daftar berikut adalah titik awal (hasil riset Desember 2026; **setiap butir wajib dibuktikan atau dibantah di CI oleh tugas yang disebut**, jangan dipercaya mentah):

| Area | Kenyataan | Penanganan wajib | Tugas |
|---|---|---|---|
| GPU di CI | Runner standar GitHub tidak memiliki GPU (runner ber-GPU adalah runner besar berbayar). | Render lewat `wgpu` dengan rantai cadangan DX12 → Vulkan → penggambar perangkat lunak (adaptor WARP atau penggambar CPU sepenuhnya); tes UI dan snapshot memakai jalur perangkat lunak. Aplikasi harus tetap bisa dipakai di VM/RDP tanpa GPU. Buktikan jalur mana yang bekerja di runner. | A-009 |
| OS di CI | `windows-latest` adalah Windows Server (basis kernel Windows 11), bukan SKU klien; `windows-11-arm` adalah Windows 11 klien ARM64. | Jalankan E2E x64 di Server dan E2E ARM64 di klien Windows 11; tandai tes yang bergantung SKU klien (Mica, notifikasi toast, `UISettings`) dan jangan mengklaim terverifikasi di klien x64 bila hanya Server yang diuji. Dokumentasikan. | P-022 |
| SmartScreen dan antivirus | Biner tanpa tanda tangan dan berreputasi rendah memicu peringatan SmartScreen; biner Rust baru kadang menjadi *false positive* antivirus. | Kebijakan penandatanganan (D.10): SignPath Foundation untuk proyek sumber-terbuka (perlu pendaftaran), sertifikat OV sumber-terbuka berbayar, atau rilis tanpa tanda tangan dengan checksum, atestasi provenance, dan panduan langkah demi langkah di README; kirim laporan *false positive* ke Microsoft bila terjadi. Azure Artifact Signing hanya untuk individu di AS/Kanada atau organisasi di AS/Kanada/UE/Inggris (per dokumentasi Microsoft Desember 2026), sehingga **tidak tersedia bagi pemilik pribadi di Indonesia**; verifikasi ulang. | P-038 |
| Installer | Alat standar (WiX/NSIS/Inno) memakai DSL non-Rust. | Installer Rust murni per-pengguna (`nalar-setup`) + arsip portabel `.zip`; MSIX opsional (P2) bila alat pembuat paket dapat dipanggil tanpa skrip DSL. | P-036 |
| Sumber daya dan manifes | Rust tidak menyisipkan manifes secara bawaan; tanpa manifes aplikasi tampil buram di DPI tinggi dan berperilaku seperti Windows lama. | Manifes dihasilkan `build.rs` (PerMonitorV2, jalur panjang, UTF-8, `asInvoker`). | P-009 |
| DPI campuran | Beberapa monitor dengan skala berbeda dan skala 100–300%. | `PerMonitorV2` + `pixels_per_point` per jendela; tes matematika skala di `app-testkit`; garis tipis dan teks tajam pada tiap skala. | A-009, A-034 |
| Teks dan IME | Windows menyediakan IME penuh lewat pustaka jendela; bidi/RTL dan aksara kompleks terbatas pada mesin teks Rust. | ID/EN (aksara Latin) adalah cakupan wajib; IME CJK diuji sekadar fungsional; RTL dinyatakan tidak didukung. | A-009 |
| Font | Segoe UI Variable adalah font sistem Windows 11 dan tidak boleh dibundel; angka tabular wajib. | Muat font sistem saat runtime bila ada (tanpa menyalinnya); cadangan font OFL yang dibundel dengan angka tabular; verifikasi lisensi. | A-011 |
| Material jendela | Mica/Acrylic memerlukan DWM dan swapchain yang mendukung transparansi; belum tentu cocok dengan semua backend `wgpu`. | Fitur opsional: coba, buktikan, jatuh anggun ke warna solid; jangan menjadi syarat. | A-011 |
| Bilah judul | Tombol maksimalkan khusus (Snap Layouts) bergantung hit-test non-klien. | Versi 1 memakai bilah judul bawaan sistem dengan mode gelap/terang; bilah judul kustom adalah P2. | A-013 |
| Aksesibilitas | UI Automation lewat AccessKit; pembaca layar (Narrator/NVDA) perlu diuji. | Tes UIA otomatis di CI (nama aksesibel dan peran untuk setiap kontrol interaktif); uji NVDA di runner sebagai P2 bila dapat diotomatisasi dengan Rust; targetkan WCAG AA. | A-032, P-022 |
| Berkas | Jalur panjang, UNC, OneDrive, berkas terkunci Excel, `%APPDATA%` terpisah, mode portabel. | A.9; tes dengan berkas terkunci dan jalur panjang di runner. | A-018 |
| Keamanan | Biner Rust bisa dikeraskan lebih jauh. | Mitigasi (ASLR/DEP/CFG), tidak ada jaringan, tidak ada eksekusi dinamis; `purity exe` memeriksa. | P-010 |
| ARM64 | Windows 11 on ARM mengemulasi x64 tetapi biner asli lebih cepat. | Bangun dan uji ARM64 asli di `windows-11-arm`; rilis keduanya. | P-009 |
| Performa | Mesin multi-core, AVX2/AVX-512, memori besar. | Deteksi fitur CPU saat runtime (x86-64) dan NEON (ARM64); paralelisme `rayon` memakai seluruh inti logis; anggaran memori dan penyimpanan kolom hemat. | C-036, A-034 |

## A.16 Keamanan, privasi, dan rantai pasok

- **Privasi:** tidak ada telemetri, tidak ada analitik, tidak ada panggilan jaringan oleh mesin atau UI. Fitur "Periksa pembaruan" hanya membuka halaman rilis GitHub di peramban (`open_url`) atas tindakan pengguna. Laporan kerusakan disimpan lokal dan hanya dibagikan bila pengguna memilihnya.
- **Data pengguna:** dataset tidak pernah keluar dari perangkat; berkas sementara ditulis di direktori cache aplikasi dan dibersihkan; tidak ada eksekusi kode dari berkas data (skrip `.do/.sps/.prg` hanya diinterpretasi oleh `stat-lang` dalam subset aman tanpa akses sistem berkas atau jaringan di luar yang disetujui pengguna).
- **Rantai pasok build:** semua Action dipin ke tag mayor atau SHA (Action pihak ketiga sensitif dipin ke SHA); `permissions:` minimal; `cargo deny` (lisensi, larangan, advisori), `cargo audit`/advisori RustSec terjadwal mingguan; `--locked` pada rilis; job rilis tidak memulihkan cache; atestasi provenance dan SBOM; dependensi diperbarui lewat Dependabot (konfigurasi YAML deklaratif di `.github/dependabot.yml`) yang PR-nya melewati CI penuh.
- **Rahasia:** hanya Actions secrets; tidak pernah dicetak; kunci penandatanganan tidak pernah berada di repo.
- **Keselamatan memori:** `unsafe` hanya di `windows-services`, `nalar-setup`, dan inti numerik yang dibenarkan ADR; tiap blok `unsafe` memiliki komentar `// SAFETY:`; `cargo geiger` atau pemindai setara (bila terverifikasi) melaporkan jumlah `unsafe` per crate di `STATUS.md`.



## A.17 ATURAN NOL BIAYA DAN REPOSITORI PUBLIK

- **Asumsi:** repositori **publik** dan awalnya kosong, milik pemilik; saya memiliki kebebasan penuh atasnya. Dengan repo publik, GitHub Actions standar dan penyimpanan rilis tidak dikenai biaya.
- **Dilarang memakai apa pun yang berbayar:** runner besar atau ber-GPU berbayar, layanan CI/CD pihak ketiga berbayar, penyimpanan atau bandwidth berbayar (termasuk Git LFS; **jangan memakai LFS**), layanan penandatanganan berbayar, perangkat lunak berlisensi komersial, dan layanan cloud berbayar. Bila sebuah kemampuan hanya tersedia berbayar, pilih alternatif gratis atau turunkan kemampuannya secara jujur.
- **Boleh dan didorong:** GitHub Actions runner standar, GitHub Releases (aset hingga batas yang diizinkan), Dependabot, pemindaian rahasia, atestasi artefak, Issues, Projects, dan **program gratis untuk sumber-terbuka** (mis. SignPath Foundation untuk penandatanganan, A.15 dan D.10).
- **Karena repo publik:** (1) **jangan pernah** meng-commit rahasia, token, kunci, atau data pribadi (milik pemilik maupun orang lain); (2) data contoh hanya data **sintetis** (dibangkitkan kode) atau data publik berlisensi jelas dengan atribusi; (3) semua orang dapat membaca isi repo dan log CI, jadi tidak ada informasi sensitif di log; (4) seluruh dependensi dan lisensi harus kompatibel dengan distribusi publik (A.9).
- **Disiplin sumber daya gratis:** meski tak berbayar, sumber daya tetap terbatas (A.3.3 poin 10). Saya menjaga: durasi job pendek, `concurrency` membatalkan run usang, cache hemat, retensi artefak singkat, rilis Nightly menimpa (tidak menumpuk aset lama).

## A.18 DISTRIBUSI DAN PENGUJIAN OLEH PEMILIK (portabel-pertama)

**Pertanyaan: apakah pemilik wajib memasang aplikasi? Jawaban dalam prompt ini: TIDAK WAJIB.** Aplikasi dirancang agar dapat diuji dengan cara termudah.

1. **Artefak yang harus selalu tersedia, berurutan dari yang paling mudah bagi pemilik:**
   - **Rilis Nightly** (pre-release bergulir bertag `nightly`, diperbarui **otomatis setiap kali `main` berubah dan CI hijau**; aset publik yang dapat diunduh tanpa login): `Nalar-nightly-win-x64.exe` (tunggal portabel), `Nalar-nightly-win-x64-portable.zip`, `Nalar-nightly-win-arm64.exe`, `Nalar-nightly-win-arm64-portable.zip`, `SHA256SUMS`, dan `BUILD-INFO.txt` (commit, tanggal, ID run CI).
   - **Rilis stabil** (`vX.Y.Z`, hanya setelah RRG lulus): aset yang sama dengan penamaan versi, ditambah `Nalar-Setup.exe` opsional.
   - **Artefak per-PR** dari CI (portabel; diunduh dari halaman run bagi yang masuk GitHub; retensi singkat).
2. **Berkas tunggal `Nalar.exe`** berjalan **tanpa instalasi dan tanpa prasyarat** (CRT statis, tanpa DLL pendamping, tanpa Visual C++ Redistributable, tanpa .NET). Bisa dijalankan dari folder mana pun, termasuk flash disk.
3. **Aturan lokasi data (tidak ambigu):**
   - **Mode portabel** aktif bila ada berkas penanda `portable.mode` di folder yang sama dengan `Nalar.exe` **atau** aplikasi dijalankan dengan argumen `--portable`. Seluruh data (pengaturan, simpan-otomatis, laporan kerusakan, riwayat berkas terbaru, cache) disimpan di folder `NalarData` di samping `Nalar.exe`. Arsip `.zip` portabel sudah memuat `portable.mode`.
   - **Mode standar** (tanpa penanda): pengaturan di `%APPDATA%\Nalar`, simpan-otomatis/cache/laporan kerusakan di `%LOCALAPPDATA%\Nalar`.
   - Layar Pengaturan dan Tentang menampilkan mode aktif beserta jalur datanya, dan tombol "Buka folder data". **Mereset aplikasi = menghapus folder data.** Tidak ada entri registri atau berkas tersebar di luar folder data pada mode portabel (asosiasi berkas hanya dibuat oleh installer opsional atau atas aksi eksplisit pengguna di Pengaturan, dan dapat dihapus dari sana).
   - Bila folder `NalarData` tidak dapat ditulis (mis. lokasi hanya-baca), aplikasi memberi tahu dengan jelas dan jatuh kembali ke mode standar dengan peringatan, tanpa crash.
4. **Identitas build yang terlihat:** layar Tentang dan bilah judul menampilkan versi, SHA commit, tanggal build, arsitektur, dan penanda **NIGHTLY** bila build bergulir. Menu Bantuan memiliki **"Salin info diagnostik"** (versi, OS, arsitektur, penyaji grafis/adaptor, mode data, jalur) ke papan klip untuk dilampirkan pada laporan bug, dan "Laporkan masalah" yang membuka halaman Issue repo (templat Issue meminta info diagnostik dan langkah reproduksi).
5. **`docs/TESTING.md` (Bahasa Indonesia; dibuat dan dirawat oleh PLATFORM):** panduan langkah demi langkah bagi pemilik untuk mengunduh Nightly, memverifikasi hash (`Get-FileHash` dituliskan sebagai teks panduan, bukan skrip repo), menangani peringatan SmartScreen dengan aman, menjalankan aplikasi, **daftar periksa asap sekitar 25 butir** (buka sample, jalankan satu metode dari tiap tier, ekspor tabel, salin ke Excel/Word, ganti tema, ganti bahasa, mode portabel, tutup paksa lalu pulihkan simpan-otomatis, dst.), cara melaporkan bug lewat Issue, dan cara kembali ke versi sebelumnya (unduh rilis lama).
6. **Verifikasi bahwa portabel benar-benar portabel dilakukan CI** (D.4 `ci-windows`): biner dijalankan dari direktori sementara bersih tanpa instalasi apa pun, di mode portabel dan standar, dan CI memeriksa bahwa pada mode portabel tidak ada berkas yang ditulis di luar folder data.


---

