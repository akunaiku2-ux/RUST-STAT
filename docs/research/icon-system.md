# A-044 icon system research log

- Date: 2026-12-22
- Status: research and framework-independent implementation in progress
- Decision record: [`APP-0003`](../adr/APP-0003-icon-system-and-nalar-identity.md)

## 1. Source pin and licence evidence

The Fluent source was pinned to `microsoft/fluentui-system-icons` commit
`acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331`; the API reported committer date
`2026-12-14T12:07:22Z`. Raw `LICENSE` and `NOTICE` were read at that exact ref, not from the moving
default branch. `LICENSE` is MIT with `Copyright (c) 2020 Microsoft Corporation`. Its Git blob is
`bc9c36b28f467f7006c4e5f1be4ca0a1a0b895f3`; `NOTICE` is
`c67aa7958e681d0fd131167c0b47992cee30dbdb`.

Sources:

- `https://github.com/microsoft/fluentui-system-icons/tree/acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331`
- `https://github.com/microsoft/fluentui-system-icons/blob/acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331/LICENSE`
- `https://github.com/microsoft/fluentui-system-icons/blob/acc9fdaa5aa29883ff9acf9b5c944c18d2eb7331/NOTICE`

The licence permits the vendored, unmodified SVGs when its copyright and permission notices are
retained. The notices are stored in `app/app-designsystem/assets/icons/` and summarized with the full
licence in `app/app-designsystem/THIRD_PARTY_LICENSES.md`. Root dependency-wide notice generation remains P-014.

## 2. Variant inventory and semantic subset

Exact Contents API inventories and a sparse checkout at the same pin were compared. The initial 30
semantic names are:

| Area | Names |
|---|---|
| Main workspaces | Table, Calculator, Cube, Document Data, Settings |
| Documents/data | Add, Document Add, Document Data, Folder Open, Save, Copy, Edit, Delete |
| Run/history | Play, Stop, Arrow Undo, Arrow Redo |
| Search/filter | Search, Filter |
| Feedback | Checkmark, Dismiss, Info, Warning, Error Circle, More Horizontal |
| Navigation/panels | Chevron Down, Chevron Right, Arrow Left, Panel Left |
| View | Zoom In, Zoom Out |

Every selected name has exact `ic_fluent_<name>_{16,20,24}_{regular,filled}.svg` files: 180 files,
132,085 bytes total before licence/provenance documents. Each is below the 524,288-byte per-image
limit and the complete icon folder remains below 1,048,576 bytes. `Panel Bottom` lacks required 16/24
variants and `Diagram` lacks required 16 variants at this pin, so neither is included. No substitute
size was copied or generated.

Upstream metadata was read for all 30 names. Only Folder Open, Arrow Undo, and Arrow Redo explicitly
declare `"directionType": "mirror"` in this subset. Other names commonly omit `directionType`; that
omission is recorded as unknown, not interpreted as an RTL ruling.

## 3. SVG feature and blob audit

A Python XML audit independently inspected all 180 checked-out files and compared each Git blob with
`git ls-tree` at the pin. Results:

- 180/180 blob identities match; zero XML, viewBox, width, or height errors.
- Every file has exactly one `svg` and one `path` element.
- Attributes are limited to `width`, `height`, `viewBox`, `fill`, and `d` (plus the XML namespace).
- Root fill is `none`; path fill is `#212121`; there are no strokes or transforms.
- There are no scripts, external images, text, gradients, clip paths, fill rules, or nested groups.
- Path commands are only absolute `M`, `C`, `V`, `H`, `L`, and `Z`.
- Every viewBox is `0 0 N N`, with matching width/height for N = 16, 20, or 24.

The per-file SHA-256, byte length, upstream path, and Git blob are stored in
`app/app-designsystem/assets/icons/PROVENANCE.json`. This is provenance and feature evidence, not a
visual-semantic approval of every icon.

