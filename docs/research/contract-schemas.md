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

### Audit lisensi dan advisory

Head boon `57cff87c6fc34eade71e82ca8adab95b3366b7b7` lulus guard `51987649060` dan CI lengkap
`51987646208` (fast `160738334933`, ARM64 `160740494201`, X64 `160740494263`, digest `160743265341`),
dengan nol failure annotation. Purity deps memeriksa 211 package pada kedua target Windows. Hash 30
artefak tetap `c70c96231ffa632ba4f676e558cdc6b9c2d79e7b1f83cca7ca9fc6b8963e7235` sebelum dan sesudah
pergantian validator.

Audit sementara memakai `cargo-deny 0.22.3`. Run `51989443829` melaporkan `bans ok`, `sources ok`,
tetapi `licenses FAILED` dan `advisories FAILED`. Finding lisensi ialah `borrow-or-share 0.2.4` berlisensi
MIT-0 melalui `fluent-uri 0.3.2 → boon 0.6.1 → xtask`. [Tag `v0.2.4`](https://github.com/yescallop/borrow-or-share/tree/v0.2.4),
commit `fa67a43ce36367757ace1824434b9edaa53f5a09`, dan
[LICENSE](https://github.com/yescallop/borrow-or-share/blob/v0.2.4/LICENSE) membuktikan MIT No Attribution:
OSI-approved, permisif, dan tidak mensyaratkan atribusi. ADR PLATFORM-0002 menempatkan allowlist pada
`deny.toml`; karena itu exception dibatasi tepat pada `borrow-or-share@0.2.4`, bukan MIT-0 secara global.
Run license-only `51989993576` kemudian selesai dengan `licenses ok` dan exit status 0.

Pemeriksaan range terhadap database RustSec resmi tidak menemukan advisory aktual pada paket baru:
`idna 1.1.0`, `url 2.5.9`, `zerovec 0.11.9`, `zerovec-derive 0.11.7`, dan `serde_json 1.0.157` berada pada
rentang patched. Candidate aktual yang ditemukan pada main maupun head ialah `chrono 0.4.46 /
RUSTSEC-2026-0543` (`unmaintained`); tidak ada candidate aktual baru pada paket validator. Notice itu
**tidak di-ignore** dan dicatat terpisah sebagai
[Issue #104](https://github.com/akunaiku2-ux/RUST-STAT/issues/104); migrasi chrono bukan scope P-008.
Run audit lengkap tidak diklaim hijau.

Boon 0.6.0 ditolak karena masih meminta `idna 0.5`, yang terkena RUSTSEC-2024-0421. Corvus ditolak karena
semua tag yang diperiksa memaksa `serde_json/preserve_order` dan `float_roundtrip`, mengubah feature
unification workspace. Validator JavaScript dan dependensi Git juga ditolak sesuai otomasi Rust dan
`unknown-git = "deny"`. Tidak ada exception purity, perubahan fitur serde_json, atau `deny_unknown_fields`.

Implementasi PLATFORM PR #105 merge sebagai `d766d392ced790b5f2b33c2a1536e70da7582c38`. Merged-main CI
`51992586845` (fast `160754029932`, ARM64 `160755748600`, X64 `160755749198`; digest skipped sesuai aturan
push) dan guard `51992586756` hijau dengan nol failure annotation. Closeout DONE ditulis dalam PR terpisah
dan baru berlaku di main setelah PR itu lulus serta merge. Full audit tetap tidak diklaim hijau karena
Issue #104; Issue #93 juga tetap terbuka.
