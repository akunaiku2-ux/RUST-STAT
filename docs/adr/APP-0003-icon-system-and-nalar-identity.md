# APP-0003: Icon system and Nalar visual identity

- Status: implemented and merged in `59cf92c`; merged-main CI green; closeout record pending
- Date: 2026-12-22
- Task: A-044
- Related: C.3b, C.3d, C.7, A-008, A-009, A-011, A-013, A-032, A-033, A-046, P-009, P-014, APP-0001, APP-0002, APP-0004
- Evidence log: [`docs/research/icon-system.md`](../research/icon-system.md)
- Applicable visual checklist: [`docs/design/icon-system-review.md`](../design/icon-system-review.md)

## Context

C.3b requires one icon family, a typed asset registry, a pure-Rust render/cache/tint path, headless
snapshots, and a Nalar application icon and wordmark drawn by Rust code. APP-0001 and APP-0004 reserve
framework selection and the production shell for A-009; they do not prevent framework-independent
asset and rendering foundations in A-044.

The design must not turn source availability, static colour calculations, or a successful compile into
claims about realized legibility, accessibility, DPI behaviour, performance, or framework adoption.

## Decision

### 1. Use only Fluent System Icons at an exact upstream pin

Nalar selects **Fluent System Icons**, licensed under MIT, from
`microsoft/fluentui-system-icons` commit
`acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331` (committer date `2026-12-14T12:07:22Z`).
The raw `LICENSE` at that commit grants MIT permission and carries `Copyright (c) 2020 Microsoft
Corporation`. No Lucide, Phosphor, Tabler, emoji, or other icon family is mixed into this system.

The initial semantic subset contains 30 icons × three sizes (16/20/24) × two styles
(regular/filled) = **180 unmodified SVG files**. `Panel Bottom` and `Diagram` are excluded because the
pin does not provide all six required variants; missing sizes must never be synthesized from another
size. The complete names, hashes, sizes, and upstream blob identities are recorded beside the assets.
The initial subset is a foundation, not a claim that every future command already has an icon.

Folder Open, Arrow Undo, and Arrow Redo have upstream `directionType: "mirror"` metadata. Their typed
registry entries retain that fact so a later RTL host can mirror them deliberately. Missing metadata
on other icons is not evidence that mirroring is safe or unsafe.

### 2. Parse a deliberately narrow SVG profile and tessellate with tiny-skia

The production path uses `roxmltree` for XML, `svgtypes` 0.15.3 for path-token parsing, and
`tiny-skia` 0.12.0 for CPU vector rasterization. Default features that pull image, font, system-font,
or native dependencies are disabled. The Fluent SVG loader accepts only the audited Nalar profile: one
square `svg`, one `path`, solid fill, no DTD/external entities/scripts/images/text/transforms/gradients,
and absolute `M/L/H/V/C/Z` path commands. A separate Nalar-owned Rust geometry constructor additionally
accepts absolute `Q` for quadratic curves in code-drawn identity and font outlines. Unsupported input
fails closed rather than being partially rendered. SVG default nonzero fill corresponds to
`FillRule::Winding`.

This is a pure-Rust vector tessellation/raster path, not a claim that the loader is a general SVG
implementation. `resvg`/`usvg` 0.51 may be used only as an independent development comparison; their
API and feature suitability are not assumed for production.

Raster requests include logical size, integer DPI percentage from 100 through 300, tint, style, and
mirror direction. Output dimensions and physical origins are rounded explicitly to whole device
pixels. Parsed vectors and rendered RGBA images have bounded caches; every raster key includes the
asset variant, output geometry, tint, and direction so theme/accent/DPI changes cannot reuse a stale
image. Cache hits are mechanism tests, not performance benchmarks.