## 4. Renderer and encoder API research

Exact-version documentation was checked before selecting APIs:

- `roxmltree` 0.21.3: `Document::parse` / `parse_with_options`; `ParsingOptions` has `allow_dtd`,
  `nodes_limit`, and `entity_resolver`. DTD is disabled by default; the Nalar loader also sets a small
  node limit and no entity resolver.
- `svgtypes` 0.15.3: `PathParser::from(&str)` yields `Result<PathSegment, Error>`. Variants expose
  absolute/relative flags and coordinates. Version 0.15.3 declares MSRV 1.65. Version 0.16.2 was not
  selected because it raises MSRV to 1.85 and resolves `kurbo` 0.13 with additional dependencies.
- `tiny-skia`/`tiny-skia-path` 0.12.0: `PathBuilder` supports `move_to`, `line_to`, `cubic_to`,
  `quad_to`, `close`, and `finish`; `Pixmap::new` returns `Option`; `Pixmap` owns premultiplied RGBA;
  `PixmapRef::data` exposes bytes; `PremultipliedColorU8::demultiply` returns straight-alpha
  `ColorU8` with RGBA accessors. `Paint::set_color_rgba8`, `Pixmap::fill_path`, `FillRule::Winding`,
  and `Transform` are the intended rendering calls.
- `resvg` 0.51.0: `render(tree, transform, &mut PixmapMut)` has three arguments, not the older
  two-argument form. `usvg` 0.51.0: `Tree::from_data(data, &Options, &Resolvers)` and `from_str`
  require resolver arguments. These are comparison-only findings, not production suitability claims.
- `ico` 0.6.0 and `png` 0.18.1 APIs were inspected as alternatives. A-044 uses a small deterministic
  Rust PNG/ICO container encoder with `miniz_oxide` 0.9.1 for zlib/DEFLATE level 6. The crate was
  already in the workspace graph. Upstream source inspected at
  `760072554b0e80efc832a681e3affba1e652a030` declares MSRV 1.60 and `MIT OR Zlib OR Apache-2.0`;
  this is source provenance, not a substitute for validating the locked crates.io tarball. The
  lockfile pins checksum `b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c`.
  PNG output remains RGBA8/filter 0, while the
  bounded decoder accepts standard compressed zlib streams rather than only stored blocks. Structural
  tests, an independent Python-zlib fixture, and artifact inspection are still required; writing the
  container ourselves is not evidence of decoder compatibility by itself.

## 5. Dependency and purity pre-screen

The crates.io index was queried through the pinned GitHub index repository. Important selected
releases are `roxmltree` 0.21.3 (MSRV 1.60), `svgtypes` 0.15.3 (MSRV 1.65), `tiny-skia` 0.12.0 (no
declared MSRV), `tiny-skia-path` 0.12.0 (no declared MSRV), and `miniz_oxide` 0.9.1 (MSRV 1.60), all
below or absent relative to the workspace Rust 1.100 requirement. Default `tiny-skia` features
include `std`, `simd`, and `png-format`; the production dependency disables defaults and enables only
`std`. `roxmltree` defaults are limited
to `std` and `positions`.

This is an index-level pre-screen, **not** a completed package licence/MSRV/purity audit. The resolved
lockfile, released package manifests/licences, `cargo deny`, `purity deps` for Windows x64/ARM64 and
Linux with all features, and actual builds must supply that evidence. No local Rust toolchain is
available in the sandbox.

## 6. Inter outline provenance for the wordmark

A-008 selected Inter as the UI fallback but did not redistribute a font or prove a Nalar text renderer.
For the A-044 wordmark only, the source under evaluation is `rsms/inter` commit
`353b61b9f4430d5f420d56605a6e7993e0941470`, file `docs/font-files/InterVariable.ttf`.

