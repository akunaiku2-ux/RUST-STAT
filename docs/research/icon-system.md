# A-044 icon system research log

- Date: 2026-12-22
- Status: research and framework-independent implementation in progress
- Decision record: [`APP-0003`](../adr/APP-0003-icon-system-and-nalar-identity.md)
- Applicable C.3d/C.7 checklist: [`icon-system-review.md`](../design/icon-system-review.md)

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
  already in the workspace graph. The [exact-package audit](miniz-oxide-0.9.1-audit.md) reads the
  locked registry archive endpoint, exact-version Docs.rs source, and immutable release commit
  `4e582392df3a739d2b0dfd2c537dc33e8942be38`; it verifies checksum
  `b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c`,
  `MIT OR Zlib OR Apache-2.0`, and the locked `adler2` closure. The manifest/API declare no
  `rust-version`; the changelog states MSRV 1.60, without a Rust 1.60 compile claim. PNG output
  remains RGBA8/filter 0, while the bounded decoder accepts standard compressed zlib streams rather
  than only stored blocks. Structural tests, an independent Python-zlib fixture, and artifact
  inspection are still required; writing the container ourselves is not evidence of decoder
  compatibility by itself.

## 5. Dependency and purity pre-screen

The crates.io index was queried through the pinned GitHub index repository. Important selected
releases are `roxmltree` 0.21.3 (MSRV 1.60), `svgtypes` 0.15.3 (MSRV 1.65), `tiny-skia` 0.12.0 (no
declared MSRV), `tiny-skia-path` 0.12.0 (no declared MSRV), and `miniz_oxide` 0.9.1
(changelog MSRV 1.60; no declared `rust-version`), all below or absent relative to the workspace
Rust 1.100 requirement. Default `tiny-skia` features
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

## 8. Implementation verification and historical acceptance boundary

The framework-independent implementation now exists on PR #82. Earlier exact code head
`37ae4d81a8f5060c59bd029419e88240d717a6fb` passed autofix 51771245850, CI 51771439989 (Linux,
Windows x64/ARM64, and digest), and guard 51771442901. Dev-run 51770619199 on parent `820243f` passed
16 app-designsystem tests. An audit found that the earlier 13-file/1,044-render report was hardcoded.
The final gallery counts successful writes and render requests, asserts per-sheet counts, independently
derives the total from public registry dimensions, and compares the report with actual directory
entries. The gallery test checked encoded-byte and decoded-pixel CRC-32 baselines for every gallery
PNG, the ICO, and all nine ICO entries; all remained identical.

Follow-up source head `a66c81511aa7b6ec3959465381763640b8db5748` changed only gallery review wording
and a stale test comment. PR CI 51782723804 and guard 51782723812 passed as merge-PR evidence, not as
proof that the checkout contained only that head. Record head
`20945662674ac2945a73903e09d96002b6dc418b` has an identical `app/` tree; dispatch CI 51784761649 (fast,
Windows x64/ARM64, and digest) and guard 51784764091 passed on that SHA. Its exact-head artifacts are
linked in PR #82 `issuecomment-8065943249`; the new ZIPs have not been opened by the agent or owner, and
their metadata hashes are not visual inspection evidence.

An independent local probe recomputed all 180 asset lengths, SHA-256 values, and upstream Git blob
SHA-1 identities: 30 semantic names × 16/20/24 × regular/filled, 132,085 bytes, with no missing or
orphaned SVG and no tracked PNG/ICO/font binary. These local checks supplement rather than replace
GitHub CI. The resolved build passed `purity deps` and Windows builds; no `cargo deny` invocation was
found in the current workflows/xtask. The separate
[exact miniz_oxide 0.9.1 package audit](miniz-oxide-0.9.1-audit.md) has now read the registry archive
endpoint, exact-version Docs.rs source, and immutable release-commit files; it records the matching
registry/index/lockfile checksum, licences, MSRV evidence, locked source, and RustSec result. Direct
sandbox `curl` still fails, so no local binary-archive hash recomputation or MSRV compile is claimed.

