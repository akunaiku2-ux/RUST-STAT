# Pengaturan GitHub untuk pemilik

Semua butir di bawah **opsional**: pekerjaan berjalan tanpa tindakan pemilik. Agen tidak punya izin
Administration pada token-nya, jadi butir yang memerlukan izin itu hanya bisa diterapkan pemilik.
Diverifikasi 2026-12-22 (tugas P-001) lewat `gh api`; bukti di `docs/research/github-platform.md`.

| Pengaturan | Status | Keterangan |
|---|---|---|
| Repositori publik | terpenuhi | `isPrivate=false`; Actions standar dan rilis gratis |
| Token menulis workflow | terpenuhi | `.github/workflows/` berhasil didorong |
| Menjalankan workflow manual (`workflow_dispatch`) | terpenuhi | run 50981036651 |
| Label Issue | terpenuhi | token boleh membuat label (P-003 melengkapinya) |
| Secret scanning (partner) dan push protection pengguna | terpenuhi (bawaan GitHub) | aktif otomatis pada repo publik |
| Workflow permissions read/write | belum, tidak wajib | setiap workflow menulis `permissions:` sendiri |
| Actions boleh membuat PR | belum, tidak wajib | agen membuka PR sendiri |
| Auto-merge | belum, tidak wajib | agen me-merge setelah check hijau |
| Hanya squash merge | tidak wajib | agen selalu memakai `--squash` (protokol P.7) |
| Hapus branch otomatis | sengaja tidak | branch sesi agen dipakai terus-menerus |
| Release immutability | biarkan mati | bawaannya mati (opt-in); token agen tidak bisa membacanya (403). Bila dinyalakan, rilis `nightly` bergulir gagal |
| Ruleset `main` | belum | lihat langkah di bawah |
| Dependabot alerts | belum | lihat langkah di bawah |
| Push protection tingkat repo | belum | lihat langkah di bawah |
| Pelaporan kerentanan privat | belum diperiksa | lihat langkah di bawah |

## Langkah bagi pemilik (bila ingin)

1. **Ruleset `main`**: Settings > Rules > Rulesets > New branch ruleset. Nama `main-protection`,
   Enforcement `Active`, Target `Include default branch`. Centang *Restrict deletions* dan
   *Block force pushes*. Centang *Require status checks to pass* **hanya setelah** nama check final
   tercantum di bagian "Check wajib" di bawah. Jangan mengaktifkan *Require a pull request
   approval* (tidak ada peninjau manusia).
2. **Dependabot alerts**: Settings > Advanced Security > Dependabot alerts > Enable.
3. **Push protection**: Settings > Advanced Security > Secret Protection > Enable, lalu
   *Push protection* > Enable.
4. **Retensi artefak** (opsional): Settings > Actions > General > Artifact and log retention: 7
   hari. Workflow proyek sudah menyetel `retention-days: 7` sendiri.
5. Jangan menonaktifkan *Allow squash merging* di Settings > General > Pull Requests.
6. **Pelaporan kerentanan privat**: Settings > Advanced Security > Private vulnerability reporting
   > Enable (dirujuk `SECURITY.md`).

## Check wajib

Nama check (kolom *job name*) yang boleh dijadikan wajib: `ci-guard`, `ci-fast`, `ci-windows-x64`,
`ci-windows-arm64`. Keempatnya melapor di setiap PR: untuk perubahan dokumen saja, job Windows
dilewati, dan job yang dilewati dihitung lulus. Run hasil dispatch (sesudah `autofix`) melaporkan
nama yang sama sebagai commit status. `ci-digest` hanya laporan; jangan diwajibkan.
