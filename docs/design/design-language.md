# Nalar design language

- Task: A-008 (MASTER_PROMPT C.3)
- Status: **decided at design-specification level; implementation and runtime verification have not started**
- Date: 2026-12-22
- Normative implementation map: A-009, A-011, A-013, A-015, A-023, A-028–A-030, A-032–A-035, A-038, A-045, and A-046 retain their existing ownership
- Decision record: [APP-0004](../adr/APP-0004-design-language.md)
- Research and calculations: [design-language research log](../research/design-language.md)

## 1. Purpose, authority, and evidence boundaries

This document is the single design-language synthesis for Nalar. It reconciles the six merged studies
A-002 through A-007 into explicit product decisions for a native Windows 11 statistical desktop
application. It does not replace MASTER_PROMPT; if this document conflicts with that frozen prompt,
the prompt wins and the conflict must be recorded rather than silently resolved.

The words **must**, **must not**, **should**, and **may** below are normative for future implementation.
Every numerical value in a table labelled **Nalar decision** is a product choice made by A-008, not a
value attributed to Fluent, WinUI, another application, or a runtime measurement. Source values and
conflicts are identified separately in section 16.

Evidence labels used here are:

- **P — product requirement:** an existing MASTER_PROMPT acceptance criterion.
- **S — source evidence:** a bounded statement traceable to a merged reference and its own pinned register.
- **D — derived decision or calculation:** a Nalar choice, arithmetic derivation, or static calculation made here.
- **V — verification required:** evidence that does not yet exist and must be produced by the named later task.

No application was installed, rendered, or benchmarked for this synthesis. No UI framework is selected.
No accessibility, usability, numerical, performance, DPI, complex-script, or framework-capability claim
is made. Static font shaping and colour-ratio calculations are evidence about the audited inputs only,
not evidence about Nalar. No third-party source code, font binary, image, icon, or other asset is copied
into this repository.

## 2. Decision summary

| ID | Nalar decision | Reason and boundary |
|---|---|---|
| D01 | Use semantic tokens in `app-designsystem`; feature code must not contain raw colour, spacing, radius, typography, or motion literals. | Prevents the source-version and resource-merge conflicts found in A-002–A-004 from leaking into features. Enforcement is future A-046/`ui-lint` work. |
| D02 | Use the native Windows type ramp, installed Segoe UI Variable when available, Inter Variable as the audited OFL UI fallback, and explicit `tnum` for numeric roles. JetBrains Mono is the audited OFL monospace fallback. | Gives a native Windows starting point and a reproducible fallback without redistributing Segoe fonts or assuming that a family name proves tabular figures. |
| D03 | Use the original semantic neutral/academic palettes in section 6, system-accent validation with fixed fallbacks, and system colour roles in contrast themes. | Separates ordinary light/dark design from user-controlled Windows contrast themes. Calculated fixed pairs do not prove runtime conformance. |
| D04 | Use radii `0/2/4/8` logical pixels with semantic roles; use 4 for ordinary controls, 8 for floating surfaces, 4 for tooltips, and 0 for joined edges. | Resolves conflicting web radius names by choosing native Windows roles rather than merging labels. |
| D05 | Use four elevation levels, a stroke as well as a shadow, optional Mica only for the long-lived window backdrop, and optional background Acrylic only for transient light-dismiss surfaces. Solid surfaces are the mandatory fallback. | Preserves legibility and avoids unproven compositor/framework assumptions. Dense data is never placed directly on a translucent material. |
| D06 | Provide exactly two coherent densities, **compact** and **comfortable**. Compact is the initial global density; comfortable is the touch and user-comfort alternative. Typography never shrinks between them. | Supports dense statistical work without treating one compact flag or one 24/32/40 control ramp as universal. |
| D07 | Use window breakpoints `w <= 640`, `640 < w < 1008`, and `w >= 1008` logical pixels, plus container-based rules for central content. Minimum window size is 500 × 360 logical pixels. | Creates a gapless, overlap-free partition and preserves a usable central statistical workspace. |
| D08 | Use the duration, curve, spring, and reduced-motion tokens in section 10. Non-essential motion becomes 0 ms when Windows requests reduced motion. | Resolves the different source ranges into one bounded Nalar scale; A-045 must produce the catalogue and deterministic evidence. |
| D09 | Use five workspaces, one typed command registry, stable document IDs, dockable panels, and document tabs. Menus, command bars, context menus, palettes, and shortcuts share command identity and enabled state. | Reconciles the statistical-suite workflows without copying their terminology or shortcut conflicts. |
| D10 | Standard controls are framework-primitive candidates; the virtual statistical grid, vector charts, and Model Canvas are Nalar-owned custom canvas components. | Makes the custom-work boundary explicit before A-009 selects a framework. |
| D11 | Keep windowing state, display state, document/data state, query/cache state, execution state, and result freshness separate. Async replies carry generation IDs and stale replies are rejected. | Prevents layout restoration, visible rendering, cached queries, and statistical freshness from being treated as the same state. |
| D12 | All size tokens are minima where text can grow. Essential content must remain available through wrapping, scrolling, an inspector, a formula bar, or an accessible alternative—not only a tooltip. | Addresses large text, long Indonesian/English strings, narrow windows, and 100–300% scaling without clipping essential content. |
| D13 | Use visible-range rendering/querying, stable identities, revisioned caches, cancellation, coalescing, bounded workers, and damage-only idle rendering. Performance numbers remain targets until A-034 measures them. | Adopts mechanisms, not vendor performance claims. |
| D14 | Persist layout preferences separately from project data, statistical state, secrets, and ephemeral caches. Restoring layout must not restore authorization, execute code, or recompute methods. | Makes persistence and privacy boundaries explicit. |
| D15 | A-008 is complete only as a sourced design specification after repository CI. Implementation acceptance remains with the existing later tasks and their Windows/headless evidence. | Prevents a documentation merge from being misreported as a rendered or accessible Nalar UI. |

## 3. Product composition and design principles

Nalar must feel like a Windows 11 application and behave like a professional statistical workbench.
The following principles resolve that combination:

1. **Data and results retain context.** Data, variable metadata, analysis options, model specification,
   scripts, generated output, editorial annotations, and frozen copies are different state, not one
   undifferentiated document.
2. **Progressive disclosure never removes a route.** Advanced options may be collapsed, secondary
   metadata may move, and commands may enter overflow, but every essential field and command remains
   keyboard- and command-palette-reachable with its accessible name.
3. **Density serves the task.** Compact reduces padding and chrome, not font size, focus visibility,
   command availability, or access to full values.
4. **Native behaviour before decoration.** Sentence case, system theme/accent/DPI changes, keyboard
   operation, visible focus, window snapping, and readable solid fallbacks take priority over material
   effects and animation.
5. **Meaning has more than one channel.** Colour, weight, icons, and animation are supplemented by
   text, shape, pattern, position, or programmatic state.
6. **Custom drawing accepts custom responsibility.** Custom grids, charts, and canvas objects must
   supply names, roles, relationships, focus order, keyboard operation, and text alternatives.

An original schematic of the decided shell is below. It is not a screenshot or a traced vendor asset.

```text
+ title bar (minimum 32 lp, grows with text) ----------------------------------+
| menu bar | contextual command bar | command palette affordance              |
+-----------+-----------------------------------------------+-----------------+
| workspace | document tabs                                 | inspector       |
| navigation| data / options / model / output central area | or context      |
| 240 or 48 | resizable docks and split document panes      | drawer          |
+-----------+-----------------------------------------------+-----------------+
| status: active document, rows/columns, engine, freshness, progress, memory   |
+-----------------------------------------------------------------------------+
          overlays: menus, flyouts, dialogs, palette, InfoBar, toast
```

The five top-level destinations are **Data Studio**, **Analyze & Console**, **Model Canvas**,
**Output Studio**, and **Settings**. This is a Nalar information architecture, not a claim that the
vendor products use equivalent workspaces.

