# PLATFORM-0005: Workspace layout, toolchain and rustflags

- Status: accepted
- Date: 2026-12-23 (task P-003)

## Context

Crates are added step by step to `rust-core/`, `app/` and `platform/`, by two agents. Cargo treats a
member glob that matches nothing as a literal path and fails (`rust-lang/cargo`,
`src/workspace/workspace.rs`, `members_paths`), so `members = ["app/*", ...]` cannot be used while
some of these directories do not exist.

## Decision

- `members = ["[apr]*/*"]` covers `app/*`, `platform/*` and `rust-core/*` at once. Every direct
  child directory of the three must be a crate. A new crate of AGEN-2 in `rust-core/` becomes a
  member automatically, without changing the root `Cargo.toml` (owned by AGEN-1).
- Every crate inherits the fields of `[workspace.package]` and uses `[lints] workspace = true`.
- `rust-toolchain.toml` pins Rust 1.100.1 (stable on 2026-12-22, installed in the runner images)
  with rustfmt, clippy and the Windows MSVC targets for x64 and ARM64. Version upgrades go through a
  normal PR.
- `.cargo/config.toml` adds `+crt-static` and `control-flow-guard` for the Windows MSVC targets
  only. The `RUSTFLAGS` variable overrides these settings, so workflows must not set it for Windows
  builds. The result is verified by `purity exe` (P-030, P-010).
- AGEN-1 handles Dependabot PRs, except those that change AGEN-2's paths, which AGEN-2 handles.

## Consequences

`cargo xtask` lives in `platform/xtask` and is compiled with the workspace lints.
