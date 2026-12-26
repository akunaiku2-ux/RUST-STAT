# Exact-package audit: `miniz_oxide` 0.9.1 (A-044)

Audit date: 2026-12-22 UTC. Scope: the package locked by this repository, not upstream `master`,
not the separate C API at the upstream repository root, and not a search-result summary.

## Result and evidence boundary

The agent-actionable package provenance, manifest, licence, locked-source, and RustSec advisory
checks are complete to the boundary stated below. This is not a security certification, an MSRV
compile, or owner acceptance of A-044. A-044 remains **IN_PROGRESS** because the visual,
accessibility, usability, realized-application, and current-head artifact reviews remain open.

The exact registry archive endpoint was accessed through the web retrieval tool at
<https://static.crates.io/crates/miniz_oxide/miniz_oxide-0.9.1.crate>, and the same package was
inspected through the exact-version Docs.rs source browser and immutable release-commit files.
A direct `curl` from the sandbox failed during TLS negotiation, so no binary `.crate` was retained
and no local SHA-256 recomputation is claimed. The authoritative registry checksum below matches
both the registry index and this repository's `Cargo.lock`; this is distinct from a locally computed
archive hash.

## 1. Locked identity and checksum

| Item | Verified value |
| --- | --- |
| Workspace requirement | `miniz_oxide = "0.9.1"` in root `Cargo.toml`; used by `nalar-graphics` and `xtask` |
| Locked package | `miniz_oxide` 0.9.1, registry `https://github.com/rust-lang/crates.io-index` |
| `Cargo.lock` SHA-256 | `b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c` |
| crates.io API checksum | The same `b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c` |
| Registry index checksum | The same value; `yanked = false`, `pubtime = 2026-03-13T00:19:26Z` |
| crates.io package size | 70,519 bytes (`crate_size`), version ID 2116675 |
| Published | 2026-03-13T00:19:26.378812Z, publisher `oyvindln` |
| Locked runtime closure | `miniz_oxide 0.9.1` -> `adler2 2.0.1` only |
| `adler2` lockfile SHA-256 | `320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa` |

Sources read directly:

- <https://crates.io/api/v1/crates/miniz_oxide/0.9.1>
- <https://crates.io/api/v1/crates/miniz_oxide/0.9.1/dependencies>
- <https://github.com/rust-lang/crates.io-index/blob/master/mi/ni/miniz_oxide>
- `Cargo.lock` in this checkout.

`flate2` 1.1.11 is also present in the lockfile, but its locked dependency is `zlib-rs`; it is not
an additional `miniz_oxide` path and must not be counted as one.

## 2. Exact archive provenance and manifest/MSRV

The archive's `.cargo_vcs_info.json` contains:

```json
{
  "git": { "sha1": "4e582392df3a739d2b0dfd2c537dc33e8942be38" },
  "path_in_vcs": "miniz_oxide"
}
```

That commit is the upstream release commit `bump version and update changelog`, dated
2026-03-13. Its exact manifest and licence files were read at that immutable revision:

- <https://github.com/Frommi/miniz_oxide/commit/4e582392df3a739d2b0dfd2c537dc33e8942be38>
- <https://github.com/Frommi/miniz_oxide/blob/4e582392df3a739d2b0dfd2c537dc33e8942be38/miniz_oxide/Cargo.toml>
- <https://docs.rs/crate/miniz_oxide/0.9.1/source/.cargo_vcs_info.json>
- <https://docs.rs/crate/miniz_oxide/0.9.1/source/Cargo.toml>
- <https://docs.rs/crate/miniz_oxide/0.9.1/source/Cargo.toml.orig>

The original and normalized manifests both identify version 0.9.1, edition 2021, and licence
`MIT OR Zlib OR Apache-2.0`. The normalized manifest explicitly has `build = false` and disables
automatic lib/bin/example/test/bench targets. The original manifest excludes `benches/*` and
`tests/*`. Neither manifest declares `rust-version`; the crates.io API also reports
`"rust_version": null`.

