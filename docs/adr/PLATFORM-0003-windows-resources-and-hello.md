# PLATFORM-0003: Rust-generated Windows resources and the hello window

- Status: accepted (design); runner verification is tracked in P-009
- Date: 2026-12-22 (task P-009)

## Context

P-009 requires `build.rs` itself to supply the application manifest, a multi-size icon, and version
metadata. A.14 forbids C/C++/assembly in the dependency graph and requires build automation to be
Rust. Committed `.rc`, `.manifest`, `.ico`, `.res`, or `.obj` inputs would also allow the generated
artifact to drift from its Rust source.

The investigated alternatives have different limits:

- `rc.exe`/`windres` adds a resource-compiler toolchain dependency and is not the Rust-only route.
- `win-resource-builder` with `images` pulls `oxipng`, `libdeflater`, `libdeflate-sys`, and `cc`.
  Without `images`, its typed manifest/version encoders remain pure Rust, but its icon module and
  raw resource insertion API are unavailable to this crate. More decisively, draft PR #110 guard run
  `52104957091` rejected the packaged `tests/fixtures/*.obj` files even with default features off.
  Tag `v0.1.0` was inspected and packages the same binary fixtures, so neither published version is
  acceptable; the dependency was removed rather than weakening `purity deps` or adding an exception.
- `editpe` can rewrite an existing PE after linking. That does not literally let `build.rs` insert
  all three resources into Nalar.exe and makes the result depend on a second PE-rewrite step.
- `embed-manifest` addresses only the manifest, not the complete icon/version requirement.

Microsoft documents that `link.exe` accepts a binary `.res` file, converts it to a resource object,
and links it into the executable. The `.res` container and icon group have documented binary
layouts, so they can be emitted directly without invoking `rc.exe` or `cvtres.exe`.

## Decision

1. `platform/nalar-windows/build.rs` uses project-owned `manifest.rs` and `version.rs` encoders.
   The deterministic manifest explicitly selects Common Controls 6, PerMonitorV2 with PerMonitor
   fallback, the shared Windows 10/11 `supportedOS` ID, `longPathAware=true`, UTF-8 `activeCodePage`,
   and `asInvoker`; `roxmltree 0.21.3` parses the complete XML on every Windows build. The bounded
   version encoder writes fixed file info, UTF-16LE strings, translation, and DWORD-aligned nodes.
   Version numbers come from `CARGO_PKG_VERSION`; product name, original filename `Nalar.exe`,
   description, company, and copyright are supplied in Rust.
2. A small `res.rs` module in the same crate validates the generated ICO and packages ordinal
   `RT_ICON`, `RT_GROUP_ICON`, `RT_VERSION`, and `RT_MANIFEST` entries into a deterministic `.res`.
   It writes the standard empty marker, uses DWORD alignment, rejects duplicate keys and malformed
   or overlapping ICO ranges, and is transactional on error. Tests for all three encoders run on
   non-Windows hosts via `platform/nalar-windows/tests/resources.rs`; the version tests parse the
   resulting nodes independently and check fixed numbers, strings, translation, and alignment.
3. `nalar-identity` draws the existing nine PNG-backed icon sizes in memory. `build.rs` writes only
   `OUT_DIR/nalar.res`, avoids rewriting identical bytes, and emits
   `cargo:rustc-link-arg-bin=nalar=<path>`. No resource binary is committed. The xtask collects the
   canonical artifact as `Nalar.exe`. Non-Windows targets do
   not receive a linker argument; unsupported Windows GNU targets fail explicitly rather than
   silently losing resources. The supported P-009 targets are x64 and ARM64 MSVC.
4. `cargo xtask exe` builds the requested target, checks the resulting PE with the existing
   `purity exe`, verifies the Nalar icon/version resource relationships, calculates SHA-256 through
   the pure-Rust `sha2` crate, and collects `Nalar.exe`, `SHA256SUMS`, and reports below
   `target/dist/<target>/`.
5. The hello window uses raw Win32 through `windows-sys` and GDI/DIB software presentation. Rust
   rasterizes the window content, including the existing Nalar mark and wordmark; no GPU is needed.
   Application Win32 calls and their `unsafe` blocks stay in `platform/windows-services`, while
   `nalar-windows/src/main.rs` remains a thin entry point. The Windows subsystem is used in every
   profile so the existing GUI-subsystem purity rule is not weakened.
6. Smoke mode shows one window, waits for a successful Rust paint, captures the actual client pixels
   from the screen DC, compares them with the painted Rust raster, writes a PNG through
   `nalar-graphics`, posts `WM_CLOSE`, and reports a clean exit. `cargo xtask ci windows` runs this
   same path on `windows-latest` and `windows-11-arm`; workflow YAML only uploads `target/dist/`
   and digest artifacts. Smoke mode alone raises its window with `SetWindowPos(HWND_TOPMOST)` and
   `SWP_NOACTIVATE` so another runner window cannot occlude the screen capture; normal windows are
   not always-on-top. Foreground-window failure is reported as information, not hidden or treated
   as proof; visibility, non-iconic state, pixel agreement (>= 0.90), process exit, and destruction
   are checked without a lower-threshold or synthetic-image fallback.

## Consequences

- The resource encoders and container are project code and must remain bounded, tested, and
  reviewed; using a linker input does not exempt their bytes from A.14 review.
- `roxmltree` is used only as an XML well-formedness parser, not as a resource compiler. Purity
  checks the resolved graph and packaged files for both Windows targets. Any future resource
  dependency must pass that package-content check; disabling a feature is not enough when binary
  fixtures remain in the crate archive.
- The direct `.res` route currently targets MSVC only. Adding GNU requires a separately reviewed
  pure-Rust COFF writer or an explicitly approved toolchain decision.
- GDI is deliberately the first software renderer, not a claim about the production UI framework or
  about A-009/A-034. This task proves resources, native x64/ARM64 launch, real pixels, clean close,
  and artifacts only.
- Runner evidence and exact run/artifact IDs must be appended to P-009's ledger/journal before the
  design is represented as verified. Until then, this ADR records the decision, not a DONE claim.