## 4. Units, window metrics, and responsive rules

### 4.1 Logical units

All lengths are **logical pixels (lp)** at 100% layout scale unless a table says otherwise. One lp is a
Nalar layout unit, not a physical pixel and not declared identical to a CSS px or Windows epx. A-011
and A-033 must define and test the exact conversion to physical pixels at 100–300% scale and mixed DPI.
Layout coordinates should land on whole physical pixels after conversion; text metrics may be fractional
before final rasterization.

Layout sizes, margins, and gutters use a 4 lp base grid. The spacing ramp is
`0, 2, 4, 6, 8, 12, 16, 20, 24, 32, 40, 48`; 2 and 6 lp are deliberate optical-alignment exceptions.
No other one-off spacing literal is permitted in feature code.

### 4.2 Window and shell minima

| Token | Nalar decision | Rule |
|---|---:|---|
| `window.min` | 500 × 360 lp | Enforced minimum; supports the Microsoft “at most 500 epx” snapping target as a design choice, not a measured Nalar result. |
| `window.recommended` | 1280 × 800 lp | Initial design target, not a required user window size. |
| `title_bar.min_height` | 32 lp | Grows when title text or text scaling requires it; icon and caption buttons remain available. |
| `navigation.rail_width` | 48 lp | Icon rail; every icon has a label in the expanded flyout and an accessible name. |
| `navigation.expanded_width` | 240 lp | Chosen for Indonesian/English workspace labels; not copied from the 320 lp WinUI or 260 lp React values. |
| `inspector.default_width` | 320 lp | Allowed non-overlay range 280–480 lp. |
| `dock.side_min` | 200 lp | Side dock minimum. |
| `dock.bottom_default` | 240 lp | Bottom dock initial height. |
| `dock.bottom_min` | 160 lp | Bottom dock minimum. |
| `dock.bottom_max` | 50% of available window height | Leaves the central document and status area visible. |
| `document.min_content` | 360 × 160 lp | If this cannot fit, a panel becomes an overlay instead of shrinking the document below the minimum. |
| `tab.min_width` / `tab.max_width` | 100 / 240 lp | Active tab keeps its close affordance visible; overflow moves to an accessible tab menu. |

### 4.3 Gapless window breakpoints

Let `w` be the current window's available width in lp, including fractional values.

| Class | Exact condition | Navigation | List/detail and inspectors | Docks and output |
|---|---|---|---|---|
| Narrow | `w <= 640` | Hidden by default or a 48 lp pinned rail; expanded 240 lp navigation is an overlay. | List/detail is stacked. Inspector is an overlay or full-width sheet. | Docks are overlays. Output comparison is stacked. |
| Medium | `640 < w < 1008` | 48 lp rail by default; 240 lp expansion may be pinned only while `document.min_content` still fits. | List/detail may be side-by-side with at least 240 lp for the list and 360 lp for detail. Inspector remains an overlay by default. | Non-overlay docks must preserve `document.min_content`; comparison is stacked unless its container rule passes. |
| Wide | `w >= 1008` | 240 lp navigation by default; the user may choose the 48 lp rail. | A 320 lp inspector may be non-overlay while at least 360 lp remains for the document. | Side/bottom docks may be non-overlay within their minima; comparison follows its container rule. |

These conditions have no gap or overlap. They deliberately resolve the Fluent boundary-expression
problem and the Windows “smaller than 640” versus “up to 640” wording by choosing the inclusive table
boundary. They do not claim that every renderer implements the same media-query semantics.

Container rules use the **central content width**, not only `w`:

- Side-by-side output comparison requires at least 960 lp for the comparison container; otherwise the
  same blocks remain available in stacked or tabbed form.
- A non-overlay inspector requires at least 360 lp remaining for the central document after navigation,
  inspector, margins, and gutters are allocated.
- Changing a breakpoint or container class preserves stable document/row identity, selection, focus,
  scroll anchor, query generation, and result freshness. It must not rerun a statistical method.

Page margins and gutters are both 12 lp in Narrow, 16 lp in Medium, and 24 lp in Wide. Essential content
may reflow but may not disappear.

## 5. Typography and numeric text

### 5.1 Type ramp

The following is the **Nalar decision**, using the native Windows ramp as its starting point. Sizes are
font size / minimum line height in lp. Weights are requested values; actual variable-axis behaviour is
V for A-011.

| Token | Size / line | Weight | Decided use |
|---|---:|---:|---|
| `type.caption` | 12 / 16 lp | 400 | Secondary metadata, status text, axis labels, and tooltips; not a substitute for essential body text. |
| `type.body` | 14 / 20 lp | 400 | Default controls, data cells, menus, dialogs, and reading text. |
| `type.body_strong` | 14 / 20 lp | 600 | Control labels, column headers, active tabs, and emphasis. |
| `type.body_large` | 18 / 24 lp | 400 | Long-form explanation and first-run reading content. |
| `type.subtitle` | 20 / 28 lp | 600 | Workspace, panel, and section titles. The native 28 lp line height resolves the web 26/28 conflict. |
| `type.title` | 28 / 36 lp | 600 | Page and dialog titles. |
| `type.title_large` | 40 / 52 lp | 600 | First-run and empty-state headings only. |
| `type.display` | 68 / 92 lp | 600 | Full-screen welcome presentation only; never routine statistical output or dense chrome. |

UI text uses sentence case. Regular is the default and Semibold is the emphasis weight; italics are not
used as the sole emphasis mechanism. Emphasis must also have text, structure, or programmatic semantics.
Long reading passages should target 50–60 characters per line where the layout permits; numeric cells
and dense labels are exempt.

### 5.2 Font stacks and redistribution boundary

| Role | Ordered stack and required features | Boundary |
|---|---|---|
| UI and reading | Installed `Segoe UI Variable`, then bundled `Inter Variable`, then per-script system fallback. Request weights 400/600 and automatic optical sizing where supported. | Segoe UI Variable and Segoe UI font files must not be copied, converted, or redistributed. Inter is not claimed to be metrically compatible with Segoe UI Variable. |
| Numeric and tabular output | The same resolved UI family as the surrounding text, with OpenType `tnum` explicitly enabled. | A family name alone is insufficient. Default Inter digits were proportional in the static audit; `tnum` produced equal advances. Decimal alignment also requires the formatter rules below. |
| Script console and identifiers | Installed `Consolas` or `Cascadia Mono`, then bundled `JetBrains Mono`, then generic monospace. | JetBrains Mono is a separate OFL font decision. Monospace advances do not prove correct shaping, ligature policy, or accessibility. Code ligatures must not change the underlying text. |
| Missing glyphs | Per-script system fallback selected by the text stack; retain the requested size/weight where possible. | Indonesian/English coverage does not establish Arabic, Devanagari, Thai, CJK, bidirectional, emoji, or complex-script support. A-032 must test those separately. |

The audited fallback pins and hashes are in section 18 and the research log. A-011 must review the exact
font files selected for bundling, include copyright/licence notices, verify reserved-name obligations,
and test actual shaping. This document selects fallback families but does not vendor them.

### 5.3 Numeric formatting and alignment

- Numeric columns use `tnum`, right alignment, and a shared decimal formatter. Integer and fractional
  parts are laid out so decimal separators align within a column when the column format permits it.
- Locale changes affect display separators only; stored data and engine contracts remain invariant.
  Changing display language or locale must not rerun a method.
- Missing, NaN, infinite, suppressed, and not-applicable values are distinct states. They must not be
  rendered as zero or silently blank. A missing-value marker has an accessible text explanation.
- User identifiers, variable names, annotations, and statistical identifiers are not translated
  accidentally. Generated UI and output messages use stable message IDs and separate catalogues.
- Full precision needed for inspection remains available in the formula bar, inspector, or export even
  when a cell uses a compact display format.

