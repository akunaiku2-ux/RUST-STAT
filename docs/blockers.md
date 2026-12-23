# Hambatan (BLOCKED_EXTERNAL)

Belum ada hambatan. Setiap entri memuat: ID tugas, hambatan, minimal lima pendekatan yang sudah
dicoba (A.3.2), bukti, dan tindakan yang tersisa bagi pemilik bila memang hanya bisa dilakukan
manusia.

## Catatan izin (tidak menghambat tugas)

- **P-035, 2026-12-23: check wajib `main`.** Agen tidak bisa memasang atau menguji aturan check
  wajib. Token adalah integrasi GitHub App tanpa izin Administration (`GET
  branches/main/protection` menjawab 403 "Resource not accessible by integration"; P-001:
  pengaturan repo juga 403). Sebagai gantinya, run dispatch melaporkan commit status bernama sama
  (PR #20). Bila pemilik membuat ruleset (`docs/OWNER_SETUP.md`), PR pertama yang memakai
  `autofix` sesudahnya membuktikannya.