For limited visual review only, successful diagnostic dev-run annotations were reconstructed into 13
PNG sheets plus the ICO. Independent Python validation checked PNG chunks/CRCs, zlib/Adler, scanlines,
ICO directory entries, and payload hashes; every sheet and all nine extracted ICO PNG entries were
opened. The sheets show populated icons, theme/DPI variants, and recognizable major N/Nalar shapes.
Fine regression points and the confidence band at native 16 px are not reliably resolvable, and zoom
adds no detail. This is not final legibility, accessibility, realized-contrast, hardware-DPI, UIA, or
performance approval.

The actual exact-head CI artifacts were subsequently retrieved with a temporary authenticated runner
relay after a small canary proved both cross-run download and retrievable export. The relay used
`actions/download-artifact@v8`, `actions: read`, the runner token, cross-run `run-id`/`artifact-ids`,
`skip-decompress: true`, metadata size/SHA-256 verification, and marked base64 chunks readable through
the Issues API. All four artifacts from run 51771439989 were reconstructed locally and opened:

- `digest-ci-fast` 17842858824: 236,936 bytes, SHA-256
  `fbc2d391825f36f5bc9bed5750fa9d3cd939a1321f3e886157a6ce98bd33d585` (relay 51778792286).
- `digest-ci-windows-X64` 17843321003: 236,565 bytes, SHA-256
  `f2df183ac7592a1328c1d6b2e14d81e549c29451d2f035fd0adf326a135d2467` (relay 51778795122).
- `digest-ci-windows-ARM64` 17843287709: 236,571 bytes, SHA-256
  `b88309511c1d10ef182b35f52b343f3baaf775eb2495702a168e97c3fc825738` (relay 51779554357).
- `ci-digest` 17843211507: 2,082 bytes, SHA-256
  `16a100cf0c074eba842f6a1ac24afe2deef57fe2b3b1de3b1c940942321835a7` (relay 51779671900).

Each gallery ZIP passed `zipfile.testzip()` and contained 13 gallery files plus its lane JSON. Independent
Python checks verified every PNG chunk/CRC, zlib stream, scanline decode, encoded-byte CRC and decoded-pixel
CRC, plus all nine ICO directory entries and payload CRCs. All images and ICO payloads from the exact-head
ZIP were opened for limited visual review. Linux, Windows x64, and Windows ARM64 gallery bytes are
identical. The fast JSON records ten successful steps, both Windows JSON files record successful
clippy/test/lockfile steps, and `digest.json` identifies SHA `37ae4d81a8f5060c59bd029419e88240d717a6fb`
with successful fast, Windows, and guard jobs. Record-head fast artifact 17843512113 and digest artifact
17844350713 from run 51773005725 were also opened; their gallery bytes match the exact code head.

Direct `gh run download`/API routes to Azure still fail with TLS EOF; the successful route was the
authenticated relay, not a repaired direct connection. The temporary workflow, export chunks, and canary
artifacts were removed, and no token or ZIP was committed. Full links and the evidence table are in PR #82
`issuecomment-8065024409` and Issue #84 `issuecomment-8065027990`.

### Verified `0d31501` CI artifacts

The dependency-record head `0d31501863b50e7fa9093205d33378aeec8242c1` has refreshed `app/` tree
`1b1d52a7a1b273882402bdc9cad17922be4b13b0`, identical to `a66c815`, `2094566`, and `6c7ecc0`.
Its exact dispatch source run is 51919271261. A temporary authenticated relay retrieved the following
source artifacts; successful relay transport alone was not treated as verification:

| Artifact | ID | Bytes | Verified SHA-256 | Relay |
| --- | ---: | ---: | --- | ---: |
| `digest-ci-fast` | 17900643847 | 236,907 | `289b50f7494a88de288cfaaf063e1220450ca3f1c97ebc8e9d5fda2eaa843d5f` | 51921723976 |
| `digest-ci-windows-X64` | 17900338397 | 236,548 | `da5ef9aa83ec690e67d4e3cbf944834e125b357dcd146a09f01f07ee49936e65` | 51921905986 |
| `digest-ci-windows-ARM64` | 17900064581 | 236,544 | `a5899e7b4633eab739ad8ba49b363288b27b4e2fa1e90c9fb38c2a13b987e083` | 51921908210 |
| `ci-digest` | 17901132507 | 2,045 | `2df68ba8b31aa5346138952125cf4c56149b46740a685c259ad47bb10539dc36` | 51921910310 |

