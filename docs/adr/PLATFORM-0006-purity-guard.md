# PLATFORM-0006: Penjaga kemurnian Rust

- Status: diterima
- Tanggal: 2026-12-23 (tugas P-030)
- Terkait: A.14, A.16, Issue #12

## Konteks

A.14.5 meminta `cargo xtask purity src|deps|exe|pkg|all`, tanpa daftar pengecualian di luar yang
diizinkan prompt. Dua hal di prompt perlu ditafsirkan: A.16 meminta `--locked` pada rilis (butuh
`Cargo.lock` yang di-commit, tetapi ekstensi `.lock` tidak ada di A.14.2), dan A.14.3 mengizinkan
crate berkunci `links` hanya lewat daftar putih ADR.

## Keputusan

### `purity src`

- Daftar putih A.14.2, ditambah **satu nama**: `Cargo.lock`. Berkas itu TOML yang dibuat Cargo,
  dibutuhkan `--locked` (A.16) dan sinkronisasi `autofix` (P-035).
- Berkas teks ditolak bila berisi byte NUL atau diawali `#!/`.
- YAML hanya di `.github/`; setiap `run:` harus satu pemanggilan `cargo xtask`; `script:` ditolak.
- Gambar paling besar 512 KiB; SVG tanpa `<script`; ikon vendor paling besar 1 MB seluruhnya.

### `purity deps`

Graf `cargo metadata --all-features` untuk `x86_64-pc-windows-msvc` dan `aarch64-pc-windows-msvc`,
digabung. Ketergantungan pengembangan ikut diperiksa (lebih ketat daripada yang diminta).

Ditolak:

- crate pembantu build C/C++/assembly (`cc`, `cmake`, `bindgen`, `pkg-config`, `nasm-rs`, dan
  sejenisnya);
- berkas `.c`, `.cc`, `.cpp`, `.cxx`, `.h`, `.hpp`, `.s`, `.asm` atau pustaka/biner jadi di paket
  crate yang bukan anggota workspace;
- `build.rs` yang menjalankan kompilator, assembler, atau `make`, atau membaca `CC`/`AR`;
- kunci `links`, kecuali dua kasus di bawah.

Daftar putih `links`:

1. **`windows-rs`** (pengecualian eksplisit A.14.3): nama `windows`, `windows-*`, atau `windows_*`
   **dan** `repository` di `https://github.com/microsoft/windows-rs`. Pustaka impor mereka hanya
   menyebut DLL sistem; `purity exe` memeriksa hasil tautnya.
2. **`rayon-core`** (Issue #12): `links = "rayon-core"` hanya mencegah dua salinan dalam satu graf.
   `rayon-core/build.rs` 1.13.0 hanya mencetak `cargo:rerun-if-changed`. Izin berlaku selama skrip
   build tidak memuat `rustc-link-lib`, `rustc-link-search`, atau `rustc-link-arg`, dan paket tidak
   memuat sumber atau biner non-Rust.

Entri baru daftar putih `links` memerlukan revisi ADR ini dengan bukti yang sama.

### `purity exe`

x64 atau ARM64, relokasi tidak dibuang, subsystem GUI, `HIGH_ENTROPY_VA`, `DYNAMIC_BASE`,
`NX_COMPAT`, `GUARD_CF`, tanpa direktori COM. Impor biasa dan tunda harus ada di daftar DLL sistem;
`vcruntime*`/`msvcp*` berarti CRT tidak statis. Sumber daya yang diawali `MZ` atau `#!` ditolak.
Manifes wajib: `PerMonitorV2`, `longPathAware`, `activeCodePage` UTF-8, `supportedOS` Windows 10/11,
`asInvoker`.

**Daftar DLL sistem masih sementara** (`SYSTEM_DLLS` di `platform/xtask`): P-010 menurunkannya dari
biner nyata dan merevisinya lewat ADR, sekaligus menambah pencatatan ukuran dan hash biner (A.14.5:
gagal bila berubah tanpa catatan).

### `purity pkg`

Hanya `Nalar.exe`, `portable.mode`, `LICENSE`, `THIRD_PARTY_LICENSES.txt`, `README-portable.txt`
(D.7). Zip dibaca sendiri (tanpa zip64 dan enkripsi; nama di header lokal harus sama dengan di
direktori pusat); entri ganda, program, atau skrip tersembunyi ditolak. Payload installer ditambah
di P-036.

## Alternatif

- Pustaka `zip` untuk membaca arsip: ditolak; kebutuhan hanya membaca entri `store`/`deflate`, dan
  pembacaan sendiri dapat menolak arsip yang menipu.
- Daftar pengecualian dalam berkas konfigurasi: ditolak (A.14.5 melarangnya).

## Konsekuensi

- `ci-fast` dan `ci-guard` menjalankan `purity src` dan `purity deps`; `ci-guard` berlaku juga untuk
  PR yang hanya mengubah dokumen.
- `purity exe` dan `purity pkg` baru diuji dengan biner nyata di P-010 (halo) dan P-036 (installer);
  `purity all` di `main` dipasang bersama jalur Windows (P-009/P-010).
- Pemeriksaan sumber bersifat heuristik teks. Jaring terakhir adalah `purity exe`, yang memeriksa
  biner yang benar-benar tertaut.
