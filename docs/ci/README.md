# Continuous integration

All workflow logic lives in Rust (`platform/xtask`); YAML only declares triggers, permissions,
runners and `cargo xtask` calls (master prompt A.14.2). `cargo xtask lint-workflows` enforces this.
Decisions: `docs/adr/PLATFORM-0007-ci-lanes.md`.

## Workflows

| Workflow / job | Runner | Triggers | Purpose |
|---|---|---|---|
| `ci` / `ci-fast` | `ubuntu-latest` | push to `main`, pull requests into `main`, manual | workflow lint, purity, method registry, rustfmt, clippy (Linux and the x64 Windows target), tests, rustdoc, lockfile |
| `ci` / `ci-windows-x64` | `windows-latest` | after `ci-fast`, unless only documentation changed | clippy/tests, real exe smoke, standalone and structural `purity exe`, post-smoke `purity all` |
| `ci` / `ci-windows-arm64` | `windows-11-arm` | the same | the same, on ARM64 |
| `ci` / `ci-digest` | `ubuntu-latest` | after the lanes, on pull requests and manual runs | one sticky pull request comment and `digest.json` |
| `ci-guard` | `ubuntu-latest` | push to `main`, pull requests into `main` (also label and title edits), manual | workstream boundaries, purity, task ledgers, repository quality |
| `autofix` | `ubuntu-latest` | manual, on a branch | format, lock, apply compiler suggestions, push and run `ci` and `ci-guard` again |
| `dev-rust` | `ubuntu-latest` | manual | tests of one package or a filter, without a pull request |
| `dev-windows` | `windows-latest` or `windows-11-arm` | manual | the same natively on Windows, `ci windows`, `purity all`, or optional fresh screenshot evidence |

## Agent commands

```text
gh workflow run autofix.yml --ref <branch>     # formatting or Cargo.lock differences
gh workflow run ci.yml --ref <branch>          # run CI again without a new commit
gh workflow run dev-rust.yml --ref <branch> -f package=xtask -f filter=digest
gh workflow run dev-windows.yml --ref <branch> -f target=arm64 -f command="ci windows"
gh workflow run dev-windows.yml --ref <branch> -f target=x64 -f command="exe --smoke"
gh workflow run dev-windows.yml --ref <branch> -f target=arm64 -f command="exe --smoke" -f upload_screenshot=true
```

`autofix` commits as `github-actions[bot]` with the branch's `Workstream:` and `Agent:` trailers,
keeps only changes to files of that workstream and `Cargo.lock`, and never runs on `main`. Run
`git pull` before the next local commit. It is dispatchable from branches that contain
`autofix.yml`, so sync with `main` first.

For the bot's push GitHub only creates `pull_request` runs that wait for approval
(`action_required`); they need not be approved. GitHub does not count the check runs of dispatched
runs for a pull request, so those runs also set commit statuses named like the checks. `gh pr checks`
and the pull request page show these statuses.

## Experiments (`dev-*`)

`dev-rust` and `dev-windows` run one experiment on the chosen ref without a pull request, for
example whether a Windows API compiles or what a test measures. Inputs: `package` (empty: the whole
workspace), `filter`, `features`, `release`; `dev-windows` also takes `target` (`x64`, `arm64`),
`command` (`test`, `ci windows`, `purity all`, `exe --smoke`, `notices`, `portable`), and
`upload_screenshot` (boolean, default `false`). Tests run with `--nocapture`; the job summary and the
`dev-rust digest N/M` annotations show the findings and the last 100 output lines. The exe experiment
cleans only `nalar-windows` before linking, then uploads the real executable, `SHA256SUMS`,
`startup.json`, and `PURITY-REPORT.md`.

For screenshot evidence, `cargo xtask dev windows` first removes cached `smoke.png` files, then moves
fresh PNGs out of the general artifact paths into `target/dev-screenshots/` with a JSON manifest of
source paths, byte lengths, and SHA-256 hashes. The general artifact never includes that staging
directory, so the default `upload_screenshot=false` uploads no screenshot. No staging directory or
empty manifest is created when there is no PNG. When true, a separate
`dev-windows-<target>-screenshots` artifact is required (`if-no-files-found: error`) and is gated by
the `screenshots_ready=true` step output; an experiment that produces no fresh PNG fails instead of
silently reusing stale evidence or uploading an empty manifest. The job summary records the choice,
staged paths, sizes, and hashes. After upload, `actions/download-artifact` retrieves the stored
artifacts on the runner and `cargo xtask dev windows` with internal command `verify-artifacts`
checks the general artifact for leaked `smoke.png`, requires the screenshot artifact exactly when
requested, and compares every uploaded file, size, and SHA-256 with the manifest. Separate by-name
downloads keep paths deterministic when only the general artifact exists. These runs set no commit
status and never count as a check. Reference verification (`dev-oracle`) comes with the harness
(P-012).

