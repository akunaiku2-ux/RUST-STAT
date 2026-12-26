# Exact-package audit: `miniz_oxide` 0.9.1 and locked `adler2` 2.0.1 (A-044)

Audit date: 2026-12-22 UTC. Scope: the packages locked by this repository, not upstream `master`,
not the separate C API at the upstream repository root, and not a search-result summary.

## Result and evidence boundary

The agent-actionable provenance, manifest, licence, relevant-source, locked-closure, RustSec,
GitHub Advisory, and exact-version OSV query checks for `miniz_oxide` and its locked `adler2`
dependency are complete to the boundary stated below. Both exact OSV responses were empty objects at
the recorded timestamp; that is point-in-time evidence, not a security certification. This is not an
MSRV compile or owner acceptance of A-044. A-044 remains **IN_PROGRESS** because owner visual,
accessibility, usability, realized-application, and final-record-head reviews remain open.

The `miniz_oxide` registry archive endpoint was accessed through the web retrieval tool at
<https://static.crates.io/crates/miniz_oxide/miniz_oxide-0.9.1.crate>; relevant package files were
inspected through the exact-version Docs.rs source browser and immutable release-commit files. The
`adler2` archive endpoint was accessed through all five decoded response chunks at
<https://static.crates.io/crates/adler2/adler2-2.0.1.crate>, and its complete runtime source was read
through Docs.rs. These decoded views are not reconstructable raw archives.

A direct `curl` from the sandbox failed during TLS negotiation for `miniz_oxide`. No binary `.crate`
was retained for either package, and no local raw-byte SHA-256 recomputation is claimed. The
authoritative registry checksums below match the official API and this repository's `Cargo.lock`;
for `miniz_oxide`, the registry index matches as well. That is distinct from a locally computed
archive hash.

## 1. Locked identity and checksums

| Item | Verified value |
| --- | --- |
| Workspace requirement | `miniz_oxide = "0.9.1"` in root `Cargo.toml`; used by `nalar-graphics` and `xtask` |
| Locked package | `miniz_oxide` 0.9.1, registry `https://github.com/rust-lang/crates.io-index` |
| `miniz_oxide` lockfile SHA-256 | `b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c` |
| `miniz_oxide` API/index checksum | The same value; index has `yanked = false`, `pubtime = 2026-03-13T00:19:26Z` |
| `miniz_oxide` API package | 70,519 bytes, version ID 2116675, published 2026-03-13T00:19:26.378812Z by `oyvindln` |
| Locked runtime closure | `miniz_oxide 0.9.1` -> `adler2 2.0.1`; no further locked dependency of `adler2` |
| `adler2` lockfile/API SHA-256 | `320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa` |
| `adler2` API package | 13,366 bytes, version ID 1596192, published 2025-06-09T22:31:53.608434Z by `oyvindln` |
| `adler2` API status | `yanked = false`, `rust_version = null`, edition 2021 |

Sources read directly:

- <https://crates.io/api/v1/crates/miniz_oxide/0.9.1>
- <https://crates.io/api/v1/crates/miniz_oxide/0.9.1/dependencies>
- <https://crates.io/api/v1/crates/adler2/2.0.1>
- <https://crates.io/api/v1/crates/adler2/2.0.1/dependencies>
- <https://github.com/rust-lang/crates.io-index/blob/master/mi/ni/miniz_oxide>
- `Cargo.lock` in this checkout.

`flate2` 1.1.11 is also present in the lockfile, but its locked dependency is `zlib-rs`; it is not
an additional `miniz_oxide` path and must not be counted as one.

## 2. Exact `miniz_oxide` provenance and manifest/MSRV

The archive's `.cargo_vcs_info.json` contains:

```json
{
  "git": { "sha1": "4e582392df3a739d2b0dfd2c537dc33e8942be38" },
  "path_in_vcs": "miniz_oxide"
}
```

