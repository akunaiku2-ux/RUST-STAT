# Rust desktop UI on Windows (R-001 topic b)

Date: 2026-12-23. Versions come from the crates.io index; licences from each project's
`Cargo.toml`. This is desk research: A-001 confirms versions and A-009 chooses the framework with
prototypes built and tested in CI.

## Queries

- "NVDA screen reader test in GitHub Actions windows runner Rust egui AccessKit CI 2026"
- "egui accesskit NVDA CI test Windows runner spoken output egui application 2026 github pull
  request"
- "egui eframe app GitHub Actions windows NVDA speech log test accesskit workflow
  nvda-testing-driver Rust 2026"

## Sources opened

- crates.io index (`rust-lang/crates.io-index`): versions, release dates, dependency closures for
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`
- egui `CHANGELOG.md`; issues [#8700](https://github.com/emilk/egui/issues/8700),
  [#8917](https://github.com/emilk/egui/issues/8917),
  [#9084](https://github.com/emilk/egui/issues/9084),
  [#9085](https://github.com/emilk/egui/issues/9085),
  [#9086](https://github.com/emilk/egui/issues/9086)
- [iced#552](https://github.com/iced-rs/iced/issues/552) (accessibility)
- AccessKit `README.md`; zed commit "gpui: Accesskit support (#56065)" (2026-05-27)
- [Spurwerk#42](https://github.com/Spurwerk-HQ/Spurwerk/issues/42): scripted NVDA and Narrator
  checks of egui 0.38.0
- wgpu `xtask/src/install_warp.rs`; [GridCraft](https://github.com/storytold/gridcraft) `README.md`
- xilem, winsafe and Dioxus `README.md`

## Candidates

| Framework | Latest (date) | Licence | Accessibility on Windows | Notes |
|---|---|---|---|---|
| egui / eframe | 0.38.1 (2026-12-15) | MIT OR Apache-2.0 | AccessKit, on by default | MSRV 1.95; shaping with `harfrust`; loads system fonts at run time since 0.37 (`egui_system_font_provider`, `fontique`); IME composition reworked in 0.35; `egui_kittest` drives the UI through the AccessKit tree without a window |
| GPUI | 0.3.0 (2026-12-09) | Apache-2.0 | AccessKit since 2026-05-27 | Windows platform crate pulls `vswhom-sys`, which compiles C++ with `cc` |
| iced | 0.14.0 (2025-12-07) | MIT | none (#552 open) | `wgpu` and `tiny-skia` renderers |
| xilem / masonry | 0.5.0 (2026-12-03) | Apache-2.0 | AccessKit | the project calls itself alpha; MSRV 1.100 |
| floem | 0.2.0 (2024-11-14) | MIT | no AccessKit dependency | no release for two years |
| Slint | 1.19.1 (2026-11-24) | GPL-3.0-only OR Slint royalty-free 2.0 OR Slint software 4.0 | not evaluated | excluded: no permissive option (`deny.toml`) |
| winsafe | 0.0.29 (2026-09-01) | MIT | native Win32 controls | safe wrappers; custom charts would need own drawing code |
| own toolkit | `wgpu` 31.0.1, `parley` 0.14.0 or `cosmic-text` 0.19.0, `vello` 0.12.1 or `tiny-skia` 0.12.0, `accesskit` 0.25.2 | permissive | AccessKit | fallback, by far the most work |

Also current: `winit` 0.30.13 (2026-03-02, Apache-2.0), `accesskit_windows` 0.35.3, `windows` and
`windows-sys` 0.101.0 (MIT OR Apache-2.0).

Excluded by A.14 whatever their quality: Dioxus desktop (WebView; its experimental native renderer
is styled with CSS), Tauri, WinUI, WPF, Qt, GTK, Flutter, Electron.

## Dependency pre-screen

`eframe`, `winit`, `wgpu`, `accesskit`, `iced`, `xilem`, `floem`, `slint`, `winsafe`, `windows`,
`vello`, `cosmic-text`, `parley`, `tiny-skia`, `resvg`, `fontdb`, `swash`, `skrifa` and
`egui_system_font_provider` show no `links` key and no native build dependency in the index
metadata. The index cannot show C or assembly files packaged inside a crate, so only
`cargo xtask purity deps` in CI decides.

## Rendering without a GPU

- Hosted runners have no GPU. Windows ships WARP, the DirectX software adapter; wgpu's own CI
  installs a newer WARP from NuGet and selects the adapter with `WGPU_ADAPTER_NAME`.
- GridCraft (egui) initialises only DirectX 12 by default because creating an OpenGL instance can
  crash some AMD drivers (`atio6axx.dll`) before the window appears.
- `egui_kittest` image snapshots need its `wgpu` and `snapshot` features.

## Accessibility

- The AccessKit Windows adapter implements UI Automation, with single- and multi-line text input;
  rich text is not supported.
- Spurwerk's scripted checks: egui 0.38.0 announces canvas nodes and live regions in NVDA 2026.3.2
  and Narrator. Gaps: flat table cells (#8700), automatic IDs that shift and make NVDA repeat old
  text (#8917), menu bar roles (#9084), unnamed modal (#9085), headings read as labels (#9086).
  A fixed ID on each live region fixed the repeated text.
- No project was found that runs NVDA against an egui application in CI. NVDA on hosted Windows
  runners is used for web and Electron apps (see `windows-gui-testing.md`).

## Decisions

These are inputs to `APP-0001` and the A-009 gate, not a framework choice.

- Prototype `eframe` first: permissive, actively released, AccessKit built in, testable through the
  accessibility tree, and clean in the pre-screen.
- On Windows use the DirectX 12 backend with WARP as the software fallback; do not enable OpenGL.
- Give live regions fixed IDs and set the missing table, heading and dialog roles in our widgets.
- GPUI is not a candidate while its Windows platform compiles C++; iced is not while it has no
  accessibility.

## Confidence and uncertainties

Versions and licences: high. Accessibility behaviour: medium (third-party reports). Performance:
not measured. Open until A-009: whether `eframe` passes `purity deps`; which adapter works on
`windows-latest` and `windows-11-arm`; Mica with a `wgpu` surface; CJK IME (egui has open IME
issues); right-to-left text (`epaint` has no `unicode-bidi` dependency, and A.15 already declares
RTL unsupported).

## A-009 hosted evidence — Xilem second prototype

Session date 2026-12-22 UTC; observed GitHub 2027-01-02 UTC. The minimal `xilem-prototype` source
was committed as `d57c261749dde2408c798eb08395bd2c8a85f035`. Autofix run
[53283769759](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53283769759) generated the
lockfile and derived status in `6395376e06a9042d41aaa8e6196f1e2cee7aa2a8`; all results below are
for that exact head.

- CI [53283976874](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53283976874) and guard
  [53283979083](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53283979083) both FAIL.
  The Windows-graph purity findings are `libloading 0.8.9` (prebuilt test DLLs), `pkg-config
  0.3.34` (native build helper), and `ttf-parser 0.25.1` (packaged C++ files under
  `testing-tools/font-view/`). The merged Linux workspace also reports that `accesskit_unix
  0.24.2` cannot enable `async-io` and `tokio` together. `yeslogic-fontconfig-sys 6.0.2` cannot
  find `fontconfig.pc`; clippy, test, and doc fail. The Windows x64 clippy step and rustfmt pass,
  but both full Windows CI jobs are skipped after `ci-fast` fails.
- Package-selected Windows tests do pass independently: x64
  [53284656166](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53284656166) and ARM64
  [53284658803](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53284658803) each run the
  exact command `cargo test --locked --no-fail-fast --message-format=json --package
  xilem-prototype -- --nocapture`, with `1 passed; 0 failed; 0 filtered out`. Each verifies one
  general artifact file and no screenshot. Linux package run
  [53284653707](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53284653707) still fails in
  `yeslogic-fontconfig-sys`. These are reducer/compile results only: no window was opened and no
  UIA, input, rendering, or G1-G12 claim follows. The package runs do not prove that the merged
  workspace `accesskit_unix` conflict is absent or resolved.
- Exact tag `v0.5.0` and the crates.io index confirm non-optional `imaging_wgpu`/`wgpu` in
  `masonry_winit`. Its optional `tracy` feature selects `tracing-tracy 0.11.4` and
  `masonry_core/tracy`. The index path continues through `tracy-client 0.18.4` to
  `tracy-client-sys 0.28.0`, which declares a `cc` build dependency. The upstream exact-tag lock
  resolves those same Tracy versions. This is a static optional-path audit, not a hosted Tracy
  result.
- Coverage boundary: `cargo metadata --all-features` activates features of selected workspace
  packages; it does not automatically activate every optional feature of external dependencies.
  The default Xilem dependency graph above therefore must not be described as a Tracy-enabled or
  exhaustive all-external-features pass. Explicit optional-path activation and any guard coverage
  change remain separate evidence/PLATFORM decisions; APP does not trim features or weaken the
  guard to obtain a pass.

Disposition: Xilem remains blocked in the required merged workspace despite the two limited
Windows package-test passes. Its source remains in Git history at `d57c261`/`6395376`; removing it
from a later tip only isolates the next candidate and does not erase these failed results. No
framework is selected and `APP-0002` is not created.

## A-009 hosted evidence — Winsafe native-control comparison

Session date 2026-12-22 UTC; observed GitHub 2027-01-02 UTC. The initial code-evidence head for this
iteration is `e7b81acba0a7bc4b7a7c2c87e8a23f601556c834`. It follows the initial Winsafe prototype,
a library-target lint fix, a bounded native smoke test, and formatting autofix
[53288979940](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53288979940). The subsequent
production-binary UIA addendum uses `f4ae6c6584872f8a1468a142c36a81a96f54a114`, recorded separately
below. Earlier red heads and the x64 artifact retry are retained in `docs/progress/JOURNAL.md`; they
are not hidden by the final results below.

### Exact-package and architecture audit

- Exact tag `v0.0.29` resolves to upstream commit
  `71ed88c2a0d18b03ee452f6d4261f4c22f443483`. Its manifest declares MIT, Rust 1.87, edition 2024,
  no package dependencies, `gui = ["comctl", "uxtheme"]`, and a separate optional `raw-dylib`
  feature. The prototype pins `=0.0.29` and selects `gui`; it does not enable `raw-dylib`.
- Exact-tag `src/macros/ffis.rs` uses ordinary system `#[link]` attributes by default and
  `kind = "raw-dylib"` only with that feature. This static branch audit is not a hosted raw-dylib
  result or an exhaustive all-external-features pass.
