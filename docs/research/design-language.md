# A-008 design-language synthesis research log

- Task: A-008 (MASTER_PROMPT C.3)
- Date: 2026-12-22
- Status: design synthesis drafted; repository acceptance and implementation verification are separate
- Normative output: [`docs/design/design-language.md`](../design/design-language.md)
- ADR: [`docs/adr/APP-0004-design-language.md`](../adr/APP-0004-design-language.md)

## 1. Scope and method

This log records how the six merged design studies were reconciled into Nalar decisions. It preserves
source boundaries, actual reading coverage, new font evidence, calculations, conflicts, alternatives,
confidence, and open implementation questions required by A.3.6.

Evidence labels are **P** (existing product requirement), **S** (bounded source statement), **D**
(derived decision/calculation), and **V** (verification still required). A design decision can be
final for A-008 while its implementation remains V. No vendor usability or performance ranking is
produced.

The work was clean-room synthesis:

- no third-party source code, image, icon, font binary, dataset, or other asset was added to Nalar;
- font binaries and audit outputs were downloaded only to `/tmp` for inspection;
- no target application, Nalar renderer, benchmark, screen reader, or numerical method was run;
- static HarfBuzz shaping and colour-ratio calculations apply only to the identified inputs;
- framework selection remains A-009 and motion catalogue/deterministic testing remains A-045.

## 2. Questions and actual reading coverage

| ID | Question | Evidence actually read | Outcome |
|---|---|---|---|
| Q01 | Which token model can reconcile Fluent web, native Windows, and WinUI resource evidence? | MASTER_PROMPT C.3 lines 1766–1855; F2 lines 56–83 and 471–489; W11 lines 529–552; WUI lines 210–292 | Semantic Nalar tokens; no source resource set is copied or declared universally resolved. |
| Q02 | Which type ramp, font stack, and numeric behaviour should Nalar use? | F2 lines 85–162; W11 lines 151–235; WUI lines 99–143; new pinned Inter and JetBrains Mono sources in section 3 | Native Windows ramp; Segoe installed-only; Inter UI and JetBrains Mono OFL fallbacks; explicit `tnum`. |
| Q03 | What colour roles and contrast rules are decisive without claiming runtime conformance? | F2 lines 163–261; W11 lines 452–528; original palette calculation in section 8 | Original Light/Dark semantic palettes, fixed-pair calculations, system-accent fallback algorithm, system contrast-theme roles. |
| Q04 | Which radius, stroke, elevation, and material decisions are supportable? | F2 lines 262–319; W11 lines 236–324; WUI lines 99–143 and 210–262 | Radii 0/2/4/8, four elevation levels, optional materials with mandatory solid fallback. |
| Q05 | What units, breakpoints, window minima, and two densities should Nalar use? | F2 lines 320–398; W11 lines 60–150 and 376–450; WUI lines 99–210; RU lines 79–170 and 491–590 | Gapless 640/1008 breakpoints, 500 × 360 lp minimum, derived 40/24 data rows and 32/28 controls. |
| Q06 | Which motion tokens and reduced-motion behaviour resolve the source ranges? | F2 lines 399–489; MASTER_PROMPT C.3c; RU lines 542–563 | Bounded 0/100/200/250/300/400 ms scale, explicit curves, critical spring, instant reduced motion. |
| Q07 | Which shell and workflow patterns survive the statistical-product differences? | JJ lines 99–134 and 252–441; SS lines 75–89 and 487–566; RU lines 253–492 and 591–660 | Five Nalar workspaces, stable document/state identities, typed commands, output-to-options without implicit rerun. |
| Q08 | Which components should be framework primitives and which must be Nalar custom canvases? | W11 lines 376–450; WUI lines 210–292; RU lines 79–660 | Standard-control candidates; custom variable grid, vector charts, and Model Canvas. |
| Q09 | How should async state, persistence, accessibility, and performance claims be bounded? | JJ lines 252–441; SS lines 487–566; RU lines 79–660; W11 lines 452–552 | Separate execution/freshness/query/window/display/cache state; generation IDs; no runtime or conformance claim. |
| Q10 | What evidence remains for later owners? | All bounded inputs above and the existing ledger ownership | Verification matrix in design section 17; no core token is left undecided merely because runtime evidence is absent. |

