# PLATFORM-0009: Where research overrides the master prompt

- Status: accepted
- Date: 2026-12-23
- Task: R-001

## Context

A.3.6 point 20 requires every claim the prompt asks to verify to be checked, and reality to win
over the prompt when a claim is refuted or has changed. `docs/research/verified-claims.md` lists all
claims. This record covers the ones that change later work. A.14 is not affected: it is the owner's
rule, and several items below follow from applying it.

## Decision

1. **No Polars and no `polars-readstat-rs`.** Every Polars variant compiles code with `cc`
   (`stacker`, `psm`), which A.14.3 and `deny.toml` forbid, and `polars-readstat-rs` is Apache-2.0
   rather than MIT and also compiles C. `stat-data` uses its own columnar store and the pure-Rust
   readers listed in `rust-data-libraries.md`; `CORE-0001` picks them (C-001).
2. **Parquet without `zstd`.** Reading and writing use `snap`, `lz4`, `brotli` and gzip. A zstd file
   is reported as unsupported until `parquet` has a Rust backend (arrow-rs#12775).
3. **UI candidates are evaluated as they are today:** `egui`/`eframe` 0.38 (not 0.37), GPUI 0.3.0
   (released on crates.io, but its Windows platform compiles C++ through `vswhom-sys`, so it fails
   A.14.3 now). No other project was found that runs NVDA against an `egui` application in CI, so
   the project verifies accessibility itself (A-032, P-022).
4. **Right-to-left text stays unsupported.** Some Rust text stacks handle bidirectional text, but
   `egui` does not reorder it.
5. **Attestations use `actions/attest`** (P-037); `attest-build-provenance` only wraps it.
6. **Signing** stays as in the prompt for an individual in Indonesia: unsigned by default, SignPath
   Foundation after a first release. The Microsoft Store (MSIX, free, re-signed by Microsoft) is an
   additional channel the owner may choose later (P-038 records it).

The remaining changed or refuted claims (`embed-manifest` 1.5.1, per-minute prices for private
repositories, a maintained `msi` crate, more organisation countries for Artifact Signing, commit
statuses for dispatched runs) change no decision beyond what `PLATFORM-0007` already records.

## Consequences

- C-001 starts from `rust-data-libraries.md` instead of Polars.
- A-001 and A-009 start from `rust-windows-ui.md`.
- A rejected library may be reconsidered only with a new ADR showing that its dependency closure
  passes `cargo xtask purity` for both targets.
