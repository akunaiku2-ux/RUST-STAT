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

## Keputusan PLATFORM: derivasi, fixture, dan validasi

Sumber primer validator diperiksa pada tag resmi, bukan dari ringkasan pencarian:

- [tag `rust-v0.30.0` jsonschema](https://github.com/Stranger6667/jsonschema/tree/rust-v0.30.0),
  commit `c594c9d51a36bae75b62b840b50eedd384976ad2`; MIT dan Rust 1.71.1 atau lebih baru.
- [`crates/jsonschema/Cargo.toml`](https://github.com/Stranger6667/jsonschema/blob/rust-v0.30.0/crates/jsonschema/Cargo.toml):
  fitur default adalah `resolve-http` dan `resolve-file`; HTTP menarik `reqwest`. PLATFORM memakai
  `jsonschema = "=0.30.0"` dengan `default-features = false`. Referensi schema yang dihasilkan bersifat
  internal dan metaschema Draft 2020-12 disediakan validator.
- [`meta::try_validate`](https://github.com/Stranger6667/jsonschema/blob/rust-v0.30.0/crates/jsonschema/src/lib.rs)
  mengembalikan nested result: kegagalan deteksi/referensi dan penolakan metaschema diperiksa terpisah.
  `Validator::is_valid` dan `iter_errors` dipakai untuk instance valid/invalid.
- `[bytecount](https://github.com/llogiq/bytecount)` snapshot `f06647f90a45ab302d9423dbe85019d595abf8c2`
  dan [SIMD `v0.8.0`](https://github.com/Nugine/simd/tree/v0.8.0) commit
  `d74c030d9dc4f3cae02146d1f497ff62726ef09a` menjadi target inspeksi karena graph validator memakai
  optimisasi SIMD. Inspeksi sumber bukan pengganti `purity deps`: bukti akhir harus berasal dari graph
  terkunci pada kedua target Windows di CI exact-head.

Generator berada di `platform/xtask/src/schema.rs` dan memakai `schemars` serta `stat-contract` yang sama
dengan CORE. Sepuluh root mencakup `ModelResult` dan `Issue` secara eksplisit di samping root gabungan.
Valid fixture berasal dari serialisasi nilai Rust nyata; invalid fixture adalah mutasi deterministik.
Semua valid fixture membawa `future_field` untuk membuktikan field tak dikenal tetap diterima. Tidak ada
`deny_unknown_fields` atau pengetatan enum yang ditambahkan oleh PLATFORM.

Kebijakan drift dipilih **selalu**, bukan hanya ketika diff menyentuh generator: `schemas-check`
meregenerasi di memori dan membandingkan setiap byte pada setiap `ci-fast` dan `ci-guard`. Dengan begitu
perubahan tipe CORE atau fixture-only tidak dapat melewati pemeriksaan. Pemeriksaan membaca nilai yang
benar-benar di-commit untuk metaschema, instance, dan serde; pemeriksaan terhadap nilai in-memory saja
tidak cukup. File hilang dan schema/fixture yatim juga menjadi finding.

Bukti kompilasi, resolved graph, determinisme, dan seluruh fixture dicatat di JOURNAL/LEDGER setelah run
exact-head selesai. Sebelum bukti itu ada, dokumen ini bukan klaim bahwa PLATFORM sudah lulus atau P-008
sudah DONE.