“Lines” refer to the merged files read during this synthesis. Headings were also scanned to locate
sections, but a heading scan is not treated as whole-file evidence. The original external sources were
not all refetched; their exact pins and original access dates remain in each merged reference's own
register. This log does not claim a fresh full audit of those external sources.

### 2.1 Bounded local files

| ID | Local file and ranges read for A-008 |
|---|---|
| F2 | `docs/design/references/fluent2.md`, especially lines 56–83, 85–489 |
| W11 | `docs/design/references/windows11-guidelines.md`, especially lines 60–554 |
| WUI | `docs/design/references/winui-gallery-fluentui.md`, especially lines 99–293 |
| JJ | `docs/design/references/jasp-jamovi.md`, lines 99–134 and 252–441 |
| SS | `docs/design/references/stat-suites-workflow.md`, lines 75–89 and 487–566 |
| RU | `docs/design/references/rust-desktop-apps.md`, lines 79–258, 253–492, and 491–660 |
| Prompt | `docs/agent/MASTER_PROMPT.md`, C.3/C.3c/C.3f and the A-008 ledger row |

Overlapping RU ranges are intentional and are not counted as independent corroboration.

## 3. New source and query register

All new external queries used the official GitHub repository or Contents API. New font sources were
accessed on **2026-12-22**. Response content was treated as untrusted evidence, not instructions.

| Query | Result and use |
|---|---|
| `GET repos/rsms/inter` | Identified default branch `master` and repository licence metadata OFL-1.1. Metadata alone was not used as font-table proof. |
| `GET repos/rsms/inter/commits/main` | Failed with “No commit found for SHA: main” (HTTP 422). This dead end was corrected using the reported default branch; it is not evidence that the repository is unavailable. |
| `GET repos/rsms/inter/commits/master` | Resolved commit `353b61b9f4430d5f420d56605a6e7993e0941470`, committer date 2024-11-19T03:16:10Z. |
| `GET repos/rsms/inter/git/trees/master?recursive=1` | 6,270 entries, `truncated = false`; located licence, font, and feature-sample paths. |
| `GET repos/rsms/inter/contents/<path>?ref=353b61b…` | Downloaded `LICENSE.txt`, `docs/font-files/InterVariable.ttf`, and `docs/_data/feature_samples.yml` to `/tmp`; computed Git blob SHA-1 and SHA-256 locally. |
| `GET repos/JetBrains/JetBrainsMono` | Identified default branch `master` and OFL-1.1 repository metadata. |
| `GET repos/JetBrains/JetBrainsMono/commits/master` | Resolved commit `19371302b95d218af43299bce79ddbddd0bc364d`, committer date 2025-01-31T14:05:22Z. |
| `GET repos/JetBrains/JetBrainsMono/git/trees/master?recursive=1` | 183 entries, `truncated = false`; distinguished `fonts/ttf` from `fonts/archives/ttf`. |
| `GET repos/JetBrains/JetBrainsMono/contents/<path>?ref=19371302…` | Downloaded `OFL.txt` and `fonts/ttf/JetBrainsMono-Regular.ttf` to `/tmp`; computed Git blob SHA-1 and SHA-256 locally. |
| PyPI installs under `/tmp/a008-tools` | fontTools 4.60.1 for font tables/cmap and uharfbuzz 0.57.0 for bounded shaping. Tools are verification assets, not Nalar dependencies. |

### 3.1 Exact new source URLs and identities

| Source | Exact immutable URL | Identity |
|---|---|---|
| Inter commit | <https://github.com/rsms/inter/commit/353b61b9f4430d5f420d56605a6e7993e0941470> | Commit `353b61b9f4430d5f420d56605a6e7993e0941470` |
| Inter licence | <https://github.com/rsms/inter/blob/353b61b9f4430d5f420d56605a6e7993e0941470/LICENSE.txt> | Blob `9b2ca37b3ffc77391d8b2ebef4a974ef32bf46ea`; SHA-256 `262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a` |
| Inter font | <https://github.com/rsms/inter/blob/353b61b9f4430d5f420d56605a6e7993e0941470/docs/font-files/InterVariable.ttf> | Blob `4ab79e0102bbe0ffa1ed879b13e52ac8c6487833`; SHA-256 `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf` |
| Inter features | <https://github.com/rsms/inter/blob/353b61b9f4430d5f420d56605a6e7993e0941470/docs/_data/feature_samples.yml> | Blob `17393dac28fb3be1132d334d5f6a073ca2d24503`; SHA-256 `887364d5c892f1fa6b1e21f2cc3e8b5642e22a35679ee689601465417267d4a3` |
| JetBrains Mono commit | <https://github.com/JetBrains/JetBrainsMono/commit/19371302b95d218af43299bce79ddbddd0bc364d> | Commit `19371302b95d218af43299bce79ddbddd0bc364d` |
| JetBrains Mono licence | <https://github.com/JetBrains/JetBrainsMono/blob/19371302b95d218af43299bce79ddbddd0bc364d/OFL.txt> | Blob `5ceee0025da23d2cd5fd14b28569708a8db4db2b`; SHA-256 `a76abf002c49097d146e86740a3105a5d00450b1592e820a1109a8c5680cd697` |
| JetBrains Mono font | <https://github.com/JetBrains/JetBrainsMono/blob/19371302b95d218af43299bce79ddbddd0bc364d/fonts/ttf/JetBrainsMono-Regular.ttf> | Blob `711830ede02a366f8b99f88e52f3148405e67eaf`; SHA-256 `e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1` |

