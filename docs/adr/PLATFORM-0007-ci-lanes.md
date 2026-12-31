# PLATFORM-0007: CI lanes, CI Digest and autofix

- Status: accepted
- Date: 2026-12-23 (task P-035)
- Related: A.3.3 points 4 to 8; evidence in PR #19

## Context

The agent has no local toolchain and cannot read run logs. `main` has no branch protection yet
(checked with `gh api`: `protected=false`, no ruleset), but the owner may add it.

## Decision

- One workflow, `ci.yml`: `ci-fast` (Linux, including clippy for `x86_64-pc-windows-msvc`), then
  `ci-windows-x64` and `ci-windows-arm64` with `needs`. No `paths` filter; when only documents
  change, the Windows jobs are skipped (`cargo xtask changes`), so every check can be made required.
  Two jobs rather than a matrix, because a skipped matrix job reports under a name that is not
  expanded.
- `ci-digest` merges the digests of all jobs (artifacts) and the `ci-guard` result (checks API) into
  one `digest.json` and one PR comment; the comment is created on failure and updated afterwards. A
  single writer avoids races between jobs. `gh` on the runner is called from Rust.
- Builds use `--locked`. Because `cargo xtask` would first rewrite a stale lockfile, `Cargo.lock`
  must also stay unchanged during the run.
- `autofix.yml` runs only by dispatch and never on `main`. Changes to the other workstream's files
  are reverted. The result is pushed with `GITHUB_TOKEN`, then `ci.yml` and `ci-guard.yml` are
  dispatched. For that push GitHub creates `pull_request` runs with status `action_required`
  (waiting for a person's approval), so the dispatched runs give the result. No personal token is
  used.
- Check runs of `workflow_dispatch` are not counted on the PR: in PR #20 the rollup of `ae35160`
  was empty although the dispatched run was green. So dispatched runs write a **commit status** with
  the same name as the check: `ci-digest` for the `ci` jobs, the `ci-guard` job for itself. Skipped
  Windows jobs count as passed only when `ci-fast` passed. The dispatched `ci-guard` reads the title
  and labels of the branch's open PR, so it is as strict as the PR run.
- Required checks on `main` can neither be set nor tested: the token has no Administration
  permission (`docs/blockers.md`).
- `dev-*` workflows (A.3.3 point 9, P-006): `dev-rust` and `dev-windows` run one experiment through
  `cargo xtask dev`. Inputs only through `env`, Windows commands from a fixed list, results without
  commit statuses. `dev-oracle` is created with the reference harness in P-012; before that there is
  nothing to verify.
- P-006.1 adds the D.4 `upload_screenshot` boolean (default false). `xtask` removes cached PNGs,
  moves each fresh `smoke.png` out of the general artifact paths into `target/dev-screenshots/`, and
  writes source/byte/SHA-256 manifest evidence. The general artifact does not include that staging
  directory. No empty-manifest artifact is created. A separate conditional upload is gated by the
  Rust step's `screenshots_ready` output and fail-closed with `if-no-files-found: error`, so true
  requires fresh evidence and false uploads no screenshot. Separate by-name hosted downloads avoid
  v8's single-match pattern flattening; a verify step checks the stored bytes, manifest membership,
  sizes, and hashes rather than trusting only pre-upload staging. Keeping selection and validation in
  Rust avoids unsupported artifact-action exclusion syntax and shell logic in YAML.
- P-006.1 closeout: PR #139 merged as `c34f72cd76bd9e908d9664a94cb5229419cb4039` after exact-head,
  PR, hosted true/false/negative artifact runs, and merged-main CI/guard passed. DONE is limited to
  this upload/artifact contract; framework selection, visual approval, UIA, and performance remain
  outside it. Exact job and artifact identities are in `docs/progress/JOURNAL.md` and `LEDGER.md`.

## Alternatives

- A third-party sticky-comment action: rejected; it adds third-party code for something `gh` can
  do.
- Every job updating its own section of the comment: rejected; the x64 and ARM64 jobs finish at
  almost the same time and overwrite each other.

## Consequences

- Documentation PRs now also run `ci-fast` (about one minute with cache).
- Every dependency change must include the new `Cargo.lock` from `autofix`.