## 6. Colour system

### 6.1 Semantic roles and fixed palettes

Components consume roles such as `color.surface.canvas`, `color.text.secondary`, and
`color.status.danger.foreground`, never raw hex values. The following original values are **Nalar
decisions (D)**. They are not represented as Fluent's brand ramp or as a universal Windows palette.

| Role | Light | Dark |
|---|---|---|
| `surface.canvas` | `#F3F6F8` | `#10161C` |
| `surface.primary` | `#FFFFFF` | `#182129` |
| `surface.alt` | `#F8FAFC` | `#202C35` |
| `surface.sunken` | `#E9EFF3` | `#0C1116` |
| `surface.hover` | `#EDF2F6` | `#24323D` |
| `surface.pressed` | `#DCE6ED` | `#2D404D` |
| `surface.selected` | `#D7E9F7` | `#23485E` |
| `text.primary` | `#17242E` | `#F3F7FA` |
| `text.secondary` | `#44545F` | `#C3D0D8` |
| `text.tertiary` | `#52616C` | `#ADBEC9` |
| `text.disabled` | `#6F7D86` | `#7E8D97` |
| `border.subtle` | `#CBD5DC` | `#42515C` |
| `border.strong` | `#647682` | `#8297A5` |
| `accent.foreground` | `#075E9C` | `#7CC4FF` |
| `accent.fill` | `#075E9C` | `#0B5C8C` |
| `accent.fill_hover` | `#074E82` | `#0E6B9F` |
| `accent.fill_pressed` | `#063D66` | `#084A73` |
| `accent.on_fill` | `#FFFFFF` | `#FFFFFF` |
| `focus.ring` | `#005FCC` | `#9BD7FF` |
| `status.info.foreground` / `background` | `#075985` / `#E8F3FA` | `#9BD7FF` / `#12374A` |
| `status.success.foreground` / `background` | `#176B3A` / `#EAF6EE` | `#8BD8A5` / `#12382A` |
| `status.warning.foreground` / `background` | `#7A4B00` / `#FFF4DB` | `#FFD58A` / `#473113` |
| `status.danger.foreground` / `background` | `#A31D2D` / `#FDECEF` | `#FFB3BD` / `#4A1F28` |
| `status.purple.foreground` / `background` | `#64388A` / `#F3ECFA` | `#D7B8FF` / `#352545` |
| `chart.series_1` | `#075E9C` | `#7CC4FF` |
| `chart.series_2` | `#A34D00` | `#FFB26B` |
| `chart.series_3` | `#176B3A` | `#8BD8A5` |
| `chart.series_4` | `#64388A` | `#D7B8FF` |
| `chart.series_5` | `#A31D2D` | `#FFB3BD` |
| `chart.series_6` | `#00677A` | `#63D5E8` |

`border.subtle` is only for decorative separation; it is not the sole indicator of an interactive
boundary or required state. `border.strong`, focus, selection, axes, and chart series use the non-text
criteria below. Disabled text is not used for secondary hints and is not claimed to meet normal-text
contrast requirements.

Status and selection always include text, an icon, a shape, or a programmatic state in addition to
colour. Positive/negative values retain their signs; series have direct labels or a legend plus distinct
dash/marker shapes. A palette alone is not claimed to be distinguishable for every colour-vision deficiency.

### 6.2 Static contrast calculations

For each sRGB channel `c` in `[0,1]`, the audit uses
`linear(c) = c/12.92` when `c <= 0.04045`, otherwise `((c+0.055)/1.055)^2.4`.
Relative luminance is `L = 0.2126 R + 0.7152 G + 0.0722 B`, and contrast is
`(L_lighter + 0.05) / (L_darker + 0.05)`. Calculations used unrounded values; displayed ratios are
rounded to two decimals.

The normative design criteria are 4.5:1 for normal text, 3:1 for large text, and 3:1 for essential
non-text indicators. Nalar applies the stricter 4.5:1 threshold to all fixed normal-text roles below,
including Caption, rather than using large-text exceptions to rescue a pair.

| Fixed pair group | Light result | Dark result | Scope |
|---|---:|---:|---|
| Primary text on `surface.primary` | 15.81:1 | 15.13:1 | Minimum across canonical canvas/alt/sunken/hover/pressed/selected surfaces is 12.49:1 light and 9.03:1 dark. |
| Secondary text on `surface.primary` | 7.84:1 | 10.35:1 | Minimum across those surfaces is 6.19:1 light and 6.17:1 dark. |
| Tertiary text on `surface.primary` | 6.39:1 | 8.53:1 | Minimum across those surfaces is 5.05:1 light and 5.09:1 dark. |
| Info foreground/background | 6.71:1 | 8.11:1 | Also at least 4.5:1 against `surface.primary`. |
| Success foreground/background | 5.91:1 | 7.67:1 | Also at least 4.5:1 against `surface.primary`. |
| Warning foreground/background | 6.78:1 | 8.82:1 | Also at least 4.5:1 against `surface.primary`. |
| Danger foreground/background | 6.65:1 | 8.19:1 | Also at least 4.5:1 against `surface.primary`. |
| Purple foreground/background | 7.35:1 | 8.12:1 | Also at least 4.5:1 against `surface.primary`. |
| White on accent rest/hover/pressed | 6.80 / 8.67 / 11.25:1 | 7.18 / 5.80 / 9.39:1 | Fixed fallback filled-button states. |
| Accent selection border on selected surface | 5.47:1 | 5.18:1 | Selection also has text/shape/programmatic state. |
| Focus ring, minimum across canonical surfaces | 4.73:1 | 6.28:1 | Essential non-text criterion is 3:1. |
| Strong border, minimum across canonical surfaces | 3.72:1 | 3.20:1 | Essential non-text criterion is 3:1. |
| Six chart series, minimum on canvas/primary/alt | 5.35:1 | 7.60:1 | Line/marker criterion is 3:1; shapes and labels remain required. |

These are **static D calculations**, not a WCAG conformance audit and not measurements of antialiasing,
material compositing, opacity, actual font rendering, every interaction state, or user-customised colours.
A-011/A-032/A-035 must measure the realized pairs, including hover, pressed, selected, disabled, focus,
and custom-drawn content.

### 6.3 System accent algorithm

The fixed palettes above are fallbacks, not permission to ignore the Windows accent.

1. On initialization and every accent/theme change, Nalar reads the candidate system accent through
   `HostServices`; no network service is involved.
2. For accent foreground, links, and focus roles, the candidate must achieve 4.5:1 for text and 3:1 for
   essential non-text roles against every surface on which it is used. If any use fails, that role uses
   the fixed theme `accent.foreground` or `focus.ring` fallback and retains a non-colour indicator.
3. For a filled accent control, rest, hover, and pressed candidates are evaluated together. Hover mixes
   the candidate 12% toward black in Light and 12% toward white in Dark; pressed mixes 25% toward black
   in both themes. Channel interpolation is rounded to the nearest integer sRGB value.
4. For each state, Nalar evaluates white and `#10161C` foregrounds and selects the higher-contrast one
   only when it reaches 4.5:1. If any state fails, the complete fixed accent rest/hover/pressed ramp and
   `accent.on_fill` are used. A mid-tone accent must not produce an unvalidated white-on-accent button.
5. The chosen mapping is cached by accent/theme revision and recomputed live without restarting. The
   fallback decision and reason are exposed in developer diagnostics, not as a blocking user dialog.

This algorithm is a **design requirement (D/P)**. Arbitrary user accents have not been exhaustively
tested; A-011 must implement property tests and A-032 must verify realized states.

### 6.4 Windows contrast themes

Contrast themes are a separate mode, not a third fixed hex palette. Nalar must map semantic roles to
system window/text, button face/text, highlight/highlight-text, hotlight, and gray-text roles supplied
by Windows. It must not hard-code High Contrast colours or mix a custom foreground with a system
background.