The exact release [CHANGELOG](https://github.com/Frommi/miniz_oxide/blob/4e582392df3a739d2b0dfd2c537dc33e8942be38/CHANGELOG.md)
states in its 0.9.0 section: `The minimum rust version is now 1.60.` The 0.9.1 section does not
announce an MSRV change. Thus **1.60 is the upstream changelog's stated MSRV, not a declared
`rust-version` field and not a compile result**. This workspace declares Rust 1.100. No Rust 1.60
compile was run because the sandbox has no Rust toolchain.

For manifest provenance, the release-commit `miniz_oxide/Cargo.toml` has Git blob
`3e6c92cf688318aae5fd192e5d486b6115b6e6fc` and SHA-256
`99266263fe2cb880c3e84bf138d96789362aec0419cc222fdada012da7c12fab`.
These are source-file identities, not the registry archive checksum.

## 3. Licence files

The exact package contains `LICENSE`, `LICENSE-MIT.md`, `LICENSE-ZLIB.md`, and
`LICENSE-APACHE.md`; the texts were read from the exact Docs.rs package and the immutable release
commit. The expression is a choice of MIT, Zlib, or Apache-2.0, not a requirement to combine all
three. The repository's `deny.toml` allowlist includes MIT, Zlib, and Apache-2.0.

| Release-commit file | SHA-256 of the upstream source file |
| --- | --- |
| `LICENSE` | `4108245a1f2df9d4e94df8abed5b4ba0759bb2f9b40a6b939f1be141077ae50b` |
| `LICENSE-MIT.md` | `799e9ca9d179295ef372f25d3769cdda7d25bb2668add6a6a1e22d1e4c678b8d` |
| `LICENSE-ZLIB.md` | `0a54e647fe54104658b5e563c04c6f9edf251710e47bce692e0bd990a4ddaa39` |
| `LICENSE-APACHE.md` | `0d542e0c8804e39aa7f37eb00da5a762149dc682d7829451287e11b938e94594` |

The notices include the RAD Game Tools/Valve, Rich Geldreich/Tenacious Software, Frommi, and
oyvindln copyright lines. Required notices must travel with any distributed package; this audit
does not replace the release-level licence aggregation owned by P-014.

## 4. Source relevant to the locked use

The release tree has 14 Rust source files under the packaged `miniz_oxide/` directory. The package
source browser lists only Rust source plus the manifest, lockfile, readme, VCS metadata, and
licence files; no `build.rs`, C/C++/assembly source, or native library is present in that packaged
crate directory. The upstream repository's separate root C API is outside this package scope.

- `src/lib.rs` has `#![forbid(unsafe_code)]` and conditional `no_std`; `deflate` is gated by
  `with-alloc`, while `inflate` is always present.
- `src/shared.rs` uses `adler2::Adler32` when `simd` is disabled. `simd-adler32`, `serde`, and the
  Rust-internal `core`/`alloc` dependencies are optional and are not in Nalar's locked runtime
  closure. The default feature is `with-alloc`.
- Nalar graphics calls `compress_to_vec_zlib` at level 6 and
  `decompress_to_vec_zlib_with_limit` with the dimensions-derived output bound. `xtask` calls
  `decompress_to_vec_with_limit` for ZIP entries and rejects entries above its 512 MiB limit before
  decompression. The exact `inflate/mod.rs` implementation caps vector growth at `max_size` and
  returns `TINFLStatus::HasMoreOutput` when the limit is reached. These are output-size bounds,
  not a claim of a wall-clock deadline or a general PNG/ZIP security boundary.
- The 0.9.1 release includes upstream commit
  [`c40992ad6df8040794df767290ed0ffc45edc2e0`](https://github.com/Frommi/miniz_oxide/commit/c40992ad6df8040794df767290ed0ffc45edc2e0),
  which rejects incomplete Huffman trees with maximum code length greater than one and adds a
  regression vector. The release comparison from 0.9.0 contains nine commits, including the
  `simd-adler32` 0.3.8 requirement and the wasm32 stack-allocation change. The locked version is
  therefore not the older 0.9.0 source.

The release-commit source inventory and hashes were also saved locally during the audit under
`target/miniz-oxide-0.9.1-upstream-inventory.json`; that ignored local snapshot is supporting
workpaper evidence, not a substitute for the public links above.

## 5. Advisories

The RustSec advisory database was queried directly at `main` commit
[`bc59f0e1a3b483937cc168f612e1fee83e0216ec`](https://github.com/RustSec/advisory-db/commit/bc59f0e1a3b483937cc168f612e1fee83e0216ec).
Its [recursive tree](https://github.com/RustSec/advisory-db/tree/bc59f0e1a3b483937cc168f612e1fee83e0216ec)
contained 2,806 entries with `truncated = false`; there is no `crates/miniz_oxide` or `crates/adler2`
advisory path.

[`RUSTSEC-2025-0056`](https://github.com/RustSec/advisory-db/blob/bc59f0e1a3b483937cc168f612e1fee83e0216ec/crates/adler/RUSTSEC-2025-0056.md)
exists for package **`adler`**, marked informational/unmaintained, and explicitly recommends `adler2`
as the alternative. It is not an advisory for `adler2` and was not misapplied
to this lockfile. No `cargo deny` invocation was found in the current workflows/xtask, so this is a
direct database inspection, not a claim that `cargo deny` ran successfully. Existing CI
`purity deps`, lockfile checks, and builds remain separate evidence.

## 6. Remaining acceptance work

No A-044 visual or realized-application gate is closed by this dependency audit. The owner still
needs to review the current-head artifacts and decide native 16 px legibility, fine regression
points, confidence band, accessibility/usability, realized contrast, hardware DPI, UIA, performance,
About/framework integration, and Windows resource embedding. If the owner requires an independent
local byte-for-byte archive hash or an actual Rust 1.60/MSRV build, those remain separate explicit
verification actions; neither is silently claimed here.
