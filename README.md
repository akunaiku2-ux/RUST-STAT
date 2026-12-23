# Nalar

**Data, dinalar.** Aplikasi desktop Windows 11 untuk statistik, ekonometrika, inferensi kausal,
dan PLS/CB-SEM, ditulis seluruhnya dalam Rust.

## Status

**Belum ada aplikasi yang bisa diunduh.** Yang sudah ada di repositori ini adalah fondasi:
workspace Rust, CI di GitHub Actions, penjaga kemurnian Rust, penjaga batas alur kerja,
pemeriksaan kualitas repo, dan awal pustaka numerik. Kemajuan per tugas ada di
[docs/STATUS.md](docs/STATUS.md).

## Filosofi

Analisis data adalah bernalar yang disiplin oleh bukti, bukan sekadar menekan tombol yang
menghasilkan angka.

| Prinsip | Arti |
|---|---|
| **Jernih** | Hierarki visual tegas, tabel rapi, pesan yang manusiawi. |
| **Jujur** | Ketidakpastian, asumsi, dan tingkat verifikasi tiap metode ditampilkan; yang belum ada tampil sebagai "Segera hadir". |
| **Ringan** | Satu berkas portabel, luring penuh, cepat dan hemat pada laptop sederhana. |
| **Tertib** | Hasil deterministik dan dapat diulang; referensi pada setiap metode; jejak audit di repo. |

Cakupan yang dituju ialah registri 882 ID metode (143 prioritas P1, 313 P2, 426 P3) di bagian A.8
[piagam kerja](docs/CHARTER.md).

## Menjalankan di Windows 11

Belum ada rilis. Rancangan distribusinya (portabel-pertama):

- `Nalar.exe` tunggal yang berjalan tanpa instalasi, dan arsip `.zip` portabel; installer
  `Nalar-Setup.exe` hanya pilihan tambahan.
- Mode portabel (berkas `portable.mode` di samping `Nalar.exe`, atau argumen `--portable`)
  menyimpan seluruh data di folder `NalarData` di sampingnya. Tanpa itu data berada di
  `%APPDATA%\Nalar` dan `%LOCALAPPDATA%\Nalar`.
- Build x64 dan ARM64. Rilis Nightly bergulir diperbarui setiap `main` hijau.

Selama belum ditandatangani, Windows SmartScreen akan menampilkan "Windows protected your PC";
lanjutkan lewat "Run anyway" hanya setelah mencocokkan SHA-256 berkas dengan `SHA256SUMS`. Bila
Smart App Control aktif, Windows dapat memblokir berkas tanpa tanda tangan
([Microsoft: reputasi SmartScreen](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)).
Panduan lengkap: [docs/TESTING.md](docs/TESTING.md).

## Kemurnian Rust

Seluruh kode di repo adalah Rust. Kode yang berjalan di dalam biner dikompilasi dari Rust: tanpa
DLL pihak ketiga, tanpa .NET, tanpa C atau C++ pihak ketiga dalam graf dependensi. Pustaka C
runtime MSVC ditautkan statis; seperti `link.exe` dan Windows SDK, ia bagian dari toolchain, bukan
kode proyek. CI menegakkannya, dan Anda dapat memeriksanya sendiri:

```sh
cargo xtask purity all
```

Perintah itu memeriksa berkas sumber dan graf dependensi. Setelah ada biner:
`cargo xtask purity all --exe <berkas.exe> --pkg <folder atau zip>`.

## Struktur repo

| Folder | Isi |
|---|---|
| `rust-core/` | mesin statistik dan data |
| `app/` | aplikasi desktop (belum ada) |
| `platform/` | `xtask` (otomasi build, CI, pemeriksaan) dan layanan Windows |
| `contracts/`, `qa/` | kontrak antarbagian dan pengujian (belum ada) |
| `docs/` | piagam, status, keputusan (ADR), riset, literatur |
| `.github/` | workflow yang hanya memanggil `cargo xtask` |

## Membangun

Versi toolchain dipatok di `rust-toolchain.toml`; `rustup` mengunduhnya otomatis.

```sh
cargo xtask ci fast
```

`cargo xtask help` menampilkan perintah lain. Cara membaca hasil CI: [docs/ci/README.md](docs/ci/README.md).

## Cara kerja

Proyek dikerjakan dua agen AI di bawah arahan pemilik: AGEN-1 (platform, aplikasi, dan
infrastruktur mesin) dan AGEN-2 (metode statistik). Aturannya di [AGENTS.md](AGENTS.md),
antreannya di `docs/progress/`. Laporan bug dan usulan diterima lewat Issue; lihat
[CONTRIBUTING.md](CONTRIBUTING.md) dan [SECURITY.md](SECURITY.md).

## Lisensi

[Apache-2.0](LICENSE).

## Kebijakan penandatanganan kode

Belum ada rilis, sehingga belum ada biner yang ditandatangani. Jalur penandatanganan gratis untuk
proyek sumber terbuka akan diputuskan sebelum rilis stabil pertama; status tanda tangan tiap rilis
akan dicantumkan apa adanya, dan setiap rilis disertai `SHA256SUMS`.

## English summary

Nalar ("reason" in Indonesian) is a Windows 11 desktop application for statistics, econometrics,
causal inference and PLS/CB-SEM, written entirely in Rust. There is no release yet: the repository
holds the build, CI and quality infrastructure and the first numerical code. Apache-2.0.