- Mica, Acrylic, transparency, background images, and decorative shadows are disabled when they would
  reduce contrast. Text is never drawn over a wallpaper or translucent surface in this mode.
- Selected, hover, pressed, and focused custom rows use the system highlight pair as a complete pair.
- Transient custom surfaces use a 2 lp system-colour border when needed to preserve their boundary.
- Charts use system foreground/background roles, direct labels, dash/marker shapes, and an underlying
  data-table alternative.
- Aquatic, Desert, Dusk, Night sky, and user-customised colours are V test matrices for A-032/A-035.
  No such run has occurred. Current Windows 11 header/constants mapping must be verified by A-011/P-031
  rather than copied from legacy documentation aliases.

## 7. Shape, strokes, and focus

| Token | Value | Nalar use |
|---|---:|---|
| `radius.none` | 0 lp | Grid cells, joined control edges, connected flyout edges, snapped/maximized window corners. |
| `radius.small` | 2 lp | Small chips, progress tracks, and compact indicators no taller than 24 lp. |
| `radius.control` | 4 lp | Buttons, inputs, check boxes, combo boxes, list items, menu items, in-page cards, bars, and tooltips. |
| `radius.overlay` | 8 lp | Dialogs, menus, flyouts, popovers, teaching tips, and top-level floating containers where the OS allows rounding. |
| `stroke.thin` | 1 lp | Ordinary control and surface boundaries. |
| `stroke.focus` | 2 lp | Keyboard focus indicator, with a 2 lp offset and a contrasting separator where the background is variable. |
| `stroke.contrast_surface` | 2 lp | Temporary boundary for floating surfaces in contrast themes when required. |
| `stroke.selection` | 3 lp | Navigation/selection indicator; minimum length 16 lp and grows with the item. |

Radius names are semantic and do not claim a one-to-one mapping to Fluent web `Large`/`X-Large` names.
DWM rounding is a hint constrained by maximized/snapped windows, VMs, and frame customization; A-009,
A-013, A-033, and P-031 must verify actual behaviour. Rounded corners must not open gaps between joined
controls or place essential content outside a clipped region.

Focus must be visible on every interactive element, including custom cells and canvas objects. Focus
order follows the visual/reading order after reflow. Focus return follows section 11 and must restore a
stable logical target rather than an obsolete display index.

## 8. Elevation, shadows, and materials

### 8.1 Elevation levels

Shadows use two layers: ambient `0 0 B` and key `0 Y B`. Light uses ambient alpha 0.12 and key alpha
0.14; Dark uses ambient alpha 0.24 and key alpha 0.28, with black shadow colour. These are Nalar token
choices informed by Fluent's two-layer model, not proof that a Rust renderer or DWM reproduces them.

| Level | Ambient | Key | Use |
|---|---|---|---|
| `elevation.flat` | None | None | Canvas, grid, ordinary in-page content; a subtle or strong stroke supplies structure. |
| `elevation.raised` | `0 0 2 lp` | `0 1 lp 2 lp` | Raised in-page cards and persistent command surfaces. |
| `elevation.overlay` | `0 0 2 lp` | `0 4 lp 8 lp` | Menus, flyouts, popovers, and non-modal overlays. |
| `elevation.modal` | `0 0 8 lp` | `0 14 lp 28 lp` | Dialogs and modal pickers. |

Every overlay also has a 1 lp semantic stroke, or 2 lp in contrast themes when needed. Shadow is never
the only boundary or state indicator. No neon gradient, decorative glass stack, or shadow animation is
allowed. Shadow changes use the motion tokens and are disabled for reduced motion.

### 8.2 Material decision and fallback

- **Mica:** optional only for the long-lived main-window backdrop, normally visible in the title bar.
  Mica Alt may be considered for a tabbed commanding layer only after A-009/A-011 proves the exact
  Windows/Rust/compositor path. It must not be applied more than once or directly to a data surface.
- **Background Acrylic:** optional only for transient light-dismiss menus, flyouts, and non-modal
  popups. It is forbidden for large application backgrounds, dense persistent data, stacked adjacent
  Acrylic panes, accent text, and hyperlinks.
- **In-app Acrylic:** not part of the initial Nalar design. Ordinary vertical navigation and inspectors
  use opaque surfaces to avoid seams and visual noise.
- **Mandatory fallback:** readable opaque `surface.canvas`/`surface.primary` roles with normal strokes.
  Fallback applies when material is unsupported, transparency is reduced/off, the window is inactive,
  Battery Saver or low-end hardware requires it, contrast themes are active, or measurement shows a
  frame/power regression.

Material availability and power/performance are V, not claims. A-009 owns framework feasibility, A-011
owns design-system fallback, P-031 owns reusable Windows services, and A-034 owns measurement.

## 9. Spacing and exactly two densities

### 9.1 Derived control and data metrics

All heights below are **minima**. The realized height is the greater of the token minimum and measured
content height plus padding/borders. Body text remains 14/20 lp in both densities.

| Metric | Comfortable | Compact | Derivation and use |
|---|---:|---:|---|
| Standard control height | 32 lp | 28 lp | Body line 20 + vertical padding `2×5`/`2×3` + two 1 lp borders = 32/28. Applies to buttons, inputs, combo boxes, and similar single-line controls. |
| Control horizontal padding | 12 lp | 8 lp | Icon-label gap is 8/4 lp; content can grow or wrap according to component rules. |
| Menu bar height | 32 lp | 28 lp | Uses the standard-control minimum for the broad menu hierarchy. |
| Menu item height | 32 lp | 28 lp | Minimum 20 lp line + `2×6`/`2×4` vertical padding; menus scroll rather than clip. |
| Data row and header minimum | 40 lp | 24 lp | Body line 20 + vertical cell padding `2×10`/`2×2` = 40/24. Horizontal cell padding is 12 lp in both. |
| Navigation item height | 36 lp | 32 lp | Body line 20 + `2×8`/`2×6`; rail width remains 48 lp and expanded width 240 lp. |
| Command bar height | 40 lp | 32 lp | Contained 32/28 lp control + `2×4`/`2×2` outer padding. This deliberately resolves native 56/40 versus 64/48 source values with a Nalar-specific derivation. |
| Document tab height | 32 lp | 28 lp | Same minimum as a standard control; grows if its label layout requires it. |
| Status bar minimum | 28 lp | 24 lp | Caption line 16 + `2×6`/`2×4`; essential status may wrap/grow. |
| InfoBar minimum | 48 lp | 40 lp | Message and actions may grow; it is not a fixed-height single-line strip. |
| Panel padding | 16 lp | 8 lp | Inspectors, option panels, and dock content. |
| Section gap | 16 lp | 8 lp | Related groups use 8/4 lp inside the section. |
| Dialog padding | 24 lp | 16 lp | Dialog maximum width is 560 lp; narrow windows use available width minus 24 lp margins. |
| Flyout padding | 16 lp | 12 lp | Menu maximum width 320 lp; general flyout maximum width 480 lp. |
| Touch interaction target | 44 × 44 lp | 44 × 44 lp | Touch/pen uses comfortable spacing and at least 44 lp targets even when compact is selected. |

At minimum width, Narrow uses 12 lp top and bottom margins. A conservative vertical budget that stacks
menu and command bars is therefore: comfortable `32 title + 32 menu + 40 command + 32 tabs + 28 status +
160 central + 24 margins = 348 lp <= 360 lp`; compact `32 + 28 + 32 + 28 + 24 + 160 + 24 = 328 lp <=
360 lp`. Additional docks become overlays when their height or width cannot fit. This arithmetic is a
layout constraint check, not a rendered-window measurement.

The two data densities deliberately select the 40 lp comfortable and 24 lp compact endpoints rather
than pretending that native Compact/Standard/Comfortable 24/32/40, React 24/34/44, and Rerun 20/32 are
one scale. Compact 24 lp data rows are for mouse/keyboard grid work; touch/pen switches to comfortable
metrics and 44 lp targets. Full keyboard routes and a visible focus rectangle are mandatory in both.