- The lockfile at `e7b81ac` has 532 packages and SHA-256
  `c0b4e972917e081babd836c6f2bb83ea6ebb99457dc9b453b833d377d657e48b`. Its `winsafe 0.0.29`
  entry has `dependencies = []`; `winsafe-prototype 0.1.0` depends on it. The merged lockfile still
  contains the existing eframe/wgpu graph, so a merged-workspace finding must not be attributed to
  Winsafe without a dependency path.
- The reducer and `HostServices` contract are in the library target. `main` calls `run_with_host`;
  Windows uses `WinsafeHost`, while non-Windows uses `UnavailableHost`. Win32 controls and messages
  are confined to the native adapter. This is a small counter prototype, not the complete shell or
  the complete `HostServices` surface required by G6.

### Hosted results at `e7b81ac`

| Run | Result | Exact evidence and boundary |
|---|---|---|
| Linux [53289275245](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53289275245) | SUCCESS | Unfiltered `cargo test --package winsafe-prototype`: 2 passed, 0 failed, 0 filtered out. Native Windows code is not compiled into this lane. |
| Windows x64 [53289278017](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53289278017), attempt 2 | SUCCESS | Unfiltered package test: 3 passed, 0 failed, 0 filtered out; zero test findings. Stored-artifact verification read one general file and found no `smoke.png` or screenshot artifact. Attempt 1 also passed all three tests but the overall run failed when the artifact download reported `Artifact not found`; it is not counted as the successful run. |
| Windows ARM64 [53289280564](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53289280564) | SUCCESS | Unfiltered package test: 3 passed, 0 failed, 0 filtered out; zero test findings. One general artifact file was verified; no `smoke.png` or screenshot artifact. |
| CI [53289283314](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53289283314) | FAIL | rustfmt, clippy on Linux and Windows x64, whole-workspace test, doc, and lockfile checks pass. `purity deps` fails on `libloading 0.8.9` prebuilt test DLLs. Both full Windows CI jobs are skipped after `ci-fast` fails; this is not a full Windows CI pass. |
| Guard [53289285944](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53289285944) | FAIL | Ownership, source purity, schemas, ledger, quality, secrets, typos, markdown, and actionlint pass. The only reported dependency finding across 340 packages per Windows target is the same `libloading 0.8.9`; no additional finding is reported for the Winsafe package itself. The merged guard nevertheless remains red. |

