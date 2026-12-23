# PLATFORM-0002: Lisensi Apache-2.0

- Status: diterima
- Tanggal: 2026-12-23 (tugas P-003)

## Konteks

Repositori publik dan belum punya lisensi. Prompt induk (D.9) menetapkan Apache-2.0 kecuali sudah
ada lisensi lain. Program penandatanganan gratis untuk sumber-terbuka (SignPath Foundation)
mensyaratkan lisensi yang disetujui OSI.

## Keputusan

Kode dan dokumen proyek berlisensi Apache-2.0 (`LICENSE`, teks dari API lisensi GitHub). Setiap
crate mewarisi `license = "Apache-2.0"` dari workspace.

## Konsekuensi

- Dependensi harus permisif dan kompatibel; daftar yang diizinkan ada di `deny.toml`.
- Aset pihak ketiga (ikon, font, data) dicatat dengan lisensinya sebelum masuk repo.