PNG/ICO container encoding stays in Nalar's Rust source and uses the already-resolved pure-Rust
`miniz_oxide` 0.9.1 for deterministic zlib level 6. The [exact-package audit](../research/miniz-oxide-0.9.1-audit.md)
verifies the registry checksum, release-commit provenance, `MIT OR Zlib OR Apache-2.0` licence files,
and locked source. The manifest and registry API declare no `rust-version`; the upstream changelog
states MSRV 1.60, but no Rust 1.60 compile was run. The decoder is limited to non-interlaced
RGBA8/filter-0 Nalar PNGs, bounds output from dimensions validated at IHDR, and checks chunk CRCs
plus zlib Adler-32. It is not presented as a general PNG decoder.

### 3. Semantic tint and consumption contracts stay independent of a UI framework

`IconId`, `IconSize`, `IconStyle`, and `IconState` are typed. Regular is the ordinary variant and
filled is the selected/active variant. Light/Dark semantic colours come from APP-0004; accent and
Windows high-contrast colours are inputs rather than invented fixed substitutions. Disabled, hover,
pressed, and selected states have explicit tint resolution and cache-key coverage.

Framework-independent descriptors require navigation items to pair a 24 lp icon with a visible label,
icon-only buttons to pair a 20 lp icon with both tooltip and accessible name, and dense-row icons to
use 16 lp. These descriptors do not prove that a future framework control exposes the correct UIA
tree. A-009/A-013/A-032/A-035 retain realized keyboard, tooltip, UIA, contrast, and live-theme tests.

### 4. Draw Nalar identity as Rust vector geometry

The application mark is original Nalar geometry: a bold `N`, data points, a diagonal regression stroke
through them, and a thin confidence band. It has colour, monochrome, and explicit high-contrast
variants. The wordmark uses vector outlines derived from the same Inter UI fallback selected by
A-008/APP-0004, with its exact source pin, variable-font instance, licence, and outline provenance
recorded. No font or icon binary is needed to draw the identity at runtime.

`build.rs` renders multiple sizes and encodes a deterministic multi-image `.ico` into Cargo's
`target/.../out/` directory. ICO/PNG bytes are generated artifacts and are never committed. A headless
binary writes PNG galleries and the ICO under `target/` for CI artifact upload and human inspection.

At native 16 px, `MarkGeometry::render` selects a dedicated optical variant rather than shrinking the
64-unit rings and faint band. Its Rust vector paths use the destination pixel grid, solid two-pixel
contrasting data points, a minimum-alpha confidence band, and disabled antialiasing; sizes above 16
retain the detailed geometry. This is a design correction, not visual evidence by itself. The 16 px
design is accepted only after actual rendered-artifact inspection. Geometry intent, nonempty alpha
tests, and image dimensions alone do not establish legibility. Realised Windows icon-resource
insertion belongs to P-009/PLATFORM-0003, not this foundation.

## Alternatives considered

1. **Use a full SVG renderer with default features:** rejected for this narrow, audited asset profile
   because font/image/system integrations enlarge the graph and obscure the supported-input boundary.
2. **Copy missing sizes or mix icon families:** rejected; it would falsify variant provenance and
   violate C.3b.
3. **Store a prebuilt ICO, font, or PNG identity asset:** rejected; C.3b requires Rust-drawn identity
   and build-time ICO generation.
4. **Treat nonempty rendering as proof of visual quality or accessibility:** rejected; C.3d/C.7
   require artifact inspection and later realized application tests.
5. **Select a UI framework or production shell here:** rejected; those decisions remain in A-009 and
   APP-0002.

## Consequences and open verification

- The asset subset is reproducible and licence notices travel with the SVGs and
  `app/app-designsystem/THIRD_PARTY_LICENSES.md`. `about_notice_data()` carries both complete Fluent
  and Inter notice records for the future About screen; A-013 owns that screen's presentation.
  Aggregation into the release-level root `THIRD_PARTY_LICENSES.txt` remains platform-owned P-014.
- Unsupported future SVGs require an explicit profile extension and new comparison tests; they must
  not be silently simplified.