The third Windows test opens a real native window, waits for visible controls, sends a Win32 button
message with `trigger_click`, reads `Count: 1` from the label, checks the final reducer state, and
closes cleanly with a bounded worker result. It is synthetic native-message evidence only: **not**
a UI Automation client, physical pointer/keyboard input, screen-reader result, screenshot, rendering
benchmark, or complete G2/G3/G8/G9/G11 proof. The production binary was not inspected with
`purity exe`; a package test executable is not a substitute. These A-009 runs also did not invoke
`cargo deny`, so no G5 pass is inferred.

### Production-binary UIA addendum at `f4ae6c6`

Commit `8d7401e95b7b04d301a9296f1ca66e5359b49ea4` adds an APP-only integration test and external
Rust UIA client driver. Autofix [53298767925](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53298767925)
produced `f4ae6c6584872f8a1468a142c36a81a96f54a114`. Relative to record `475e3c4`, no production
file under `app/winsafe-prototype/src`, root manifest, `deny.toml`, workflow, guard, or `platform/**`
changed. The lockfile remains at 532 packages, now 134481 bytes with SHA-256
`3cc8ef8deb282e16a7a52fffe721b88045bdcdcb4c11518949b5458fc147e395`. Only the
`winsafe-prototype` entry gains the already-present `serde_json`, `sha2`, and `windows 0.101.0` as
dev-dependencies; every other parsed package entry is unchanged. This is test wiring, not a
supply-chain resolution.

