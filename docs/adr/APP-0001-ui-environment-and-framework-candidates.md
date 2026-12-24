# APP-0001: Application environment and UI framework candidates

- Status: accepted
- Date: 2026-12-24
- Task: A-001
- Related: C.2, A-009, R-001, PLATFORM-0006, PLATFORM-0007

## Context

A-001 audits the application toolchain, GitHub-native verification path, current crate versions,
and UI framework candidates. C.2 reserves the framework choice for A-009 and ADR `APP-0002`, after
real Windows prototypes pass G1-G12. This ADR therefore records an audit and a prototype order, not
a final framework selection.

Exact versions and MSRVs were rechecked on 2026-12-24 against the `rust-lang/crates.io-index`
entries through the GitHub Contents API. Licences come from the released crate or project
`Cargo.toml` records gathered in R-001 and spot-checked against the project workspaces. An index
entry describes dependency requirements; it does not prove that the packaged crate or linked
binary satisfies A.14.

## Decision

### Toolchain and verification environment

- Rust **1.100.1** remains pinned in `rust-toolchain.toml`, with `rustfmt`, `clippy`,
  `x86_64-pc-windows-msvc`, and `aarch64-pc-windows-msvc`. The workspace uses edition 2024 and
  `rust-version = "1.100"`. Every selected release below declares an MSRV no higher than the pinned
  toolchain, or does not declare one; compilation in A-009 remains necessary for the latter.
- The sandbox has no Rust toolchain. Builds and tests use `ci.yml` (`ci-fast`, Windows x64, and
  Windows ARM64), while `dev-rust.yml` and `dev-windows.yml` run focused experiments. A PR that
  changes only documentation skips the Windows jobs, so this ADR is not evidence that a UI candidate
  builds on Windows.
- Standard hosted runners have no GPU. A-009 must exercise DirectX 12 with WARP or another Rust
  software-rendering path on both Windows architectures; Vulkan and adapter fallback remain
  measurements, not assumptions.
- `purity deps` checks the merged Windows graphs with `--all-features` and also checks development
  dependencies. Feature trimming can reduce the prototype runtime, but it cannot turn a trimmed
  graph into a `purity deps` pass. `purity exe` must inspect the binary that was actually linked.

### `gh` and Actions capability recheck

On 2026-12-24, `gh auth status`, `gh repo view`, `gh workflow list --all`, `gh pr view 44`, and
`gh issue view 45` succeeded. The token is configured for HTTPS Git operations; the public
repository reports push and admin repository permissions, although organization and settings
endpoints can still return 403 as recorded in `docs/OWNER_SETUP.md`. The active workflows are
`ci`, `ci-guard`, `autofix`, `dev-rust`, and `dev-windows`.

Existing probes and merged PRs establish the rest of the path:

