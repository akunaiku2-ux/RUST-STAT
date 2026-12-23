# PE resources, installer and code signing (R-001 topic c)

Date: 2026-12-23. Desk research for P-009, P-036 and P-038; the signing decision belongs to
`PLATFORM-0004`.

## Queries

- "SignPath Foundation free code signing open source conditions \"code signing policy\"
  requirements 2026"
- "Certum Open Source Code Signing certificate 2026 price SimplySign cloud individual requirements
  CA/B 460 days"
- "certum.store \"Open Source Code Signing\" cloud SimplySign price EUR 2026"
- "GitHub-hosted Windows runner interactive desktop session UI Automation GUI tests screen
  resolution 2026"

## Sources opened

- [SignPath Foundation terms](https://signpath.org/terms.html) (marked as a draft)
- [Artifact Signing quickstart](https://learn.microsoft.com/en-us/azure/artifact-signing/quickstart)
- `MicrosoftDocs/windows-dev-docs`: `code-signing-options.md` (2026-04-20),
  `smartscreen-reputation.md`, `smart-app-control/overview.md`, `open-a-developer-account.md`
- [Certum shop](https://shop.certum.eu/code-signing.html),
  [Certum store](https://certum.store/code-signing.html),
  [open-source certificate guide](https://my-ssl.com/learn/open-source-code-signing-certificate)
- [`/MANIFEST`](https://learn.microsoft.com/en-us/cpp/build/reference/manifest-create-side-by-side-assembly-manifest),
  Win32 `high-dpi-desktop-application-development-on-windows.md`
- `rust-lang/rust` `compiler/rustc/build.rs` and `linker.rs`; rustc codegen options; Rust
  reference, linkage; `winit` 0.30.13 Windows event loop
- `README.md` of `winresource`, `editpe`, `cargo-packager`; `embed-resource` `windows_msvc.rs`;
  crates.io records of `embed-manifest` and `msi`

## Manifest, icon and version information

- `link.exe` defaults to `/MANIFEST`, which writes a side-by-side file instead of embedding it, and
  rustc passes no manifest option. An unmarked process is DPI unaware and bitmap-stretched.
  `winit` makes its own process per-monitor aware at run time, but long paths, the UTF-8 code page
  and the supported-OS list still need a manifest.
- `embed-manifest` 1.5.1 (MIT) embeds a manifest from `build.rs` without LLVM or MinGW tools.
- The compiler's own build script embeds its manifest with the linker options `/MANIFEST:EMBED`
  and `/MANIFESTINPUT`. A build script can do the same with XML written to `OUT_DIR`, so no
  `.manifest` file (forbidden by A.14) enters the repository.
- `winresource` 0.1.34, `winres` (last release 2021) and `embed-resource` 3.0.12 run a resource
  compiler (`rc.exe` or `windres`).
- `editpe` 0.2.4 (BSD-2-Clause, pure Rust) rewrites the resource directory of a built PE file:
  icons, manifest and version information.
- `-C target-feature=+crt-static` links the C runtime statically; `-C control-flow-guard` is off by
  default and available.

## Installer

- WiX, NSIS and Inno Setup are scripting languages, forbidden by A.14.4. `cargo-packager` builds
  installers through NSIS or WiX.
- The `msi` crate (rust-msi) is maintained (0.11.1, 2026-10-31, MIT) but is a database library, not
  an installer builder.
- So `nalar-setup` stays a Rust installer of our own (P-036), next to the portable `.zip`.

## Code signing

| Route | Cost | For an individual in Indonesia | SmartScreen |
|---|---|---|---|
| Microsoft Store, MSIX (the Store re-signs) | free; free registration with ID check | yes | no warning |
| Microsoft Store, MSI or EXE | needs a certificate from a trusted CA | only with one of the rows below | no prompt for Store installs |
| SignPath Foundation | free, application required | possible | reputation builds over time |
| Certum Open Source (cloud) | EUR 49 (other forms from EUR 25) | yes | reputation builds over time |
| Azure Artifact Signing | about USD 10 per month | no: individuals only in the US and Canada | reputation builds over time |
| No signature | free | yes | warns for each new file |

- SmartScreen reputation is per file, so every new unsigned build starts at zero. EV certificates no
  longer skip this (since 2024). Smart App Control, on clean Windows 11 installs, can block unknown
  unsigned programs outright.
- SignPath conditions include: OSI licence without commercial dual licensing, no proprietary code,
  the project is maintained and already released, its own CI builds the binaries, multi-factor
  authentication, a "code signing policy" page naming SignPath, product name and version metadata,
  and manual approval of each release. The certificate names SignPath Foundation as publisher, and
  acceptance is at their discretion.
- Certum certificates are issued to individuals with "Open Source Developer" in the name. Signing
  uses the SimplySign mobile app, which makes unattended CI signing doubtful. Certificates last at
  most 460 days since 2026-03-01.
- Microsoft's two pages disagree about Artifact Signing organisations: `code-signing-options.md`
  lists the US, Canada, the EU and the UK; the newer quickstart adds Australia, New Zealand, Japan,
  Korea, Singapore, Switzerland, Norway and Israel. Individuals remain US and Canada only.

## Decisions

- P-009: embed the manifest with `embed-manifest` or the linker options (chosen in that task); add
  icon and version information with `editpe` or our own resource writer (`PLATFORM-0003`), not
  with `rc.exe`.
- P-036: write `nalar-setup` in Rust.
- P-038: releases stay unsigned (checksums, attestations, clear guidance) until the owner chooses.
  SignPath is the free route after a first release exists. The Store is a later, optional channel:
  it needs an MSIX package, which A.15 ranks P2.

## Confidence and uncertainties

Microsoft documentation and SignPath terms: high; prices and country lists change. Unchecked:
whether Store registration accepts this owner's ID; MSIX packaging without a scripted tool; whether
`editpe` output keeps Authenticode-ready headers; whether SignPath accepts a project developed by
an agent.
