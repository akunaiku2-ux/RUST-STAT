# Fluent 2 Design System reference

- Task: A-002
- Research date: 2026-12-24
- Status: sourced reference study, not a Nalar design decision
- Related work: A-003, A-004, A-008, A-009, A-011, and A-045

## Scope and evidence

This study covers Fluent 2 tokens, typography, colour, motion, shape, elevation, and layout. It uses
Microsoft's official Fluent 2 website for design guidance and a pinned Fluent UI source snapshot for
concrete token names and values. The numeric React values below are a **web implementation reference**,
not universal WinUI values and not selected Nalar tokens.

The official [development guide](https://fluent2.microsoft.design/get-started/develop) explicitly directs
Windows applications to WinUI, while React, Web Components, iOS, and Android have separate libraries.
Windows/WinUI control behaviour and native resources therefore remain A-003/A-004 work. Studying Fluent 2
does not select React, WinUI, or any Rust UI framework; A-009 alone selects the framework through its
prototype gates.

### Source snapshot and verification

| Evidence | Version or location | How it was checked |
|---|---|---|
| Fluent 2 design guidance | [fluent2.microsoft.design](https://fluent2.microsoft.design/) | Official pages fetched on 2026-12-24; these are living documents without a page version in the fetched text |
| Design-language source of truth | [Fluent 2 in Figma](https://fluent2.microsoft.design/get-started/design) | The official page identifies the design-language file as the styling source of truth; the Figma file itself was not opened or dumped |
| Fluent UI source | [`microsoft/fluentui` commit `2a7b620d972da33efc97f8f19030cb7d6e41910b`](https://github.com/microsoft/fluentui/tree/2a7b620d972da33efc97f8f19030cb7d6e41910b) | Token source and manifests read through the GitHub API on 2026-12-24 |
| React theme package | `@fluentui/react-theme` 9.2.3 | The pinned manifest declares this version and a dependency on `@fluentui/tokens` 1.0.0-alpha.25 |
| Token package | `@fluentui/tokens` 1.0.0-alpha.25 | The published npm artifact was packed and its CommonJS theme exports executed with Node to resolve selected values |

The npm artifacts were obtained from the registry on 2026-12-24. Their SHA-1 values were
`c877ab93e8868142c7572429fbe2f8c9c8906154` for `@fluentui/react-theme` 9.2.3 and
`8823c1cadc87b9858b48aa47c76f7ca6e80055c7` for `@fluentui/tokens` 1.0.0-alpha.25.
React values quoted below were cross-checked between the pinned source and the executed published
exports. This was a data probe, not a Fluent application build, a Rust build, or a UI test.

Generated alias files contain inline hexadecimal comments that do not always describe the brand ramp
passed to the theme factory. For example, `webLightTheme` calls `createLightTheme(brandWeb)`, and the
executed export resolves `colorBrandBackground` to `brandWeb[80]` = `#0f6cbd`, although an inline comment
in the generated alias file says `#0078d4`. This reference uses the resolved export, not that inline
comment. Other brand themes, including Teams, intentionally resolve differently. The inline comment is
therefore not a reliable description of the resolved ramp.

The [Fluent UI licence](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/LICENSE)
and both package manifests identify MIT. The licence also notes separate terms for referenced fonts and
icons. No Fluent source files, images, fonts, or icons are copied into this repository; this document
records token facts, short values, attribution, and paraphrased guidance.

### Limits

- The Figma design-language file was not inspected, so this is not an exhaustive Figma-variable export.
- No WinUI/XAML control template, native Windows animation, or Windows system colour was measured.
- No visual rendering, font licence, tabular-figure support, contrast pairing, or DPI behaviour was proven.
- Third-party Fluent summaries were not used as evidence where they conflicted with Microsoft sources.

## Token model

The [official token guidance](https://fluent2.microsoft.design/design-tokens) describes **two layers**:

| Layer | Meaning | Examples |
|---|---|---|
| Global | Context-agnostic raw values such as colour, type, radius, stroke, spacing, and animation primitives | `grey[14]`, `brandWeb[80]`, `fontSizeBase300`, `borderRadiusMedium`, `durationNormal` |
| Alias | Semantic meaning attached to stored values; complex aliases can combine several values | `colorNeutralForeground1`, `colorBrandBackground`, `typographyStyles.body1`, `shadow4` |

A React theme object contains global primitives and resolved aliases. Component styles consume semantic
aliases rather than hard-coded hex values. Component-level overrides exist in the implementation, but the
official design-token page still describes two layers; this study does not relabel implementation details
as an official third layer.

Theming supports light, dark, high-contrast, and branded experiences. The Figma guidance exposes global
and alias variables with mode, theme, and brand controls. In the pinned React source,
`createLightTheme(brand)` and `createDarkTheme(brand)` combine shared globals with alias mappings and a
supplied brand ramp. `createHighContrastTheme()` uses a separate high-contrast alias mapping rather than
simply inverting the dark theme.

| Token family | What this study records | Primary pinned source |
|---|---|---|
| Colour | Neutral, brand, shared/status aliases and light/dark mappings | [`alias/`](https://github.com/microsoft/fluentui/tree/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/alias) and [`global/colors.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/colors.ts) |
| Typography | Font stacks, sizes, line heights, weights, and composite styles | [`global/fonts.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/fonts.ts) and [`typographyStyles.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/typographyStyles.ts) |
| Spacing and size | The website size ramp and distinct React horizontal/vertical spacing tokens | [`global/spacings.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/spacings.ts) |
| Shape | Corner radii and stroke widths | [`borderRadius.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/borderRadius.ts) and [`strokeWidths.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/strokeWidths.ts) |
| Elevation | Ambient/key shadow pairs and six shadow levels | [`utils/shadows.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/utils/shadows.ts) |
| Motion | Eight durations and nine cubic-bezier curves | [`durations.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/durations.ts) and [`curves.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/curves.ts) |

## Typography

### Font stacks

The [official typography guidance](https://fluent2.microsoft.design/typography) names Segoe UI as
Fluent's primary typeface but defaults each platform to native system fonts. It specifies Segoe UI
Variable for the Windows ramp. The pinned web package provides these distinct family tokens:

| Token | Published value | Interpretation |
|---|---|---|
| `fontFamilyBase` | `'Segoe UI', 'Segoe UI Web (West European)', -apple-system, BlinkMacSystemFont, Roboto, 'Helvetica Neue', sans-serif` | Web stack with platform fallbacks |
| `fontFamilyMonospace` | `Consolas, 'Courier New', Courier, monospace` | Code and technical identifiers |
| `fontFamilyNumeric` | `Bahnschrift, 'Segoe UI', 'Segoe UI Web (West European)', -apple-system, BlinkMacSystemFont, Roboto, 'Helvetica Neue', sans-serif` | Numeric-family option; this name alone does not prove tabular figures |

A-011 must verify actual tabular-number support, fallback fonts, Indonesian/English glyphs, and font
redistribution rights. No such proof is inferred from `fontFamilyNumeric` here.

### Web type ramp: guidance versus pinned React values

The website and the pinned React package mostly agree, but not completely. Both columns are retained so
a later decision cannot silently mix versions.

| Website style | React composite style | Weight | Website size / line | React size / line |
|---|---|---|---|---|
| Caption 2 | `caption2` | Regular (400) | 10 / 14 px | 10 / 14 px |
| Caption 2 Strong | `caption2Strong` | Semibold (600) | 10 / 14 px | 10 / 14 px |
| Caption 1 | `caption1` | Regular (400) | 12 / 16 px | 12 / 16 px |
| Caption 1 Strong | `caption1Strong` | Semibold (600) | 12 / 16 px | 12 / 16 px |
| Caption 1 Stronger | `caption1Stronger` | Bold (700) | 12 / 16 px | 12 / 16 px |
| Body 1 | `body1` | Regular (400) | 14 / 20 px | 14 / 20 px |
| Body 1 Strong | `body1Strong` | Semibold (600) | 14 / 20 px | 14 / 20 px |
| Body 1 Stronger | `body1Stronger` | Bold (700) | 14 / 20 px | 14 / 20 px |
| Not listed | `body2` | Regular (400) | — | 16 / 22 px |
| Subtitle 2 | `subtitle2` | Semibold (600) | 16 / 22 px | 16 / 22 px |
| Subtitle 2 Stronger | `subtitle2Stronger` | Bold (700) | 16 / 22 px | 16 / 22 px |
| Subtitle 1 | `subtitle1` | Semibold (600) | **20 / 26 px** | **20 / 28 px** |
| Title 3 | `title3` | Semibold (600) | 24 / 32 px | 24 / 32 px |
| Title 2 | `title2` | Semibold (600) | 28 / 36 px | 28 / 36 px |
| Title 1 | `title1` | Semibold (600) | 32 / 40 px | 32 / 40 px |
| Large Title | `largeTitle` | Semibold (600) | 40 / 52 px | 40 / 52 px |
| Display | `display` | Semibold (600) | 68 / 92 px | 68 / 92 px |

The React primitive tokens are `fontSizeBase100` through `fontSizeBase600` and `fontSizeHero700` through
`fontSizeHero1000`, with corresponding `lineHeight*` tokens. `fontWeightMedium` = 500 also exists even
though it is not used by the composite styles listed above. The Subtitle 1 discrepancy and the additional
React `body2` style are open version-mapping questions for A-008, not errors to hide by choosing whichever
value fits a mockup.

### Windows type ramp

The official website publishes a separate Windows ramp using Segoe UI Variable:

| Windows style | Published weight or optical label | Size / line |
|---|---|---|
| Caption | Regular small | 12 / 16 px |
| Body | Regular | 14 / 20 px |
| Body Strong | Semibold text | 14 / 20 px |
| Body large | Regular | 18 / 24 px |
| Subtitle | Semibold display | 20 / 28 px |
| Title | Semibold display | 28 / 36 px |
| Large Title | Semibold display | 40 / 52 px |
| Display | Semibold display | 68 / 92 px |

Labels such as “Regular small”, “Semibold text”, and “Semibold display” must not be flattened into web
weight numbers without checking the native font axes. The Windows names also do not align one-to-one with
the web names.

### Text use and accessibility

The official guidance calls for sentence case rather than all caps, baseline alignment for vertical
rhythm, left alignment for left-to-right text, and right alignment for right-to-left text. Centre and
right alignment should be used selectively, not for long left-to-right passages.

For text contrast, the page specifies at least **4.5:1** for standard text and **3:1** for large text,
describing large text as above 18.5 px bold or 24 px regular. These are text criteria; component and
non-text contrast still needs separate verification. Semantic emphasis must not rely on font weight or
colour alone when assistive technology would not communicate it.

## Colour

### Palette roles and interaction

The [official colour guidance](https://fluent2.microsoft.design/color) defines three palettes:

| Palette | Role |
|---|---|
| Neutral | Black, white, and greys for surfaces, text, layout, and state changes |
| Shared | Cross-product colours for avatars, calendars, badges, and semantic feedback; use sparingly |
| Brand | Product identity and emphasis; avoid large overuse that weakens hierarchy |

Selected shared colours communicate status or urgency. They must convey real information, not decoration,
and must be paired with text, graphics, or other indicators so colour is not the only channel. Shared
colours shift saturation and brightness in dark mode.

The website describes a general interaction-state progression from rest through hover towards selected,
and a thicker container stroke for focus. It also records a platform distinction: Windows interaction
colours currently become lighter, the reverse of the general web description. Actual aliases, not the
prose alone, determine each state. Component-specific focus and Windows behaviour remain A-004 evidence.

### Resolved web aliases

These selected values come from executing `webLightTheme` and `webDarkTheme` in the pinned package
versions. They are examples of semantic mapping, not a complete palette dump.

| Alias | Web light | Web dark |
|---|---|---|
| `colorNeutralBackground1` | `#ffffff` | `#292929` |
| `colorNeutralBackground2` | `#fafafa` | `#1f1f1f` |
| `colorNeutralBackground3` | `#f5f5f5` | `#141414` |
| `colorNeutralForeground1` | `#242424` | `#ffffff` |
| `colorNeutralForeground2` | `#424242` | `#d6d6d6` |
| `colorNeutralForeground3` | `#616161` | `#adadad` |
| `colorNeutralStroke1` | `#d1d1d1` | `#666666` |
| `colorNeutralStroke2` | `#e0e0e0` | `#525252` |
| `colorNeutralStrokeAccessible` | `#616161` | `#adadad` |
| `colorBrandBackground` | `#0f6cbd` | `#115ea3` |
| `colorBrandForeground1` | `#0f6cbd` | `#479ef5` |
| `colorBrandForegroundLink` | `#115ea3` | `#479ef5` |
| `colorNeutralForegroundOnBrand` | `#ffffff` | `#ffffff` |

The official [alias colour tables](https://fluent2.microsoft.design/color-tokens) expose many more
background, foreground, stroke, shadow, brand, and status roles. A component should choose the role that
matches its meaning and state rather than reuse a raw hex value because it looks similar.

### `brandWeb` ramp and state mapping

[`brandColors.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/brandColors.ts)
defines separate Web, Teams, Office, and Teams V21 ramps. The Web ramp is:

| Step | Hex | Step | Hex |
|---|---|---|---|
| 10 | `#061724` | 90 | `#2886de` |
| 20 | `#082338` | 100 | `#479ef5` |
| 30 | `#0a2e4a` | 110 | `#62abf5` |
| 40 | `#0c3b5e` | 120 | `#77b7f7` |
| 50 | `#0e4775` | 130 | `#96c6fa` |
| 60 | `#0f548c` | 140 | `#b4d6fa` |
| 70 | `#115ea3` | 150 | `#cfe4fa` |
| 80 | `#0f6cbd` | 160 | `#ebf3fc` |

The resolved `colorBrandBackground` states demonstrate why state values must be read explicitly:

| State | Web light | Web dark |
|---|---|---|
| Rest | brand 80 = `#0f6cbd` | brand 70 = `#115ea3` |
| Hover | brand 70 = `#115ea3` | brand 80 = `#0f6cbd` |
| Pressed | brand 40 = `#0c3b5e` | brand 40 = `#0c3b5e` |
| Selected | brand 60 = `#0f548c` | brand 60 = `#0f548c` |

In this mapping, pressed is darker than selected. A generic statement that one state is always darkest
must not override the actual alias table.

### Status and high contrast

The pinned package defines `Danger`, `Success`, and `Warning` status families. Selected resolved values
are:

| Alias | Web light | Web dark |
|---|---|---|
| `colorStatusDangerBackground1` | `#fdf3f4` | `#3b0509` |
| `colorStatusDangerForeground1` | `#b10e1c` | `#dc626d` |
| `colorStatusSuccessBackground1` | `#f1faf1` | `#052505` |
| `colorStatusSuccessForeground1` | `#0e700e` | `#54b054` |
| `colorStatusWarningBackground1` | `#fff9f5` | `#4a1e04` |
| `colorStatusWarningForeground1` | `#bc4b09` | `#faa06b` |

The inspected declarations do not define `colorStatusInfoBackground1` or
`colorStatusInfoForeground1`; those names must not be invented from third-party tables. An information
role for Nalar remains a later token-design decision.

[`highContrastColor.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/alias/highContrastColor.ts)
maps aliases to roles including `hcCanvas`, `hcCanvasText`, `hcHighlight`, `hcHighlightText`, and
`hcDisabled`. This is a separate semantic mapping, not a fixed set of colours to reuse on Windows. The
package defaults are not evidence that they match actual Windows palettes. Every Windows high-contrast
palette and foreground/background/state pair requires later testing. Token availability alone does not
prove contrast for an arbitrary new pairing.

## Shape and elevation

### Corner radius and stroke are source-specific

Fluent uses rectangle, circle, pill, and beak forms. The [shape guidance](https://fluent2.microsoft.design/shapes)
says rectangles commonly default to 4 px, shapes smaller than 32 px use 2 px, and larger components use
8 px or 12 px. It also warns against rounded corners that create gaps between joined controls or appear
unnecessarily at screen edges.

The website's named radius table and the pinned React tokens are not identical:

| Website label | Website value | Pinned React token | React value |
|---|---|---|---|
| None | 0 px | `borderRadiusNone` | 0 |
| Small | 2 px | `borderRadiusSmall` | 2 px |
| Medium | 4 px | `borderRadiusMedium` | 4 px |
| Large | 8 px | `borderRadiusLarge` | **6 px** |
| X-Large | 12 px | `borderRadiusXLarge` | **8 px** |
| — | — | `borderRadius2XLarge` | 12 px |
| — | — | `borderRadius3XLarge` | 16 px |
| — | — | `borderRadius4XLarge` | 24 px |
| — | — | `borderRadius5XLarge` | 32 px |
| — | — | `borderRadius6XLarge` | 40 px |
| Circle | 50% | `borderRadiusCircular` | 10000 px |

Thus website Large = 8 px corresponds numerically to React XLarge, while website X-Large = 12 px
corresponds to React 2XLarge. `50%` and `10000px` are different representations and must not be treated
as the same literal token value.

For strokes, the website lists web/mobile values of Thin 1/1 px, Thick 2/2 px, Thicker 3/4 px, and
Thickest 4/6 px. The pinned **web** tokens are only `strokeWidthThin` = 1 px, `strokeWidthThick` = 2 px,
`strokeWidthThicker` = 3 px, and `strokeWidthThickest` = 4 px. Mobile values must not be copied into a
web or Windows token set.

### Elevation

The [elevation guidance](https://fluent2.microsoft.design/elevation) describes depth through light and
shadow. A key shadow is sharp and directional; an ambient shadow is soft and diffuse. Larger, softer
shadows imply greater distance. It specifically notes that Windows uses strokes instead of key shadows
to outline an object.

The pinned [`createShadowTokens`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/utils/shadows.ts)
builds six levels from ambient and key colours:

| Token | Ambient layer | Key layer |
|---|---|---|
| `shadow2` | `0 0 2px` | `0 1px 2px` |
| `shadow4` | `0 0 2px` | `0 2px 4px` |
| `shadow8` | `0 0 2px` | `0 4px 8px` |
| `shadow16` | `0 0 2px` | `0 8px 16px` |
| `shadow28` | `0 0 8px` | `0 14px 28px` |
| `shadow64` | `0 0 8px` | `0 32px 64px` |

For the resolved web light theme, ambient = `rgba(0,0,0,0.12)` and key = `rgba(0,0,0,0.14)`; for web
dark they are `rgba(0,0,0,0.24)` and `rgba(0,0,0,0.28)`. Each layer also includes its respective colour
when expanded to CSS. Brand-shadow variants use separate brand ambient/key aliases. These web formulas
are reference data, not proof that a Rust renderer or Windows DWM can reproduce them.

## Layout

### Spacing and proximity

The [layout guidance](https://fluent2.microsoft.design/layout) uses proximity to express relationships:
closer elements appear related, while more space weakens that relationship. Empty space can create
hierarchy and visual rest. Spacing is applied at component, pattern, layout, and responsive levels; the
same spacer must not be used blindly when alignment or touch-target needs differ.

The global ramp has a **4 px base unit**. Values 2, 6, and 10 px are deliberate exceptions that account
for icon padding and alignment to the four-pixel grid. Space is measured from an element's bounding box.
The website uses native units per platform: points on iOS, density-independent pixels on Android, and
pixels in Web React.

The website `size*` ramp and React `spacingHorizontal*` / `spacingVertical*` ramp overlap but are not
identical:

| React suffix | React value | Corresponding website token |
|---|---|---|
| `None` | 0 | `sizeNone` = 0 |
| `XXS` | 2 px | `size20` = 2 |
| `XS` | 4 px | `size40` = 4 |
| `SNudge` | 6 px | `size60` = 6 |
| `S` | 8 px | `size80` = 8 |
| `MNudge` | 10 px | `size100` = 10 |
| `M` | 12 px | `size120` = 12 |
| `L` | 16 px | `size160` = 16 |
| `XL` | 20 px | `size200` = 20 |
| `XXL` | 24 px | `size240` = 24 |
| `XXXL` | 32 px | `size320` = 32 |

For example, the full React name is `spacingHorizontalSNudge` or `spacingVerticalSNudge`. The website
continues with `size360` = 36, `size400` = 40, `size480` = 48, `size520` = 52, and `size560` = 56;
those values have no counterpart in the inspected React spacing file. The website also mentions minimum
touch targets of 44 × 44 for iOS/Web and 48 × 48 for Android; these are not universal desktop dimensions.

### Grid, alignment, and breakpoints

Every grid has columns, gutters, and margins; regions group columns, rows, or modules. A 12-column grid
is common because it divides flexibly, but the guidance explicitly rejects one-size-fits-all behaviour.
It describes column, manuscript, modular, and baseline grids. Gutters should use multiples of the base
unit, while margins may be fixed or percentage-based and can change at breakpoints.

Alignment includes vertical, horizontal, and object alignment. Consistent edges and baselines establish
scannable rhythm; central object alignment and left-aligned text are common combinations.

The published responsive size classes are reproduced exactly below. The website's range and breakpoint
expression columns do not form a clean partition at every boundary, so both are shown rather than
silently corrected:

| Size class | Published range | Published breakpoint expression |
|---|---|---|
| small | 320–479 | `< 479 pixels` |
| medium | 480–639 | `< 639 pixels` |
| large | 640–1023 | `< 1023 pixels` |
| x-large | 1024–1365 | `> 1024 pixels` |
| xx-large | 1366–1919 | `> 1366 pixels` |
| xxx-large | 1920 and up | `> 1920 pixels` |

A-008 must define unambiguous Nalar breakpoints and density behaviour instead of copying these boundary
expressions blindly.

### Responsive and adaptive composition

Responsive design uses one fluid layout that adapts to available space. Adaptive design selects among
different fixed layouts. A product can combine them. The guidance names five techniques:

| Technique | Meaning |
|---|---|
| Reposition | Move elements to preserve reading order, balance, and focus |
| Resize | Change element sizes and margins to use available space |
| Reflow | Rearrange content, such as one column becoming two |
| Show/hide | Change secondary content or metadata to suit available space |
| Re-architect | Collapse or fork structures, such as list/detail arrangements |

For a dense statistical desktop application, later synthesis must show which data, commands, and accessible
names remain available after reflow or show/hide. That is an open Nalar design question, not a Fluent rule
that essential functionality may be hidden.

## Motion

### Principles and transition patterns

The [official motion guidance](https://fluent2.microsoft.design/motion) defines four principles:

- **Functional:** motion identifies a next step, communicates change, or celebrates completion.
- **Natural:** inertia, gravity, weight, and velocity make movement believable and predictable.
- **Consistent:** repeated behaviour creates familiarity across experiences.
- **Appealing:** well-designed moments can be engaging without becoming decoration that delays work.

Duration depends on element size and travel distance; larger elements may need more time, but people
should not be made to wait. The page describes linear, ease-in, ease-out, and ease-in-out conceptually:
linear has constant speed, ease-in starts slowly and accelerates, ease-out starts quickly and decelerates,
and ease-in-out accelerates then decelerates. Linear is suggested for constant-rate cases such as rotation.

Four common transition patterns are enter/exit, elevation, top-level navigation, and container transform.
Top-level destinations should use a quick fade rather than large sliding movements. Choreography covers
staggering and hierarchy: offsets should be short, total duration controlled, important elements
emphasised, and related elements synchronised where appropriate.

Accessible motion requires a **no-motion setting**, short natural movement, no flashes or jarring motion,
and movement constrained to the focused element. Information conveyed by animation needs an alternative,
such as an ARIA live region where appropriate.

### Numeric tokens come from Fluent UI, not the motion article

The official motion article supplies principles but no numeric duration or cubic-bezier table. The
following values come from the pinned Fluent UI [`durations.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/durations.ts)
and [`curves.ts`](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/curves.ts),
and were confirmed in the executed package exports.

| Duration token | Value |
|---|---|
| `durationUltraFast` | 50 ms |
| `durationFaster` | 100 ms |
| `durationFast` | 150 ms |
| `durationNormal` | 200 ms |
| `durationGentle` | 250 ms |
| `durationSlow` | 300 ms |
| `durationSlower` | 400 ms |
| `durationUltraSlow` | 500 ms |

| Curve token | Value |
|---|---|
| `curveAccelerateMax` | `cubic-bezier(0.9,0.1,1,0.2)` |
| `curveAccelerateMid` | `cubic-bezier(1,0,1,1)` |
| `curveAccelerateMin` | `cubic-bezier(0.8,0,0.78,1)` |
| `curveDecelerateMax` | `cubic-bezier(0.1,0.9,0.2,1)` |
| `curveDecelerateMid` | `cubic-bezier(0,0,0,1)` |
| `curveDecelerateMin` | `cubic-bezier(0.33,0,0.1,1)` |
| `curveEasyEaseMax` | `cubic-bezier(0.8,0,0.2,1)` |
| `curveEasyEase` | `cubic-bezier(0.33,0,0.67,1)` |
| `curveLinear` | `cubic-bezier(0,0,1,1)` |

These are available React tokens, not proof that every Fluent interaction uses every value or that
WinUI uses the same scale. The inspected official guidance does not prescribe one universal
duration/curve pairing for every entrance, exit, or component. A-045 must define and test Nalar's actual
catalogue rather than infer pairings from token names alone.

### Correction to the earlier motion note

C.3b calls 83–100 ms, 167–200 ms, 250–300 ms, and a 400 ms maximum **initial Nalar values that may be
tuned after verification**. They are not the pinned Fluent UI React token scale, which runs from 50 to
500 ms in the eight steps above. Earlier research shorthand also mentioned WinUI 83/167/250 ms; those
WinUI values were not re-verified by this Fluent 2 web-source study and must not be presented as confirmed
here. A-003/A-004 must check native Windows/WinUI sources independently.

This reference does not automatically replace C.3b's starting values. A-008 must synthesise the unified
language, A-045 must produce the animation catalogue and deterministic tests, and the resulting tuning
must be recorded in the ADR required by C.3b.

## Consequences and open decisions for Nalar

The following are boundaries for later work, not decisions made by A-002:

1. **Reference versus product:** Fluent values are candidate inputs to A-008, not final Nalar tokens.
2. **Platform mapping:** Web React, Windows/WinUI, Figma, and native Windows resources must remain
   distinct evidence sources. A-003/A-004 close the native gaps.
3. **Version conflicts:** Subtitle 1 line height, radius names, spacing-ramp endpoints, and breakpoint
   boundaries need explicit mappings with reasons.
4. **Colour system:** Nalar still needs its own brand ramp, semantic roles, system-accent behaviour,
   high-contrast behaviour, and measured contrast pairs. Fluent's blue is not automatically Nalar's brand.
5. **Typography:** Font licensing, runtime availability, fallback, complex scripts, and tabular figures
   remain implementation evidence requirements, especially for A-011.
6. **Motion:** Final durations, curves, springs, reduced-motion behaviour, and performance budgets belong
   to A-008/A-045 and their ADR; the Fluent token range alone does not choose them.
7. **Framework:** No UI framework is selected by this document. A-009 still requires real Windows
   x64/ARM64 prototypes, run/artifact evidence, `cargo deny`, `purity deps`, and `purity exe`.

## Source register

### Official design guidance

- [Start designing and Figma kit organisation](https://fluent2.microsoft.design/get-started/design)
- [Start developing and platform libraries](https://fluent2.microsoft.design/get-started/develop)
- [Design tokens](https://fluent2.microsoft.design/design-tokens)
- [Typography](https://fluent2.microsoft.design/typography)
- [Colour](https://fluent2.microsoft.design/color) and [alias colour tokens](https://fluent2.microsoft.design/color-tokens)
- [Shapes](https://fluent2.microsoft.design/shapes) and [elevation](https://fluent2.microsoft.design/elevation)
- [Layout](https://fluent2.microsoft.design/layout) and [motion](https://fluent2.microsoft.design/motion)

### Pinned implementation evidence

- [`@fluentui/tokens` manifest](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/package.json)
  and [`@fluentui/react-theme` manifest](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-theme/library/package.json)
- [Web light theme factory call](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/themes/web/lightTheme.ts)
  and [web dark theme factory call](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/themes/web/darkTheme.ts)
- [Light theme construction](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/utils/createLightTheme.ts),
  [dark theme construction](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/utils/createDarkTheme.ts),
  and [high-contrast construction](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/utils/createHighContrastTheme.ts)
- [Light aliases](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/alias/lightColor.ts),
  [dark aliases](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/alias/darkColor.ts),
  and [high-contrast aliases](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/alias/highContrastColor.ts)
- npm registry metadata for [`@fluentui/react-theme` 9.2.3](https://registry.npmjs.org/@fluentui%2freact-theme/9.2.3)
  and [`@fluentui/tokens` 1.0.0-alpha.25](https://registry.npmjs.org/@fluentui%2ftokens/1.0.0-alpha.25)
/1.0.0-alpha.25)
