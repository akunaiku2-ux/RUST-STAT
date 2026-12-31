# PLATFORM-0006: Rust purity guard

- Status: accepted
- Date: 2026-12-23 (task P-030)
- Related: A.14, A.16, Issue #12

## Context

A.14.5 asks for `cargo xtask purity src|deps|exe|pkg|all`, without exception lists other than those
the prompt allows. Two points of the prompt need interpretation: A.16 asks for `--locked` releases
(which need a committed `Cargo.lock`, but the `.lock` extension is not in A.14.2), and A.14.3 allows
crates with a `links` key only through an ADR allow list.

## Decision

### `purity src`

- The A.14.2 allow list, plus **one name**: `Cargo.lock`. It is a TOML file written by Cargo, needed
  by `--locked` (A.16) and by the `autofix` synchronisation (P-035).
- A text file is rejected when it contains a NUL byte or starts with `#!/`.
- YAML only under `.github/`; every `run:` must be one `cargo xtask` call; `script:` is rejected.
- Images at most 512 KiB; SVG without `<script`; vendored icons at most 1 MB in total.

### `purity deps`

The `cargo metadata --all-features` graphs for `x86_64-pc-windows-msvc` and
`aarch64-pc-windows-msvc`, merged. Development dependencies are checked too (stricter than asked).

Rejected:

- C, C++ or assembly build helper crates (`cc`, `cmake`, `bindgen`, `pkg-config`, `nasm-rs` and the
  like);
- `.c`, `.cc`, `.cpp`, `.cxx`, `.h`, `.hpp`, `.s`, `.asm` files or prebuilt libraries and binaries
  in the package of a crate that is not a workspace member;
- a `build.rs` that runs a compiler, an assembler or `make`, or reads `CC` or `AR`;
- a `links` key, except in the two cases below.

The `links` allow list:

1. **`windows-rs`** (the explicit A.14.3 exception): the name `windows`, `windows-*` or `windows_*`
   **and** `repository` under `https://github.com/microsoft/windows-rs`. Their import libraries only
   name system DLLs; `purity exe` checks the linked result.
