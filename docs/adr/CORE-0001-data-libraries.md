# CORE-0001: Toolchain, CI and data libraries

- Status: accepted
- Date: 2026-12-23
- Task: C-001

## Context

C-001, as narrowed by the dual-agent protocol (P.14), fixes what the engine builds on: the
toolchain, what CI can do, and the libraries that read and write tabular and statistical files.
Numerical libraries belong to C-001M (AGEN-2). `PLATFORM-0009` already excluded Polars and
`polars-readstat-rs`, because they compile C.

## Decision

### Toolchain and CI

- Rust 1.100.1, the current stable release (published 2026-11-27), stays pinned in
  `rust-toolchain.toml` with `rustfmt`, `clippy` and both MSVC targets. Every chosen library
  declares an MSRV of 1.89 or lower, or none.
- Checks run in the Linux, Windows x64 and Windows ARM64 lanes of `PLATFORM-0007`. Experiments run
  through `dev-rust` and `dev-windows`, and `autofix` writes `Cargo.lock` and formatting
  (`docs/ci/README.md`).

### File libraries

`stat-data` keeps its own columnar storage (C-002, C-004); the libraries only read and write files.

| Format | Library | Licence | Notes |
|---|---|---|---|
| CSV, TSV | `csv` 1.4.0 | Unlicense OR MIT | |
| Text encodings | `encoding_rs` 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | UTF-8 and UTF-16 with BOM, Windows-1252 |
| XLSX, XLS, XLSB, ODS, read | `calamine` 0.40.0 | MIT | |
| XLSX, write | `rust_xlsxwriter` 0.107.0 | MIT OR Apache-2.0 | |
| Parquet | `parquet` 60.2.0 | Apache-2.0 | column API; `snap`, `flate2-zlib-rs`, `lz4`, `simdutf8` |
| SPSS `.sav`, `.zsav` | `ambers` 0.6.0 | MIT | read and write through `arrow` 57 |
| Stata `.dta`, read | `dta` 0.6.0 | MIT | releases 102 to 119 |
| Stata `.dta`, write | own code (C-005) | | see below |
| `.nalar` container | `zip` 9.10.1 | MIT | deflate only |
| SmartPLS `.splsm` | `quick-xml` 0.42.0 | MIT | the version `calamine` already uses |

- Parquet goes through the column API, without the `arrow` feature: `ambers` already brings `arrow`
  57, and the feature would add `arrow` 60 beside it.
- `dta` 0.6.0 cannot write value labels: it has no public constructor for a value-label set. C-005
  writes Stata files with its own code and checks them with the `dta` reader.

## Limitations

- Parquet files compressed with Zstandard or Brotli cannot be read. The `zstd` feature compiles C
  (`zstd-sys`), and a Rust backend is only proposed (arrow-rs#12775). `brotli-decompressor` 6.4.2
  ships a C file (`scripts/dict_corpus/harness.c`), which `purity deps` rejects. C-004 reports such a
  file with a message that asks for a Snappy-compressed copy.
- `ambers` and `dta` are young crates (first published in 2026), each published by one person. C-005
  tests them against reference files and replaces a reader that proves wrong with own code.

## Verification

- `rust-core/stat-data/tests/libraries.rs` writes and reads back CSV, XLSX (written by
  `rust_xlsxwriter`, read by `calamine`), ZIP, Parquet with every codec above, SPSS `.sav` and `.zsav`
  with labels and user-missing values, Stata with tagged missing values, text encodings and XML. It
  runs on all three lanes.
- `purity deps` covers both MSVC targets on the pull request.
- Every licence of the `x86_64-pc-windows-msvc` graph, listed by `cargo metadata` in run
  <https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/51291438016>, is covered by the allow list
  of `deny.toml`. `cargo deny check` itself enters CI with P-014.

## Consequences

- C-004 and C-005 move the libraries that they use from `[dev-dependencies]` to `[dependencies]`.
- `sav` is a word in `rust-core/stat-data/_typos.toml`; because a nested configuration replaces the
  root one, the file repeats the root words.