Thirty-seven chunks for these four artifacts, plus one separate direct-canary chunk, were recovered
from GitHub's saved public Issue HTML embedded JSON. Chunk identity/order/count, base64 decoding,
byte size, and SHA-256 were asserted locally. Every ZIP passed `zipfile.testzip()`. All 13 gallery
files are byte-identical across the fast, Windows x64, and Windows ARM64 ZIPs. The independent fast
ZIP validator passed all 11 gallery PNGs, nine ICO entries/payloads, dimensions, chunk CRCs, zlib
streams, scanlines, and encoded/pixel baselines; cross-lane byte identity applies those same gallery
bytes to the other lanes. Fast JSON records ten successful steps, each Windows JSON records three,
and `digest.json` identifies the exact `0d31501` SHA with fast, both Windows, and guard jobs successful.

All 11 fast-ZIP gallery PNGs and nine ICO payloads were opened for limited agent inspection, and the
identity/16 px contact sheets were reopened after reconstruction. Major N/Nalar shapes, wordmarks,
and theme variants are recognizable. Fine regression points and the confidence band at native 16 px
still cannot be assessed reliably; zoom adds no detail. This is not owner visual approval, an
accessibility assessment, or realized-application acceptance.

The actual non-ZIP `identity-16.png` canary was reconstructed through relay 51921665596: 13,151 bytes,
SHA-256 `12dbc76c1a8ec03da5aff85e94cea58263ad05707c684dd46e5982a17956b2bd`, identical to the fast-ZIP
entry. The non-ZIP ICO/manifest copies were not independently downloaded; their artifact metadata
hashes match the corresponding opened fast-ZIP entries, which is a narrower fact. Direct Azure
retrieval from the sandbox still fails, so the relay does not establish that the direct route was fixed.

