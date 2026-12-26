# Derivation JSON Schema kontrak (P-008)

## Keputusan CORE: schemars 1.2.3

Sumber primer diperiksa langsung pada tag, bukan dari ingatan atau ringkasan pencarian:

- [tag `v1.2.3`](https://github.com/GREsau/schemars/tree/v1.2.3), commit
  `4791bb7352555d339e45658ca09c092ed9fa1f5d`;
- [`schemars/Cargo.toml`](https://github.com/GREsau/schemars/blob/v1.2.3/schemars/Cargo.toml):
  MIT, Rust 1.74 atau lebih baru, fitur default `derive` dan `std`;
- [`schemars_derive/Cargo.toml`](https://github.com/GREsau/schemars/blob/v1.2.3/schemars_derive/Cargo.toml):
  macro memakai `proc-macro2`, `quote`, `syn` dan `serde_derive_internals`;
- [lisensi MIT](https://github.com/GREsau/schemars/blob/v1.2.3/LICENSE).

Pilihan dinyatakan tepat sebagai `schemars = "=1.2.3"` dengan `default-features = false` dan fitur
`derive, std`. Fitur `preserve_order` tidak diaktifkan; representasi map default `serde_json` memberi
keluaran deterministik. Tree tag yang diperiksa tidak memuat `build.rs`. Ini bukan pengganti bukti
kompilasi dan inspeksi seluruh graph transitif: `purity deps` pada kedua target Windows dan CI exact-head
tetap menjadi gate.

## Arah kontrak dan keluaran

`SchemaSettings::draft2020_12()` dipilih secara eksplisit agar peningkatan dependency tidak diam-diam
mengubah draft. Request dan model SEM memakai kontrak deserialize; dataset, rows, result, katalog,
laporan validasi dan galat yang dikeluarkan engine memakai kontrak serialize. Pembedaan ini penting
karena `Option`, `default` dan `skip_serializing_if` mengubah himpunan field yang wajib.

Ownership memisahkan derive pada `rust-core/stat-contract` (CORE) dari generator `xtask`, berkas
`contracts/v1` dan validator (PLATFORM). Keduanya diselesaikan sebagai PR serial dengan sinkronisasi
`main` di antaranya; satu PR tidak mencampur trailer workstream. Pada catatan sumber ini belum ada
klaim schema ter-generate, validator lulus, atau P-008 DONE.
