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
