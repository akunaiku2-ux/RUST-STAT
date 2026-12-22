# Continuous integration

All workflow logic lives in Rust (`platform/xtask`); YAML only declares triggers, permissions,
runners and `cargo xtask` calls (master prompt A.14.2). `cargo xtask lint-workflows` enforces this.

## Workflows

| Workflow | Runner | Triggers | Purpose |
|---|---|---|---|
| `ci-fast` | `ubuntu-latest` | push to `main`, pull requests into `main`, manual | workflow lint, rustfmt, clippy (`-D warnings`), tests, rustdoc |

## Stack and caching

Only Rust/Cargo exists in the repository. The single cache is `Swatinem/rust-cache`, set up by
`actions-rust-lang/setup-rust-toolchain` (registry and `target/`, shared key `fast`). Nothing else
is cached.

## Quota and speed choices

- `push` only on `main`, `pull_request` only into `main`, `workflow_dispatch` for reruns: no
  duplicate runs for one pull request.
- `concurrency` cancels superseded runs of the same ref.
- `paths` filters skip the lane for documentation-only changes.
- Pull requests build the `dev` profile only; release builds belong to `main` and tags.
- Every job has `timeout-minutes` and minimal `permissions`.

## Reading CI results

Run logs are not available to the development agent through the API, so each lane publishes its
findings as annotations (`ci-fast digest N/M`), in the job summary and in
`target/digest/<lane>.json`. A failing lane lists every finding as
`level[code] file:line message`, with compiler suggestions after `help:`.

```text
gh api repos/<owner>/<repo>/actions/runs/<run>/jobs --jq '.jobs[].id'
gh api repos/<owner>/<repo>/check-runs/<job>/annotations
```

If `xtask` itself does not compile, the Rust problem matcher from the toolchain action still
annotates the compiler errors that carry a file location.

## Fixing CI

1. Read the digest and fix every listed finding in one commit.
2. Formatting differences are listed per hunk; match the `+` lines.
3. Run `cargo xtask ci fast` locally when a toolchain is available.