- Bounded caching costs memory and requires invalidation tests; no latency or memory target is claimed
  without A-034 measurements.
- Earlier code head `37ae4d81a8f5060c59bd029419e88240d717a6fb` passed autofix 51771245850, CI
  51771439989 (Linux, Windows x64/ARM64, digest), and guard 51771442901. Dev-run 51770619199 on parent
  `820243f` passed 16 app-designsystem tests. An audit found that the earlier gallery totals were
  hardcoded; the final implementation counts successful file writes and render requests, tests each
  sheet, independently derives 1,044 requests from the public inventory, and compares 13 reported files
  with 13 directory entries. All encoded/pixel CRC baselines remain unchanged. These are branch results,
  not merged-main acceptance.
- Follow-up source head `a66c81511aa7b6ec3959465381763640b8db5748` changed only the gallery review
  wording and a stale test comment. PR CI 51782723804 and guard 51782723812 passed as merge-PR evidence,
  not exact-head evidence. Record head `20945662674ac2945a73903e09d96002b6dc418b` has an identical `app/`
  tree; dispatch CI 51784761649 (fast, Windows x64/ARM64, digest) and guard 51784764091 passed on that SHA.
  Its four exact-head artifacts are linked in PR #82 `issuecomment-8065943249`, but those ZIPs have not been
  opened by the agent or owner; metadata hashes are not visual inspection evidence.
- The locked dependency graph, `purity deps`, and Windows x64/ARM64 builds passed in that CI run.
  No `cargo deny` invocation was found in the current workflows/xtask. The separate
  [exact miniz_oxide 0.9.1 package audit](../research/miniz-oxide-0.9.1-audit.md) has now read the
  registry archive endpoint and exact release source, matched the registry/index/lockfile checksum,
  and inspected licences, MSRV evidence, locked source, RustSec, GitHub Advisory, and exact OSV results.
  Run 51924752120 returned `{}` for both exact package/version queries at `2026-12-26T08:56:16Z`;
  this is point-in-time evidence, not proof that no undisclosed defect exists. The audit explicitly does
  not claim a local binary-archive hash recomputation, an MSRV compile, or a `cargo deny` run.
- Diagnostic PNGs reconstructed from successful CI annotations and all nine ICO payloads passed
  independent structure/CRC/zlib checks and were opened for limited visual review. The actual exact-head
  CI artifact ZIPs have now also been retrieved through a temporary authenticated runner relay: all four
  artifacts from run 51771439989 (Linux, Windows x64/ARM64, and digest) matched their metadata size and
  SHA-256, passed ZIP integrity checks, and were opened. Every gallery PNG, all nine ICO payloads, and
  the lane/digest JSON were inspected; galleries across lanes are byte-identical. Direct Azure downloads
  from the sandbox still fail with EOF, so this is evidence obtained by the relay, not a claim that the
  direct route was fixed. Links and digests are recorded in PR #82 `issuecomment-8065024409`.
