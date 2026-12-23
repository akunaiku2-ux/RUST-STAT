# PLATFORM-0008: Repository quality checks

- Status: accepted
- Date: 2026-12-23 (task P-007)
- Related: A.12, D.3, D.9; `platform/xtask/src/quality/`

## Context

D.9 asks for a typo checker, editorconfig, Markdown and link checks, the forbidden patterns of A.12
and `prompt-check`; D.3 adds YAML, JSON and TOML parsing, a secret scanner, a file-size limit and
`actionlint` or an equivalent. Two agents share the repository, so old findings in one agent's paths
must not block the other agent's PR (D.9: findings in another workstream's paths become Issues).

## Decision

- `cargo xtask quality`, also part of the `ci-guard` lane. A finding fails the run when the PR or
  push changes its file; in other files it becomes one warning per file and rule. A broken link also
  fails when the change removes files. Secrets, files that cannot be parsed, emoji in agent commits
  and a changed copy of an original document always fail.
- Third-party tools are version-pinned in `quality/tools.rs`: `typos` 1.53.0 and `rumdl` 0.4.3
  (Rust, installed with `cargo install --locked` when missing), `actionlint` 1.7.12 (Go, started
  with `go run`, verified by the Go checksum database). CI tools are not project code, so A.14 is
  not violated; D.3 itself names `actionlint` as a CI tool.
- `cargo install` runs without LTO and with 16 code generation units
  (`CARGO_PROFILE_RELEASE_LTO=off`, `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`): the tools' release
  profiles use full LTO, and building `rumdl` alone took 549 s. The tools run only in CI, so the
  speed of their binaries does not matter; with this setting it takes 144 s.
- `typos` checks only code and configuration (`.rs`, `.toml`, `.yml`, `.json`). Over the whole
  repository it reports more than a thousand Indonesian words as typos (`jurnal`, `sistem`).
  Indonesian words in code strings are listed in `_typos.toml`.
- `rumdl` uses `.rumdl.toml`: no line-length rule (MD013), and the two original documents are
  excluded. `rumdl` does not report `|` inside a code span in a table cell, although GitHub splits
  the cell there, so that rule is in `xtask`.
- The `.editorconfig` rules, name patterns, emoji, task markers without an Issue (in comments only),
  the 1 MiB size limit, parsing and secrets are written in Rust without new dependencies. The secret
  scanner recognises tokens with a provider-specific prefix; lines added by old commits only raise a
  warning, because history is not rewritten.
- `prompt-check` compares the git blobs of the two original documents with the recorded values; an
  `owner-update` PR must update both.

## Alternatives

- A third-party action for each tool: rejected; it adds third-party code that must be pinned, and
  its output does not reach CI Digest.
- `editorconfig-checker` (Go) and `lychee`: not needed; the rules used here are few, and relative
  links are already checked by `rumdl`. External links are not checked (they need the network and
  the result is unstable).

## Consequences

- The first `ci-guard` run without a cache builds `typos` and `rumdl` (several minutes); the `guard`
  cache keeps them for later runs.
- Upgrading a tool is a one-line change in `quality/tools.rs`.