| Run at exact code head `f4ae6c6` | Result | Exact evidence and boundary |
|---|---|---|
| Linux [53299022745](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53299022745) | SUCCESS | Unfiltered package test: 2 passed, 0 failed, 0 filtered out. Windows code and UIA are not exercised on Linux. |
| Windows x64 [53299024927](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53299024927) | SUCCESS | Unfiltered package test: 3 library tests plus 1 external production-binary UIA integration test passed; 0 failed/filtered and zero findings. The runner verified two general files and found no `smoke.png` or screenshot artifact. |
| Windows ARM64 [53299027353](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53299027353) | SUCCESS | The same 3 library plus 1 UIA integration tests passed; 0 failed/filtered and zero findings. Two general files were verified; no `smoke.png` or screenshot artifact. |
| CI [53298985897](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53298985897) | FAIL | rustfmt, clippy on Linux and Windows x64 (including the new driver), whole-workspace test (555.8 s), doc, and lockfile checks pass. `purity deps` fails on `libloading 0.8.9`; both full Windows CI jobs are skipped, not passed. |
| Guard [53298988197](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53298988197) | FAIL | The only reported finding across 340 packages per Windows target remains `libloading 0.8.9` with its prebuilt test DLLs. Other recorded guard checks pass; the merged gate remains red. |

The new test launches the actual `CARGO_BIN_EXE_winsafe-prototype`, not the in-process `cfg(test)`
smoke host. An external COM client initializes UIA, validates the top-level window title against the
child PID, and reads `ElementFromHandle` plus a descendant control-view snapshot. Both architectures
report eight control elements. The root is the expected window (control type 50032); `Count: 0` is
text (50020), and Increment/Decrement/Reset are buttons (50000), with automation IDs 1001–1004,
`framework_id = Win32`, enabled/on-screen state, non-empty bounds, and keyboard-focusable buttons.
The client invokes **Increment only** through `IUIAutomationInvokePattern`, takes a new snapshot, and
requires `Count: 1` while the other three required elements remain present. Decrement and Reset are
inspected but not invoked. Final stdout also contains `Count: 1`.

| Target | Child PID / HWND | Actual EXE bytes and SHA-256 | Pretty UIA JSON bytes and SHA-256 |
|---|---|---|---|
| x86_64-pc-windows-msvc | 7912 / 459092 | 440832; `fe558974ede9c642b054e4c14df91254e953beaf0a460e7643683e7419f628a1` | 5249; `e4fc4f86dc5ba5c2d835dd4a0158a63accf22b445f5342c0d03efb590713a2ce` |
| aarch64-pc-windows-msvc | 6288 / 327862 | 425984; `5f4421c8570383ca65a48d31c0bb2c9e523c431cf08f04234d3113ba39773863` | 5252; `750c6d8c116b966ccfd5f8094081b09be849d49e2fd259c28b50becad7962f0c` |

Each JSON embeds its exact head, run ID/attempt, target, PID/HWND, and EXE hash. All four compact
runner-emitted chunks were recovered from GitHub check-run annotations. Reconstruction matched the
runner's compact byte count/SHA-256 (`3677`/`cd90402462130e18ee5ff29a905effc488cb1eec52e352afec73298ec65e51f9`
on x64; `3680`/`cfd5c7738c026e57b17c4fe861a1a2a8b8e33026b73b783ece506b73d4d1148b`
on ARM64) and the pretty byte count/SHA-256 tabled above. Direct Actions log ZIP download failed with
EOF in the sandbox, so independent artifact-byte download is not claimed. API run/job/annotation
readbacks and reconstructed JSON are under `target/a009-winsafe-uia-f4ae6c6/`.

Production has no auto-close hook. After inspection, the external driver sends `WM_CLOSE`, requires a
bounded clean exit and successful status, and kills the child on cleanup failure. This proves the
tested child could be closed cleanly; it is not an application-initiated lifecycle test. The evidence
closes only the previous counter-path gap of having no real UIA client. It is not NVDA/screen-reader
speech, physical pointer/keyboard input, focus-traversal or conformance coverage, exhaustive UIA tree
coverage, Decrement/Reset behaviour, screenshot/rendering proof, DPI/IME/Snap Layouts/Mica/performance
testing, complete G9/G11, or all G1–G12. The EXE hash is identity evidence, **not** `purity exe`.