The Inter licence states “This Font Software is licensed under the SIL Open Font License, Version 1.1.”
The JetBrains Mono licence states the same. This supports selection as OFL fallback candidates; A-011
must still review the exact redistribution files, copyright notices, and any reserved-name terms.

## 4. Source findings carried into synthesis

### 4.1 Typography and metrics

- F2 and W11 establish different web/native ramps and warn against flattening optical labels into
  guessed weights. W11 also establishes that Segoe UI Variable must not be redistributed and that a
  family name does not prove tabular figures.
- WUI supplies control-specific values rather than a universal size ramp. Its TableView 24/32/40
  densities are preview evidence with internal API conflicts; React 24/34/44 and native values are not
  interchangeable.
- W11 supplies native 4/8/0 radius roles and Mica/Acrylic roles/fallbacks, but explicitly leaves Rust
  compositor feasibility and actual contrast-theme behaviour unverified.
- F2 supplies candidate two-layer shadows, a 4 px spacing base, duration/curve tokens, and conflicting
  breakpoint/radius names. Those values are inputs, not automatic Nalar decisions.

### 4.2 Statistical workflow and Rust mechanisms

- JJ supports preserving data → options → results context, output-to-options restoration, progressive
  disclosure, separate generated/editorial state, keyboard alternatives, and honest accessibility and
  localization evidence. It does not specify a complete async state machine.
- SS demonstrates that container, view, output, filter, mutation, frozen copy, and reproducibility terms
  are product-specific. Nalar therefore uses explicit state identities rather than a universal vendor
  glossary.
- RU supplies visible-range rendering, stable identities, display-to-model mapping, revisioned text
  geometry, generation-checked reads, dock/tab persistence, and custom frozen-quadrant painting. It also
  records full-table caches, uniform-list assumptions, placeholder widgets, and unrun benchmarks that
  must not be turned into Nalar quality claims.

## 5. Alternatives considered

| Alternative | Decision | Reason |
|---|---|---|
| Copy Fluent web tokens wholesale | Rejected | Web/native ramps, radius names, spacing endpoints, and breakpoint expressions conflict; web values are not native Windows proof. |
| Copy current WinUI resources wholesale | Rejected | Resource merge order was not executed, several values conflict, and TableView evidence is experimental/internally inconsistent. |
| Defer every token until A-009 | Rejected | C.3 explicitly requires A-008 to set the synthesis decisively; framework uncertainty does not prevent semantic design decisions. |
| Use one universal 24/32/40 control ramp | Rejected | Coincident values across frameworks represent different slots and evidence classes. Nalar uses component-specific derivations. |
| Treat system accent as always safe for white text | Rejected | Mid-tone accents can fail text contrast. A validated fallback ramp is mandatory. |
| Treat dark mode as High Contrast | Rejected | Windows contrast themes are user-customisable system palettes with different semantic pairs. |
| Use Inter defaults for numeric columns | Rejected by direct shaping evidence | Default Inter digits were proportional; `tnum` is explicitly required. |
| Use a framework TableView/UniformList as the assumed statistical grid | Rejected as an assumption | Exact framework is unselected and source widgets have placeholder, experimental, or uniform-height limitations. Nalar owns the grid contract. |
| Copy vendor shortcuts and shell terminology | Rejected | Sources contain shortcut collisions and non-equivalent document/output/state models. A-038 owns one typed Nalar registry. |
| Claim performance from reference applications | Rejected | No target benchmark was run; mechanisms and existing Nalar targets are recorded separately from results. |