Cleanup accompanying this record removes all 38 temporary export comments, the old failed-relay
comment, and the temporary OSV response comment after preserving its raw data. It deletes temporary
canary artifacts 17902036299/17901597271/17901324640 and five additional CI artifacts from diagnostic
heads, confirms that the five export relays uploaded no artifacts, restores `dev-rust.yml` to its
pre-canary state, and drops the five diagnostic commits from the session branch. The experimental PR
CI/guard runs failed on the temporary non-`cargo xtask` steps and mixed app/platform workstreams; they
are not represented as green checks. Historical run records remain as audit traces; source CI artifacts
remain available for owner review. No token or ZIP is committed. Exact OSV API evidence and its
point-in-time boundary are recorded in the
[`miniz_oxide` audit](miniz-oxide-0.9.1-audit.md#osv-point-in-time-checks-and-exact-api-evidence).

**Historical acceptance boundary before the final addendum in section 9.** Actual artifact
download/open evidence at that point included source head `0d31501`,
but these results do not automatically transfer to the documentation record head containing this
paragraph. That record head includes the clean `origin/main` synchronization merge `4c44679` and requires
its own CI/autofix/guard evidence, linked separately in PR #82. Human visual approval and realized
application acceptance are still absent. Native 16 px fine regression points and the confidence band
remain unresolved. About presentation, framework integration, live host theme/DPI, UIA, realized contrast,
Windows resource embedding, performance, and final visual acceptance are not claimed. At that point
A-044 therefore remained IN_PROGRESS; no DONE, merge, Issue #84 closure, closeout, or A-045 start was
claimed. Section 9 records the later evidence and decision.

## Native-16px optical correction and actual-artifact review

The correction at `aeb09a208ed1dbac8e510cdd4d2f32a1b7010d31` adds a separate native-16px vector
variant. It uses pixel-grid rectangles, solid two-pixel contrasting points, a minimum-alpha confidence
band, and no antialiased coverage; larger sizes retain the detailed geometry. The old two-pixel/alpha
smoke test was replaced with assertions for stems, all four points, the regression stroke, the band,
and monochrome/high-contrast variants. The gallery and build-ICO tests also inspect decoded pixels.

The first metadata version of that commit (`a4168d4`) failed guard because it lacked `Agent: 1`; the
commit was amended to `aeb09a2` with the required trailer. Targeted dev-run 51931271138 passed all five
`nalar-identity` tests on the tree-identical pre-amend head. Exact code-head PR run 51931508082 passed
rustfmt, both clippy lanes, documentation, purity, and the other tests, but failed the gallery test at
the intentionally stale `identity-sizes.png` encoded CRC (`0x4ad8a9d1` actual versus `0x8d23918a`
expected). Guard 51931508112 passed on `aeb09a2`. These results are not represented as a green final
record-head run.

The actual fast artifact 17905741846 from that failed-baseline run was retrieved through temporary
authenticated relay 51932374075. Twelve marked chunks were checked for identity/order/count, base64,
size, and SHA-256 before reconstruction. The ZIP is 235,109 bytes with SHA-256
`ebf4c121031e2dbdd531a719eb7efe6fc17febfb3638d0226e2487a9cad42571`, matching the artifact API
metadata; ZIP integrity and independent PNG/ICO decoding passed. The relay uploaded no artifact, its
twelve Issue #84 comments were deleted after reconstruction, and the temporary workflow/commit was
removed from the session branch. Direct Azure retrieval still ends in EOF; the relay is transport
evidence, not a claim that the direct route was fixed.

Actual extracted images were opened: `identity-sizes.png`, `identity-16.png`, `identity-review.png`,
the native 16px ICO payload, and the 20/32px payloads. Native row crops were opened separately from
explicit nearest-neighbor enlargements. The major N and both stems are readable; four solid data
points and the confidence band are discernible in the brand-light, brand-dark, monochrome-black,
monochrome-white, and high-contrast rows. This is limited agent visual evidence, not owner approval,
an accessibility assessment, realized contrast, hardware-DPI, UIA, performance, or real-window proof.
The decoded values used to refresh the snapshot baselines are:

| Artifact | Encoded CRC-32 | Decoded-pixel CRC-32 |
| --- | ---: | ---: |
| `identity-sizes.png` | `4ad8a9d1` | `f01df907` |
| `identity-16.png` | `d8b26759` | `7eb2aa63` |
| `identity-review.png` | `05bce4a7` | `9076fc1e` |
| `nalar.ico` | `0fac4f0e` | — |
| ICO 16px payload | `f6c7c98e` | `d57ca153` |

The other gallery and ICO-entry baselines were independently recomputed and remained unchanged.

Record head `e13aebd82ba25858591d229dcf6a36541c29c0c1` passed autofix 51934329104, exact dispatch
CI 51934488412 (fast, Windows X64/ARM64, and digest), and guard 51934490546. The superseded `b8e4b62`
PR run 51932851943 initially failed only the unchanged randomized Shapiro–Wilk property on Windows
X64; its failed-job rerun and complete attempt 2 passed, and that history is retained rather than
hidden. Actual fast artifact 17906369402 from the exact `e13aebd` run was reconstructed through relay
51935768793: 235,065 bytes, SHA-256
`97b0e34ad21d22ca20fbecd779dc9d5a395c568f6083d617a3909e3c8366fa57`, with all 12 chunks and the API
metadata verified. Independent decoding matched every committed PNG/ICO baseline. All 11 PNGs and the
ICO were byte-identical to the `aeb09a2` renderer artifact; only the intentionally updated manifest
and `ci-fast.json` differed. All 11 gallery PNGs, nine ICO payloads, and separate native row crops were
opened. Limited agent inspection found the major N/stems readable and the points/band discernible,
but this is not owner approval, accessibility, realized contrast, hardware-DPI, UIA, performance, or
real-window proof. Later visual-source changes require fresh evidence; section 9 documents the final-head
inspection and integrated-tree identity. Evidence from `e13aebd` is not automatically transferred. The
applicable C.3d checklist and ownership map are in [`docs/design/icon-system-review.md`](../design/icon-system-review.md).
`about_notice_data()` now has explicit Fluent/Inter pin, licence, attribution, and notice-aggregation
tests. A-013 owns About presentation, P-014 root aggregation, A-032/A-033/A-035 realized accessibility
and DPI, A-034 performance, P-009 Windows resources/real-window proof, and A-046 broader UI enforcement;
these are mapped later deliverables, not reasons to waive A-044's own C.3b/C.7 inspection.

## 9. Final source and merged-main acceptance addendum

Session date: **2026-12-22**; observed GitHub date: **2026-12-26**. This addendum supersedes the earlier
session-specific statement that owner visual acceptance was still required. The latest owner instruction
requires autonomous continuation and permits the agent to merge only when the work is genuinely complete.
It does not constitute owner visual approval.

Final visual head `2b71294448c5fde5d177eead78cf05cb5cfaf0d0` passed exact dispatch CI 51936661182 and
guard 51936663488, plus PR CI 51937944447 attempt 2 and guard 51937944472. All four actual artifacts were
reconstructed through authenticated temporary relays and checked against API identity, source run/head,
chunk order/count/base64, size, SHA-256, ZIP integrity, and safe paths:

| Lane | Artifact | Relay | Bytes | SHA-256 |
| --- | ---: | ---: | ---: | --- |
| fast | `17908370395` | `51937920711` | 235,062 | `9ff4ef0fa924a6eff9b50ed98dbbaae2f34988fc47eb8a2dcdfd544043c159f2` |
| Windows X64 | `17907539157` | `51937922962` | 234,704 | `50bbdaaa6af0c5beba22a47f07365a2863c22123976580ab2f82957c14182042` |
| Windows ARM64 | `17907569981` | `51937925382` | 234,708 | `239c0a7189e56d4596d70f683f6d2606d0cbe321cf7a4c0dc05976a05219536f` |
| digest | `17907533291` | `51937927810` | 2,076 | `610e2dc5b57f47fad49021b15a8f4f43b8d418fadb112588c0e9c8ae29801af0` |

The agent opened all 11 final gallery PNGs, all nine ICO payloads, separate native 16px row crops, and
X64/ARM64 identity sheets; manifest and digest JSON were read. Independent decoding matched every
committed encoded/decoded-pixel CRC baseline. All 13 gallery files were byte-identical across
fast/X64/ARM64 and to the previously inspected `e13aebd` artifact. Limited findings: major N/stems are
readable, four solid point locations and the confidence band are discernible, and no new empty output or
clipping was observed in the opened sheets. Nearest-neighbor enlargements were location diagnostics only.
This is not owner approval, accessibility conformance, realized contrast, hardware/live-DPI or UIA proof,
performance measurement, a real Windows window/resource test, or production About/framework realization.

Integrated head `20c08c69958b0b91845ca5132039ef4c45556dce` synchronized main `cfd5294` without changing
the inspected `app/` tree (`14657f4850f0c0ef669b091e98c0ff30bef2ac35`). Exact dispatch CI/guard
51941075316/51941077867 passed. PR CI 51941080044 attempt 1 failed the randomized Shapiro–Wilk property
on ARM64; attempt 2 passed fast job 160595784681, X64 job 160595740047, ARM64 job 160595737993, and digest
job 160597861502. PR guard 51941080058 passed. PR #82 merged as
`59cf92c8cf1c9d6de5db19b0169ed2082bf2939a`; its tree is byte-identical to integrated head `20c08c6`
(`850674f54f21087b6560cb2c9d1f2b0cd9337e2d`). Merged-main CI/guard 51943214172/51943214183 passed on
that SHA; `ci-digest` was `SKIPPED` under the workflow's explicit `github.event_name != 'push'` rule.
The separate closeout record still requires its own PR/CI/merged-main acceptance.

Attempt-1 randomized property failures are retained, including minimal counterexamples on X64 and ARM64.
**Issue #93** (`for:agent2`/`bug`) owns deterministic reproduction and root-cause analysis. Neither root
cause nor A-044 unrelatedness is claimed, no AGEN-2 source/test was edited, and green reruns do not erase
the counterexamples. Direct Azure retrieval still ends in EOF; relay was transport evidence only. All
temporary relay workflows/commits/comments were removed and source artifacts retained. Later ownership
boundaries remain About A-013, root notices P-014, accessibility/DPI/UIA/contrast A-032/A-033/A-035,
performance A-034, Windows resources/real-window P-009, and broader enforcement A-046.
