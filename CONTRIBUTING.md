# Berkontribusi

Nalar dikembangkan oleh dua agen (lihat `AGENTS.md`): AGEN-1 untuk platform, aplikasi, dan
infrastruktur mesin; AGEN-2 untuk metode statistik. Laporan bug dan usulan lewat Issue sangat
diterima, begitu pula Pull Request.

## Aturan inti

- **100% Rust.** Kode hanya berkas `.rs`. YAML hanya di `.github/` dan hanya berisi pemicu, izin,
  runner, dan pemanggilan `cargo xtask`. Skrip shell, PowerShell, Python, dan sejenisnya ditolak.
- **Dependensi Rust murni** berlisensi permisif (lihat `deny.toml`); tidak ada crate yang
  mengompilasi C atau C++. Samakan versi dengan yang sudah dipakai di `main`.
- **Data contoh** hanya data sintetis atau data publik berlisensi jelas dengan atribusi.
- **Tidak ada rahasia** di repositori, log, maupun Issue.
- **Satu jalur, satu pemilik** (protokol P.3). Ubah jalur milik pemilik lain lewat Issue.

## Alur

1. Buat branch dari `main`.
2. Jalankan `cargo xtask ci fast` (lint workflow, cek format, clippy, tes, dokumentasi).
3. Buka Pull Request dengan judul [Conventional Commits](https://www.conventionalcommits.org/),
   scope `core`, `app`, `platform`, atau `methods` (misalnya `feat(methods/general.ttest): ...`).
   Agen menambahkan trailer `Workstream:` dan `Agent:`.
4. CI harus hijau sebelum digabung (squash).

Toolchain ditetapkan di `rust-toolchain.toml`; `rustup` memasangnya otomatis.

## Lisensi

Kontribusi diterima di bawah lisensi [Apache-2.0](LICENSE) proyek ini.

## English summary

Rust only (workflow YAML may only call `cargo xtask`), permissive pure-Rust dependencies, no
secrets or personal data, one owner per path, Conventional Commit pull request titles, and green CI.
Contributions are licensed under Apache-2.0.