- Exact source head `0d31501863b50e7fa9093205d33378aeec8242c1` has refreshed `app/` tree
  `1b1d52a7a1b273882402bdc9cad17922be4b13b0`. All four artifacts from source run 51919271261 were
  reconstructed through authenticated relays and verified against their actual sizes/SHA-256 values:
  fast 17900643847/`289b50f7…843d5f`, x64 17900338397/`da5ef9aa…36e65`, ARM64
  17900064581/`a5899e7b…e083`, and digest 17901132507/`2df68ba8…dc36`. Every ZIP passed integrity
  checks; all 13 gallery files are byte-identical across fast/x64/ARM64; the independent PNG/ICO
  structural validator passed; and lane/digest JSON identifies the expected SHA and successful jobs.
  All fast-ZIP PNG/ICO payloads were opened for limited agent review. Full digests, chunk/cleanup
  evidence, and the direct-route boundary are in [the icon evidence log](../research/icon-system.md#verified-0d31501-ci-artifacts).
  These facts belong to `0d31501`, not automatically to the final documentation record head.
- Limited agent inspection of the earlier `37ae4d8` and `0d31501` artifacts found recognizable major
  N/Nalar shapes but could not reliably resolve the fine regression points or confidence band at native
  size. Zooming the raster adds no detail. That earlier finding triggered the native-16px correction;
  the final artifact inspection and its limits are recorded in the addendum below.
- Native-16px correction head `aeb09a208ed1dbac8e510cdd4d2f32a1b7010d31` passed the focused identity
  tests and guard 51931508112. PR run 51931508082 passed compilation/lint/document/purity checks and
  stopped only at the intentionally stale gallery CRC. Relay 51932374075 retrieved actual fast
  artifact 17905741846 (235,109 bytes, SHA-256 `ebf4c121…42571`); its decoded gallery/ICO images were
  opened and the corrected N, four points, and band were discernible across all five identity rows.
  The relay comments and temporary workflow were removed. Snapshot CRCs were refreshed from those
  decoded bytes. Record head `e13aebd` then passed exact CI 51934488412 and guard 51934490546; its
  actual fast artifact 17906369402 was independently decoded and opened through relay 51935768793.
  Later visual-source changes require new evidence; record-only/integration treatment and the final
  inspected-tree identity are addressed in the addendum below. Full boundaries and values are in
  [the evidence log](../research/icon-system.md#native-16px-optical-correction-and-actual-artifact-review).
- About-screen presentation belongs to A-013; live host colour/DPI, UIA, and realized contrast belong to
  A-013/A-032/A-033/A-035; performance belongs to A-034; Windows resource embedding and real-window
  proof belong to P-009; broader enforcement belongs to A-046; and root notice aggregation belongs to
  P-014. Those later deliverables are explicitly mapped, not silently waived or bundled into A-044's
  scope. The applicable rubric and inspection protocol are in
  [`docs/design/icon-system-review.md`](../design/icon-system-review.md).

## Final acceptance addendum

- Session date: **2026-12-22**; observed GitHub timestamps: **2026-12-26**. PR #82 merged as
  `59cf92c8cf1c9d6de5db19b0169ed2082bf2939a`. Integrated head `20c08c6` and the merged tree are
  byte-identical (`850674f54f21087b6560cb2c9d1f2b0cd9337e2d`). Exact integrated dispatch
  CI/guard 51941075316/51941077867, PR CI 51941080044 attempt 2/guard 51941080058, and merged-main
  CI/guard 51943214172/51943214183 passed. Merged-main `ci-digest` was `SKIPPED` by the explicit push
  rule, not failed. The closeout record itself still requires its own PR/CI.
- The latest owner instruction requires autonomous continuation and assigns merging to the agent only
  when all work is genuinely complete. The earlier owner-visual-acceptance gate in the historical
  bullets was self-imposed, not a C.7 text requirement, and is superseded. No owner visual approval is
  claimed. C.7 agent inspection was performed on actual `2b71294` ZIP artifacts: all 11 gallery PNGs,
  nine ICO payloads, native crops, and X64/ARM64 identity sheets were opened. The inspected and
  integrated `app/` trees are identical (`14657f4850f0c0ef669b091e98c0ff30bef2ac35`).
- Full final artifact identities and hashes are now recorded in `docs/research/icon-system.md`.
  Randomized Shapiro–Wilk attempt-1 failures and minimal X64/ARM64 counterexamples remain open in
  **Issue #93** (`for:agent2`/`bug`); green reruns do not prove root cause or A-044 unrelatedness.
  Direct Azure retrieval still ends in EOF; relay transport and cleanup do not claim a route fix.
- DONE is limited to this framework-independent foundation and its honest records. Accessibility,
  realized contrast, hardware/live DPI, UIA, performance, real Windows resources/window, production
  About/framework realization, and broader enforcement remain in their mapped later tasks.