- Run [50981036651](https://github.com/akunaiku2-ux/RUST-STAT/actions/runs/50981036651) dispatched a
  workflow and probed Ubuntu, Windows x64, and Windows ARM64 runners. The images provided Rust
  1.100.1 and `gh` 2.107.0; public standard runners have 4 vCPU and 16 GiB RAM.
- Issues, labels, pulls, pushes, PR creation, and squash merges have already been used successfully;
  C-002 is PR #44 and its handover is Issue #45.
- Run logs and artifacts on blob storage are not directly readable from the sandbox. CI findings
  must remain available through check-run annotations, commit statuses, PR comments, and the CI
  digest. Dispatched check runs do not satisfy PR required checks, so `PLATFORM-0007` also writes
  commit statuses.
- The agent cannot administer rulesets or every repository setting. Required-check configuration
  remains an owner action, not a capability claimed by this audit.

### Verified crate versions

Versions in this table are exact release entries, not versions on a project's development branch.
`winit` 0.31.0-beta.5 exists in the index, but 0.30.13 is the latest stable release and the version
required by the selected `egui` and `xilem` releases. `wgpu` 30.0.2 and 31.0.1 are listed separately
so that incompatible major-version APIs are not mixed.

| Crate | Verified version | MSRV | Licence | Use and compatibility |
|---|---|---|---|---|
| `eframe`, `egui`, `egui-wgpu`, `egui-winit`, `egui_kittest` | 0.38.1 | 1.95 | MIT OR Apache-2.0 | UI, window integration, and headless AccessKit tests |
| `winit` | 0.30.13 | 1.70.0 | Apache-2.0 | Windowing and IME; required as `^0.30.13` by `egui-winit` 0.38.1 |
| `wgpu` | 30.0.2 | 1.87.0 | MIT OR Apache-2.0 | Resolved for `egui-wgpu` 0.38.1 and optional in `vello` 0.12.1 |
| `wgpu` | 31.0.1 | 1.87.0 | MIT OR Apache-2.0 | Latest stable in the index; only for a compatible build such as the own-toolkit fallback |
| `accesskit` | 0.25.2 | 1.87 | MIT OR Apache-2.0 | Accessible tree used by `egui` 0.38.1 and `masonry` 0.5.0 |
| `accesskit_windows` | 0.35.3 | 1.87 | MIT OR Apache-2.0 | Windows UI Automation adapter |
| `accesskit_winit` | 0.34.3 | 1.87 | Apache-2.0 | Winit adapter resolved for the `egui` and `xilem` candidates |
| `parley` | 0.14.0 | 1.96 | Apache-2.0 OR MIT | Text layout option for the own-toolkit fallback |
| `cosmic-text` | 0.19.0 | 1.89 | MIT OR Apache-2.0 | Alternative text layout option |
| `vello` | 0.12.1 | 1.89 | Apache-2.0 OR MIT | Vector rendering option; its optional `wgpu` dependency is `^30.0.0` |
| `tiny-skia` | 0.12.0 | not declared | BSD-3-Clause | CPU vector-rendering fallback |

### Candidate frameworks and purity pre-screen

The pre-screen resolved the crates.io index graphs for both MSVC targets and looked for native build
helpers and `links` keys. It did not download every package, execute build scripts, inspect every
packaged C/assembly file, or link a Windows executable. Consequently, “no helper found” below is a
reason to prototype, **not** a purity pass. Package contents, `cargo deny`, `purity deps`, and
`purity exe` remain A-009 evidence.

| Candidate | Verified release | Licence | MSRV | Audit result and disposition |
|---|---|---|---|---|
| `egui` through `eframe` | 0.38.1 (2026-12-15) | MIT OR Apache-2.0 | 1.95 | **Prototype first.** AccessKit is enabled by default and `egui_kittest` can query the tree without a window. Default and trimmed index closures found no native build helper or unapproved `links`; `renderdoc-sys` and `windows-sys` still require package-level and binary checks. |
| `xilem` / `masonry` | 0.5.0 (2026-12-03) | Apache-2.0 | 1.100 | **Prototype second.** AccessKit is present, but the project describes itself as alpha. The index closure found no native build helper or `links`; actual package and runner behaviour are unproven. |
| `winsafe` | 0.0.29 (2026-09-01) | MIT | 1.87 | **Retain for native-control comparison.** Its index closure contains only the crate itself and no `links` or native helper. Custom charts still need Rust drawing code, and Windows API isolation through `HostServices` needs a real prototype. |
| Own toolkit | Components in the table above | All listed licences are allow-listed | Highest declared: 1.96 (`parley`) | **Fallback.** No integrated graph exists yet. It offers the most control over purity, accessibility, and custom canvases, but also the largest implementation and test burden. |
| `iced` | 0.14.0 (2025-12-07) | MIT | 1.88 | **Hold.** The index closure found no native build helper or `links`, but accessibility issue #552 is open and there is no AccessKit integration. G9 would require our own accessibility implementation. |
| `floem` | 0.2.0 (2024-11-14) | MIT | 1.80 | **Hold.** No AccessKit dependency and no newer crates.io release; its graph uses `wgpu` 22. `rayon-core` is allow-listed, while `glutin_wgl_sys` and `renderdoc-sys` still need package-level checks. |
| GPUI | 0.3.0 (2026-12-09) | Apache-2.0 | not declared | **Reject the current graph.** AccessKit is present, but Windows pulls `vswhom-sys` 0.1.3, which uses `cc` to compile C++. That violates A.14 unless the upstream graph changes and CI proves otherwise. |
| Slint | 1.19.1 (2026-11-24) | GPL-3.0-only OR Slint royalty-free 2.0 OR Slint software 4.0 | 1.95 | **Excluded.** There is no permissive licence option accepted by `deny.toml`; technical evaluation cannot remove that blocker. |

Dioxus desktop, Tauri, WinUI 3, WPF, WinForms, Qt, GTK, Flutter, and Electron remain excluded for the
reasons in C.2 and R-001: WebView/HTML/JavaScript, a non-Rust UI language or runtime, or native
C/C++ dependencies.

### Prototype order and constraints

1. Build `eframe` 0.38.1 first. Use the DirectX 12 path with WARP fallback and do not enable the
   `glow`/OpenGL backend for the Windows prototype. If `eframe` prevents the required `HostServices`
   boundary, compare the lower-level `egui-winit`/`egui-wgpu` integration before changing frameworks.
2. Build `xilem`/`masonry` 0.5.0 second and `winsafe` as the native-control comparison. Assemble the
   own-toolkit fallback if the shortlisted candidates cannot close G1-G12 with Rust code in `app-*`.
3. Reconsider `iced` or `floem` only if accessibility and maintenance evidence changes. Reconsider
   GPUI only after its Windows dependency graph passes the same guard. Slint remains licence-
   excluded.
4. For AccessKit-based prototypes, give live regions stable IDs and explicitly supply missing table,
   heading, dialog, and menu roles. Test the tree with `egui_kittest` on Linux where applicable and
   with a UI Automation client on Windows; a third-party NVDA report is not our G9 evidence.
5. Preserve Clean Architecture and MVI. Reducers remain pure, the UI thread performs no engine or
   file I/O, Windows services stay behind `HostServices`, and fake engine/host implementations stay
   in `app-testkit` or `#[cfg(test)]`.

## Alternatives

- **Choose a framework from this desk audit:** rejected; C.2 explicitly requires A-009 prototypes
  and `APP-0002`.
- **Treat the index pre-screen as proof of Rust purity:** rejected; it cannot see every packaged
  source file, build-script action, or imported DLL.
- **Combine `eframe` 0.38.1 with the latest `wgpu` 31.0.1:** rejected; `egui-wgpu` 0.38.1 requires
  `wgpu` `^30.0`. The prototype must use the compatible 30.x line unless the UI crate also changes.
- **Enable every runtime backend:** rejected for the Windows prototype. It expands the runtime and
  driver surface without improving the required DX12/WARP evidence. The separate `--all-features`
  purity check still applies.

## Consequences

- A-009 must add real prototype crates and a lockfile, then publish run links and artifacts for
  G1-G12 on Windows x64 and ARM64. In particular, it must resolve the `renderdoc-sys` package
  questions, run `cargo deny` and `purity deps`, and inspect actual imports with `purity exe`.
- `APP-0002` will select the framework or document the closest candidate and the Rust code needed to
  close its gaps. Until then, no production `app-*` crate may claim that a framework has passed.
- The first UI PRs must include code and tests, not only documentation, so the Windows lanes actually
  run. Performance, IME, DPI, Snap Layouts, Mica, and screen-reader behaviour remain unmeasured here.
