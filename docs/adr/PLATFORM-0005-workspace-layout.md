# PLATFORM-0005: Tata letak workspace, toolchain, dan rustflags

- Status: diterima
- Tanggal: 2026-12-23 (tugas P-003)

## Konteks

Crate ditambahkan bertahap di `rust-core/`, `app/`, dan `platform/`, oleh dua agen. Cargo
memperlakukan glob anggota yang tidak cocok dengan apa pun sebagai jalur literal dan gagal
(`rust-lang/cargo`, `src/workspace/workspace.rs`, `members_paths`), jadi `members = ["app/*", ...]`
tidak dapat dipakai selama sebagian direktori belum ada.

## Keputusan

- `members = ["[apr]*/*"]` mencakup `app/*`, `platform/*`, dan `rust-core/*` sekaligus. Setiap
  direktori anak langsung dari ketiganya harus berupa crate. Crate baru AGEN-2 di `rust-core/`
  otomatis menjadi anggota tanpa mengubah `Cargo.toml` akar (milik AGEN-1).
- Setiap crate mewarisi field `[workspace.package]` dan memakai `[lints] workspace = true`.
- `rust-toolchain.toml` mem-pin Rust 1.100.1 (stabil pada 2026-12-22, terpasang di image runner)
  dengan rustfmt, clippy, serta target Windows MSVC x64 dan ARM64. Kenaikan versi lewat PR biasa.
- `.cargo/config.toml` memberi `+crt-static` dan `control-flow-guard` hanya untuk target Windows
  MSVC. Variabel `RUSTFLAGS` menimpa pengaturan ini, jadi workflow tidak boleh menyetelnya untuk
  build Windows. Hasil diverifikasi `purity exe` (P-030, P-010).
- PR Dependabot ditangani AGEN-1, kecuali yang mengubah jalur AGEN-2; itu ditangani AGEN-2.

## Konsekuensi

`cargo xtask` berada di `platform/xtask` dan ikut dikompilasi dengan lint workspace.