- Git blob: `4ab79e0102bbe0ffa1ed879b13e52ac8c6487833`.
- SHA-256: `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf`.
- UPEM 2048; axes `opsz` 14–32 (default 14) and `wght` 100–900 (default 400).
- Raw `LICENSE.txt` is SIL OFL 1.1, Git blob
  `9b2ca37b3ffc77391d8b2ebef4a974ef32bf46ea`, SHA-256
  `262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a`.

Only vector outlines instanced for the logotype may be emitted as Rust source; the TTF remains in
`/tmp` and is not vendored by A-044. General UI font bundling, shaping, `tnum`, fallback, complex
scripts, and live text scaling remain A-011/A-032/A-033 work.

## 7. Evidence boundaries

No production shell, framework, About window, Windows resource embedding, UIA tree, or live system
theme/DPI provider exists in this increment. Nonempty alpha, correct output dimensions, deterministic
hashes, cache statistics, and static tint tests do not prove 16 px legibility, visual quality, DPI
correctness on hardware, accessibility conformance, or performance. C.3d/C.7 require the generated
Rust PNG/ICO artifacts to be downloaded and inspected before final acceptance; if artifact access
fails, that limitation must remain explicit.

## 8. Implementation verification and remaining acceptance boundary

The framework-independent implementation now exists on PR #82. Exact code head
`37ae4d81a8f5060c59bd029419e88240d717a6fb` passed autofix 51771245850, CI 51771439989 (Linux,
Windows x64/ARM64, and digest), and guard 51771442901. Dev-run 51770619199 on parent `820243f` passed
16 app-designsystem tests. An audit found that the earlier 13-file/1,044-render report was hardcoded.
The final gallery counts successful writes and render requests, asserts per-sheet counts, independently
derives the total from public registry dimensions, and compares the report with actual directory
entries. The gallery test checked encoded-byte and decoded-pixel CRC-32 baselines for every gallery
PNG, the ICO, and all nine ICO entries; all remained identical.

An independent local probe recomputed all 180 asset lengths, SHA-256 values, and upstream Git blob
SHA-1 identities: 30 semantic names × 16/20/24 × regular/filled, 132,085 bytes, with no missing or
orphaned SVG and no tracked PNG/ICO/font binary. These local checks supplement rather than replace
GitHub CI. The resolved build passed `purity deps` and Windows builds; no `cargo deny` invocation was
found in the current workflows/xtask. The exact miniz_oxide 0.9.1 crate tarball still has not been
independently downloaded for licence/MSRV inspection, so upstream master is not cited as crate-tarball
proof.

For limited visual review only, successful diagnostic dev-run annotations were reconstructed into 13
PNG sheets plus the ICO. Independent Python validation checked PNG chunks/CRCs, zlib/Adler, scanlines,
ICO directory entries, and payload hashes; every sheet and all nine extracted ICO PNG entries were
opened. The sheets show populated icons, theme/DPI variants, and recognizable major N/Nalar shapes.
Fine regression points and the confidence band at native 16 px are not reliably resolvable, and zoom
adds no detail. This is not final legibility, accessibility, realized-contrast, hardware-DPI, UIA, or
performance approval.

**Acceptance remains open.** The actual current-head CI artifact ZIPs were listed but could not be
downloaded: `gh run download 51771439989` followed the GitHub redirect and failed with TLS EOF at
`productionresultssa10.blob.core.windows.net`; earlier API/request routes failed similarly. In
particular, `digest-ci-fast` artifact 17842858824 (metadata SHA-256
`fbc2d391825f36f5bc9bed5750fa9d3cd939a1321f3e886157a6ce98bd33d585`) was not opened. Issue #84 records
the blocker and attempted routes. Reconstructed annotations are not a substitute for the C.3b/C.7
requirement to download, link, and inspect the real CI artifact ZIP. A-044 therefore remains
IN_PROGRESS; About presentation, framework integration, live host theme/DPI, UIA, Windows resource
embedding, and final visual acceptance are not claimed.
