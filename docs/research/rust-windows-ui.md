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

Session date 2026-12-22 UTC; observed GitHub 2027-01-02 UTC. The final code-evidence head for this
iteration is `e7b81acba0a7bc4b7a7c2c87e8a23f601556c834`. It follows the initial Winsafe prototype,
a library-target lint fix, a bounded native smoke test, and formatting autofix
[53288979940](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/53288979940). Earlier red
heads and the x64 artifact retry are retained in `docs/progress/JOURNAL.md`; they are not hidden by
the final results below.

### Exact-package and architecture audit

- Exact tag `v0.0.29` resolves to upstream commit
  `71ed88c2a0d18b03ee452f6d4261f4c22f443483`. Its manifest declares MIT, Rust 1.87, edition 2024,
  no package dependencies, `gui = ["comctl", "uxtheme"]`, and a separate optional `raw-dylib`
  feature. The prototype pins `=0.0.29` and selects `gui`; it does not enable `raw-dylib`.
- Exact-tag `src/macros/ffis.rs` uses ordinary system `#[link]` attributes by default and
  `kind = "raw-dylib"` only with that feature. This static branch audit is not a hosted raw-dylib
  result or an exhaustive all-external-features pass.
- The lockfile at the code-evidence head has 532 packages and SHA-256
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

### Candidate comparison and disposition

| Candidate and exact evidence head | Hosted evidence obtained | Overall disposition |
|---|---|---|
| eframe `c71d1354e8344e486fff4795a21867b4987ee9ac` | Linux run `53211676195` passed 38 tests. Windows x64 `53212014927` and ARM64 `53212014875` attempt 2 each passed 12 unfiltered tests, with bounded DX12 CPU captures, native dialog/clipboard checks, clean close, and direct Rust UIA COM focus/Invoke readback. CI `53212014644` and guard `53212014657` fail on the merged `libloading` graph. | `PROTOTYPE_VERIFIED__OVERALL_GATE_BLOCKED` within the recorded bounds. UIA Invoke is not physical input or NVDA; captures and launch-to-exit are not fps or cold-start proof; complete G1-G12 is not established. |
| Xilem/masonry `6395376e06a9042d41aaa8e6196f1e2cee7aa2a8` | Windows package runs each passed one reducer test without opening a window. Linux package and merged CI/guard fail as detailed above, including fontconfig and additional purity findings. | Blocked in the required merged workspace. No window, UIA, screenshot, rendering, Tracy-enabled, or G1-G12 claim follows. |
| Winsafe `e7b81acba0a7bc4b7a7c2c87e8a23f601556c834` | Linux reducer/host tests and Windows x64/ARM64 native window-message smoke pass as tabled above. Merged CI/guard remain red on `libloading`; full Windows CI and production `purity exe` were not obtained. | Limited native-control comparison only. No screenshot, UIA client, custom-canvas, host-service matrix, DPI matrix, performance, or complete G1-G12 evidence. |

This is a comparison of evidence coverage, not a performance benchmark or framework selection.
Physical Explorer/touch input, sustained frame rates, complete text/IME behaviour, all host services,
custom vector canvas requirements, exhaustive UIA/screen-reader behaviour, mixed-DPI movement,
Snap Layouts/window-state persistence, and cold-start/size budgets remain unproven where noted.
No candidate is selected, `APP-0002` is not created, A-009 remains `IN_PROGRESS`, and no supply-chain
guard or dependency decision is weakened.