## 6. Decision register and rationale

The normative wording and complete values are in design sections 2–15. This register records why the
choices were made and their evidence confidence.

| ID | Decision and rationale | Confidence and remaining evidence |
|---|---|---|
| D01 | Semantic tokens prevent source-version conflicts from becoming feature literals. | High confidence in traceability; A-046 must enforce. |
| D02 | Native type ramp plus audited OFL fallbacks balances Windows feel and redistribution limits. | High for pinned font-file observations; actual Nalar shaping/axes/metrics are V. Suitability has no usability study. |
| D03 | Original semantic palettes and accent fallback avoid unsafe arbitrary pairs and separate contrast themes. | High for arithmetic on fixed inputs; dynamic accents and realized rendering are V. |
| D04 | Semantic 0/2/4/8 radii avoid incompatible web names and follow native control/overlay roles. | High as a design decision; DWM/frame behaviour is V. |
| D05 | Four elevation levels and optional materials preserve legibility while limiting compositor risk. | Medium design confidence; no material rendering/power evidence. |
| D06 | Exactly two densities with explicit derivations satisfy C.3 without hiding source conflicts. | Medium design confidence; compact-default comfort and touch behaviour need usability/runtime tests. |
| D07 | Gapless 640/1008 breakpoints and central minima preserve statistical workspaces. | Medium design confidence; real snap/reflow/mixed-DPI evidence is V. |
| D08 | A bounded motion scale and critical spring are explicit and testable. | Medium design confidence; feel, frame cost, and deterministic behaviour are V for A-045. |
| D09 | Five workspaces and one command registry preserve context without copying vendor models. | High traceability to product requirements; implementation is V. |
| D10 | Custom grid/chart/canvas ownership makes the hard implementation boundary explicit. | High as scope decision; exact framework primitives remain A-009 evidence. |
| D11 | Separate state axes and generation IDs address known async/layout/cache non-equivalences. | High architectural traceability; race freedom is not claimed and stress tests are V. |
| D12 | Minimum heights and alternative full-content routes address large text without tooltip-only content. | High requirement coverage; actual reflow/UIA results are V. |
| D13 | Visible ranges, revisions, cancellation, and damage-only rendering are mechanisms rather than vendor numbers. | High mechanism traceability; all performance outcomes are V. |
| D14 | Separate layout/project/cache persistence protects data, trust, and privacy boundaries. | High design traceability; migration/recovery implementation is V. |
| D15 | Documentation acceptance is separated from implementation acceptance. | High process boundary; A-008 still needs its own PR/CI/main closeout. |

“High” above describes confidence in the source-to-decision trace or static calculation, not predicted
user preference, accessibility conformance, or runtime quality.

## 7. Conflict and correction register

| ID | Conflict found | Resolution recorded in design section 16 |
|---|---|---|
| X01 | Subtitle 20/26 versus 20/28 | Native 20/28 selected explicitly. |
| X02 | Fluent website and React radius names/values differ | Semantic Nalar 0/2/4/8 roles; no label mapping. |
| X03 | Fluent and Windows breakpoint boundaries are inconsistent | Gapless `<=640`, `640 < w < 1008`, `>=1008`. |
| X04 | Command-bar 56/40 versus 64/48 | Nalar-derived 40/32; no claim of resolved WinUI resources. |
| X05 | Three or more incompatible density scales | Exactly two Nalar sets; data 40/24, controls 32/28. |
| X06 | Navigation 320/48 versus 260 | Nalar 240/48. |
| X07 | Native Segoe use versus redistribution restriction and unproven fallback | Installed-only Segoe; pinned OFL Inter/JetBrains fallbacks; no font copied. |
| X08 | Inter default proportional digits versus tabular requirement | Explicit `tnum`; shaping evidence recorded below. |
| X09 | Material guidance versus unproven Rust/compositor path | Optional material, mandatory solid fallback. |
| X10 | Fixed dark colours versus editable contrast themes | System semantic pairs in contrast themes. |
| X11 | Live results versus missing async/announcement specification | Separate execution/freshness/query axes and generation checks. |
| X12 | Halloy restart behaviour versus Nalar live updates | Revision invalidation without restart required. |
| X13 | Full cache, uniform list, and placeholder table versus large variable data | Nalar custom visible-range variable-height grid. |
| X14 | Different statistical-product terms and shell models | Five Nalar workspaces and explicit state identities. |
| X15 | Vendor shortcut collisions | A-038 typed context-aware registry; no wholesale copied bindings. |
| X16 | Motion 50–500 ms sources versus earlier 83–400 ms notes | Nalar 0/100/200/250/300/400 ms and explicit pairings. |
| X17 | Four-second notification evidence and extension difficulty | Eight seconds, extension, close, and persistent centre; tests V. |
| X18 | Accessibility statements, VPATs, features, and TODOs are non-equivalent | No imported conformance; application-level evidence required. |