2. **`rayon-core`** (Issue #12): `links = "rayon-core"` only prevents two copies in one graph.
   `rayon-core/build.rs` 1.13.0 only prints `cargo:rerun-if-changed`. The permission holds while the
   build script contains no `rustc-link-lib`, `rustc-link-search` or `rustc-link-arg` and the
   package contains no non-Rust sources or binaries.

A new `links` allow-list entry needs a revision of this ADR with the same evidence.

### `purity exe`

x64 or ARM64, relocations not stripped, GUI subsystem, `HIGH_ENTROPY_VA`, `DYNAMIC_BASE`,
`NX_COMPAT`, `GUARD_CF`, no COM directory. Normal and delay-load imports must be in the system DLL
list; `vcruntime*` or `msvcp*` means the CRT is not static. A resource that starts with `MZ` or `#!`
is rejected. The manifest is required: `PerMonitorV2`, `longPathAware`, `activeCodePage` UTF-8,
`supportedOS` Windows 10/11, `asInvoker`.

### P-010 revision: observed imports and recorded baselines (2026-12-27)

The normalized import set below was observed in both real P-009 debug binaries, x64 job
`161229415066` and ARM64 job `161229415077` of merged-main CI `52139973134`. Raw PE tables can
print the same DLL with different casing (for example `kernel32.dll` and `KERNEL32.dll`); the guard
normalizes case and reports the set, rather than treating casing as a new dependency.

| Normalized DLL | Observed x64 | Observed ARM64 | Decision |
|---|---|---|---|
| `api-ms-win-core-synch-l1-2-0.dll` | yes | yes | Windows API-set system DLL |
| `bcryptprimitives.dll` | yes | yes | Windows cryptography primitive DLL |
| `gdi32.dll` | yes | yes | Windows graphics DLL |
| `kernel32.dll` | yes | yes | Windows core DLL |
| `ntdll.dll` | yes | yes | Windows native system DLL |
| `user32.dll` | yes | yes | Windows windowing DLL |

This is the reviewed `SYSTEM_DLLS` typed Rust list, not a general exception for third-party or
runtime DLLs. `vcruntime*.dll`, `msvcp*.dll`, a COM descriptor, and every unlisted import remain
failures. Adding an import requires new real-binary evidence and a revision of this table and the
typed list in the same change.

The same normalized six-DLL set was observed again on head `796b241` in hosted dev runs
`52379570233` (x64) and `52379574493` (ARM64), including the raw `KERNEL32.dll` casing variant.
The active baselines are **debug-profile hosted observations**, not universal release baselines. The
superseded P-009 links did not use `/Brepro`; their hashes remain here as history under annotation
`P-010-DEBUG-X64-BASELINE-001` (`3c85dd21cc3fa8b60d4909e41f72acae34594ad5f8c49ed499fb22531a0e3f63`)
and `P-010-DEBUG-ARM64-BASELINE-001`
(`b8fbfd70b682684b91742b9ce9bb31284f26c10483d0919ee857db1fbcd7d62f`). Sizes did not change.
Candidate annotations `P-010-DEBUG-X64-BASELINE-002` and `P-010-DEBUG-ARM64-BASELINE-002` recorded
the same current sizes/hashes with startup unrecorded; the `...-003` rows below supersede them by
adding the measured raw startup integers and their hosted evidence.

| Target | Profile | Bytes | SHA-256 | Evidence | Startup | Annotation |
|---|---|---:|---|---|---|---|
| `x86_64-pc-windows-msvc` | debug | 1732096 | `ed838a96f2ece84e9d83a312f67676a2d1a588e4f6fcd3df4a5257ca7e8f65ed` | P-010 hosted debug 796b241: dev 52379570233/job/162016334878; hash reproduced on 6519d5a dev 52378912480/job/162014051836 | 91884 us (91.884 ms) | `P-010-DEBUG-X64-BASELINE-003` |
| `aarch64-pc-windows-msvc` | debug | 1385984 | `6787d1ba88971bcc187ee80348268db50be207d9de4ac2387a14636f0d4b7c4e` | P-010 hosted debug 796b241: dev 52379574493/job/162016350430; hash reproduced on 6519d5a dev 52378916689/job/162014067895 | 308012 us (308.012 ms) | `P-010-DEBUG-ARM64-BASELINE-003` |

These two `...-003` rows are the P-010 closeout measurements. Their supersession for the intentionally
changed P-041 product is recorded explicitly below rather than by rewriting this history.

Both `...-003` measurements came from fresh `/Brepro` links on head `796b241`; both complete dev
smoke/`purity all` runs passed with real 640×420 captures, agreement 1.000, and clean exit zero.
The raw integer microseconds were read from the hosted job annotations after artifact ZIP downloads
failed with blob `EOF`; no claim is made that those ZIPs were inspected. Each hash was also
reproduced on integrated head `6519d5a` by the second dev run named in its evidence cell. Startup
varies between runs and is recorded evidence, not a pass/fail performance threshold. For the debug
profile, a size or SHA-256 mismatch fails the complete `purity exe`/`purity all` check. Changing the
typed values without the matching ADR row, annotation, raw startup integer, and evidence also fails;
a release profile needs its own separately measured reference and must not inherit these debug values.

For comparable links, Windows MSVC uses `-C link-arg=/Brepro`; the exe lane cleans only
`nalar-windows` before linking so a cached executable cannot masquerade as a fresh measurement.
This is a reproducibility control for the stated runner/toolchain/profile scope, not a claim that
all local toolchains or future release artifacts are byte-identical.

### P-041 debug baseline revision (2026-12-31)

The active typed debug rows now come from exact-head hosted CI `52979378719` on `93ddfe2`.
Intentional P-041 product changes added build identity, portable data selection, and real fallback
behavior in `platform/windows-services`; the product files were unchanged between `a1ce39b` and
`93ddfe2`, and both heads produced the same two hashes. The P-010 `...-003` rows above remain as
closeout history and are superseded for the current product only by the explicit rows below. This is
not a relaxed gate: debug size/SHA-256 remain exact, and PE/import/resource, real-capture, clean-exit,
and hosted startup-evidence checks are unchanged. Run `52979378719` remains a red measurement run
against the old rows, not green acceptance.

| Target | Profile | Bytes | SHA-256 | Evidence | Startup | Annotation |
|---|---|---:|---|---|---|---|
| `x86_64-pc-windows-msvc` | debug | 1800704 | `278dd4daf75f408480354257deac910c7ed613fb0c55fde5511ed41571897bce` | P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264704; intentional portable product change; supersedes P-010-DEBUG-X64-BASELINE-003 | 61982 us (61.982 ms) | `P-041-DEBUG-X64-BASELINE-001` |
| `aarch64-pc-windows-msvc` | debug | 1446400 | `b79ee0b52ce6bac5f1147ac9e1eefe76375c3424557734b5777f40a674e9679a` | P-041 hosted debug 93ddfe2: ci 52979378719/job/164039264712; intentional portable product change; supersedes P-010-DEBUG-ARM64-BASELINE-003 | 215573 us (215.573 ms) | `P-041-DEBUG-ARM64-BASELINE-001` |

Both fresh links passed build/tests, structural PE and resource inspection, and real 640×420/113-colour
capture at agreement 1.000 with clean exit zero. Each architecture reported only the two expected
old-baseline size/SHA findings. The raw startup integers above are observations, not performance
thresholds. A descendant acceptance head must reproduce the exact debug size/SHA values and pass the
complete lane with these typed rows and annotations.

### P-041 release reference rows (2026-12-31)

The active typed release rows are **reference measurements**, not exact cross-commit hash gates.
They were refreshed explicitly from complete hosted development portable runs on `e4da6cb`: x64
`52977830620` and ARM64 `52977129023` passed fresh EXE links, PE/import/resource and release purity,
notices, independent ZIP reading, and all four real launches. Nightly identity intentionally changes
release bytes, so a later hash/size difference is reported beside the reference row but is not by
itself a finding. The complete release lane still requires the typed row and this ADR annotation,
PE/import/resource checks, and hosted `startup.json` evidence matching the actual current binary.
Startup cells below are the initial dist launch, not dialog-inclusive fallback timing.

| Target | Profile | Bytes | SHA-256 | Evidence | Startup | Annotation |
|---|---|---:|---|---|---|---|
| `x86_64-pc-windows-msvc` | release | 833536 | `ab78537d0a32e0f573f7fd739acfdd91a87844cf6ea5b0c24bd478058c993014` | P-041 hosted release e4da6cb: dev 52977830620/job/164029363868; development identity; reference only; supersedes P-041-RELEASE-X64-REFERENCE-001 | 52206 us (52.206 ms) | `P-041-RELEASE-X64-REFERENCE-002` |
| `aarch64-pc-windows-msvc` | release | 699392 | `8482408c99e31a78ffc50c29e66557dcf406974fca5b59ae07917e7326ed2f02` | P-041 hosted release e4da6cb: dev 52977129023/job/164027048537; development identity; reference only; supersedes P-041-RELEASE-ARM64-REFERENCE-001 | 302383 us (302.383 ms) | `P-041-RELEASE-ARM64-REFERENCE-002` |

The initial `...-001` rows are retained here as history and are explicitly superseded by the active
`...-002` rows above; no reference value was silently replaced. Both generations used development
identity and neither claims final-head Nightly acceptance. Fresh final-head/Nightly measurements
remain required.

| Target | Profile | Bytes | SHA-256 | Evidence | Startup | Annotation |
|---|---|---:|---|---|---|---|
| `x86_64-pc-windows-msvc` | release | 833536 | `ab78537d0a32e0f573f7fd739acfdd91a87844cf6ea5b0c24bd478058c993014` | P-041 hosted release 09e15cf: dev 52959429976/job/163968367521; development identity; reference only | 39252 us (39.252 ms) | `P-041-RELEASE-X64-REFERENCE-001` |
| `aarch64-pc-windows-msvc` | release | 699392 | `8482408c99e31a78ffc50c29e66557dcf406974fca5b59ae07917e7326ed2f02` | P-041 hosted release 09e15cf: dev 52959432957/job/163968378513; development identity; reference only | 103055 us (103.055 ms) | `P-041-RELEASE-ARM64-REFERENCE-001` |

Final hosted verification on 2026-12-28 used head
`a749ab938ba6fbe7ca2a8bf9066a3e2e2ff6f415`. Exact dispatch CI/guard `52387022729`/`52387028081`
and PR attempt-2 CI/guard `52387036775`/`52387036962` passed, including both Windows lanes and the
architecture-appropriate standalone `purity exe` steps. PR #118 was squash-merged as
`c3af0de4e850ecd2f97c439c4807b0c8eec042c5`; its patch-id
`b74b7a3d13ba60719adabde5e72524b546429973` and tree
`4349a3562897c192fffdcd9cf60727b0e8f6ecef` match the tested head. Merged-main CI `52392640552`
(fast `162060813171`, x64 `162064641467`, ARM64 `162064641469`) and guard `52392640659`/job
`162060813307` then passed; digest job `162072010653` was skipped by the push-event rule.

The merged-main annotations again matched both recorded sizes and SHA-256 values, passed the real
640×420/113-colour capture at agreement 1.000 and clean exit zero, and passed complete `purity all`
plus standalone `purity exe`. New startup observations were 76689 us (76.689 ms) on x64 and 579191
us (579.191 ms) on ARM64. These observations do not replace the `...-003` baselines and are not
performance thresholds. Artifact ZIP downloads still failed with blob `EOF`, so this evidence comes
from completed GitHub job steps/annotations and does not claim local ZIP inspection.

The startup artifact is `startup.json` beside `Nalar.exe`. Its metric is `WaitForInputIdle`:
host monotonic time from immediately before `Command::spawn` until `WaitForInputIdle` returns
zero, with a ten-second timeout. The smoke notes and `PURITY-REPORT.md` include both the raw
`startup_us` integer and formatted milliseconds. The artifact is written only after real screen
capture, the existing agreement/colour gates, and clean close pass. It is **not** a cold-cache,
first-pixel, hardware, or UI-responsiveness benchmark. The complete post-smoke `purity all` lane requires this artifact to
match the current target, profile, byte size, and SHA-256; hosted CI also requires the hosted-runner
marker. A missing or stale artifact fails.

### `purity pkg`

Only `Nalar.exe`, `portable.mode`, `LICENSE`, `THIRD_PARTY_LICENSES.txt` and `README-portable.txt`
(D.7). The zip is read by our own code (no zip64 and no encryption; the name in the local header
must equal the one in the central directory); duplicate entries and hidden programs or scripts are
rejected. The installer payload is added in P-036.

## Alternatives

- The `zip` library to read the archive: rejected; only `store` and `deflate` entries need reading,
  and our own reader can refuse deceptive archives.
- An exception list in a configuration file: rejected (A.14.5 forbids it).

## Consequences

- `ci-fast` and `ci-guard` run `purity src` and `purity deps`; `ci-guard` also applies to PRs that
  only change documents.
- P-010 runs the structural PE gate before launch and the complete `purity all` gate after the real
  smoke on both Windows lanes, including merged `main`. A subsequent workflow step runs the
  standalone `cargo xtask purity exe <real-halo> --profile debug` command on the same executable.
  The lane uploads `PURITY-REPORT.md`, `startup.json`, the executable, and its hash as artifacts.
  Package purity remains separate P-036/P-037 work and is not claimed complete.
- The source checks are textual heuristics. The last net is `purity exe`, which examines the binary
  that was actually linked, enforces the recorded debug size/hash exactly, validates the release
  reference row, and requires post-smoke startup evidence bound to the actual bytes.
