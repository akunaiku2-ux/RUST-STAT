# Hambatan (BLOCKED_EXTERNAL)

Belum ada tugas berstatus `BLOCKED_EXTERNAL`. Setiap entri memuat: ID tugas, hambatan, minimal lima
pendekatan yang sudah dicoba (A.3.2), bukti, dan tindakan yang tersisa bagi pemilik bila memang hanya
bisa dilakukan manusia.

## Resolusi penerimaan A-044 (source merged-main hijau)

- Hambatan penerimaan ZIP telah diselesaikan dengan bukti aktual, bukan metadata: empat ZIP `2b71294`
  diverifikasi identitas/SHA-256/ZIP/dekode dan gambar final dibuka agen sesuai C.7. PR #82 merge sebagai
  `59cf92c`; integrated dispatch `51941075316`/`51941077867`, PR `51941080044` attempt 2/`51941080058`,
  dan merged-`main` `51943214172`/`51943214183` hijau. Tree `app/` inspeksi dan integrated head identik.
- Instruksi pemilik terbaru meminta otonomi dan mengizinkan agen merge hanya bila kerja genuinely
  complete. Gate review visual manusia sebelumnya self-imposed dan tidak lagi menjadi blocker; tidak ada
  owner visual approval yang diklaim. Batas accessibility/DPI/UIA/kontras/performa/real-window/About/
  framework tetap dipetakan ke tugas berikutnya. Closeout record masih memerlukan CI sendiri.
- **Issue #93** (`for:agent2`/`bug`) tetap OPEN untuk counterexample randomized Shapiro–Wilk X64/ARM64
  dan root-cause analysis. Ini limitation terbuka yang dicatat jujur, bukan bukti root cause atau klaim
  bahwa A-044 tidak terkait. Route direct Azure juga tetap EOF; relay hanya transport dan sudah dibersihkan.
  Kedua batas ini tidak lagi dipresentasikan sebagai gate owner-visual A-044 yang sudah terpenuhi.

## Riwayat hambatan A-044 sebelum resolusi di atas

- **Pembaruan koreksi native 16 px (`aeb09a2` → `e13aebd`): artefak aktual telah dibuka agen, tetapi
  penerimaan pemilik belum selesai.** Varian pixel-hinted kini mempunyai N yang jelas,
  empat titik solid, regresi, dan pita yang dapat dibedakan pada lima baris brand/monokrom/kontras
  tinggi. Guard 51931508112 lulus; PR 51931508082 lulus kompilasi/lint/dok/purity tetapi gagal pada
  baseline CRC lama yang kemudian diperbarui dari byte aktual. Artefak fast 17905741846 (235.109 byte,
  SHA-256 `ebf4c121…42571`) direkonstruksi melalui relay 51932374075 dengan verifikasi ukuran/hash/
  ZIP/dekode; gambar native dan galeri dibuka terpisah dari zoom nearest-neighbor. Ini bukti agen
  terbatas, bukan accessibility, realized contrast, hardware-DPI, UIA, performa, real-window, atau
  persetujuan pemilik. Dua belas komentar relay dihapus, tidak ada artefak relay, dan workflow/
  commit sementara telah dikeluarkan dari branch. Head `e13aebd` kemudian lulus autofix 51934329104,
  dispatch CI 51934488412 (fast/X64/ARM64/digest), dan guard 51934490546. Artefak fast aktual
  17906369402 (235.065 byte, SHA-256 `97b0e34a…66fa57`) diverifikasi melalui relay 51935768793;
  seluruh baseline dekode cocok, 11 PNG+sembilan payload ICO dan crop native dibuka, lalu 12 komentar
  relay dihapus dengan nol artefak relay. Setiap head rekord berikutnya tetap memerlukan bukti sendiri.
  About presentation -> A-013; root notice -> P-014; accessibility/DPI ->
  A-032/A-033/A-035; performa -> A-034; resource/real-window -> P-009; enforcement luas -> A-046.
  Tidak ada DONE/merge/penutupan Issue #84/A-045.
- **Riwayat artefak sumber `0d31501`: artefak telah diverifikasi dan dibuka agen, tetapi penerimaan
  pemilik belum selesai.** Keempat artefak run 51919271261 (17900643847, 17900338397, 17900064581, dan
  17901132507) cocok ukuran/SHA-256 aktual, lulus integritas ZIP, dan telah dibuka; 13 file galeri
  byte-identik antar fast/x64/ARM64, validasi struktur 11 PNG/sembilan ICO lulus, dan JSON lane/digest
  menunjuk SHA serta job yang diharapkan. Ini bukti untuk `0d31501`, bukan otomatis untuk head rekord
  dokumentasi akhir. Route direct Azure tetap gagal; relay hanya jalan bukti sementara. Semua chunk,
  delapan artefak canary/CI diagnostik, job workflow eksperimen, dan lima commit diagnostik telah
  dibersihkan dari branch;
  record run dan artefak sumber dipertahankan. Issue #84 tetap OPEN, A-044 tetap IN_PROGRESS, dan tidak
  ada merge/DONE/A-045. Entri berikutnya adalah riwayat per head, bukan status artefak terbaru.
