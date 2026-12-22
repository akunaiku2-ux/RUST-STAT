# AGENTS.md: pintu masuk agen proyek Nalar

Nalar adalah aplikasi desktop Windows 11 untuk statistik, ekonometrika, inferensi kausal, dan
PLS/CB-SEM. Seluruh kode ditulis dalam Rust. Repositori: `akunaiku2-ux/RUST-STAT` (publik).
Instruksi tertinggi: `docs/agent/MASTER_PROMPT.md` (disimpan byte demi byte; jangan diubah).

## Mulai setiap sesi (wajib, berurutan)

1. `git fetch origin`, lalu baca `docs/agent/MASTER_PROMPT.md`, `docs/agent/CONTEXT.md`,
   `docs/progress/LEDGER.md`, bagian akhir `docs/progress/JOURNAL.md`, dan `docs/blockers.md`.
2. Periksa PR terbuka, Issue terbuka, dan run `main` terakhir
   (`gh pr list`, `gh issue list`, `gh run list --branch main`).
3. Lanjutkan tugas berstatus `IN_PROGRESS` tanpa bertanya. Bila tidak ada, ambil tugas `TODO`
   teratas di LEDGER. Satu tugas pada satu waktu.

## Dua belas aturan mutlak (ringkasan; rinciannya di Bagian A prompt)

1. Hanya Rust di repo dan di biner (A.14); penegak: `cargo xtask purity`.
2. GitHub adalah tempat kebenaran; `DONE` hanya bila CI hijau pada commit yang di-merge (A.3.3).
3. Satu tugas pada satu waktu, berurutan menurut LEDGER (A.3.2).
4. Tidak meminta izin untuk hal yang bisa diputuskan sendiri (A.3.1).
5. Riset dari sumber primer sebelum menulis kode; jangan menebak API, rumus, atau sitasi (A.3.6).
6. Prompt dan seluruh memori kerja disimpan di repo (A.0).
7. Nol UI mati; metode belum ada tampil sebagai "Segera hadir" (C.3e).
8. UI Fluent/Windows 11 buatan sendiri, ringan, terukur (C.3).
9. Portabel-pertama: `Nalar.exe` tanpa instalasi; setiap merge hijau menghasilkan Nightly (A.18).
10. Nol biaya: hanya fitur gratis GitHub untuk repo publik (A.17).
11. Jujur: tanpa hasil palsu, tanpa klaim lulus tanpa bukti CI, tanpa sitasi karangan (A.3.4).
12. Tanpa rahasia di repo atau log; hanya data sintetis atau publik berlisensi jelas (A.17).

## Penyesuaian platform agen (berlaku selama platform membatasinya)

- Agen hanya boleh memakai satu branch sesi yang diberikan platform (mis. `arena/...`). Prefix
  branch `core/`, `app/`, `platform/` (A.5) diganti dengan trailer commit `Workstream: <topi>`;
  penjaga batas alur kerja memeriksa trailer dan jalur, bukan nama branch.
- PR di-merge dengan merge commit (bukan squash) supaya branch sesi tetap bisa maju cepat ke
  `main` tanpa menulis ulang riwayat. Branch sesi tidak pernah dihapus.
- Toolchain Rust tidak tersedia di sandbox (MODE-GH): kompilasi dan tes hanya di GitHub Actions.

## Wilayah tulis per topi (ringkas; lengkap di A.4)

- CORE: `rust-core/**`, `docs/literature/**`, `docs/methods/**`, `docs/adr/CORE-*`.
- APP: `app/**`, `docs/design/**`, `docs/adr/APP-*`.
- PLATFORM: `platform/**`, `qa/**`, `contracts/v1/**`, `.github/**`, berkas akar, `docs/ci/**`,
  `docs/release/**`, `docs/adr/PLATFORM-*`, serta dokumen PLATFORM lain di A.4.
- Bersama: `docs/agent/**`, `docs/progress/**`, `docs/research/**`, `docs/blockers.md`,
  `Cargo.lock`.