## Repository quality

`cargo xtask quality` (part of `ci-guard`) checks spelling in code and configuration (`typos`),
Markdown and relative links (`rumdl`, `.rumdl.toml`), workflows (`actionlint`), `.editorconfig`,
parsing of YAML, JSON and TOML, secrets, file size, the forbidden patterns of master prompt A.12 and
the verbatim documents. A finding fails when the pull request changes its file and warns elsewhere.
Missing tools are installed at the versions pinned in `platform/xtask/src/quality/tools.rs`.
Decisions: `docs/adr/PLATFORM-0008-quality-checks.md`.

## Derived documents

`cargo xtask status` writes `docs/STATUS.md`, `docs/progress/METHODS-STATUS.md`, the status block
of `docs/agent/CONTEXT.md`, `docs/CHARTER.md` (part A of the master prompt, checked by
`prompt-check`) and `contracts/v1/method-registry.json` (the IDs of master prompt A.8, checked by
`registry-check`). Nobody edits them by hand. The `autofix` workflow runs it, so one dispatch at a
task boundary formats the code, locks dependencies and refreshes these documents. The open Issue
counts come from the GitHub API and only appear when the command runs in Actions.

`registry-check` also compares the actual `list_methods` response with the A.8 registry, optional
additions and an independent method registration. It checks IDs, priorities, tiers, families and
registration-derived `implemented`/`planned` status, then byte-compares the marked catalog blocks in
`STATUS.md` and `METHODS-STATUS.md`, including every per-ID row and separate addition counts. Catalog
`implemented` follows C-002 and means registered in the engine; it is not a claim of complete B.8 DoI,
independent reference verification or release readiness.

## Reading CI results

Run logs are not available to the development agents, so each lane publishes its findings as
annotations (`<lane> digest N/M`), in the job summary and in `target/digest/<lane>.json`. A failing
pull request also gets one comment (`CI Digest`) that lists every failing job, updated by later
runs. A failing lane lists every finding as `level[code] file:line message`, with compiler
suggestions after `help:`; formatting differences show as `-`/`+` hunks.

```text
gh api repos/<owner>/<repo>/issues/<pr>/comments --jq '.[].body'
gh api repos/<owner>/<repo>/actions/runs/<run>/jobs --jq '.jobs[].id'
gh api repos/<owner>/<repo>/check-runs/<job>/annotations
```

If `xtask` itself does not compile, only the Rust problem matcher of the toolchain action annotates
the errors that carry a file location. The action also sets `CARGO_BUILD_WARNINGS=deny`, so a Cargo
warning such as an unused dependency of `xtask` stops the job before any digest.

## Dependency lockfile

`Cargo.lock` is committed and the build steps use `--locked`. `cargo xtask` resolves dependencies
itself and would rewrite a stale lockfile first, so each lane also fails when its run changes the
committed file. After changing a dependency, dispatch `autofix` and pull its commit.

## Stack and caching

Only Rust/Cargo exists in the repository. The caches are `Swatinem/rust-cache`, set up by
`actions-rust-lang/setup-rust-toolchain` (registry, `target/` and installed tools; keys `fast`,
`guard` and `windows-<arch>`). Nothing else is cached.

## Quota and speed choices

- `push` only on `main`, `pull_request` only into `main`, `workflow_dispatch` for reruns: no
  duplicate runs for one pull request.
- `concurrency` cancels superseded runs of the same ref.
- Windows runners start only after `ci-fast` passed and only when something besides documentation
  changed.
- The current exe lane builds the `debug` profile on pull requests and `main`. `purity exe` and
  `purity all` accept `--profile debug|release`; a release baseline must be measured and annotated
  separately and never inherits the debug hash.
- Every job has `timeout-minutes` and minimal `permissions`; artifacts are kept for 7 days.

## Fixing CI

1. Read the digest and fix every listed finding in one commit.
2. Formatting differences: dispatch `autofix`, or match the `+` lines.
3. Run `cargo xtask ci fast` locally when a toolchain is available.