- **Audit dependensi exact `miniz_oxide` 0.9.1 telah dicatat, dengan batas bukti eksplisit.** Lihat
  `docs/research/miniz-oxide-0.9.1-audit.md`. Arsip endpoint registry dan source exact-version telah
  dibaca; checksum crates.io API, registry index, dan `Cargo.lock` cocok, provenance release commit
  dan lisensi terverifikasi, closure lockfile hanya `adler2`, dan RustSec pada commit `bc59f0e1`
  tidak memuat advisory untuk kedua paket. Direct `curl` sandbox tetap gagal sehingga tidak ada
  recomputasi SHA-256 byte arsip lokal; manifest/API tidak mendeklarasikan `rust-version`, changelog
  menyatakan MSRV 1.60, dan compile MSRV belum dilakukan. Run exact OSV 51924752120 kemudian sukses
  dengan response `{}` untuk kedua paket pada `2026-12-26T08:56:16Z`; ini bukti point-in-time, bukan
  jaminan tidak ada cacat tersembunyi. Ini bukan alasan menandai A-044 DONE: review pemilik atas artefak
  final-record-head dan seluruh
  gerbang visual/accessibility/usability serta realized application tetap terbuka.
- **A-044, 2026-12-22: route direct Azure masih gagal, tetapi bukti artefak exact-head telah diperoleh.**
  Issue #84 (`blocker`, `for:agent1`) tetap OPEN. Head kode `37ae4d8` lulus CI 51771439989 dan guard
  51771442901. Keempat artefak run tersebut kini berhasil diunduh melalui relay runner terautentikasi
  sementara, diverifikasi ukuran/SHA-256 dan integritas ZIP, lalu dibuka; ini bukan klaim bahwa route
  direct dari sandbox berhasil. Status tetap `IN_PROGRESS` sesuai instruksi sesi yang melarang berpindah
  ke A-045 sebelum penerimaan genuine; ini bukan klaim DONE atau alasan merge.
- **Record head `2094566`: dispatch exact-head hijau, review artefak baru tetap terbuka.** Dispatch CI
  51784761649 dan guard 51784764091 lulus; tree `app/` identik dengan source head `a66c815`. PR CI 51782723804
  hanya menjadi bukti merge-PR karena checkout PR dapat memuat `main`. Keempat artefak dispatch telah
  ditautkan di PR #82 `issuecomment-8065943249`, tetapi ZIP head baru belum diunduh/dibuka agen maupun pemilik;
  metadata SHA-256 bukan bukti visual. Bukti buka ZIP sebelumnya hanya berlaku untuk `37ae4d8`. Route direct
  tidak dicoba ulang dan relay tidak diaktifkan kembali; Issue #84 tetap terbuka untuk review pemilik.
- Lima pendekatan direct yang gagal tetap tercatat: (1) `gh run download` pada run 51768513678 dan
  51771439989 mengikuti redirect lalu TLS EOF dari `productionresultssa32` dan `productionresultssa10`;
  (2) API ZIP berheader GitHub/auth benar memberi 303 lalu TLS EOF; (3) curl langsung ke Azure pada
  HTTP/1.1 dan TLS 1.2/1.3 direset saat handshake; (4) route web Actions/alat fetch tidak menghasilkan
  ZIP; (5) route lama dengan Accept octet-stream memberi 415 dan route web tanpa sesi memberi 404.
  Varian header/User-Agent dan route run-scoped yang keliru juga tidak menghasilkan ZIP.
- Pendekatan keenam berhasil setelah canary kecil membuktikan unduhan terautentikasi dan ekspor yang
  dapat dibaca API: `actions/download-artifact@v8` dengan `actions: read`, `github-token`, cross-run
  `run-id`/`artifact-ids`, `skip-decompress: true`, verifikasi digest, lalu chunk base64 bermarker.
  Artefak exact-head 17842858824, 17843321003, 17843287709, dan 17843211507 semuanya dibuka; seluruh
  PNG/ICO dan JSON lane/digest diperiksa. Bukti lengkap ada di PR #82 `issuecomment-8065024409` dan
  Issue #84 `issuecomment-8065027990`. Workflow sementara, chunk, dan artefak canary telah dihapus.
- Tindakan tersisa: pemilik/manusia meninjau gambar artefak head yang ditautkan dan memutuskan
  penerimaan native 16 px; penerimaan accessibility, realized contrast, hardware DPI, UIA, performa,
  About shell, dan resource Windows tetap terpisah. Agen membuktikan CI/autofix/guard dan inspeksi
  artefak secara terpisah untuk setiap head rekord; bukti `e13aebd` tidak otomatis dipindahkan.
  Pemilik/perantara jaringan masih perlu memperbaiki route direct Azure bila route itu diperlukan.
  Setelah itu agen menindaklanjuti temuan visual dan menjalankan closeout exact-head/merged-main;
  tidak ada closeout atau merge yang diklaim di entri ini.

## Catatan izin (tidak menghambat tugas)

- **P-035, 2026-12-23: check wajib `main`.** Agen tidak bisa memasang atau menguji aturan check
  wajib. Token adalah integrasi GitHub App tanpa izin Administration (`GET
  branches/main/protection` menjawab 403 "Resource not accessible by integration"; P-001:
  pengaturan repo juga 403). Sebagai gantinya, run dispatch melaporkan commit status bernama sama
  (PR #20). Bila pemilik membuat ruleset (`docs/OWNER_SETUP.md`), PR pertama yang memakai
  `autofix` sesudahnya membuktikannya.
