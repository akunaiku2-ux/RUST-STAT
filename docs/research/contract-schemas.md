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

Percobaan pertama memakai `jsonschema =0.30.0` dengan `default-features = false`. Autofix
`51986539486` berhasil menghasilkan artefak dan `contract-schemas` pada guard `51986721424` lulus,
tetapi guard keseluruhan **gagal**: `fancy-regex 0.14.0` merupakan dependensi wajib dan paketnya
memuat fixture C `tests/oniguruma/test_utf8.c` serta `test_utf8_ignore.c`. Memilih engine `regex`
saat runtime tidak menghapus dependensi tersebut dari resolved graph. A.14 melarang allowlist purity
tanpa revisi owner, jadi validator diganti, bukan pemeriksaannya dilemahkan. Dua belas finding typos
untuk kata Indonesia juga dicatat dan ditangani melalui `[default.extend-words]` yang memang sudah
menjadi mekanisme repo.

Penggantinya diverifikasi pada sumber primer:

- [tag `v0.6.1` boon](https://github.com/santhosh-tekuri/boon/tree/v0.6.1), commit
  `a9a9852313e91220539c3273af901df9d0af7181`; MIT OR Apache-2.0 dan mendukung Draft 2020-12 serta
  official JSON Schema Test Suite.
- [`Cargo.toml`](https://github.com/santhosh-tekuri/boon/blob/v0.6.1/Cargo.toml) menetapkan dependensi
  library dan mengecualikan direktori tes dari paket. Ini bukan pengganti inspeksi resolved graph:
  `purity deps` pada kedua target Windows tetap menjadi gate.
- [`roots.rs`](https://github.com/santhosh-tekuri/boon/blob/v0.6.1/src/roots.rs#L70-L94) menunjukkan
  `create_root` memanggil validasi metaschema untuk resource non-`json-schema.org`.
  `Compiler::add_resource` dan `compile` dipakai pada URI unik `contracts.nalar.invalid`.
- [`loader.rs`](https://github.com/santhosh-tekuri/boon/blob/v0.6.1/src/loader.rs#L22-L26) mendefinisikan
  `UrlLoader`. Implementasi offline menolak setiap resource eksternal; self-test memastikan
  `CompileError::ValidationError` untuk `type: 12` dan `LoadUrlError` dari loader untuk `$ref` eksternal.
- `Schemas::validate` memeriksa instance valid/invalid setelah kompilasi. Serde independently
  memeriksa penerimaan dan penolakan fixture yang sama.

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

Bukti kompilasi, resolved graph, determinisme, dan seluruh fixture pada validator pengganti dicatat di
JOURNAL/LEDGER setelah run exact-head selesai. Sebelum bukti itu ada, dokumen ini bukan klaim bahwa
PLATFORM sudah lulus atau P-008 sudah DONE.