**Compact is the initial global density** because Nalar's primary workspace is dense statistical data.
Comfortable is available in Settings and from the status-bar density control. Touch/pen input temporarily
uses comfortable interaction metrics without overwriting the saved preference. Density changes preserve
selection, focus, stable row/document identity, and scroll anchor; they invalidate display measurement
but never recompute statistics.

### 9.2 Large-text and overflow behaviour by component

- **Data cells:** single-line by default with visual ellipsis only when needed. The full value is always
  available in the formula bar/inspector and accessible name. Optional wrapping increases row height;
  essential content must not exist only in a hover tooltip.
- **Column headers:** wrap to at most two lines before visual ellipsis; full name, sort, filter, and
  help remain keyboard-accessible. Header and cell column widths share one geometry model.
- **Tabs and navigation:** no mid-word clipping. Tabs ellipsize within 100–240 lp and expose the full
  title in the tab menu and accessible name. Navigation labels move to an expanded flyout in rail mode.
- **Dialogs, messages, and options:** wrap and scroll; essential instructions and errors are not
  ellipsized. Dialog maximum height leaves at least 32 lp top and bottom window margins.
- **Formula and multiline options:** grow automatically to five lines, then scroll. Manual expansion is
  capped at 50% of window height while preserving status, tabs, column headings, and at least two grid
  rows. Reduced motion makes the change instant.
- **Charts:** labels wrap, stagger, or selectively truncate using a documented collision policy; the
  underlying data table and accessible summary remain available. No label may be the only route to a
  statistical value.
- **Text/DPI changes:** invalidate shaping, measurement, wrapping, row geometry, and scroll anchoring by
  revision. Preserve caret, selection, top visible stable row, and focus. No restart is required by this
  design.

## 10. Motion system

### 10.1 Duration and curve tokens

All values are **Nalar decisions**. Cubic-bezier values use `(x1, y1, x2, y2)` notation.

| Token | Value | Curve | Decided use |
|---|---:|---|---|
| `motion.instant` | 0 ms | Not applicable | Reduced motion, initial state, and non-animated updates. |
| `motion.micro` | 100 ms | Enter `decelerate_min (0.33, 0, 0.1, 1)`; exit `accelerate_min (0.8, 0, 0.78, 1)` | Hover, press, focus, menu/flyout/tooltip exit, and small state feedback. |
| `motion.standard` | 200 ms | Enter `decelerate_mid (0, 0, 0, 1)`; move `easy_ease (0.33, 0, 0.67, 1)` | Standard entrance, selection movement, InfoBar, and result-card transitions. |
| `motion.panel` | 250 ms | `easy_ease (0.33, 0, 0.67, 1)` | Panel, workspace, and tab transitions; top-level destinations use a quick fade rather than a large slide. |
| `motion.large` | 300 ms | `easy_ease (0.33, 0, 0.67, 1)` | Large panel/container transforms and optional chart-line drawing. |
| `motion.maximum` | 400 ms | Determined by the catalogue entry | Upper bound for any optional animation, including snap/chart emphasis. No routine transition may exceed it. |

Result-card staggering is at most 20 ms between the first three cards, each card uses at most 120 ms,
and the complete result-card sequence must finish within 200 ms. Later cards appear without adding
unbounded delay. Progress indication is functional and does not use flashing or pulsing decoration.

### 10.2 Drag, snap, and reorder spring

Direct manipulation follows the pointer without a spring while the pointer is down. On release, snap,
and reorder use one spring token set: **stiffness 400, damping 40, mass 1**, with pointer release
velocity as initial velocity and a hard 400 ms cap. Since `2 × sqrt(stiffness × mass) = 40`, this is a
critically damped starting point, not a claim about measured feel. One drag release submits one command,
not a command per pointer update. Reduced motion completes the state change instantly.

### 10.3 Reduced motion and performance rules

- When Windows requests reduced motion, or the user selects Nalar's reduce-motion option, all
  non-essential durations become 0 ms: no spring, stagger, animated scroll, shadow animation, or chart
  growth. Content, focus, commands, and final states remain identical.
- Indeterminate work uses static accessible text and a non-motion indicator in reduced-motion mode.
  Determinate values update without animation.
- Animation requests redraw only while running and only for the damaged region. At rest there must be
  no animation timer, reactive invalidation loop, or continuous repaint.
- A-045 owns [the complete motion catalogue](motion.md), deterministic clock, initial/final-state tests,
  idle scheduler evidence, and automatic duration reduction/off switching when frame budgets are exceeded.
  Its implementation decisions are recorded in [APP-0005](../adr/APP-0005-motion-system.md).
- Runtime degradation uses the host-supplied 16 ms frame budget: one over-budget frame halves effective
  duration/delay, two consecutive over-budget frames switch non-essential motion off, and four fast
  frames recover one level. This runtime policy does not rewrite tokens. Any token tuning after
  measurement requires an APP-0004 amendment, not a silent rewrite.
- Windows query/event adaptation stays in `platform/windows-services`; `app-designsystem` exposes only
  the preference port and host binding. Deterministic no-timer/no-redraw counters are not hardware CPU
  measurements; idle CPU <= 1% and frame <= 16 ms remain A-034 targets on named hardware.

## 11. Component and workflow specification

### 11.1 Shared component rules

| Component | Decided behaviour | Primary implementation route |
|---|---|---|
| Side navigation | Five workspaces; 240 lp expanded or 48 lp rail; icon + label when expanded, accessible name and flyout label in rail. Single selection; arrows/Home/End/Enter/Space; no essential destination hidden. | Framework navigation/list primitive candidate plus Nalar-owned responsive controller. |
| Menu and command bar | Broad menu hierarchy plus contextual frequent commands; 40/32 lp heights; overflow is keyboard-accessible; shortcuts and enabled reasons come from the same typed registry. | Framework menu/button primitives candidate; Nalar command registry and overflow model. |
| Document tabs | Stable document ID, active/dirty/preview states, 100–240 lp widths, reorder/close/overflow, `Ctrl+Tab` and `Ctrl+Shift+Tab` cycling, `Ctrl+W` close. Dirty state has text/programmatic semantics, not only colour or italics. Focus returns to a stable adjacent document. | Framework tab primitive candidate plus Nalar document controller; custom overflow if required. |
| Resizable/docked panels | Left/right/bottom docks, split central panes, resize, maximize, and output/inspector pop-out. Respect section 4 minima; repair active indices after moves. Disconnected displays fall back to the main window. | Nalar-owned layout tree and persistence; framework containers/rendering candidate. |
| Dialog | Modal only for a required choice or consequential/irreversible action. Maximum width 560 lp, radius 8, focus contained, safe Escape/cancel, predictable default button, and focus return. Reversible actions prefer Undo over confirmation. | Framework dialog primitive candidate; Nalar-owned result/focus contract. |
| Flyout and context menu | Light dismiss, radius 8, keyboard arrows/Escape, `Shift+F10` or Menu key, all relevant contextual commands, and focus return. No hover-only command. | Framework menu/flyout primitive candidate; Nalar command/context model. |
| InfoBar | Inline information, validation, warning, error, and success with icon + text, optional action/close, 48/40 lp minimum. Validation offers `fix` actions before Run. Final status uses a polite announcement; intermediate changes are not spammed. | Framework message/inline container candidate; Nalar state and live-region policy. |
| Toast | Non-critical background completion only; maximum width 400 lp, at most three visible, default eight seconds, hover/focus extends, explicit close, and a persistent notification centre. Never the sole route for an error or required action. | Nalar-owned queue/notification centre plus framework overlay primitive candidate. |
| Tooltip | Supplementary only; Caption 12/16, maximum width 320 lp, radius 4, about 500 ms hover delay and immediate keyboard-focus availability. No interactive content; essential information exists elsewhere. | Framework tooltip primitive candidate. |
| Command palette | `Ctrl+Shift+P` or `Ctrl+K`; searches typed commands and methods, rejects stale filter replies, restores focus before dispatch, and exposes enabled reasons. Local usage history is opt-in, command-ID-only, excluding parameter values/dataset content, with a deletion path. | Nalar query/ranking controller plus virtual list primitive/custom accessible list. |