No conflict was resolved by choosing the newest or most favourable document silently. Where source
behaviour remains unknown, the Nalar choice is labelled D and the missing runtime evidence remains V.

## 8. Static calculations

### 8.1 Font tables and shaping

Tools: fontTools 4.60.1 and uharfbuzz 0.57.0, installed only under `/tmp/a008-tools`.

#### InterVariable.ttf

- Size 879,708 bytes; Git blob `4ab79e0102bbe0ffa1ed879b13e52ac8c6487833` matched the API tree entry.
- SHA-256 `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf`.
- Axes: `opsz` 14/default 14/max 32 and `wght` 100/default 400/max 900; units/em 2048.
- GSUB includes `tnum` and `pnum`; the pinned feature YAML labels `tnum` as Tabular numbers.
- Default `0123456789` advances: `[1292, 833, 1249, 1265, 1323, 1215, 1270, 1130, 1267, 1270]`.
- With `tnum`: every advance is 1328; glyphs are `zero.tf`, `one.tf`, …, `nine.tf`.
- With `pnum`: the default proportional advances are retained.
- Audit JSON SHA-256 `fe0c710a06f04bfbf0df3a9d03ba069267d27973c653248e5d9632feab541557`.

#### JetBrainsMono-Regular.ttf

- Size 270,224 bytes; Git blob `711830ede02a366f8b99f88e52f3148405e67eaf` matched the API tree entry.
- SHA-256 `e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1`.
- Units/em 1000; default `0123456789` shaping produced ten 600-unit advances with glyphs `zero` through
  `nine`.
- Audit JSON SHA-256 `3dee985bbcd21acb3b2fdb1e9e257248b87e082a0244f94d55b3c56324df0b7c`.

Both audits found no missing cmap entry in one representative string containing Latin letters, digits,
selected Greek/math symbols, punctuation, and—for JetBrains Mono—code punctuation. This is not a full
coverage test and supports no complex-script, bidirectional, emoji, or Nalar renderer claim.

### 8.2 Colour contrast

The script `/tmp/a008_contrast_audit.py` implements the channel linearization, relative-luminance, and
contrast formulas reproduced in design section 6.2. It evaluates Light and Dark roles over canvas,
primary, alt, sunken, hover, pressed, and selected surfaces as applicable.

- **148 assertions passed**: 74 per theme covering normal-text roles, filled-accent states, status pairs,
  essential non-text roles, six chart series, and selection border.
- The first candidate failed because Light tertiary text on pressed surface was 4.3535:1; the colour was
  changed from `#5B6B76` to `#52616C` and the complete audit rerun.
- A later candidate failed because Dark tertiary text on selected surface was 4.3566:1; it was changed
  from `#9FB0BC` to `#ADBEC9` and the complete audit rerun.
- Final minima include Light tertiary 5.0483:1, Dark tertiary 5.0858:1, Light strong border 3.7222:1,
  Dark strong border 3.2032:1, and chart-series minima 5.3466:1 Light/7.6010:1 Dark on the tested
  canvas/primary/alt surfaces.
- Audit JSON SHA-256 `70b91d0859808bf3288c63bc5256f2e5d1271a113057011434435499d130279d`.

These corrections are why the final document uses the revised tertiary values. Ratios are static D
calculations, not accessibility conformance or realized rendering measurements.

### 8.3 Density and spring arithmetic

