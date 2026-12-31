# PLATFORM-0003: Rust-generated Windows resources and the hello window

- Status: accepted; scoped runner verification is recorded in P-009's ledger/journal and below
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
   and digest artifacts. Smoke mode alone raises its window with `SetWindowPos(HWND_TOPMOST)`,
   activation, and `BringWindowToTop`; normal windows are not always-on-top. This Z-order request
   is not treated as proof that the screen is unoccluded: a hosted ARM64 first-run setup window
   caused a real mismatch in the diagnostic runs, and P-041 ARM64 runs `52960156133` and
   `52961407454` recorded a centre-occluding `Windows.UI.Core.CoreWindow` titled `Start` in the hit
   tests. Only the CI host matches an exact visible full-screen `Windows.UI.Core.CoreWindow` titled
   `Microsoft account` and posts a bounded, verified `WM_CLOSE`. A host-side monitor also matches
   only the exact hosted ARM64 `Start` class/title, another PID, and geometry covering the screen
   centre, then uses bounded, verified `ShowWindowAsync(SW_HIDE)` before and during launch; it
   does not close the shell process. Product startup never closes, minimizes, or hides foreign
   windows. Diagnostic run `52976288848` showed why `SW_MINIMIZE` was insufficient: Start became
   iconic but remained visible at `[0,0,1024,720]`, so iconic state alone is not accepted as
   cleared. On `e4da6cb`, ARM64 run `52977129023` hid only the exact matched Start window and
   passed all four real portable launches; marker capture was 640×420 with agreement 0.987.
   Foreground and occlusion diagnostics remain visible. Visibility and geometry, real screen-pixel
   agreement (>= 0.90), process exit, and destruction are checked without a lower threshold or
   synthetic-image fallback.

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
- Runner evidence and exact run/job IDs are recorded in P-009's ledger/journal and the scoped
  verification below. Design acceptance alone is not a DONE claim, and the evidence does not extend
  to the production UI framework, hardware/live DPI, accessibility/UIA, or performance tasks.

## Scoped verification

- Source head `5ab25fb2f2377c271bf1b92ef5ee629d85bc6974` passed distinct exact-head CI/guard
  `52125161011`/`52125164044` and PR-event CI/guard `52124987773`/`52124987808`, plus metadata guard
  `52127987691`. Both Windows lanes on both events launched Nalar.exe, reported a real 640x420
  capture with 113 colours and agreement 1.000, and exited cleanly. Resources reported 12 entries,
  nine PNG icons, and manifest/version present; SHA-256 was recorded independently for each run.
- The earlier Z-order-only ARM64 run `52122797594` remained red at agreement 0.6455654761904762,
  and exact CI `52123661307` exposed dead code for `band_fraction` outside tests. Those attempts
  remain in PR #110's history; the final green runs do not erase them or prove a universal ARM64/DPI
  root cause. The evidence supports the observed hosted setup-window occlusion only.
- PR #110 merged as `a2d4eb1ac2ee954ddb58e28207f6c0127353d66f`. Its merged-main CI `52128172687`
  was red because derived method-catalog blocks were stale after C-120, although its 307 tests passed.
  PR #114 regenerated those blocks through autofix and merged as
  `4c500ba1b22c975df018849d17d43aef1cb5b8c9`; merged-main CI `52132096976` and guard `52132096896`
  then passed with `registry-check` at zero findings. Issue #113 preserves both the red and green
  evidence. This later green integrated-tree result is not represented as erasing the earlier red.
- Artifact annotations and check-run results are the evidence used here. Artifact ZIP contents were
  not visually reviewed because artifact/raw-log transports were unreliable; no owner visual-review,
  hardware-DPI, accessibility, performance, P-010, or P-041 claim is made.