A-038 must define the actual shortcut map and prove uniqueness by context. The shortcuts listed here are
existing prompt requirements or Nalar decisions, not copied vendor bindings. Every drag operation has a
keyboard/command alternative.

### 11.2 Data Studio grid

The statistical grid is a **Nalar-owned custom canvas component**, not an assumption that a framework
TableView or UniformList will satisfy the contract.

- Render and query only visible ranges plus at most one viewport of overscan on each side. A scroll-to
  operation may temporarily union another window; this is not represented as a hard widget or memory cap.
- Use stable row IDs and explicit display-index → model-index mapping under sort/filter/edit. Selection
  follows stable identity, not an obsolete linear index.
- Support frozen headers/columns with clipped quadrants, shared header/cell geometry, variable row
  heights, prefix-sum or equivalent geometry, actual-viewport settlement, and scroll-anchor correction.
- Cache measurement by stable content ID plus font/size/width/DPI/content revision. Font, wrap width,
  theme, density, and DPI changes invalidate the affected entries explicitly.
- Keep data mutation, display sorting/filtering, estimation sample, selection, and pending transform as
  different state. Import replacement and destructive transformations require explicit confirmation;
  reversible edits use grouped Undo/Redo.
- Data View and Variable View share variable identity but not storage semantics: storage type,
  measurement level, labels, formats, missing definitions, inferred/coerced state, and user overrides
  remain distinct and inspectable.
- Loading, populated, empty, filtered-empty, stale, and error presentations are mandatory. The existing
  one-million-row workload and 60 fps target are V for A-015/A-034, not results claimed here.

### 11.3 Analyze, output, and Model Canvas

**Analyze & Console** preserves data → method → variable roles → options → Run → result context.
Guided Mode hides advanced options in an accordion; Expert Mode reveals them without changing the
underlying option snapshot. Run, validation, cancellation, stale results, and script console state are
explicit. Selecting output restores the option snapshot that produced it without silently rerunning
unrelated analyses.

**Output Studio** combines an output navigator with structured blocks. Generated blocks, user
annotations, live results, stale results, and frozen/editorial copies have stable but distinct identities.
Blocks can collapse, pin, and compare. Tables use section 5 numeric rules; charts are Nalar-owned vector
canvas components with direct labels, keyboard-accessible inspection, and underlying data-table
alternatives. Export representations do not change the source block's freshness or authorship.

**Model Canvas** is also a Nalar-owned vector canvas. Semantic constructs/paths are separate from their
layout coordinates. Construct type is conveyed by label/shape/pattern as well as tone. Pan, zoom, connect,
invert, selection, alignment, auto-layout, snap, and minimap all require keyboard/command routes. Model
specification, layout, selection, and generated results persist and invalidate separately.

### 11.4 Execution, freshness, and asynchronous state

Execution state and result freshness are orthogonal:

- Execution: `idle`, `validating`, `running`, `succeeded`, `failed`, or `cancelled`.
- Result freshness: `none`, `current`, or `stale`.
- Query/display availability: `idle`, `loading`, `ready`, `empty`, or `error`.

Every request carries a document ID, request generation, and resource revision. Newer requests supersede
older ones; cancellation is propagated where supported; stale completions are rejected; and a snapshot
reader remains consistent while a newer result arrives. The last valid result may remain visible only
with an explicit stale label. Intermediate live-region announcements are coalesced; final success,
actionable failure, and cancellation have polite status semantics.

Windowing state (dock/tab/split), display state (font/wrap/geometry), document/data state, query/cache
state, execution state, and freshness must not be collapsed into one Boolean such as “ready” or “saved”.

## 12. Accessibility, localization, and input

The following are design requirements, not conformance claims:

- Every actionable element has an accessible name, role, value/state, enabled reason, visible focus, and
  logical keyboard order. Icon-only commands also have a tooltip and accessible name.
- Custom grid cells, charts, and canvas objects expose equivalent programmatic structure and keyboard
  operation. Toolkit support or a feature flag is not accepted as application-level proof.
- Theme, accent, DPI, text scale, locale, density, and reduced-motion changes apply live without restart.
  Language change does not recompute methods or translate user content.
- Indonesian and English messages use stable IDs and exhaustive catalogues. Long-label, pseudo-localized,
  mixed-direction, and complex-script tests remain V for A-032.
- Text and essential non-text contrast must be measured in realized light, dark, all four Windows
  contrast themes, custom colours, and every interaction state. Static ratios in section 6 are only
  prechecks.
- Toasts and InfoBars have keyboard-accessible dismiss/actions and enough time or a persistent equivalent.
  No information is available only through hover, colour, sound, or animation.
- Touch/pen uses at least 44 × 44 lp targets. Mouse compactness never removes the keyboard route or an
  accessible name.

A-032/A-035 and P-022 own Narrator/UIA/keyboard/text-scale/contrast evidence. A-046 owns gallery and
coverage enforcement. This A-008 document supplies requirements and token inputs, not test outcomes.

## 13. Performance mechanisms and unmeasured budgets

### 13.1 Required mechanisms

1. Visible-range layout/rendering and windowed data queries; no assumption that a streaming or full-table
   cache is bounded.
2. Stable entity/document/row IDs, display-to-model mapping, and definite invalidation for cached views.
3. Revisioned shaping, measurement, wrap, and geometry caches with explicit capacity/eviction policies
   before implementation. Cache hit ratios and memory must be measured rather than inferred.
4. Generation-checked single-flight reads per resource, cancellation, stale-response rejection,
   coalescing, and consistent snapshot readers.
5. Background workers bounded by an explicit semaphore; the UI thread must not perform engine or blocking
   I/O work. Worker count and statistical thread configuration remain separate settings.
6. Damage-only redraw and no idle animation/invalidation. Expensive font discovery/prewarming may happen
   in the background but must not delay the first usable frame or block input.
7. Named workloads for cold/warm startup, scroll/sort/filter, font scaling, wrapping, output rendering,
   canvas interaction, memory, and idle CPU. Vendor numbers and source benchmark protocols are not Nalar
   baselines.

### 13.2 Existing product targets — V until measured

| Target | Existing requirement | Evidence owner |
|---|---|---|
| First window | <= 1.5 s on the reference device | A-034/P-023; reference hardware must be named. |
| Common interaction frame | <= 16 ms (60 fps target) | A-034, including software rendering. |
| Idle CPU | <= 1% | A-034/A-045. |
| Idle memory after opening a sample | <= 200 MiB | A-034; cache and process memory reported separately. |
| Long operation | > 200 ms has progress and cancellation | A-020/A-021/A-034. |
| Release binary | Initial target <= 60 MiB | P-010/P-041; measured artifact, not a design claim. |
| Data grid | Existing one-million-row workload and 60 fps target | A-015/A-034. |

Nothing in this section reports that Nalar meets any target.

## 14. Persistence, privacy, and recovery

- Application preferences may persist theme, density, navigation mode, panel sizes, dock order,
  active workspace, and active document ID by stable layout key and schema version.
- Project documents separately persist data, metadata, model specification, analysis options, scripts,
  generated results, annotations, and explicitly saved view state according to their own contracts.
- Selection, scroll, focus, query windows, and caches are not implicitly persisted as statistical data.
  Any project-saved selection/view requires an explicit schema and migration rule.
- Restoring layout must not restore permissions, trust decisions, execute project-supplied code, reveal
  secrets, or recompute methods. Untrusted code remains default-deny with visible inspection/permission.
