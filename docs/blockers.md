# Hambatan (BLOCKED_EXTERNAL)

Belum ada tugas berstatus `BLOCKED_EXTERNAL`. Setiap entri memuat: ID tugas, hambatan, minimal lima
pendekatan yang sudah dicoba (A.3.2), bukti, dan tindakan yang tersisa bagi pemilik bila memang hanya
bisa dilakukan manusia.

## Hambatan terbuka tanpa perpindahan tugas (A-044)

- **A-044, 2026-12-22: ZIP artefak CI tidak dapat diunduh.** Issue #84 (`blocker`, `for:agent1`).
  Head kode `37ae4d8` lulus CI 51771439989 dan guard 51771442901, tetapi artefak aktual belum dapat
  dibuka. Status tetap `IN_PROGRESS` sesuai instruksi sesi yang melarang berpindah ke A-045 sebelum
  penerimaan genuine; ini bukan klaim DONE atau alasan merge.
- Lima pendekatan telah dicoba: (1) `gh run download` pada run 51768513678 dan 51771439989 mengikuti
  redirect lalu TLS EOF dari `productionresultssa32` dan `productionresultssa10`; (2) API ZIP berheader
  GitHub/auth benar memberi 303 lalu TLS EOF; (3) curl langsung ke Azure pada HTTP/1.1 dan TLS 1.2/1.3
  direset saat handshake; (4) route web Actions/alat fetch tidak menghasilkan ZIP; (5) route lama dengan
  Accept octet-stream memberi 415 dan route web tanpa sesi memberi 404. Artefak head `37ae4d8` adalah
  17842858824, 17843321003, 17843287709, dan 17843211507. Rekonstruksi anotasi bukan pengganti ZIP.
- Tindakan tersisa: pemilik/perantara jaringan membuat ZIP run 51771439989 dapat diunduh, atau mengunduh
  dan mereview isinya lalu menyediakan hasilnya. Setelah itu agen menindaklanjuti temuan visual dan
  menjalankan closeout exact-head/merged-main.

## Catatan izin (tidak menghambat tugas)

- **P-035, 2026-12-23: check wajib `main`.** Agen tidak bisa memasang atau menguji aturan check
  wajib. Token adalah integrasi GitHub App tanpa izin Administration (`GET
  branches/main/protection` menjawab 403 "Resource not accessible by integration"; P-001:
  pengaturan repo juga 403). Sebagai gantinya, run dispatch melaporkan commit status bernama sama
  (PR #20). Bila pemilik membuat ruleset (`docs/OWNER_SETUP.md`), PR pertama yang memakai
  `autofix` sesudahnya membuktikannya.
