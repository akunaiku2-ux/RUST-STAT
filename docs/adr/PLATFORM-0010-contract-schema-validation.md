# PLATFORM-0010: Contract schema validation

- Status: accepted
- Date: 2026-12-26 (task P-008)

## Context

P-008 requires Draft 2020-12 schemas derived from the A.7 serde types, deterministic artifacts, valid and
invalid fixtures, metaschema and instance validation, serde compatibility checks, and always-on drift
detection. The implementation must remain Rust-only, preserve additive unknown-field behavior, and satisfy
the repository's dependency purity and licence policies.

## Decision

1. CORE derives schemas with `schemars =1.2.3`; PLATFORM generates ten roots and twenty fixtures through
   `cargo xtask schemas` and compares every committed byte during every fast and guard run.
2. Runtime validation uses `boon =0.6.1`. Each schema is registered in memory with an offline loader;
   compilation checks the Draft 2020-12 metaschema and `Schemas::validate` checks both instances. Negative
   probes prove metaschema rejection and rejection of external references. Serde independently checks
   acceptance and rejection.
3. `borrow-or-share@0.2.4` is the only crate granted a MIT-0 licence exception. The exception is exact to
   that name and version in `deny.toml`; MIT-0 is not added to the global allow list. No purity exception,
   serde feature change, Git dependency, or `deny_unknown_fields` is introduced.

## Alternatives considered

- `jsonschema 0.30.0` compiled and validated the artifacts, but mandatory `fancy-regex` ships C fixtures
  and fails A.14.3. Runtime selection of another regex engine does not remove that package.
- `boon 0.6.0` still requires `idna 0.5`, affected by RUSTSEC-2024-0421; it is not a safe downgrade.
- Corvus requires `serde_json/preserve_order` and `float_roundtrip` on every inspected tag, changing
  feature unification across the workspace and the fidelity of production builds.
- JavaScript validation conflicts with Rust automation. `json-schema-check` and `es-regex` are not on
  crates.io, while `unknown-git = "deny"` rejects their Git dependencies.

## Evidence

- CORE PR #103 merged as `6070c02b39e0b83fc22d354a1f2a497c0378c9f8`.
- PLATFORM head `57cff87c6fc34eade71e82ca8adab95b3366b7b7` passed guard `51987649060` and complete CI
  `51987646208`: fast `160738334933`, ARM64 `160740494201`, X64 `160740494263`, digest `160743265341`.
- `cargo deny check licenses` run `51989993576` completed with `licenses ok` and exit status 0 using the
  exact exception. The earlier full audit `51989443829` identified the MIT-0 dependency and a separate
  pre-existing chrono advisory.
- `borrow-or-share` tag `v0.2.4`, commit `fa67a43ce36367757ace1824434b9edaa53f5a09`, declares MIT-0 and
  includes the MIT No Attribution text. It is OSI-approved and requires no attribution.
- `chrono 0.4.46 / RUSTSEC-2026-0543` was already present on main. It remains visible in Issue #104 and is
  not ignored; this ADR does not claim that a full `cargo deny check` is green.

## Consequences

The schema generator remains deterministic and additive. The licence exception is reviewable: an update
to `borrow-or-share` no longer matches the exact exception and therefore requires a new audit. The chrono
migration is separate work. Implementation merged as `d766d392ced790b5f2b33c2a1536e70da7582c38` and passed
merged-main CI `51992586845` and guard `51992586756`. The DONE record is limited to the P-008 schema scope
and takes effect on main only after the separate closeout PR passes; no full `cargo deny check` success is
claimed.