- Command-palette history is opt-in and command-ID-only by default design; parameter values, passwords,
  dataset contents, and annotations are excluded and a deletion path is required.
- On display removal or invalid layout data, clamp sizes to section 4 minima and fall back to a safe
  main-window layout while preserving document identity. Recovery offers a readable dialog and local
  report; it never sends data automatically.

A-042 owns autosave/recovery implementation and tests; A-039/A-037 own file trust boundaries. This
section defines the design separation only.

## 15. Rust implementation map

This map names ownership and capability routes, not unverified crate APIs. A-009 must select the actual
framework through G1–G12 and ADR APP-0002. “Primitive candidate” means use a framework primitive only if
its exact version passes accessibility, purity, Windows x64/ARM64, and behaviour gates; otherwise the
Nalar-owned fallback must implement the same contract in Rust.

| Area | Required Rust ownership | Primitive candidate versus Nalar custom work | Verification handoff |
|---|---|---|---|
| Token model | `app-designsystem`: semantic colour/type/spacing/radius/elevation/density/motion/layout tokens; theme revision and contrast-pair calculation. | Nalar-owned typed model in all cases. No feature-level raw literals. | A-011 unit tests; A-046 `ui-lint`; A-032 realized contrast. |
| System services | `app-platform-api`/`HostServices`: theme, accent, DPI, text scale, locale, contrast colours, reduced motion/transparency, display changes. | Trait owned by Nalar; Windows implementation through Rust bindings selected by existing platform work. | A-011/A-033/P-031 live-change and mixed-DPI tests. |
| Standard controls | `app-designsystem` and `app-shell`. | Buttons, inputs, menus, dialogs, tabs, InfoBar, and tooltip are primitive candidates with Nalar semantic wrappers. | A-009 capability gate; A-011/A-032/A-046 states/gallery/UIA. |
| Shell and documents | `app-shell`: five workspaces, stable document IDs, focus router, responsive controller, dock/tree/tab state, layout migration. | Nalar-owned controller; framework window/container/tab rendering candidate. | A-013/A-033/A-038/A-042 reflow, focus, persistence, recovery. |
| Commands | `app-shell` plus A-038 registry: ID, label, icon, shortcut/context, enabled reason, handler, journal/undo metadata. | Nalar-owned single registry feeding every surface; framework input dispatch candidate. | A-038 uniqueness/coverage; A-046 `enumerate_actionable`. |
| Data grid | `app-feature-data` with windowed query interface to engine/data services. | **Nalar custom canvas:** virtual ranges, frozen quadrants, variable geometry, decimal alignment, selection/editing. | A-015/A-016/A-017/A-034/A-032. |
| Output tables/charts | `app-feature-output` and shared custom vector drawing in `app-designsystem` or a dedicated app crate. | Structured blocks use primitive containers where suitable; **charts and decimal-critical tables are Nalar custom drawing**. | A-023–A-027/A-043/A-032/A-034. |
| Model Canvas | `app-feature-canvas`. | **Nalar custom vector canvas:** semantic model separate from layout, keyboard editing, snap, minimap, auto-layout. | A-028–A-030/A-032/A-034. |
| Async work | App workers plus engine gateway: generation IDs, cancellation, snapshots, freshness, bounded semaphores. | Nalar-owned state machine independent of framework; framework subscription/dispatcher candidate. | A-020/A-021/A-034 stress and stale-reply tests. |
| Motion | `app-designsystem` tokens and `app-testkit` deterministic clock. | Nalar-owned catalogue/policy; framework animation primitives only after equivalence tests. | A-045/A-046; ADR amendment for tuning. |
| Icons | A-044 asset/pipeline and typed `IconId`; design system consumes semantic icon roles. | Separate task; no icon family or asset is selected here. | A-044 licence, coverage, render, snapshot, and app identity. |
| Quality gates | `app-testkit`, `platform/xtask`: token/contrast tests, headless state tests, gallery, snapshots, `ui-lint`, `ui-coverage`. | Nalar-owned Rust tooling only. | A-046 and existing CI; no local Rust result claimed in MODE-GH. |

## 16. Conflict resolution register

| ID | Source conflict or non-equivalence | A-008 resolution |
|---|---|---|
| X01 | Fluent web Subtitle 1 is 20/26 in one source and 20/28 in another; native Windows uses 20/28. | Choose native `type.subtitle` 20/28; do not blend web and native ramps. |
| X02 | Fluent website Large/X-Large radii 8/12 differ from React token names/values 6/8 and beyond. | Discard label mapping; choose semantic Nalar radii 0/2/4/8 from native roles. |
| X03 | Fluent breakpoint ranges/expressions do not form a clean partition; Windows prose says “smaller than 640” while its table says “up to 640”. | Use exact `<=640`, `640 < w < 1008`, `>=1008` conditions and separate container rules. |
| X04 | Native command-bar values include 56/40 and 64/48 with unresolved resource merge order. | Choose derived Nalar 40/32 heights from contained controls plus outer padding; do not claim a resolved WinUI merge. |
| X05 | Native TableView has 24/32/40 densities, React tables use 24/34/44, Rerun uses 20/32, and Windows warns against universal compact mode. | Define exactly two coherent Nalar densities; data rows 40/24 and standard controls 32/28 with component-specific rules. |
| X06 | Navigation widths include native 320/48 and React 260; these are different evidence classes. | Choose Nalar 240/48 for label fit and central-data space; verify long labels later. |
| X07 | Segoe UI Variable is native but its licence does not permit outside redistribution; prior studies did not prove a fallback's tables. | Use installed Segoe without copying it; audit and select Inter/JetBrains Mono OFL fallbacks with exact pins and future notice checks. |
| X08 | Inter's default digits shaped as proportional in the audit, while Nalar requires tabular numbers. | Enable `tnum` explicitly for numeric roles; do not claim default tabular behaviour. JetBrains Mono shaped all digits at 600 units in its own audit. |
| X09 | Mica/Acrylic have documented roles/fallbacks, but Rust/framework/compositor feasibility is unproven. | Make materials optional and solid fallback mandatory; dense data never sits directly on Acrylic. |
| X10 | A fixed dark palette cannot represent user-editable Windows contrast themes. | Use system semantic colour pairs in contrast themes and disable reducing effects; fixed hex values apply only to ordinary Light/Dark. |
| X11 | JASP/jamovi live-update patterns do not specify scheduling, stale results, or announcement policy. | Separate execution/freshness/query state, use generations/cancellation, preserve labelled last-valid output, and announce final status politely. |
| X12 | Halloy documents restart for font changes; Nalar requires live theme/accent/DPI behaviour. | Require revision-based invalidation and scroll/focus preservation without restart; implementation remains V. |
| X13 | Rerun has a full-table cache, GPUI UniformList assumes uniform height, and libcosmic TableView is a placeholder. | Require a Nalar custom variable-height visible-range grid; make no bounded-memory or mature-widget claim. |
| X14 | SmartPLS, EViews, Stata, SPSS, JASP, and jamovi use different containers, views, output, and mutation terms. | Adopt Nalar's five workspaces and explicit state identities; do not declare vendor terms equivalent. |
| X15 | Vendor keyboard guides contain collisions and context-dependent mappings. | Use one A-038 typed registry with context-aware uniqueness tests; copy no vendor binding wholesale. |
| X16 | Source motion values span 50–500 ms and earlier Nalar notes mention 83–400 ms; no universal pairing is sourced. | Choose the bounded 0/100/200/250/300/400 ms Nalar scale and explicit curves/spring in section 10; A-045 owns catalogue/tests. |
| X17 | A reviewed jamovi VPAT notes four-second notifications and extension difficulties. | Choose eight-second Nalar toasts with hover/focus extension, close, and persistent notification centre; real timing tests remain V. |
| X18 | Vendor accessibility statements, VPATs, toolkit features, and maintainer TODOs describe different things. | Import no conformance claim. Require application-level keyboard/UIA/contrast/text-scale evidence in A-032/A-035. |

