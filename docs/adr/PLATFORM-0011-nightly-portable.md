# PLATFORM-0011: portable Nightly distribution

- Status: implementation is present on this branch; hosted acceptance and publication evidence are in progress (task P-041)
- Date: 2026-12-29
- Related: A.18, D.4 `nightly.yml`, D.7 point 6, P-010 and the later P-014/P-036/P-037 tasks

## Context

P-009/P-010 produced and checked a Windows halo executable. At the start of P-041 there was no
portable package, portable data-location implementation, release-profile measurement, or Nightly
workflow. The current program is still the hello window, not the statistical application. P-041
makes that existing halo downloadable without pretending that the application shell or statistical
checklist exists.

Primary sources inspected before implementation:

- GitHub, [events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run):
  `workflow_run` runs for every conclusion, supports a `main` branch filter, and its payload carries
  the triggering run and head SHA. A successor must check the conclusion itself.
- GitHub, [workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
  and [token permissions](https://docs.github.com/en/actions/concepts/security/github_token):
  permissions not named by a job are disabled, `contents: write` permits releases, and events caused
  by `GITHUB_TOKEN` normally do not start another workflow.
- GitHub, [managing releases](https://docs.github.com/en/repositories/releasing-projects-on-github/managing-releases-in-a-repository)
  and the Releases REST documentation: prereleases and release assets are managed independently;
  immutable releases must be detected rather than assumed writable.
- `zip-rs/zip2` [9.10.1 manifest](https://github.com/zip-rs/zip2/blob/v9.10.1/Cargo.toml) and
  [writer](https://github.com/zip-rs/zip2/blob/v9.10.1/src/write.rs): the already locked crate can
  write ZIP with default features disabled and the Rust zlib backend; `ZipWriter::finish` must not
  be discarded because finalisation can fail.
- Cargo, [metadata output](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html):
  `--filter-platform` narrows the resolve graph and `dep_kinds` distinguishes normal, build and dev
  edges.
- Embark Studios, [cargo-about 0.9.3](https://github.com/EmbarkStudios/cargo-about/tree/0.9.3) and
  [generate documentation](https://embarkstudios.github.io/cargo-about/cli/generate/index.html):
  the pinned external build tool can fail on an unresolved licence, select targets, omit dev edges,
  and write output from a template. It is a runner tool, not a dependency of Nalar.exe.

## Decision

### Bounded product scope

P-041 distributes the **current Windows halo**. It implements data-location selection, write-failure
fallback, build identity in the window title, portable ZIP creation, release measurement, automated
publication, and post-publication download checks. The existing A-013 shell, A-038 command/menu
registry, and P-031 host services remain responsible for the full About/Settings pages, Help menu,
clipboard diagnostics, and statistical owner checklist. Their absence is recorded in release notes
and must not be described as a completed statistical application. Installer P-036, winget and the
general portable-package completion in P-037, stable releases/RRG, signing, and unrelated UI or
statistical work are not absorbed by this task.

The minimal notice generation needed to make this halo package distributable covers the normal and
build graph of `nalar-windows` for the two Windows targets plus the already reviewed Fluent/Inter
asset notices. It does not mark the repository-wide P-014 audit DONE.

### Data locations and fallback

A platform-owned, testable Rust module resolves the executable directory, exact `--portable` argument,
and adjacent `portable.mode` marker. Portable settings and local state both live below adjacent
`NalarData`; standard settings use `%APPDATA%\Nalar` and standard local state uses
`%LOCALAPPDATA%\Nalar`. Missing standard variables are errors, never a silent portable fallback.

Startup creates the selected directories and writes a small truthful runtime report. If portable
initialisation fails, the application retries in standard mode and records/displays a warning; it
does not crash or silently continue with an unwritable portable path. The normal window title carries
version, full commit, build date, architecture, and `NIGHTLY` when those compile-time values are
supplied by the release build.

Hosted verification runs the real executable in portable-marker, `--portable`, standard, and forced
portable-write-failure cases. A host-side snapshot covers a clean sandbox, a different working
directory, and canary APPDATA/LOCALAPPDATA/TEMP/TMP directories. Only additions or changes below the
portable `NalarData` are allowed in portable mode. This is evidence about writes observable in the
controlled sandbox, not a claim to have audited every Windows system location. The forced failure uses
an obstructing `NalarData` file; it tests the fallback path but is not represented as an ACL/read-only
test.

### Package and notices

`cargo xtask portable` uses the locked pure-Rust `zip` crate with default features disabled and only
the zlib-rs deflate backend. It writes exactly `Nalar.exe`, an empty `portable.mode`, `LICENSE`,
`THIRD_PARTY_LICENSES.txt`, and a bilingual `README-portable.txt`, with stable entry order and
timestamps. The independent existing `purity pkg` reader checks the resulting bytes; the test then
extracts those bytes without an installer and launches the extracted executable.

A pinned `cargo-about` 0.9.3 runner tool generates structured dependency JSON with `--locked
--fail` for each Windows target, with dev dependencies omitted. Rust validates that graph against
independent `cargo metadata`, renders the plain-text notice below `target/`, and appends the
reviewed asset notice. Both JSON inputs are retained as hosted evidence; a mismatch reports node
features and incoming edges. Missing licence information fails packaging; no placeholder notice is
accepted.

### Release profile and baselines

The workspace release profile is explicit: opt-level 3, thin LTO, one codegen unit, unwind panic,
and safe stripping subject to PE inspection. Debug and release artifacts use different directories
and different typed baseline rows. P-010 debug values are never copied into release rows.

Nightly compile-time metadata contains commit/date/run identity, so its bytes intentionally change
between commits and runs. A fixed cross-commit release hash gate would therefore be false. Release
baseline rows are **reference measurements**, with size/hash/startup and hosted run evidence; the
complete release check still validates PE structure/imports/resources and requires `startup.json` to
match the exact current binary. It reports the reference values but does not reject a changed Nightly
hash solely because dynamic metadata changed. The active `...-002` references came from complete
`e4da6cb` development portable runs; the initial `...-001` rows remain explicit history in
PLATFORM-0006. The debug exact size/hash gate also remains intact, with a separately annotated P-041
revision for the intentional portable product changes. Neither kind of row is silently rebased or
claims final-head Nightly acceptance.

### Workflow and publication

`nightly.yml` is triggered by completed `ci` on `main` and by manual dispatch. A dispatch defaults to
a dry run. Build jobs use the triggering head SHA, never an unverify moving branch tip. Before any
publish, Rust code checks the triggering CI conclusion, `main`/push identity, exact head SHA, and a
successful `ci-guard` check for that same SHA. Both architectures must build and pass their real
portable/release checks before the publish job starts.

Only the publish job receives `contents: write` (plus artifact-read permission where required).
Release concurrency is shared and has `cancel-in-progress: false`. The rolling `nightly` prerelease
and its tag are moved to the verified commit; canonical assets are replaced with `--clobber`, and
unexpected old assets are removed rather than accumulated. `SHA256SUMS` covers all four architecture
assets and `BUILD-INFO.txt` records full commit, UTC date, CI run ID/attempt, target and run URL.

GitHub does not offer an atomic multi-asset/tag transaction. Publication is therefore followed by a
fresh download of the public URLs, hash and purity checks, and another real portable launch on each
Windows architecture. Any mismatch fails the workflow and is reported honestly; the implementation
does not claim atomic visibility during replacement. Immutable-release settings or permission errors
stop publication rather than being bypassed.

The implementation exposes `nightly verify`, `build`, `assemble`, `publish`, and `verify-download`. The first verify job exports one build timestamp and guard run ID to both
architectures. Build metadata binds the exact SHA, CI attempt, guard, Nightly attempt, target,
startup evidence, smoke identity, and EXE/ZIP hashes; assembly rejects mismatched pairs and writes
four architecture assets plus `SHA256SUMS`, `BUILD-INFO.txt`, and a local manifest. Publication
revalidates the checkout and assembled bytes, rechecks CI/guard immediately before mutation, moves
`refs/tags/nightly` itself, uploads six canonical assets with `--clobber`, and removes unexpected
old assets. It does not rewrite or require `target_commitish`: GitHub can ignore that creation-time
field for an existing tag, so the directly verified tag-to-commit ref and exact-SHA manifest are the
rolling identity. Public verification compares downloaded metadata with the pre-publication manifest,
uses unauthenticated HTTPS curl downloads, and repeats hash, package/PE purity, startup, and real
portable launches. The exact-head hosted dry-run evidence is recorded below; publication,
public-download verification, and a DONE claim remain separate gates.

### Hosted ARM64 occluder correction

The first host monitor used `SW_MINIMIZE`, but diagnostic run `52976288848` proved that this only
made the exact Start window iconic while it remained visible at `[0,0,1024,720]`; the product
capture still failed. The host now requires visible occlusion to disappear and uses `SW_HIDE` only
for the same exact hosted ARM64 class/title/PID/geometry match. It never closes the shell process
and the product does not manipulate foreign windows. On implementation head `e4da6cb`, ARM64
`52977129023` passed the EXE checks and all four portable launches; marker capture was 640×420,
821 colours, agreement 0.987, with clean exit and approved data-root writes. This is hosted dev
evidence only, not a Nightly dry-run, publication, or final-head acceptance claim.

### Exact-head dry-run evidence (session 2026-12-22; GitHub run 2026-12-31 UTC)

Manual `workflow_dispatch` run `52986597021` attempt 1 tested exact commit
`e33448f68fafe3611da41d9d1b42e0f74cb7e4b5` with successful same-SHA CI `52983176068` attempt 1 and
guard `52983178852`. The input was `publish=false`. Verify, both architecture builds, and assemble
succeeded; publish and both public-download jobs were skipped. API queries after completion still
returned no `refs/tags/nightly` and no `nightly` release. Assemble's success includes exact-SHA
manifest/identity validation and six canonical release assets: four architecture assets,
`SHA256SUMS`, and `BUILD-INFO.txt`, plus a local manifest; this is not public-download evidence.

| Target | EXE bytes / SHA-256 | ZIP bytes | Dist startup | Launch startup: marker / argument / standard / fallback |
|---|---|---:|---:|---|
| x64 | 833536 / `deaebc27fa3472844c0cf6e1e26800557f09a1c707f595ab3beed252edcffc6f` | 416316 | 35433 us | 35157 / 33974 / 32028 / 61461 us |
| ARM64 | 699392 / `770becf7b569ca2777f178c822bcaf0630c8498dae721e698daa02596a53fea5` | 374474 | 216289 us | 64006 / 41714 / 38762 / 119296 us |

Both initial dist captures were 640×420/113 colours/agreement 1.000 with clean exit. All four
portable launches passed on each architecture with approved data-root writes and unchanged EXE
bytes. Every x64 capture had agreement 1.000. ARM64 marker/argument/standard/fallback agreements
were 1.000/0.987/1.000/1.000; fallback timing includes dialog automation and is not a baseline.
Notices contained 37 packages/11 license texts and were 82131 bytes (x64) and 82132 bytes (ARM64).
The dynamic Nightly EXE hashes differ from the development references, as intended. These
observations do **not** replace the active `...-002` reference rows or constitute a silent
rebaseline. No publication, public download, merged-main acceptance, or P-041 DONE is claimed.

## Alternatives

- Embedding no dynamic identity to preserve one fixed release hash: rejected because A.18 requires
  visible commit/date/run identity. Dynamic release bytes need explicitly different baseline semantics.
- Treating the existing manual ZIP reader as a writer: rejected; writing and independent validation
  are separate responsibilities.
- Committing an incomplete `THIRD_PARTY_LICENSES.txt`: rejected; generated notices must fail closed.
- Using `pull_request_target` or a write token in build jobs: rejected; only the publish job is
  privileged and only verified `main` commits are published.
- Claiming the hello window satisfies the full application About/Help/statistical checklist:
  rejected; those criteria stay with their existing application tasks.

## Consequences and evidence gates

1. Unit tests and exact-head hosted dev runs prove data selection, fallback, ZIP bytes and real
   portable/standard launches. No release is published from this gate.
2. Fresh release links on both hosted architectures supply separate reference size/hash/startup
   values and ADR annotations. Debug evidence remains unchanged.
3. Exact-head workflow dispatch `52986597021` on `e33448f` passed with publication disabled;
   publish and public-download jobs were skipped and no tag/release was created. This satisfies
   only the branch dry-run gate. Workflow lint alone is not acceptance evidence.
4. After review/merge, merged-main CI/guard and the real Nightly run must pass. Public assets are
   downloaded again and checked on both architectures before a bounded P-041 DONE proposal.
5. A separate closeout records exact-head, PR-event, merged-main and final branch synchronization
   evidence. Until all applicable gates pass, P-041 remains IN_PROGRESS.
