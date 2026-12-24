# Verified claims of the master prompt (platform, app and engine infrastructure)

Status of every claim the prompt asks to verify (A.3.6 point 20), except the numerical-method claims
that AGEN-2 records in `verified-claims-methods.md`, and the A.14 rules, which are the owner's
decision (the library examples in A.14 are checked here).
Status values: `dikonfirmasi` (confirmed), `dibantah` (refuted), `berubah` (changed). "Where" names
the prompt section (line). All checks are dated 2026-12-23. Desk research: claims about behaviour on
our runners are proven by the named task.

| Claim | Where | Status | Evidence |
|---|---|---|---|
| Standard runners are free and unlimited for public repositories, `windows-11-arm` included | A.3.3 (161), D.2 (1890) | dikonfirmasi | GitHub docs; `github-platform.md` |
| Labels `windows-latest`, `windows-2025`, `windows-2025-vs2026`, `windows-2022`, `windows-11-arm`, `windows-11-vs2026-arm`, `ubuntu-latest`, `ubuntu-24.04`; 4 vCPU and 16 GB on public repositories, 2 vCPU and 8 GB on private ones | A.3.3 (161), D.2 (1890) | dikonfirmasi | runner docs and images; `ubuntu-latest` is already Ubuntu 26.04 |
| Job time, cache size (about 10 GB, oldest evicted), artifact retention and parallel jobs are limited; scheduled workflows stop after 60 idle days | A.3.3 (161) | dikonfirmasi | `github-platform.md` |
| A push with `GITHUB_TOKEN` starts no workflow, a dispatch does; do dispatched check runs satisfy required checks? | A.3.3 (159) | dibantah for the checks | they are not counted on the pull request, so dispatch runs write commit statuses (PLATFORM-0007) |
| Workflows need *Read and write permissions* as the repository default | D.2 (1892) | berubah | explicit `permissions:` are enough (`github-platform.md`); applied settings are in `docs/OWNER_SETUP.md` |
| Private repositories: monthly quota and a Windows minute multiplier | D.2 (1890) | berubah | per-minute SKU rates replace the multiplier page |
| Only larger (paid) runners have a GPU | D.2 (1890), A.15 (1530) | dikonfirmasi | larger-runners docs; WARP path to prove at A-009 |
| `windows-latest` is Windows Server, `windows-11-arm` a Windows 11 client; MSVC preinstalled | D.2 (1890), A.15 (1531) | dikonfirmasi | runner-images: Server 2025, Windows 11 26200, both VS 2026 |
| A rolling pre-release can be updated with `gh release` and `contents: write`; public assets need no login, Actions artifacts do | D.2 (1891) | dikonfirmasi, unless release immutability is enabled | `github-platform.md` |
| Typical Actions include `actions/attest-build-provenance` | D.2 (1893) | berubah | it only wraps `actions/attest` |
| Azure Artifact Signing (GA January 2026, GitHub Actions integration): organisations in US, CA, EU, UK and individuals in US, CA; not available to an individual in Indonesia | D.2 (1894), A.15 (1532) | berubah | individuals unchanged; the quickstart lists more organisation countries; `artifact-signing-action` exists; GA date not checked |
| SignPath Foundation signs open-source projects for free, with conditions | D.2 (1894), A.15 (1532) | dikonfirmasi | terms; also requires a released, maintained project and approval per release |
| Certum Open Source certificates cost tens of euros a year, with cloud signing | D.2 (1894) | dikonfirmasi | EUR 49 cloud, EUR 25 code |
| Unsigned files trigger SmartScreen; every certificate type, Azure included, still builds reputation | D.2 (1894), A.15 (1532) | dikonfirmasi | Microsoft docs; the Store MSIX channel shows no warning; antivirus false positives not checked |
| `embed-manifest` (MIT, 1.5.0) embeds a manifest without LLVM or MinGW | D.2 (1895), A.14.4 | berubah | latest is 1.5.1; the rest confirmed |
| Rust does not embed a manifest by default | A.15 (1534) | dikonfirmasi | `link.exe` default `/MANIFEST`; rustc passes no option; proof at P-009 |
| `winres`, `winresource` and `embed-resource` call the resource compiler; a pure-Rust option must be found | D.2 (1895) | dikonfirmasi | option: `editpe` |
| WiX and NSIS are non-Rust DSLs; `cargo-packager` uses them | D.2 (1896), A.15 (1533) | dikonfirmasi | project README |
| `rust-msi` is stale for this purpose | D.2 (1896) | dibantah | `msi` 0.11.1 (2026-10-31) is maintained, but builds no installer |
| `egui`/`eframe` 0.37 is current | D.2 (1897) | berubah | 0.38.1 |
| AccessKit's Windows adapter implements UI Automation, text editing included | D.2 (1897), A.15 (1540) | dikonfirmasi | AccessKit README; proof at A-032 |
| Other projects run NVDA on Windows runners to check spoken words | D.2 (1897) | dikonfirmasi | orbit#124, bootible#155 |
| `egui` with AccessKit is used in NVDA tests in other projects' CI | C.2 (1746) | berubah | no egui example found in CI; a scripted NVDA check of egui 0.38 exists (Spurwerk#42) |
| GPUI ships an old crates.io release, so users pin snapshots | D.2 (1897), C.2 (1746) | berubah | 0.3.0 released 2026-12-09 |
| GPUI has AccessKit since May 2026 | D.2 (1897), C.2 (1746) | dikonfirmasi | zed commit of 2026-05-27 |
| Slint is excluded for its licence | D.2 (1897), C.2 (1746) | dikonfirmasi | no permissive option |
| `iced` is MIT with `wgpu` and `tiny-skia` renderers | C.2 (1746) | dikonfirmasi | crate index and `Cargo.toml` |
| `xilem`/`masonry` are alpha; `winsafe` wraps native Win32 controls without a GPU | C.2 (1746) | dikonfirmasi | project READMEs |
| Dioxus desktop is an HTML UI in a WebView | C.2 (1746) | dikonfirmasi | Dioxus README; its native renderer is experimental and CSS-styled |
| Static CRT and Control Flow Guard are available through rustc flags, on the latest stable Rust | D.2 (1898) | dikonfirmasi | rustc book, Rust reference; 1.100.1 is the latest release |
| Rust compression, ZIP, Parquet, font and image crates can replace C libraries | A.14.3 (1505) | berubah | all clean except Parquet `zstd`, which has no Rust backend yet (arrow-rs#12775) |
| Lean Polars features pass the purity rule | B.6 (1642) | dibantah | every variant compiles code with `cc` |
| `polars-readstat-rs` is MIT | B.6 (1642) | dibantah | Apache-2.0, and its closure compiles C |
| Fluent System Icons are MIT; fallbacks Lucide ISC, Phosphor MIT, Tabler MIT | C.3b (1788) | dikonfirmasi | repository licences |
| `usvg`/`resvg` are permissive and pure Rust | C.3b (1790) | dikonfirmasi | Apache-2.0 OR MIT; clean closure |
| Initial Nalar motion tokens (83–100, 167–200, 250–300, maximum 400 ms) are proposals that may be tuned after Fluent 2 verification | C.3b (1798) | dikonfirmasi as prompt guidance, not as Fluent token values | Pinned Fluent UI React durations span 50–500 ms in eight named steps; WinUI is separate and remains A-003/A-004. This study does not auto-tune C.3b; final Nalar values belong to A-008/A-045 and an ADR. See `docs/design/references/fluent2.md` |
| High DPI needs `PerMonitorV2`; unaware windows are bitmap-stretched | A.15 (1535) | dikonfirmasi | Microsoft High DPI docs; proof at A-009, A-034 |
| Windows IME works through the window library; bidi and complex scripts are limited in Rust text engines | A.15 (1536) | berubah | `winit` has IME events; `cosmic-text` uses `unicode-bidi`, `epaint` does not; RTL stays unsupported |
| Segoe UI Variable may not be bundled | A.15 (1537) | dikonfirmasi | Microsoft font FAQ; load at run time (A-011) |
| Mica needs DWM and Windows 11 | A.15 (1538) | dikonfirmasi | Microsoft design docs (22000+); `wgpu` compatibility at A-011 |
| Snap Layouts on a custom title bar needs hit testing | A.15 (1539) | dikonfirmasi | `HTMAXBUTTON` in `apply-snap-layout-menu.md` |
| Long paths need the manifest setting | A.15 (1541) | dikonfirmasi | `longPathAware` plus the `LongPathsEnabled` registry value |
| Windows 11 on Arm emulates x64; native ARM64 is faster | A.15 (1543) | dikonfirmasi | Microsoft Arm docs; proof at P-009 |

Numerical-library claims (B.6, 1633) are in `verified-claims-methods.md` and `METHODS-0001`. Changed
and refuted claims that alter later work are recorded in ADR `PLATFORM-0009`.