## 17. Verification and ownership matrix

| Design area | Specified here | Evidence still required and existing owner |
|---|---|---|
| Framework and materials | Primitive/custom boundary and mandatory solid fallback | Real Windows x64/ARM64 prototypes, purity, rendering, compositor and power evidence: A-009/A-011/A-034/P-031. |
| Fonts and text | Ramp, stacks, `tnum`, overflow and invalidation rules | Exact bundled files/notices, axes, shaping, fallback, tabular/decimal layout, complex scripts, 100–300% and mixed DPI: A-011/A-015/A-023/A-032/A-033. |
| Colour | Fixed Light/Dark roles, static ratios, system-accent algorithm, contrast-theme mapping | Property tests for accents and realized pairs in every state/theme/custom colour: A-011/A-032/A-035. |
| Layout and density | Units, minima, breakpoints, two metric sets, large-text behaviour | Real resize/snap/reflow/focus/scroll tests at long labels and text scales: A-013/A-015/A-033/A-035. |
| Components and commands | Behaviour and focus/context contracts | Typed registry, unique shortcuts, UIA names/roles/order, no dead UI: A-038/A-032/A-046. |
| Grid/output/canvas | Custom-canvas contracts and state separation | Exact supported implementation, large workloads, export and accessibility evidence: A-015/A-023–A-030/A-034/A-043. |
| Motion | Tokens, spring, reduced motion, idle rules | Catalogue, deterministic clock, initial/final states, frame/idle measurements and ADR tuning: A-045/A-046. |
| Icons | Semantic consumption only | Family, licence, assets, `IconId`, rendering and identity: A-044/APP-0003. |
| Performance | Mechanisms and existing targets | Named-hardware baseline and repeated measurements: A-034/P-023/P-010. |
| This document | Synthesis, source register, decisions, calculations, implementation map | Static probe, Markdown/quality guards, exact-head CI, merged-main CI, and closeout synchronization for A-008 only. |

## 18. Source register

### 18.1 Merged design studies

The following local documents are the synthesis inputs. Their own sections contain the exact external
URLs, commit/blob pins, licence evidence, access dates, and limitations; this A-008 document does not
promote those source statements into runtime facts.

| ID | Merged input | Use in this synthesis |
|---|---|---|
| F2 | [`references/fluent2.md`](references/fluent2.md), A-002 PR #50 | Token model, web/native type differences, colour roles, radius/shadow candidates, spacing, breakpoints, motion values and conflicts. |
| W11 | [`references/windows11-guidelines.md`](references/windows11-guidelines.md), A-003 PR #53 | Effective units, native ramp, Segoe licensing, Mica/Acrylic, native radii, commanding, dense data, contrast themes. |
| WUI | [`references/winui-gallery-fluentui.md`](references/winui-gallery-fluentui.md), A-004 PR #56 | Control metrics, TableView density, resource/version conflicts, primitive behaviour and evidence classes. |
| JJ | [`references/jasp-jamovi.md`](references/jasp-jamovi.md), A-005 PR #63 | Data-options-results context, progressive disclosure, output/options restore, async/freshness, accessibility/localization boundaries. |
| SS | [`references/stat-suites-workflow.md`](references/stat-suites-workflow.md), A-006 PR #74 | Statistical terminology, document/output/state separation, shell patterns, import/mutation/reproducibility boundaries. |
| RU | [`references/rust-desktop-apps.md`](references/rust-desktop-apps.md), A-007 PR #78 | Rust architecture, density, dock/tab state, large text/data, async generations, custom grid/canvas mechanisms and performance-evidence limits. |

### 18.2 New pinned font evidence for A-008

New sources were accessed on **2026-12-22** through GitHub's official repository/Contents API. Downloaded
binaries were kept under `/tmp` for static inspection and were not added to Nalar.

| Role | Exact source and identity | Bounded result |
|---|---|---|
| Inter repository pin | [`rsms/inter` commit `353b61b9f4430d5f420d56605a6e7993e0941470`](https://github.com/rsms/inter/commit/353b61b9f4430d5f420d56605a6e7993e0941470) | Default branch was `master`; an initial `main` query returned “No commit found” and was corrected rather than treated as evidence. |
| Inter licence | [`LICENSE.txt`](https://github.com/rsms/inter/blob/353b61b9f4430d5f420d56605a6e7993e0941470/LICENSE.txt), blob `9b2ca37b3ffc77391d8b2ebef4a974ef32bf46ea` | Copyright 2016 The Inter Project Authors; text states SIL Open Font License 1.1. Future bundling still requires A-011 notice/reserved-name review. |
| Inter font | [`docs/font-files/InterVariable.ttf`](https://github.com/rsms/inter/blob/353b61b9f4430d5f420d56605a6e7993e0941470/docs/font-files/InterVariable.ttf), blob `4ab79e0102bbe0ffa1ed879b13e52ac8c6487833`; SHA-256 `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf` | 879,708 bytes; `opsz` 14–32 and `wght` 100–900; GSUB contains `tnum` and `pnum`. |
| Inter feature documentation | [`docs/_data/feature_samples.yml`](https://github.com/rsms/inter/blob/353b61b9f4430d5f420d56605a6e7993e0941470/docs/_data/feature_samples.yml), blob `17393dac28fb3be1132d334d5f6a073ca2d24503` | Labels `tnum` “Tabular numbers” and describes fixed-width numbers for tabular data. |
| JetBrains Mono repository pin | [`JetBrains/JetBrainsMono` commit `19371302b95d218af43299bce79ddbddd0bc364d`](https://github.com/JetBrains/JetBrainsMono/commit/19371302b95d218af43299bce79ddbddd0bc364d) | Exact default-branch `master` snapshot used for the monospace fallback audit. |
| JetBrains Mono licence | [`OFL.txt`](https://github.com/JetBrains/JetBrainsMono/blob/19371302b95d218af43299bce79ddbddd0bc364d/OFL.txt), blob `5ceee0025da23d2cd5fd14b28569708a8db4db2b` | Copyright 2020 The JetBrains Mono Project Authors; text states SIL Open Font License 1.1. |
| JetBrains Mono font | [`fonts/ttf/JetBrainsMono-Regular.ttf`](https://github.com/JetBrains/JetBrainsMono/blob/19371302b95d218af43299bce79ddbddd0bc364d/fonts/ttf/JetBrainsMono-Regular.ttf), blob `711830ede02a366f8b99f88e52f3148405e67eaf`; SHA-256 `e6fd0d7e91550b3ed2b735d4312474362c4716edc4fc0577a0f61ed782d5aed1` | 270,224 bytes; units/em 1000; default shaping of `0123456789` produced ten 600-unit advances. |

Static tools were fontTools 4.60.1 and uharfbuzz/HarfBuzz 0.57.0. Inter `0123456789` shaped to default
advances `[1292, 833, 1249, 1265, 1323, 1215, 1270, 1130, 1267, 1270]` at 2048 units/em; with `tnum`,
all ten advances were 1328 and glyphs were `zero.tf` through `nine.tf`. These are reproducible font-file
observations, not Nalar renderer results. Representative Latin/Greek/math characters had cmap entries in
the audited sample, but no comprehensive coverage or complex-script claim follows.

## 19. Acceptance boundary for A-008

A-008 delivers a decisive, internally traceable design language and implementation map. It does **not**
deliver Rust token code, a selected framework, bundled fonts, rendered screens, a component gallery,
accessibility conformance, usability findings, numerical results, or performance measurements. Later
tasks must implement and prove their own scope. A-008 may be marked DONE/`terbukti` only for this
sourced documentation synthesis after exact-head and merged-`main` repository evidence and final
synchronization exist.
