# PLATFORM-0007: Jalur CI, CI Digest, dan autofix

- Status: diterima
- Tanggal: 2026-12-23 (tugas P-035)
- Terkait: A.3.3 poin 4 sampai 8; bukti di PR #19

## Konteks

Agen tidak punya toolchain lokal dan tidak bisa membaca log run. `main` belum punya proteksi branch
(diperiksa lewat `gh api`: `protected=false`, tanpa ruleset), tetapi pemilik boleh menambahkannya.

## Keputusan

- Satu workflow `ci.yml`: `ci-fast` (Linux, termasuk clippy untuk `x86_64-pc-windows-msvc`), lalu
  `ci-windows-x64` dan `ci-windows-arm64` dengan `needs`. Tanpa filter `paths`; bila hanya dokumen
  yang berubah, job Windows dilewati (`cargo xtask changes`), sehingga semua check bisa diwajibkan.
  Dua job, bukan matriks, karena job matriks yang dilewati melapor dengan nama yang tidak diurai.
- `ci-digest` menggabungkan digest semua job (artefak) dan hasil `ci-guard` (checks API) menjadi
  satu `digest.json` dan satu komentar PR; komentar dibuat saat gagal dan diperbarui sesudahnya.
  Satu penulis mencegah balapan antar-job. `gh` di runner dipanggil dari Rust.
- Build memakai `--locked`. Karena `cargo xtask` lebih dulu menulis ulang lockfile yang usang,
  `Cargo.lock` juga harus tidak berubah selama run.
- `autofix.yml` hanya lewat dispatch dan tidak pernah di `main`. Perubahan pada berkas topi lain
  dikembalikan. Hasilnya didorong dengan `GITHUB_TOKEN`, lalu `ci.yml` dan `ci-guard.yml`
  di-dispatch. Untuk push itu GitHub membuat run `pull_request` berstatus `action_required`
  (menunggu persetujuan orang), jadi run dispatch yang memberi hasil. Token pribadi tidak dipakai.
- Check run dari `workflow_dispatch` tidak dihitung untuk PR: di PR #20 rollup `ae35160` kosong
  walaupun run dispatch hijau. Maka run dispatch menulis **commit status** bernama sama dengan check:
  `ci-digest` untuk job `ci`, job `ci-guard` untuk dirinya. Job Windows yang dilewati dinilai lulus
  hanya bila `ci-fast` lulus. `ci-guard` versi dispatch membaca judul dan label PR terbuka branch,
  sehingga seketat run PR.
- Check wajib `main` sendiri tidak bisa dipasang atau diuji: token tidak punya izin Administration
  (`docs/blockers.md`).
- Workflow `dev-*` (A.3.3 poin 9, P-006): `dev-rust` dan `dev-windows` menjalankan satu percobaan
  lewat `cargo xtask dev`. Input hanya lewat `env`, perintah Windows dari daftar tetap, dan hasil
  tanpa commit status. `dev-oracle` dibuat bersama harness referensi di P-012; sebelum itu tidak ada
  yang bisa diverifikasi.

## Alternatif

- Action komentar sticky pihak ketiga: ditolak; menambah kode pihak ketiga untuk hal yang dapat
  dilakukan `gh`.
- Setiap job memperbarui bagiannya sendiri di komentar: ditolak; job x64 dan ARM64 selesai hampir
  bersamaan dan saling menimpa.

## Konsekuensi

- PR dokumen kini juga menjalankan `ci-fast` (sekitar satu menit dengan cache).
- Setiap perubahan dependensi harus menyertakan `Cargo.lock` baru dari `autofix`.
