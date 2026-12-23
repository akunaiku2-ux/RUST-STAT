# PLATFORM-0001: Agent operating model, branch adaptation and CI feedback channels

- Status: accepted
- Date: 2026-12-22
- Task: P-001

## Context

The master prompt assumes an agent that can create topic branches (`core/*`, `app/*`,
`platform/*`), squash-merge and delete them, and read Actions logs. The execution platform differs:

1. The agent is bound to one session branch (`arena/207dea8f-rust-stat`); creating or pushing other
   branches is forbidden.
2. The sandbox has no Rust toolchain and cannot reach the official distribution hosts, crates.io,
   docs.rs or the blob storage that serves Actions logs and artifacts.
3. The GitHub token lacks the Administration and Secrets permissions (403 on those endpoints) but
   can push workflow files, dispatch workflows, merge pull requests and manage labels.

## Decision

1. **Mode MODE-GH.** All compilation, linting, testing and packaging happens in GitHub Actions.
   A local rustfmt compiled to WebAssembly (`@dprint/rustfmt`, outside the repository) is used only
   as a formatting pre-check; `cargo fmt --check` in CI is the authority. Unofficial binary
   toolchain redistributions on npm/PyPI are rejected for supply-chain reasons.
2. **Topic identity** is carried by the `Workstream:` commit trailer and the changed paths, not by
   branch names. The ownership guard (P-004) enforces that all commits of a pull request name one
   workstream and that the changed paths belong to it (shared paths excepted).
3. **Merging** uses merge commits, not squash merges, so the single session branch can always be
   fast-forwarded to `main` without rewriting history. The branch is never deleted. Pull request
   titles follow Conventional Commits, so the merge history stays readable.
4. **CI feedback** must be readable through `api.github.com`. The `xtask` digest publishes compact
   results as check-run annotations (at most 10 per level per step, 4096 characters each, so it
   packs several findings per annotation), a sticky pull request comment, the job summary and a
   `digest.json` artifact for humans.
5. **Runner labels**: `ubuntu-latest`, `windows-latest` and `windows-11-arm`, verified by probe run
   50981036651. The Rust toolchain is pinned in `rust-toolchain.toml` (1.100.1).
6. **P-002 bootstrap scope**: the repository is empty, so the CI optimisation task also creates the
   smallest workspace and `xtask` entry point its workflows need; P-003 and P-005 complete them.

## Consequences

- Required status checks, auto-merge and repository settings cannot be configured by the agent;
  they are listed with exact steps in `docs/OWNER_SETUP.md`.
- The agent verifies check results itself before merging.
- History on `main` contains merge commits plus the individual commits of each task.

## Amendment 2026-12-23 (dual-agent protocol)

The owner added `docs/agent/DUAL_AGENT_PROTOCOL.md`. Decision 3 is replaced: pull requests are
squash merged (protocol P.7), with the `Workstream:` and `Agent:` trailers in the squash commit
body. The session branch is kept and re-synchronised with `git merge origin/main`; no force push
and no `--auto`. "One task at a time" now means one `IN_PROGRESS` task per agent (protocol P.0).
Decision 2 still applies to AGEN-1: the guard reads the workstream from the trailer when the
branch has no ownership prefix.