The existing `dev-windows` lane cannot honestly fill the remaining candidate-PE gap: `purity all`
ignores `DEV_PACKAGE`, while `exe --smoke` is hardcoded to `nalar-windows` and `Nalar.exe` in
`platform/xtask/src/dev.rs` and `exe.rs`. No run that would inspect the wrong binary was dispatched.
A distinct Winsafe x64/ARM64 structural `purity exe` and `cargo deny` lane remains PLATFORM work under
Issue #146; no new `cargo deny` execution or supply-chain exception is claimed here.

### Canvas pixels and four-action addendum at red-CI code head `009198b`

Autofix [53309511655](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53309511655)
succeeded and produced code head `009198b222de98153c8e5d7cde43adc6e5fb5220`. Two intervening
activation experiments remain visible in history rather than being rewritten: `6e95251` / run
`53308748171` tried own-window raise plus temporary topmost and still timed out; `5e3cab6` / run
`53309128894` hid only the repeatedly observed, proportionally exact hosted Search CoreWindow.
Search became `visible=false`, but `GetForegroundWindow` still returned that Search HWND, so the
prototype still did not activate. Reverts `82953a5` and `35a8c9b` removed both experiments; the
tree at `35a8c9b` was verified identical to `f27b9ef` before autofix produced `009198b`. Neither
experiment is counted as passing evidence, and no generic close/hide rule was added.

| Lane at exact code head `009198b` | Result | Exact evidence and boundary |
|---|---|---|
| Linux [53309790132](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53309790132) | SUCCESS | Unfiltered package test: 4 passed, 0 failed, 0 filtered out. Windows/UIA code was not exercised. |
| Windows x64 [53309793082](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53309793082), job `165094136027` | SUCCESS | Six unit tests plus one production-binary UIA integration test passed; 0 failed/filtered. Initial/final snapshots had 9 elements, 5 required elements, and four verified focus/Invoke/new-snapshot actions: Increment, Decrement, Increment, Reset. Final stdout was `Count: 0`; external close and exit succeeded. |
| Windows ARM64 [53309795999](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53309795999), job `165094143564` | FAIL | Six unit tests passed, but the integration test stopped at activation before COM, capture, or action markers. Prototype HWND `131606` / PID `9532` did not become foreground within 15 s; foreground was hosted Search HWND `131520` / PID `9164`, class `Windows.UI.Core.CoreWindow`, rect `[112,36,912,720]` on 1024×768. Exact setup/Start handling ran, but Search remained the foreground occluder. No fresh `smoke.png` or screenshot artifact was produced. No ARM64 action/capture pass is claimed at this head. |
| Guard [53309747128](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53309747128) | FAIL | The guard command reported 39 commit subject/trailer findings in retained branch history, including the two revert commits; `purity deps` separately reported `libloading 0.8.9` with `tests/nagisa64.dll` and `tests/nagisa32.dll`. These are distinct blockers. No force-push, history rewrite, guard exception, or dependency workaround was used. |
| CI [53309744281](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53309744281) | FAIL | Windows Clippy reported `chunks_exact_to_as_chunks` at `app/winsafe-prototype/src/native.rs:157`; `purity deps` separately retained `libloading 0.8.9`. Linux Clippy, rustfmt, workspace tests, doc, lockfile, and the other listed checks passed; `ci-digest` succeeded and both full Windows jobs were skipped. The lint was changed in later heads, whose evidence is recorded separately rather than transferred to this red attempt. |

The x64 child was PID `3904`, root HWND `196992`, and canvas HWND `196972`. The EXE was 1,426,944
bytes with SHA-256 `dab6b068f2c2dccfa8c7e0ca0ee9d7064a6b39fb5cc7b90910d70fe293808d85`.
Runner-reported pretty `uia.json` was 14,709 bytes with SHA-256
`9cb18562f04824abd52ff3899e31102d0bc252d3846be88f1d26d1bff6ca0e73`. All ten compact chunks were
recovered from check-run annotations and independently reconstructed to 9,915 bytes with SHA-256
`ae0cf7424bf50f362dd49a59959cae6708576b0ed4796de2f5424c51af252c9b`; exact head/run/attempt/target,
action transitions, focus/Invoke flags, capture metadata, and clean lifecycle were checked against
that JSON. A locally re-serialized pretty file is not claimed to be byte-identical to the hosted
pretty file.