- Standard control: `20 + 2×5 + 2×1 = 32` comfortable; `20 + 2×3 + 2×1 = 28` compact.
- Data row/header: `20 + 2×10 = 40` comfortable; `20 + 2×2 = 24` compact.
- Command bar: `32 + 2×4 = 40` comfortable; `28 + 2×2 = 32` compact.
- Status bar: `16 + 2×6 = 28` comfortable; `16 + 2×4 = 24` compact.
- Pre-commit vertical review corrected the initial 500 × 320 lp window/360 × 240 lp central proposal.
  The final 500 × 360 lp window and 360 × 160 lp central minimum include an explicit menu bar and a
  conservative stacked-chrome budget: comfortable `32 + 32 + 40 + 32 + 28 + 160 + 24 = 348 lp` and compact
  `32 + 28 + 32 + 28 + 24 + 160 + 24 = 328 lp`, including 24 lp vertical Narrow margins. Both fit 360 lp;
  additional docks use overlays when necessary. The superseded values remain in append-only JOURNAL history.
- Spring: `2 × sqrt(400 × 1) = 40`, so stiffness 400/damping 40/mass 1 is critically damped as a starting
  token. No subjective motion or frame-rate conclusion follows.

## 9. Open verification questions for existing owners

These are implementation evidence questions, not undecided A-008 token values:

1. **A-009:** Which exact framework primitives satisfy G1–G12, accessibility, purity, and Windows
   x64/ARM64 behaviour? Can the selected compositor path provide optional Mica/Acrylic with solid fallback?
2. **A-011:** Do the exact bundled Inter/JetBrains files, notices, variable axes, fallback order, `tnum`,
   decimal formatter, system-accent algorithm, and realized colour pairs pass tests?
3. **A-013/A-033:** Do the 500 × 360 minimum, 640/1008 breakpoints, dock minima, snap behaviour, live
   DPI/theme changes, and mixed-DPI scaling preserve focus and content?
4. **A-015/A-016/A-017:** Does the custom grid preserve stable identity, variable geometry, decimal
   alignment, editing/filter/sample semantics, and full-value access under large workloads?
5. **A-023–A-030/A-043:** Do output blocks, charts, exports, and Model Canvas preserve identity,
   freshness, authorship, keyboard access, and text alternatives?
6. **A-032/A-035/P-022:** What do real Narrator/UIA/keyboard/text-scale/contrast-theme tests show,
   including complex scripts and user-customised colours?
7. **A-034/P-023:** What repeated named-hardware measurements establish startup, frame, memory, idle CPU,
   cache, and large-data baselines?
8. **A-038/A-046:** Does one registry cover every actionable element with unique contextual shortcuts,
   handlers, enabled reasons, gallery entries, and tests?
9. **A-044:** Which single licensed icon family and identity pipeline satisfy APP-0003?
10. **A-045:** Does the deterministic catalogue confirm initial/final states, reduced motion, idle CPU,
    and automatic frame-budget degradation? Any token tuning requires an ADR amendment.

## 10. Verification performed and limits

- The normative design document contains D01–D15, X01–X18, all C.3 token families, nine required
  component patterns plus grid/output/canvas/palette, a Rust ownership map, and this source log.
- Static font audit: exact pins, licence texts, Git blob identities, SHA-256 values, font tables, and
  bounded HarfBuzz shaping recorded above.
- Static colour audit: 148 assertions passed after two documented palette corrections.
- Density/spring arithmetic is reproduced above. Breakpoint conditions were chosen as an exact partition.
- Initial static probe `/tmp/a008_probe.py`: **1,796 assertions passed**, including independent contrast
  recomputation, exact palette values, pinned-font binary hashes/tables/shaping, density/spring arithmetic,
  breakpoint partitions, decision/conflict registers, relative links, and Markdown table structure.
- Final draft probe after record updates: **1,804 assertions passed**; the post-correction pre-commit repeat passed **1,820 assertions** with the same full audits.
  Exactly eight intended documentation paths were present in both runs.
- `rumdl` 0.4.3 reported zero findings in the design specification, this log, the ADR, and all five changed
  research/progress records (eight files total). Relative-link, table-pipe, trailing-whitespace, and
  `git diff --check` prechecks passed. These are local static checks, not GitHub Actions evidence.
- No local cargo/Rust build is claimed; the sandbox remains MODE-GH. Repository `autofix`, exact-head
  CI/guard, merged-main CI/guard, and final synchronization are still required before A-008 can be
  marked DONE/`terbukti` for the documentation synthesis.
- No runtime, rendering, numerical, accessibility, usability, performance, framework-adoption, or font
  redistribution completion claim is made. AnovaCraft/`variance` and all AGEN-2 method work remain
  outside this task.
