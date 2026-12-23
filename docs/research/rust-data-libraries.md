# Pure-Rust data, file and numerical libraries (R-001 topic d)

Date: 2026-12-23. Input to `CORE-0001` (C-001). Linear algebra, distributions and optimisation are
AGEN-2's decision, `METHODS-0001` and `methods-foundation-numerics.md`; they are listed here only
for completeness.

## Queries

- crates.io searches "spss" and "stata dta"
- Dependency closures computed from the crates.io index for both Windows MSVC targets, with
  default features unless noted

## Sources opened

- crates.io index (`rust-lang/crates.io-index`); crates.io records of `polars-readstat-rs`,
  `ambers`, `dta`
- `Cargo.toml` and licence files of each project
- `apache/arrow-rs` `parquet/src/compression.rs` and
  [issue #12775](https://github.com/apache/arrow-rs/issues/12775) (open)
- [`ambers`](https://github.com/albertxli/ambers) and [`dta`](https://github.com/almus-the-dan/dta)

## Data and files

"Clean" means no `links` key and no native build dependency in the closure.

| Need | Crate | Version (date) | Licence | Pre-screen | Verdict |
|---|---|---|---|---|---|
| DataFrame | `polars` | 0.55.2 (2026-08-06) | MIT | every variant pulls `stacker` and `psm` (`cc`); `lazy` adds `ring`, `blake3`, `lz4-sys`, `zstd-sys` | rejected: `deny.toml` bans `cc` |
| SAS, Stata, SPSS with Polars | `polars-readstat-rs` | 0.27.1 (2026-11-25) | Apache-2.0 | `lz4-sys`, `zstd-sys`, `ring` and more | rejected |
| SPSS `.sav`/`.zsav` | `ambers` | 0.6.0 (2026-11-17) | MIT | clean; read and write; uses `arrow` 57 | candidate, young (created 2026-02) |
| Stata `.dta` | `dta` | 0.6.0 (2026-05-15) | MIT | clean; reads and writes versions 102 to 119 | candidate, young |
| XLSX read | `calamine` | 0.40.0 (2026-12-07) | MIT | clean | use |
| XLSX write | `rust_xlsxwriter` | 0.107.0 (2026-12-21) | MIT OR Apache-2.0 | clean | use |
| CSV, TSV | `csv` | 1.4.0 (2025-10-17) | Unlicense OR MIT | clean | use |
| Text encodings | `encoding_rs` | 0.8.44 (2026-10-30) | (Apache-2.0 OR MIT) AND BSD-3-Clause | clean | use |
| XML (`.splsm`) | `quick-xml` | 0.43.0 (2026-12-20) | MIT | clean | use |
| ZIP (`.nalar`) | `zip` | 9.10.1 (2026-12-22) | MIT | clean with `deflate` | use |
| Parquet | `parquet` | 60.2.0 (2026-11-21) | Apache-2.0 | clean with `snap`, `lz4`, `brotli`, gzip; `zstd` means `zstd-sys` | use without `zstd` |

Compression and images are clean: `miniz_oxide` 0.9.1 (MIT OR Zlib OR Apache-2.0), `brotli` 9.1.6
(BSD-3-Clause AND MIT), `lz4_flex` 0.14.2 (MIT), `snap` 1.1.2 (BSD-3-Clause), `ruzstd` 0.9.1
(MIT), `png` 0.18.1 (MIT OR Apache-2.0), `tiny-skia` 0.12.0 (BSD-3-Clause), `resvg` 0.51.0
(Apache-2.0 OR MIT).

## Numerics (decided in `METHODS-0001`)

- `faer` 0.24.4 is clean only without default features; not used.
- `nalgebra` 0.35.0 (Apache-2.0), `statrs` 0.19.1 (MIT) and `argmin` 0.11.0 (MIT OR Apache-2.0) are
  clean; not used.
- `dashu` 0.6.4 (MIT OR Apache-2.0) and `astro-float` 0.9.6 (MIT) are clean candidates for the
  high-precision reference implementation.

## Decisions

Recommendations for C-001:

- Build a small columnar store in `stat-data` instead of Polars.
- Read and write with `csv`, `calamine`, `rust_xlsxwriter`, `parquet` (no `zstd`), `dta`, `zip` and
  `quick-xml`.
- For SPSS, weigh `ambers` against our own reader and writer: `ambers` brings `arrow` 57 while
  `parquet` 60 brings `arrow` 60.
- Report a zstd-compressed Parquet file with a clear message until `parquet` gets a Rust zstd
  backend (arrow-rs#12775).

## Confidence and uncertainties

Versions, licences and `links`: high. The index cannot show packaged C or assembly sources, and no
crate here has been compiled for the two targets yet; C-001 does that in CI with `cargo deny` and
`purity deps`. File-format coverage of `ambers` and `dta` is from their own documentation and needs
test files.