Actual 600×320 canvas pixels were read from the canvas HWND window DC through a compatible bitmap
and `GetDIBits`. Initial `smoke.png` was 5,516 bytes, 15 RGBA colours, PNG SHA-256
`acc8e43a366bbb02936e1f7f2db8e5c3a3058bf80b772995f6d730e1c650cb76`, pixel SHA-256
`c9afffb56373357a37a7e467ff0c83c51f4fbff51ee8021a2e0ad37f7d17cb2f`. After Increment,
`increment.png` was 5,518 bytes, 18 colours, PNG SHA-256
`88f915d3434cdfb9305acae059c48c1eda51797f3eda87c0c0cac98c0f220cc3`, pixel SHA-256
`b4fda8fd53cf8b0214bda0a90058c88ceca5f89995e775c9bf743c2902f3452a`. Nonblank content, changed pixel
hash, stable consecutive readback, and PNG decode roundtrip were reported true. BI_RGB alpha was
not verified; opaque alpha was synthesized during BGRA-to-RGBA conversion.

Artifact transport is narrower than the capture claim. The existing collector stages only files
named `smoke.png`; x64 artifact `18469639545` (`dev-windows-x64-screenshots`) contained one such
PNG plus its manifest, and the hosted post-download verifier reported matching size/SHA-256.
General artifact `18470746425` contained no `smoke.png` by design. `increment.png` remained in the
general artifact path, but the existing verifier did not compare its downloaded bytes/hash with
the capture metadata. Direct local artifact/log download failed at the Azure blob redirect with
EOF, consistently with the documented sandbox egress limit. Therefore hosted post-download
verification is claimed for `smoke.png` only, **not** for `increment.png`; no local ZIP-byte audit
is claimed. The P-006.1 collector/workflow contract was not broadened or weakened to disguise this
gap.

These are actual canvas pixels, not full-desktop captures, owner visual approval, accessibility or
visual conformance, NVDA/Narrator speech, physical input, exhaustive UIA coverage, `purity exe`,
`cargo deny`, performance evidence, complete G9/G11, or all G1–G12. The earlier ARM64 run
`53308140709` at `39d0d21` reached only an initial-capture marker with the same initial PNG hash;
it is historical partial evidence, not an ARM64 pass and not a substitute for the failed final-head
run above. API metadata, annotations, reconstructed JSON, and structured verification records are
under `target/a009-winsafe-uia-009198b/`.

### Lint-fix attempt at `23dc1cf`

Commit `23dc1cfd35652bc6644a8227a8acfb18a9a7d962` replaced the first reported constant-size
`chunks_exact` loop with `as_chunks::<4>()`; autofix `53311306877` succeeded without a new commit.
Linux `53311590820` passed and x64 `53311593410` / job `165099767657` passed six unit plus one
integration test with the same four actions and the same initial/increment PNG and pixel hashes as
the previous x64 run. Its EXE changed to 1,425,920 bytes, SHA-256
`ff4ea04914e87dee978894199293dc35aff7daf480f809fe05243f25c5e148e4`; runner pretty JSON was 14,709
bytes, SHA-256 `b45bdfc80fc01527b31eaf930bbbe86820eb82d28256d9507fb11c0057809a81`, and the
independent 10-chunk compact reconstruction was 9,915 bytes, SHA-256
`4d849c7dc8b78ff17d1d51f56d9fe3bf125fff3e7ce192c640517a7358426448`. Screenshot artifact
`18470897811` again passed hosted post-download manifest size/SHA-256 verification for one
`smoke.png`; `increment.png` post-download verification remains unperformed.

ARM64 `53311595938` / job `165099774623` failed later than the previous head: PID `10664`, HWND
`131608` reached foreground, a 9-element snapshot, and initial capture with PNG SHA-256
`acc8e43a…cb76`, then stopped after `focus_requested` for Increment because no fresh snapshot
showed the required focus within 15 seconds. No `focus_verified`, `invoke_returned`, or post-action
capture is claimed. CI `53311598520` nevertheless failed on five Windows Clippy findings in
`hosted_desktop.rs`, `native_capture.rs`, and `native_uia_driver.rs`, plus `libloading`; guard
`53311601223` retained the same 39 history findings and separate purity finding. These results stay
attached to `23dc1cf`; subsequent lint/focus-diagnostic commits require their own exact-head runs.
Structured records are under `target/a009-winsafe-uia-23dc1cf/`.

### Compile-failure attempt at `7195fc9`

Autofix `53313846012` produced `7195fc9e63bdec724e14e5d49a649cfaadc784d1` after the five-lint fix
and focus diagnostics. Linux `53314135146` passed, but both Windows probes stopped before opening a
window: x64 `53314137756` and ARM64 `53314140589` reported three `E0061` errors because three call
sites still supplied eight arguments to the refactored seven-parameter `focus_invoke_and_wait`.
No UIA stage, capture, or screenshot artifact was produced on either Windows lane. Commit `a54eb08`
removed the three redundant arguments and a static check verified seven arguments at the definition
and all four call sites; its hosted results are recorded independently below. The compile-failure
records are under `target/a009-winsafe-uia-7195fc9/`.