That commit is the upstream release commit `bump version and update changelog`, dated
2026-03-13. Its manifest and licence files were read at that immutable revision:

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

### `miniz_oxide` 0.9.1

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

### `adler2` 2.0.1

The exact package contains `LICENSE-0BSD`, `LICENSE-MIT`, and `LICENSE-APACHE`, with expression
`0BSD OR MIT OR Apache-2.0`. The texts were read from
[Docs.rs](https://docs.rs/crate/adler2/2.0.1/source/), the decoded registry archive endpoint, and
immutable commit [`89a031a0f42eeff31c70dc598b398cbf31f1680f`](https://github.com/oyvindln/adler2/commit/89a031a0f42eeff31c70dc598b398cbf31f1680f).
The 0BSD notice names Jonas Schievink. Source-file SHA-256 values at that commit are:

| Release-commit file | SHA-256 of the upstream source file |
| --- | --- |
| `LICENSE-0BSD` | `861399f8c21c042b110517e76dc6b63a2b334276c8cf17412fc3c8908ca8dc17` |
| `LICENSE-MIT` | `23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3` |
| `LICENSE-APACHE` | `8ada45cd9f843acf64e4722ae262c622a2b3b3007c7310ef36ac1061a30f6adb` |

These source-file hashes are not archive hashes. `0BSD` is not explicitly present in this
repository's `deny.toml` allowlist, but the `OR` expression also offers MIT and Apache-2.0, which
are listed. That is a static licence-expression observation, not a claimed `cargo deny` pass.

## 4. Source relevant to the locked use

### `miniz_oxide` 0.9.1

The release-tree inventory has 14 Rust source files under the packaged `miniz_oxide/src/`
directory. The package source browser lists Rust source plus the manifest, lockfile, readme, VCS
metadata, and licence files; no `build.rs`, C/C++/assembly source, or native library is present in
that packaged crate directory. The upstream repository's separate root C API is outside this
package scope.

- [`src/lib.rs`](https://docs.rs/crate/miniz_oxide/0.9.1/source/src/lib.rs) has
  `#![forbid(unsafe_code)]` and conditional `no_std`; `deflate` is gated by `with-alloc`, while
  `inflate` is always present.
- [`src/shared.rs`](https://docs.rs/crate/miniz_oxide/0.9.1/source/src/shared.rs) uses
  `adler2::Adler32` when `simd` is disabled. `simd-adler32`, `serde`, and the Rust-internal
  `core`/`alloc` dependencies are optional and are not in Nalar's locked runtime closure. The
  default feature is `with-alloc`.
- Nalar graphics calls `compress_to_vec_zlib` at level 6 and
  `decompress_to_vec_zlib_with_limit` with the dimensions-derived output bound. `xtask` calls
  `decompress_to_vec_with_limit` for ZIP entries and rejects entries above its 512 MiB limit before
  decompression. The exact
  [`inflate/mod.rs`](https://docs.rs/crate/miniz_oxide/0.9.1/source/src/inflate/mod.rs)
  implementation caps vector growth at `max_size` and returns `TINFLStatus::HasMoreOutput` when the
  limit is reached. These are output-size bounds, not a claim of a wall-clock deadline or a general
  PNG/ZIP security boundary.
- Upstream [Issue #137](https://github.com/Frommi/miniz_oxide/issues/137), `miniz_oxide accepts
  invalid literal/length trees`, reports that a malformed stream accepted by miniz_oxide is rejected
  by zlib. [PR #190](https://github.com/Frommi/miniz_oxide/pull/190) rejects over-subscribed and
  invalid incomplete Huffman trees and adds the Issue #137 regression vector. Its merge commit is
  [`c40992ad6df8040794df767290ed0ffc45edc2e0`](https://github.com/Frommi/miniz_oxide/commit/c40992ad6df8040794df767290ed0ffc45edc2e0),
  included in 0.9.1. The PR API's post-image `src/inflate/core.rs` blob
  `322c4fc0ec8229ab60b48b3a33ab166ea7ee2331` is identical to the release-tree blob, and the release
  `tests/test.rs` contains `issue_137_reject_incomplete_litlen_tree`. This establishes the fix's
  presence in the release source, not exploitability in Nalar or the existence of an advisory ID.
- The release comparison from 0.9.0 contains nine commits, including the `simd-adler32` 0.3.8
  requirement and the wasm32 stack-allocation change. The locked version is therefore not the older
  0.9.0 source.

The release-commit source inventory and hashes were saved locally under
`target/miniz-oxide-0.9.1-upstream-inventory.json`; that ignored workpaper is not a substitute for
the public links above.

### Locked `adler2` 2.0.1

The package's [`.cargo_vcs_info.json`](https://docs.rs/crate/adler2/2.0.1/source/.cargo_vcs_info.json)
binds it to commit `89a031a0f42eeff31c70dc598b398cbf31f1680f` with an empty `path_in_vcs`.
The exact-commit `Cargo.toml` has Git blob `78ffd9a9d9ec0bb22dd11599f51fa92f926b3e87` and SHA-256
`077df9094ac86443a4d05305f74782bd237c1f15fa39640463e4c62e9e4a310a`; these are source-file
identities, not the registry archive checksum. The
[source index](https://docs.rs/crate/adler2/2.0.1/source/) and crates.io API identify two
runtime Rust files, `src/lib.rs` and `src/algo.rs`; the package also contains benchmark source,
manifests, documentation, and licences, but no `build.rs` or native library.

- [`src/lib.rs`](https://docs.rs/crate/adler2/2.0.1/source/src/lib.rs) has
  `#![forbid(unsafe_code)]` and conditional `no_std`. It implements `Adler32`, slice/reader APIs,
  and checksum/resumption tests. [`src/algo.rs`](https://docs.rs/crate/adler2/2.0.1/source/src/algo.rs)
  implements the chunked Adler-32 arithmetic. Both complete files were read through Docs.rs.
- The exact original manifest declares edition 2021, `0BSD OR MIT OR Apache-2.0`, default feature
  `std`, and optional Rust-internal `core` via `rustc-dep-of-std`; it declares no `rust-version`.
  `miniz_oxide` disables `adler2` default features, so this project's locked path uses `no_std` and
  the optional `rustc-std-workspace-core` package is absent from the project lockfile.
- The exact [README](https://docs.rs/crate/adler2/2.0.1/source/README.md) says support starts at
  Rust 1.56.0. Like the miniz changelog statement, this is not a declared manifest field or a
  compile-tested result; no Rust 1.56 build was run.
- No `unsafe` block, FFI, process execution, or native build script was found in the two runtime
  source files and manifest. This source review does not prove the absence of all defects.

Exact-commit source files and hashes were saved locally under
`target/adler2-2.0.1-source-records.json`; these are supporting workpapers, not raw archive evidence.

## 5. Advisories

The RustSec advisory database was queried directly at `main` commit
[`bc59f0e1a3b483937cc168f612e1fee83e0216ec`](https://github.com/RustSec/advisory-db/commit/bc59f0e1a3b483937cc168f612e1fee83e0216ec).
Its [recursive tree](https://github.com/RustSec/advisory-db/tree/bc59f0e1a3b483937cc168f612e1fee83e0216ec)
contained 2,806 entries with `truncated = false`; there is no `crates/miniz_oxide` or `crates/adler2`
advisory path.

[`RUSTSEC-2025-0056`](https://github.com/RustSec/advisory-db/blob/bc59f0e1a3b483937cc168f612e1fee83e0216ec/crates/adler/RUSTSEC-2025-0056.md)
exists for package **`adler`**, marked informational/unmaintained, and explicitly recommends `adler2`
as the alternative. It is not an advisory for `adler2` and was not misapplied to this lockfile.

The GitHub Advisory Database API was also queried directly on the audit date. Both exact-version
queries returned an empty JSON array:

- <https://api.github.com/advisories?affects=miniz_oxide@0.9.1&per_page=100>
- <https://api.github.com/advisories?affects=adler2@2.0.1&per_page=100>

No CVE, RUSTSEC, or GHSA identifier appears in the upstream Issue #137/PR #190 bodies or file diff,
and none is assigned here. Empty advisory results and absence from those upstream discussions are
not proof that no undisclosed defect exists.

### OSV point-in-time checks and exact API evidence

The public OSV list pages below were retrieved on the session audit date. Both displayed `No results`
with the crates.io ecosystem filter:

- <https://osv.dev/list?q=miniz_oxide&ecosystem=crates.io>
- <https://osv.dev/list?q=adler2&ecosystem=crates.io>

These package-name list results are corroborating point-in-time observations, not substitutes for an
exact name/version response. The exact queries were subsequently executed as
`POST https://api.osv.dev/v1/query` with these bodies:

```json
{"package":{"name":"miniz_oxide","ecosystem":"crates.io"},"version":"0.9.1"}
{"package":{"name":"adler2","ecosystem":"crates.io"},"version":"2.0.1"}
```

Direct sandbox POST attempts initially ended in transport EOF. GitHub rejected two earlier dispatches
with secondary rate-limit HTTP 403 at external sandbox timestamps `2026-12-26T08:37:03Z` (request
`BAF4:3DD9D2:1FF1FE7:3314F92:6B2F7CAF`) and `08:39:31Z` (request
`CA86:35837F:1F431D3:3257EFC:6B2F7D43`); neither created a run. One scheduled attempt after the
published quota reset then succeeded without a retry loop:

- [Run 51924752120](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/51924752120), head
  `7622ce9e907cc7c52b22ba2f24112b289b907a76`, completed successfully. Job 160540061777
  `a044-exact-osv-query` and all its steps succeeded; the three other conditional jobs were skipped,
  and the run uploaded no artifacts.
- The job published comment 8089150566 as `github-actions[bot]` at `2026-12-26T08:56:19Z`, with
  `queried_at=2026-12-26T08:56:16Z`. Independent local parsing verified both exact request bodies,
  response JSON types, and absence of `next_page_token`. The raw responses are preserved below; the
  temporary comment was then deleted during cleanup. External clock values remain source metadata and
  do not rewrite the session audit date above.

```text
package=miniz_oxide version=0.9.1
response={}
package=adler2 version=2.0.1
response={}
```

Thus each exact-version response contained no `vulns` array and no pagination token at that timestamp.
This supersedes the earlier “OSV unresolved” working status, but it does **not** prove that no
undisclosed defect exists and is not a line-by-line security certification.

These results cover the locked `miniz_oxide`/`adler2` closure, not optional `simd`/`serde` paths that
are absent from this project's lockfile. No `cargo deny` invocation was found in the current
workflows/xtask, and no local Rust toolchain is installed. Consequently this is direct database/API
inspection, not a claim that `cargo deny` ran successfully; `deny.toml` has `all-features = true`,
which is a separate configuration from the locked-runtime review above. Existing CI `purity deps`,
lockfile checks, and builds remain separate evidence.

## 6. Remaining acceptance work

No A-044 visual or realized-application gate is closed by this dependency audit. The owner still
needs to review the final-record-head artifacts and decide native 16 px legibility, fine regression
points, confidence band, accessibility/usability, realized contrast, hardware DPI, UIA, performance,
About/framework integration, and Windows resource embedding. The exact OSV result in section 5 is
point-in-time evidence, not a security certification. If the owner requires independent local
byte-for-byte archive hashes or actual Rust 1.60/1.56 MSRV builds, those remain separate explicit
verification actions; neither is silently claimed here.
