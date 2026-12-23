# GUI testing on Windows CI (R-001 topic f)

Date: 2026-12-23. Input to A-009, A-032 and P-022.

## Queries

- "GitHub-hosted Windows runner interactive desktop session UI Automation GUI tests screen
  resolution 2026"
- "NVDA screen reader test in GitHub Actions windows runner Rust egui AccessKit CI 2026"
- "egui eframe app GitHub Actions windows NVDA speech log test accesskit workflow
  nvda-testing-driver Rust 2026"

## Sources opened

- [Hosted-runner desktop probe](https://github.com/Sixteen1-6/eileen/pull/24) (six runs on
  2026-10-21), [shattered-islands#26](https://github.com/frandev94/shattered-islands/issues/26),
  [slop-calc-sheet-manager#114](https://github.com/viell-dev/slop-calc-sheet-manager/issues/114)
- [actions/runner-images#14049](https://github.com/actions/runner-images/issues/14049)
- NVDA on hosted runners: [orbit#124](https://github.com/pooya-labs/orbit/pull/124),
  [bootible#155](https://github.com/bootible/bootible/pull/155)
- `egui_kittest` and `uiautomation` crate records; wgpu `xtask/src/install_warp.rs`

## Findings

| Finding | Confidence |
|---|---|
| x64 hosted Windows runners run job steps in an interactive console session: windows are visible to UI Automation and screenshots are not black. One 1024x768 display at 96 DPI, no audio device, no physical input, only one monitor. | medium (third-party probes) |
| Job processes run elevated; a medium-integrity client cannot drive an elevated window, and Windows reports success while doing nothing. A test client and the app under test must run at the same integrity level. | medium |
| Loading the .NET `System.Windows.Automation` client in a process hides native controls from the COM client in that process. Use the COM `IUIAutomation` API. | medium |
| On `windows-11-arm` a full-screen "Microsoft account" window holds the foreground, so `SetForegroundWindow` fails (#14049). UI Automation reads work; injected input may not. | medium |
| NVDA can run on hosted runners without a sound card, with speech captured as text (Speech Viewer read through UIA, or Guidepup). The examples test web and Electron apps, not egui. | medium |
| `uiautomation` 0.26.0 (Apache-2.0) is a Rust client for the COM UI Automation API; `egui_kittest` 0.38.1 runs egui headless and queries its AccessKit tree, with optional image snapshots. | high |

## Decisions

A test ladder, cheapest first:

1. Logic and layout tests in Linux `ci-fast` without a window (`egui_kittest` if egui is chosen).
2. Snapshot tests with the software renderer on the Windows runner.
3. UI Automation smoke tests of the built `Nalar.exe` with `uiautomation` on x64: names and roles of
   every interactive control, open a sample, run one method. On ARM64, read-only checks until the
   foreground problem is solved.
4. NVDA only as a later, optional check (A.15 ranks it P2).

No test may depend on screen size beyond 1024x768, on audio, or on DPI other than 96; DPI scaling
is tested with the app's own scale harness.

## Uncertainties

Nothing here has been run by this project. P-022 verifies the desktop claims on our runners before
relying on them.