### Candidate code head `a54eb08`: bounded x64 pass, hosted ARM64 focus blocker

Commits `44f5833` and `53dcf0a` addressed the five Windows Clippy findings without suppression and
added independent focus diagnostics; `a54eb08d7e2a24141e14c5ed219e7d617a6b0344` then corrected the
three remaining call-site arity errors. Autofix `53314412317` succeeded without a new commit. The
results below belong only to `a54eb08`; they do not relabel the preceding red heads. All three
`dev-windows` dispatches used `command=test`, `package=winsafe-prototype`, and
`upload_screenshot=true`.

| Lane at exact code head `a54eb08` | Result | Exact evidence and boundary |
|---|---|---|
| Linux [53314700636](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53314700636) | SUCCESS | Four passed, zero failed/filtered; Windows/UIA was not exercised. |
| Windows x64 [53314703692](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53314703692), job `165109528240` | SUCCESS | Six unit plus one production-binary integration test passed with four verified focus/Invoke/new-snapshot actions and final `Count: 0`. PID `5836`, root HWND `328034`, canvas HWND `262478`; clean external close and successful exit. |
| Windows ARM64 first run [53314706429](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53314706429), job `165109537092` | FAIL | Six unit tests passed; integration stopped at activation. Prototype PID `6112` / HWND `131606` did not become foreground; hosted Search HWND `65994` / PID `8696` was foreground. No COM/capture/action stage or fresh screenshot artifact. |
| Windows ARM64 single diagnostic retry [53315138224](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53315138224), job `165110893042` | FAIL | PID `9844` / HWND `131610` reached foreground, a 9-element snapshot, and initial capture with the known initial PNG hash. After `focus_requested` for Increment, independent `GetFocusedElement` identified hosted XAML `SearchTextBox` / Search box, PID `8384`, `focused=true`; root and every prototype control were `focused=false`, and Search remained visible. No `focus_verified`, Invoke, or post-action capture is claimed. This was one explicit diagnostic run, not a hidden rerun; no further retry or occluder expansion followed. |
| Guard [53314709632](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53314709632) | FAIL | The same set of 39 historical commit subject/trailer findings as `23dc1cf`, with no additional finding for the new properly trailered commits, plus one separate `libloading 0.8.9` purity finding. |
| CI [53315494187](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53315494187) | FAIL | `ci-fast` failed only for `error[purity] libloading 0.8.9`. Rustfmt, Linux and Windows Clippy (zero findings), workspace tests, doc, lockfile, workflow lint, registry, schemas, and purity src passed; the earlier E0061 and five Clippy findings were absent. `ci-digest` succeeded; both full Windows jobs were skipped after the fast-lane failure. This separates the remaining dependency blocker from the repaired lint/test lanes; it is not green CI. |

The x64 EXE remained 1,425,920 bytes with SHA-256
`ff4ea04914e87dee978894199293dc35aff7daf480f809fe05243f25c5e148e4` because the subsequent changes
were test-driver-only. Runner pretty JSON was 14,709 bytes, SHA-256
`632975de2227519554681fb335f883189a7650a04efd8934a734e358fab5c08d`; independent reconstruction of
all ten compact chunks produced 9,915 bytes, SHA-256
`88df64c2cd537a12612099b06dded12677b224636f1dcac24d0ab030c33b83d8`, with exact head/run/attempt/
target, all action transitions, focus/Invoke flags, capture metadata, and lifecycle checked. Initial
and post-Increment PNG/pixel hashes were identical to the full values recorded in the `009198b`
addendum above.

Screenshot artifact `18472782302` passed hosted post-download manifest size/SHA-256 verification for
one `smoke.png`; general artifact `18472693539` contained no `smoke.png` by design. As before,
`increment.png` post-download byte/hash verification was not performed; fresh local download
attempts for both artifacts failed at the Azure blob EOF and left 0-byte files, so no local ZIP audit
was possible. No collector, workflow, guard, or P-006.1 contract was changed to hide
that limitation. Structured records and reconstructed JSON are under
`target/a009-winsafe-uia-a54eb08/`.

Disposition: `X64_BOUNDED_PASS__ARM64_HOSTED_FOCUS_BLOCKED__OVERALL_GATE_BLOCKED`. The diagnostic is
evidence of where UIA focus actually went on that hosted run, not proof of a universal ARM64 product
defect or root cause for every earlier activation failure. It is not NVDA/physical input,
conformance, `purity exe`, `cargo deny`, performance, complete G9/G11, or all G1–G12 evidence.

### Candidate comparison and disposition

| Candidate and exact evidence head | Hosted evidence obtained | Overall disposition |
|---|---|---|
| eframe `c71d1354e8344e486fff4795a21867b4987ee9ac` | Linux run `53211676195` passed 38 tests. Windows x64 `53212014927` and ARM64 `53212014875` attempt 2 each passed 12 unfiltered tests, with bounded DX12 CPU captures, native dialog/clipboard checks, clean close, and direct Rust UIA COM focus/Invoke readback. CI `53212014644` and guard `53212014657` fail on the merged `libloading` graph. | `PROTOTYPE_VERIFIED__OVERALL_GATE_BLOCKED` within the recorded bounds. UIA Invoke is not physical input or NVDA; captures and launch-to-exit are not fps or cold-start proof; complete G1-G12 is not established. |
| Xilem/masonry `6395376e06a9042d41aaa8e6196f1e2cee7aa2a8` | Windows package runs each passed one reducer test without opening a window. Linux package and merged CI/guard fail as detailed above, including fontconfig and additional purity findings. | Blocked in the required merged workspace. No window, UIA, screenshot, rendering, Tracy-enabled, or G1-G12 claim follows. |
| Winsafe `f4ae6c6584872f8a1468a142c36a81a96f54a114` (historical UIA addendum); earlier message-smoke head `e7b81acba0a7bc4b7a7c2c87e8a23f601556c834` | Linux passed 2 tests. Windows x64/ARM64 each passed 3 library tests plus 1 real production-binary UIA integration test: native names/types, Invoke Increment, a new `Count: 1` snapshot, EXE/run identity, and external clean close. Merged CI/guard remained red on `libloading`; full Windows CI and candidate production `purity exe` were not obtained. | Historical limited native-control/UIA evidence only. It did not establish screenshot/rendering, NVDA/physical input, Decrement/Reset invocation, custom-canvas, host-service matrix, DPI/performance, `cargo deny`, or complete G1-G12 evidence. |
| Winsafe `009198b222de98153c8e5d7cde43adc6e5fb5220` (red-CI canvas/actions attempt) | Linux `53309790132` passed 4 tests. x64 `53309793082` passed 6 unit plus 1 integration test with four focus/Invoke/new-snapshot actions and actual canvas captures; hosted post-download verification covered `smoke.png`. ARM64 `53309795999` failed during activation behind hosted Search before COM/capture/actions. Guard `53309747128` retains 39 commit subject/trailer findings plus the separate `libloading` purity finding. | `X64_BOUNDED_PASS__ARM64_AND_OVERALL_GATE_BLOCKED`. `increment.png` post-download hash verification, ARM64 actions/captures, NVDA/physical input, conformance, `purity exe`, `cargo deny`, performance, and complete G1-G12 remain unproven. |
| Winsafe `23dc1cfd35652bc6644a8227a8acfb18a9a7d962` (red-CI lint-fix attempt) | Linux `53311590820` and x64 `53311593410` passed with four actions and unchanged capture hashes. ARM64 `53311595938` reached initial capture then failed Increment focus. CI `53311598520` retained five Windows Clippy findings plus `libloading`; guard `53311601223` remained red. | Historical attempt only. Its x64 pass does not erase same-head CI/ARM64 failures or transfer to later SHAs. |
| Winsafe `a54eb08d7e2a24141e14c5ed219e7d617a6b0344` (latest candidate code head) | Linux `53314700636` and x64 `53314703692` passed with four actions and actual canvas captures. ARM64 `53314706429` failed activation; diagnostic `53315138224` reached initial capture but independent focus readback identified hosted Search box while all prototype controls were unfocused. Guard `53314709632` remains red; CI `53315494187` fails only on `libloading` after the lint/test lanes pass. | `X64_BOUNDED_PASS__ARM64_HOSTED_FOCUS_BLOCKED__OVERALL_GATE_BLOCKED`. No ARM64 Invoke/final capture, increment post-download hash verification, framework selection, or complete G1-G12 claim. |

This is a comparison of evidence coverage, not a performance benchmark or framework selection.
Physical Explorer/touch input, sustained frame rates, complete text/IME behaviour, all host services,
custom vector canvas requirements, exhaustive UIA/screen-reader behaviour, mixed-DPI movement,
Snap Layouts/window-state persistence, and cold-start/size budgets remain unproven where noted.
No candidate is selected, `APP-0002` is not created, A-009 remains `IN_PROGRESS`, and no supply-chain
guard or dependency decision is weakened.
