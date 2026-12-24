# Windows 11 native design reference

- Task: A-003
- Research date: 2026-12-24
- Status: sourced reference study, not a Nalar design decision
- Related work: A-004, A-008, A-009, A-011, A-013, A-015, A-023, A-032, A-033, A-034, A-035, A-038, A-041, A-044, A-045, and P-031

## Scope and evidence

This study covers the A-003 subjects: Windows 11 layout, Segoe UI Variable, Mica and Acrylic,
iconography, geometry, commanding and navigation, dense-data patterns, and High Contrast. It uses
official Microsoft native Windows design guidance, current WinUI line-of-business (LOB) guidance, and
Win32 API references. It does not reuse Fluent React/web values as though they were native Windows
values; the separate A-002 study remains the evidence base for those web tokens.

The evidence classes must stay distinct:

| Class | What it can support here | What it cannot prove for Nalar |
|---|---|---|
| Native Windows design guidance | Design intent, published native type/layout values, materials, geometry, navigation, and contrast-theme behaviour | That a Rust renderer implements the behaviour or that a value is already a Nalar token |
| XAML/WinUI guidance and resources | Control-independent patterns plus the names and behaviour of resources in that framework | That `ThemeResource`, `ListView`, `ICommand`, or a XAML resource exists in the selected Rust stack |
| Current WinUI LOB guidance | Dense-data patterns and the documented control availability on the access date | A permanent API promise, a third-party grid recommendation, or a complete statistical worksheet design |
| Win32 API references | HWND/DWM/system-colour integration points and documented constraints | That the calls compile, link, render, or pass accessibility tests in Nalar |
| Nalar consequences identified below | Questions and candidate requirements assigned to later tasks | A selected framework, final token set, implemented control, or measured result |

### Source snapshots, attribution, and limits

Twenty-six Windows app pages were read from `MicrosoftDocs/windows-dev-docs` at commit
[`9faccce8e799865138ad3d9833c2e553cefeebbc`](https://github.com/MicrosoftDocs/windows-dev-docs/tree/9faccce8e799865138ad3d9833c2e553cefeebbc),
commit dated 2026-12-21. The Learn pages identify `main` as their content source, so that newer branch
was pinned rather than the repository's older default `docs` branch. Two auxiliary sources were pinned
separately: `MicrosoftDocs/win32` at
[`dde92a9933ecb63b086044457760d580e9512c0b`](https://github.com/MicrosoftDocs/win32/tree/dde92a9933ecb63b086044457760d580e9512c0b)
and `MicrosoftDocs/sdk-api` at
[`656e9656bfaef34dd29cd7ee9e1146aec17e924c`](https://github.com/MicrosoftDocs/sdk-api/tree/656e9656bfaef34dd29cd7ee9e1146aec17e924c).
The canonical Learn pages were also fetched on 2026-12-24 to check rendered wording, redirects, and
current LOB statements. All 28 downloaded source files were hashed locally as a research check; those
temporary hashes are not acceptance evidence and are not committed as a second source of truth.

The three source repositories report **CC-BY-4.0** for documentation. Attribution for the paraphrased
and reorganised material in this reference is to Microsoft Corporation and the contributors to
[`MicrosoftDocs/windows-dev-docs`](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/LICENSE),
[`MicrosoftDocs/win32`](https://github.com/MicrosoftDocs/win32/blob/dde92a9933ecb63b086044457760d580e9512c0b/LICENSE),
and [`MicrosoftDocs/sdk-api`](https://github.com/MicrosoftDocs/sdk-api/blob/656e9656bfaef34dd29cd7ee9e1146aec17e924c/LICENSE),
under Creative Commons Attribution 4.0 International. Changes consist of selection, paraphrase,
reorganisation, cross-source comparison, and Nalar-specific open questions; no endorsement is implied.
Their separate code licences do not grant rights to Microsoft fonts or icons. No source code, image,
font, or icon file is copied into this repository.

The [Font redistribution FAQ](https://learn.microsoft.com/en-us/typography/fonts/font-faq) is cited as
a living official page because its public content-source repository was not located during this study;
it is not represented as part of the three pinned snapshots. Its licensing statements are recorded as
source facts, not as legal advice or a new licence grant.

This was documentation research only. It produced **no** Windows render, DPI measurement, contrast
measurement, font-redistribution permission, UI Automation result, Rust build, framework benchmark, or
proof that `wgpu` can reproduce DWM/composition effects. Documentation-only CI must not be described as
any of those things.

## 1. Layout, units, and window behaviour

### 1.1 Effective pixels and breakpoints

The [screen-size guidance](https://learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design)
defines effective pixels (epx) as a virtual XAML layout unit independent of screen density. Its scaling
algorithm accounts for density and viewing distance. The same page says `epx`, `ep`, and `px` are used
interchangeably **in that guidance**. This does not make an epx identical to a physical pixel, a CSS px
in every renderer, or an automatically implemented unit in Nalar.

Design against the **app window's available width**, not the physical monitor size. The published table
is:

| Size class | Published table range | Example window sizes in the source |
|---|---|---|
| Small | Up to 640 px | 480 × 854, 540 × 960 |
| Medium | 641–1007 px | 960 × 540 |
| Large | 1008 px and up | 1024 × 640, 1366 × 768, 1920 × 1080 |

There is a boundary-wording discrepancy in the source: its introductory bullet says Small is “smaller
than 640px”, while its table says “up to 640px”. This reference preserves the table and records the
conflict rather than silently choosing a different boundary. A-008 must define unambiguous Nalar
breakpoints; the [list/details pattern](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/list-details)
separately recommends stacked panes at 320–640 epx and side-by-side panes at 641 epx or wider.

For XAML, sizes, margins, and positions should use multiples of **4 epx**; text is exempt. The stated
reason is whole-pixel alignment at XAML scaling plateaus from 100% through 400%. The
[alignment/margin/padding guidance](https://learn.microsoft.com/en-us/windows/apps/develop/ui/alignment-margin-padding)
also recommends 12 epx gutters below 640 px and 24 epx gutters at larger widths, fluid layout for most
elements, and measurements only on key elements. These are native XAML recommendations, not proof of
Nalar's DPI conversion or a final spacing scale.

### 1.2 Spacing and responsive composition

The [content layout guidance](https://learn.microsoft.com/en-us/windows/apps/design/basics/content-basics)
uses proximity and consistent gutters to express grouping. Examples include 8 epx between buttons or a
control and its header, 12 epx between a control and label or between content areas, and 16 epx between
a surface edge and text. They are examples for those compositions, not universal control metrics;
A-004 owns detailed control behaviour and sizes.

The [responsive-design techniques](https://learn.microsoft.com/en-us/windows/apps/design/layout/responsive-design)
are distinct:

| Technique | Source meaning | Dense-data consequence to evaluate later |
|---|---|---|
| Reposition | Move elements as window space changes | Preserve reading and keyboard order when panes move |
| Resize | Adjust margins and element sizes | Do not shrink text or targets until they become unusable |
| Reflow | Change flow, columns, containers, or item arrangement | Keep every essential field reachable after reflow |
| Show/hide | Reveal secondary content or metadata when space allows | Provide another route to hidden information and commands |
| Re-architect | Collapse or fork structures, such as list/details | Preserve selection, context, and navigation history |
| Adaptive layout | Replace one layout with another at breakpoints | Test both layouts rather than assuming a fluid resize covers them |

The last column identifies Nalar verification questions, not additional Microsoft rules. In particular,
“show/hide” is not permission to make an essential statistical operation unreachable.

### 1.3 Shell silhouettes, title bar, and snapping

The [app-silhouette guidance](https://learn.microsoft.com/en-us/windows/apps/design/basics/app-silhouette)
describes top-navigation, menu-bar, left-navigation, and tab-view arrangements. Its 56 epx content
margins in media/navigation examples and 12 epx margins in editor examples are explicitly examples;
they are not a mandatory Nalar shell grid. Current [WinUI LOB guidance](https://learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/design-for-lob)
also distinguishes `NavigationView` for stable app sections, `TabView` for multiple open records or
documents, and `MenuBar` for a broad command hierarchy. Those control names do not select a Rust UI
framework or prove equivalent controls exist.

The [title-bar design reference](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design)
publishes the following native design values and behaviours:

| Topic | Published guidance |
|---|---|
| Standard bar | 32 px high; blend with the window where possible; distinguish active/inactive and adapt to theme/contrast changes |
| Window icon | 16 × 16 px, vertically centred, normally 16 px from the leading edge; 16 px from a back button when present |
| Title | Caption style, Segoe UI Variable if available or Segoe UI; normally 16 px from icon/back button; may truncate while icon and caption buttons remain visible |
| Empty bar space | Draggable; non-interactive right-click/press-and-hold opens the system menu; double-click/tap toggles maximize/restore |
| Search or person picture | Increase bar height to 48 px for the documented patterns; search must respond to window size |
| Text scaling | Title-bar text must respond and the bar may need to grow |

These values come from a design page last updated in 2024. The newer
[title-bar customization documentation](https://learn.microsoft.com/en-us/windows/apps/develop/title-bar)
introduces a `TitleBar` control in Windows App SDK 1.7 and distinguishes simple colour customization
from fully extended client content. A-004 must check current control behaviour in WinUI 3 Gallery;
A-013/A-033 must prove Nalar's own drag regions, caption behaviour, scaling, and DPI rather than copy
32/48 px uncritically.

For desktop snapping, Microsoft says a custom title bar can prevent Snap Layouts. A Win32 implementation
must answer `WM_NCHITTEST` with `HTMAXBUTTON` for its maximize/restore button, or use Windows App SDK
windowing so the platform draws the caption buttons. The
[Snap Layouts guidance](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu)
says minimum width should be **at most 500 epx** for common screen sizes and recommends **330 epx or
less** for broader compatibility. These are integration targets to test, not measured Nalar behaviour.

## 2. Segoe UI Variable and typography

### 2.1 Font axes and runtime behaviour

The native [Windows typography guidance](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography)
identifies Segoe UI Variable as the Windows system font for supported languages. It has:

- an incremental `wght` axis from Thin 100 through Bold 700; and
- an automatic, default-on `opsz` optical-size axis covering 8–36 pt, intended to prioritise legibility
  at small sizes and outline character at display sizes.

The published named weight rows are Light 300, Semilight 350, Regular 400, Semibold 600, and Bold 700.
Common XAML controls select Segoe UI Variable by default for supported languages, and optical sizing
follows the requested font size when a variable font with an optical axis is used. HTML also performs
optical scaling automatically but requires the family in CSS. None of those statements proves that a
Rust text shaper exposes both axes, selects the same font, or produces identical outlines.

### 2.2 Native Windows type ramp

The following is the **native Windows ramp**, not the Fluent React/web ramp in A-002. Size/line values
are published in effective pixels. Optical labels such as “Text” and “Display” are preserved instead of
being flattened into guessed numeric weights.

| Native style | Published weight/optical label | Size / line height |
|---|---|---|
| Caption | Small | 12 / 16 epx |
| Body | Text | 14 / 20 epx |
| Body Strong | Text semibold | 14 / 20 epx |
| Body Large | Text | 18 / 24 epx |
| Body Large Strong | Text semibold | 18 / 24 epx |
| Subtitle | Display semibold | 20 / 28 epx |
| Title | Display semibold | 28 / 36 epx |
| Title Large | Display semibold | 40 / 52 epx |
| Display | Display semibold | 68 / 92 epx |

The styles are available as XAML static resources under XAML type-ramp conventions. Bold and Italic are
not part of this ramp; the guidance says to use Semibold for emphasis and excludes Italic because it can
reduce readability, including for people with dyslexia. Resource availability in XAML is not a Nalar
token mapping.

### 2.3 Usage rules and an internal source conflict

The guidance recommends Regular for most text, Semibold for titles, left alignment by default, centre
alignment only in rare cases such as text below icons, and sentence case for UI text including titles.
Its summary table gives minimum values of **14 px Semibold** and **12 px Regular**, warning that smaller
sizes/weights can be illegible in some languages. It also suggests 50–60 characters per line for reading
passages; that is not a rule for numeric cells or dense labels.

The truncation advice is not internally consistent and must not be collapsed into one universal rule:

- the summary table recommends ellipses in most cases and clipping only rarely;
- the later clipping section recommends clipping and wrapping when multiple lines are enabled, says not
  to use ellipses merely to avoid clutter, but calls for ellipses when containers are not well defined
  or a link exposes more text.

A-004/A-008 must choose behaviour per component and test long Indonesian/English strings, localization,
and text scaling. This reference does not declare a winner between those source statements.

### 2.4 Language fallback, Selawik, and redistribution

Segoe UI Variable is specified for English, European languages, Greek, and Russian. For other languages,
Microsoft recommends its `LanguageFont` mapping APIs and publishes family guidance—for example Nirmala
UI for South Asian scripts, Leelawadee UI for several Southeast Asian scripts, and Segoe UI for Arabic,
Armenian, Georgian, and Hebrew. Indonesian/English coverage, complex-script shaping, bidirectional text,
fallback, and actual glyph metrics still require A-011/A-032 runtime evidence.

The same typography page describes **Selawik** as an open-source font metrically compatible with
**Segoe UI**, intended for apps on other platforms that do not want to bundle Segoe UI. That statement
does not establish metric compatibility with Segoe UI Variable, variable-axis support, tabular figures,
or selection as Nalar's font. A-011 must inspect Selawik's actual licence and font tables before use.

The official [Font redistribution FAQ](https://learn.microsoft.com/en-us/typography/fonts/font-faq)
states that applications on a Windows computer can use installed system fonts to render content, but
Windows fonts generally may not be copied, redistributed, converted, or modified. Document-embedding
permission applies to documents, not to embedding fonts in apps, games, or devices. Most importantly for
this study, it says Segoe UI can be licensed from Monotype, while **Segoe UI Variable is not available
for licensing or use outside Microsoft products or on non-Windows platforms**. Therefore:

1. do not copy Segoe UI Variable or Segoe Fluent Icons font files into Nalar or convert them to web or
   bitmap fonts;
2. treat runtime use of an installed Windows font and any cross-platform fallback as separate A-011
   design/licence questions; and
3. do not infer tabular-number support from a family name or from the type ramp. Numeric output and
   dense grids need explicit font-table and rendering tests in A-011/A-015/A-023.

## 3. Mica, Acrylic, and fallback behaviour

### 3.1 Intended roles

| Material | Official intended role | Important constraints |
|---|---|---|
| [Mica](https://learn.microsoft.com/en-us/windows/apps/design/style/mica) | Opaque, dynamic backdrop for long-lived windows; base layer that incorporates theme/wallpaper and helps show window focus | Samples wallpaper once for performance; normally visible in title bar; use layered content surfaces above it |
| Mica Alt | Stronger desktop-background tint for deeper hierarchy, especially tabbed title bars and distinct commanding layers | Documented for Windows App SDK 1.1+ on Windows 11 version 22000+; adds a commanding layer rather than replacing content legibility |
| [Background Acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic) | Translucent texture revealing desktop/other windows; primarily transient light-dismiss UI such as menus, flyouts, and non-modal popups | Do not use on large app backgrounds or stack adjacent/multiple acrylic panes; avoid accent text and hyperlinks over it |
| In-app Acrylic | Depth within the app for supporting UI that overlaps content, including some compact/minimal navigation panes | Opaque backgrounds are recommended for ordinary vertical panes; avoid seams and unnecessary visual noise |

Mica guidance says not to apply backdrop material more than once and not to apply it directly to a UI
element: intervening layers must be transparent for the backdrop to show. Standard Mica layering uses a
low-opacity `LayerFillColorDefaultBrush` content layer; Mica Alt additionally documents a commanding
layer with `LayerOnMicaBaseAltFillColorDefaultBrush`. These are WinUI resource names, not Nalar tokens.

Current [LOB productivity guidance](https://learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/design-for-lob)
is especially relevant to Nalar: place readable content on appropriate layered surfaces, use Acrylic for
transient separation, and **avoid dense, persistent data directly on a highly translucent surface**.

### 3.2 Fallbacks and implementation boundary

In High Contrast, users see their chosen background instead of Mica. Mica also documents solid fallback
colours (`SolidBackgroundFillColorBase` and `SolidBackgroundFillColorBaseAlt`) when transparency is off,
Battery Saver is active, hardware is low-end, a desktop window is inactive, or the Windows version is
below 22000. Acrylic also becomes solid in High Contrast, with transparency off, Battery Saver, or
low-end hardware; background Acrylic additionally becomes solid when the window deactivates and on Xbox
or in tablet mode. Acrylic rendering is GPU-intensive and can increase power use.

These fallback lists describe the platform materials; they do not prove that a custom Nalar material
will inherit them. A-011 must implement and test an explicit readable solid fallback, theme changes,
inactive windows, reduced transparency, Battery Saver where testable, and power/performance behaviour.

The [Win32 Mica guide](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-mica-win32)
requires Windows App SDK and demonstrates WinRT initialization, a `DispatcherQueue`, `Compositor`,
window target/root, and `MicaController`. Its sample is C++/WinRT. This is evidence of the native
integration path, **not** evidence that Nalar can call it from Rust, that it works with the selected
renderer, or that a `wgpu` swap chain automatically receives Mica. A-009 must establish framework
feasibility and A-011 owns the optional material/fallback behaviour; any reusable Win32 service remains
P-031. Real Windows artifacts are still required.

## 4. Geometry and iconography

### 4.1 Corner radius

The native [geometry guidance](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry)
publishes three rounding levels:

| Published radius | Use |
|---|---|
| 8 px | Top-level containers such as app windows, flyouts, and dialogs; transient/overlay elements including `ContentDialog`, `Flyout`, `MenuFlyout`, and `TeachingTip` |
| 4 px | Standard in-page controls such as Button, CheckBox, ComboBox, TextBox, and ListView; bars including ProgressBar, ScrollBar, and Slider |
| 0 px | Touching straight edges, connected flyout edges, and snapped/maximized window corners |

`ToolTip` is an explicit transient-surface exception using 4 px because of its small size. XAML exposes
`ControlCornerRadius` = 4 px and `OverlayCornerRadius` = 8 px as global resources. Those resource names
and values must not be relabelled as already-selected Nalar tokens.

For Win32, the [rounded-corners guide](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-rounded-corners)
says many windows are rounded automatically, but frame customization can prevent it.
`DwmSetWindowAttribute` with `DWMWA_WINDOW_CORNER_PREFERENCE` accepts `DWMWCP_DEFAULT`,
`DWMWCP_DONOTROUND`, `DWMWCP_ROUND`, or `DWMWCP_ROUNDSMALL`; the opt-in is a **hint**, not a guarantee.
Maximized, snapped, VM, Azure Virtual Desktop, and Windows Defender Application Guard windows are not
rounded by design, and per-pixel alpha layering or window regions can make rounding impossible. Actual
DWM/window-frame evidence remains with the existing framework/shell work; P-031 owns reusable DWM
services.

### 4.2 System icons and application icons

[Windows iconography](https://learn.microsoft.com/en-us/windows/apps/design/iconography/) distinguishes
application, system, and file-type icons. Segoe Fluent Icons are the Windows 11 system-icon font for
commands, navigation, and status. Their published characteristics are:

- monoline glyphs made from a single **1 epx** stroke;
- minimal detail, simple geometric/harmonious forms, and modern/evolved metaphors;
- a square-em footprint, so a 16 epx font size corresponds to a 16 × 16 epx icon area;
- base icons occupying the footprint and modifiers placed in a bottom quadrant; and
- layering for states such as active/selected, with cultural connotations validated in context.

[Application-icon guidance](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icons)
is a different problem: app icons represent the product in Start, taskbar, title bar, search, settings,
and other shell surfaces. It asks for simple, universal, recognisable metaphors rather than assuming the
monoline system-icon style is appropriate for the app icon.

No font licence, glyph coverage, SVG equivalence, or rendering fidelity follows from these design pages.
A-044 must select and license Nalar's own icon family, record any vendor subset and notices, prove the
render pipeline and `IconId` coverage, and create the application identity. This A-003 study does not
choose or vendor Segoe Fluent Icons.

## 5. Commanding and navigation

### 5.1 One logical command across input surfaces

The [commanding design guidance](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/commanding)
describes sharing and managing commands across control types, devices, and input types. Commands can be
invoked by clicking, menu selection, keyboard accelerators, gestures, speech, or automation tools.
Microsoft recommends exposing commands through as many appropriate surfaces as possible and using
input-specific accelerators for critical commands.

| Surface/input | Published pattern |
|---|---|
| Canvas | Frequent core commands can sit near the objects they affect; avoid crowding the canvas |
| Command bar/menu bar | Organise frequent commands; use a menu bar when functionality is too complex for a command bar |
| Context menu or `CommandBarFlyout` | Include **all relevant contextual commands**, because these surfaces support all input types |
| Pointer accelerator | Hover buttons may supplement, but must not be the only route to a command |
| Keyboard accelerator | Provide shortcuts/access keys for critical commands |
| Touch accelerator | Swipe or pull-to-refresh may supplement input-agnostic commands |

WinUI implements shared commands through `ICommand`, `XamlUICommand`, and `StandardUICommand`, including
labels, icons, descriptions, and keyboard shortcuts. Those APIs are evidence for the conceptual model,
not libraries available to Nalar. A-038 still needs its own typed registry so menu, command bar, context
menu, palette, and shortcuts share identity, enablement, handlers, and accessible names.

The [commanding basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics)
add that direct manipulation is preferred where possible, with command affordances retained for input
and accessibility needs. Feedback should be integrated without unnecessary interruption. Confirmation
is recommended for irreversible actions with major consequences; reversible actions generally need a
simple Undo instead. Excess confirmation dialogs are explicitly discouraged.

### 5.2 Structure, controls, and back behaviour

[Navigation basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/navigation-basics)
emphasise consistency, simplicity, and clarity:

| Structure/control | Published recommendation |
|---|---|
| Flat/lateral | Peers can be viewed in any order, have no obvious parent/child relationship, and fewer than 8 pages are in the group |
| Hierarchical | Use for a required traversal order, clear parent/child relationships, or more than 7 pages; deeper trees add navigation overhead |
| Combined | Flat top-level destinations can coexist with hierarchical subtrees; peer links should remain within the current subtree |
| Breadcrumb | Provide one beyond two navigation levels so users can understand and leave the hierarchy |
| Top/left navigation | Top shows peer links and saves vertical space; left suits top-level pages, many items (the page says more than 5), and less frequent switching |
| Tabs | Support dynamically opened, closed, and rearranged pages/documents, potentially many at once |
| List/details | Suit frequent switching between child items and operations on individual items or groups |

Avoid “pogo-sticking”, where related content requires going up a level and then down again. For custom
back stacks, crossing peer groups normally adds history; transient UI is dismissed rather than added as
a page; and enumerating items in list/details should return to the page preceding that enumeration.
Same-peer history with an on-screen navigation element is deliberately context-dependent. A-013/A-038
must specify Nalar's actual history model and test it with keyboard and assistive technology.

## 6. Dense-data patterns

### 6.1 Density without a universal compact mode

Current [WinUI LOB productivity guidance](https://learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/design-for-lob)
says WinUI has **no general-purpose compact mode appropriate for every control and workflow**. Start
with default control sizes; when more information is needed, first improve grouping, filtering,
progressive disclosure, and window adaptation. Any workflow-specific spacing adjustment must preserve
readable text, keyboard focus visuals, pointer targets, and touch targets, and must be tested with the
actual controls and input methods rather than applied as an app-wide density override.

At narrower widths, the same guidance suggests moving details below/behind the list, changing the
navigation display mode, collapsing secondary metadata while retaining essential status, and moving
less-frequent commands into overflow. Nalar must additionally prove that no essential data, command, or
accessible name disappears. Two densities in A-011 therefore remain a product requirement to design and
test, not a mode inherited from WinUI.

### 6.2 Tabular control availability on the access date

The current [Display tabular data in a WinUI app](https://learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/display-tabular-data)
page states that stable Windows App SDK releases do **not** include a first-party WinUI 3 data grid. Its
decision table is:

| Requirement | Documented WinUI starting point |
|---|---|
| List/card layout with custom item content | `ListView` or `ItemsView` |
| Simple read-only table with a small, known set of columns | `ListView` or `ItemsView` with a columnar `DataTemplate` |
| Sorting, filtering, grouping, resizing, frozen columns, or cell editing in a prototype | Evaluate the experimental `TableView` |
| Production resizing, grouping, frozen columns, complex sorting, or spreadsheet-style editing | Evaluate a supported third-party grid against requirements |

`ListView` and `ItemsView` are not drop-in `DataGrid` replacements. Experimental `TableView` APIs can
change or be removed and are not supported for production. The page also says not to use the older UWP
Community Toolkit `DataGrid` in a new WinUI 3 app. This is a date-sensitive WinUI control-availability
statement, not a recommendation to adopt WinUI or any third-party Rust dependency; A-009/A-015 must
reverify it when choosing an implementation.

### 6.3 Simple columns, sorting, and selection

For a simple table-like `ListView`/`ItemsView`, Microsoft warns that each item template is measured
independently, so `Auto` and proportional `*` columns can produce different widths in different rows.
Its procedure is to place a header above the collection, use the same explicit widths in header and item
templates, add trimming and tooltips for overflowing values, and test different text scales and window
widths. User-resizable or dynamically sized columns call for a purpose-built grid rather than
recreating those behaviours manually.

Headers do not automatically become sortable columns. Sorting belongs in the data layer or view model,
followed by an update to the bound collection/view, and the selected record should be preserved when the
order changes. Selection chooses a record and is separate from a destructive command; every interactive
element needs an accessible name and keyboard behaviour.

The [list/details pattern](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/list-details)
provides the responsive companion pattern: only one pane is visible in stacked mode, while side-by-side
mode keeps a selection visual in the list and updates details when selection changes.

### 6.4 What this study does not specify

No official source reviewed here supplies a complete Windows statistical worksheet specification,
final Nalar row heights, column-width algorithm, frozen-column behaviour, or a million-row rendering
proof. In particular, `ListView`/`ItemsRepeater` guidance must not be presented as a finished Nalar
Data Studio grid.

The following remain explicit later-task requirements rather than sourced facts:

- A-004: detailed control metrics, states, templates, and current WinUI 3 Gallery behaviour.
- A-008: unified type/spacing/colour tokens, unambiguous breakpoints, and the rationale for two
  densities.
- A-009: framework/control capability and licence gates on real Windows x64/ARM64 prototypes.
- A-011: semantic surfaces, readable solid fallbacks, text scaling, and actual control targets.
- A-015: virtualization, windowed paging, header/frozen columns, selection, and grid interaction.
- A-032/A-035: keyboard/UIA exposure, contrast themes, text scaling, and no clipped content.
- A-034: large-grid and chart performance, memory, startup, and software-renderer measurements.

Loading, populated, empty, filtered-empty, and error presentations should be designed as Nalar states,
but their presence here is a product consequence, not a claim that the cited tabular page specifies a
complete state machine.

## 7. High Contrast and accessibility

### 7.1 Keep the contrast claims separate

Current Microsoft pages use **contrast themes** for the feature often called High Contrast. Three
different statements must not be merged:

| Source statement | Meaning and limit |
|---|---|
| [Accessible text requirements](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements): visible text minimum **4.5:1** against its background | Default text design must already have sufficient contrast; exceptions include logos, incidental text such as inactive UI, and non-informational decorative text. The page links WCAG 2.0 G18 and calls for measurement |
| [Contrast themes](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes): constrained palette **typically at or above 7:1** | A description of the system contrast-theme palette, not a universal threshold for every custom Nalar colour pair and not a substitute for testing user-customised colours |
| Fluent 2 web guidance in A-002 | A separate web evidence source; its large-text and component rules must not be silently imported as native Windows values |

The current accessible-text page does not provide a basis here for copying A-002's large-text threshold
into a native Windows rule. A-008 must define Nalar's text and non-text criteria with explicit sources;
A-011/A-032 must measure actual foreground/background/state pairs, including material and custom-drawn
content. A numeric ratio alone also does not establish readability for every colour-vision deficiency.

### 7.2 Semantic colour pairs

Contrast themes provide four built-in choices—**Aquatic, Desert, Dusk, and Night sky**—and users can
edit individual colours. Test the running app in all four rather than assuming one dark theme covers
them. Recommended WinUI pairings include:

| Role | WinUI `SystemColor` foreground/background pair | Use restriction |
|---|---|---|
| Page/body text | `SystemColorWindowTextColor` on `SystemColorWindowColor` | Pages, panes, popups, windows, headings, lists, and non-interactive UI |
| Hyperlink | `SystemColorHotlightColor` on `SystemColorWindowColor` | Hyperlinks only, not general accent or status text |
| Disabled | `SystemColorGrayTextColor` on `SystemColorWindowColor` | Disabled content only; not secondary body or hint text |
| Selected/interacted | `SystemColorHighlightTextColor` on `SystemColorHighlightColor` | Selected, hover, pressed, or in-progress foreground/background |
| Button/interactive | `SystemColorButtonTextColor` on `SystemColorButtonFaceColor` | Buttons and interactive UI; preserve the pair in every state |

Do not hard-code High Contrast colours or mix incompatible pairs. WinUI uses `ThemeDictionaries` with
`Default`, optional `Light`, and `HighContrast` resources; a two-stage `{ThemeResource}` lookup allows
runtime substitution. `HighContrastAdjustment` should be set to `None` **only when** correct
system-aware brushes are already defined. These are XAML mechanisms, not directives to copy XAML into
Rust.

For custom Win32 rendering, the [high-contrast parameter reference](https://learn.microsoft.com/en-us/windows/win32/winauto/high-contrast-parameter)
says to query `SystemParametersInfo` with `SPI_GETHIGHCONTRAST` during initialization and
`WM_SYSCOLORCHANGE`, and to check `HCF_HIGHCONTRASTON`. It also describes
`SPI_GETDISABLEOVERLAPPEDCONTENT` for backgrounds, textures, alpha blending, and transparency that can
reduce contrast. Background images behind text should be omitted and multicolour images redrawn with
the selected foreground/background colours.

There is a Win32 documentation caveat: that parameter page mentions `COLOR_BTNTEXT`/`COLOR_BTNFACE`,
while the current [`GetSysColor` reference](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsyscolor)
marks `COLOR_BTNFACE` and several legacy caption/menu constants unsupported on Windows 10 or later. Its
current mapping table instead pairs `COLOR_BTNTEXT` with `COLOR_3DFACE`; `COLOR_BTNFACE` and
`COLOR_3DFACE` have the same numeric value, 15. Do not blindly copy every legacy constant name into
Nalar. The actual Windows 11 headers, runtime colours, and supported pairs remain unverified here;
they are implementation evidence for the existing framework, Windows-service, and accessibility owners,
not a conclusion of A-003. The current reference documents `COLOR_WINDOWTEXT`/`COLOR_WINDOW`, `COLOR_HOTLIGHT`/`COLOR_WINDOW`,
`COLOR_GRAYTEXT`/`COLOR_WINDOW`, `COLOR_HIGHLIGHTTEXT`/`COLOR_HIGHLIGHT`, and
`COLOR_BTNTEXT`/`COLOR_3DFACE` for window, hyperlink, disabled, highlight, and button roles respectively.

### 7.3 Rows, custom drawing, and verification

The contrast-theme guide warns that explicit `TextBlock.Foreground` values inside a `ListView`
`DataTemplate` can break inheritance from `ListViewItem`; nested text then fails to invert during hover,
press, or selection. It recommends conditional styles that omit the explicit foreground setter in
High Contrast. For Nalar's custom-drawn rows, the equivalent risk is a hard-coded cell foreground that
remains unreadable on the selected/highlight background. Every rest/hover/pressed/selected/disabled/
focus combination needs testing, not just the default row.

A contrast-theme-only border may be needed to preserve boundaries between same-colour regions; the guide
recommends 2 px for transient surfaces such as flyouts and dialogs. That is not a universal 2 px Nalar
border token.

Finally, visual layout is not programmatic accessibility. Custom cells, charts, icon-only commands, and
canvas content need meaningful names, roles, relationships, logical keyboard order, visible focus, and
announcements where appropriate. The [accessibility-testing guidance](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing)
recommends combining automation with manual assistive-technology testing and identifies Accessibility
Insights Live Inspect/FastPass, Inspect, UI Accessibility Checker, and UI Automation Verify. No such
tool was run for this study. A-032/A-035 must produce the actual Narrator/UIA/keyboard/text-scaling and
four-theme evidence.

## 8. Consequences and open decisions for Nalar

Owner names below point to existing LEDGER scope; they are not new acceptance criteria or a
reassignment. A-011 owns `app-designsystem` tokens/components/material fallbacks, A-032 owns
accessibility/localisation verification, and P-031 owns reusable Windows API/DWM services. This study
does not move those boundaries or implement any of them.

| Area | Established reference input | Evidence still required and owner |
|---|---|---|
| Layout | Window-based native breakpoints, 4 epx XAML grid, responsive techniques, list/details ranges | Unambiguous Nalar units/breakpoints in A-008; real resize, snap, mixed-DPI and text-scale tests in A-013/A-033 |
| Typography | Native Segoe UI Variable ramp and language guidance | Runtime family/axes/fallback/shaping/tabular figures and licence review in A-011; output verification in A-023/A-032 |
| Materials | Distinct Mica/Mica Alt/background/in-app Acrylic roles and platform fallbacks | Rust/Win32/compositor/renderer feasibility and solid fallback in A-009/A-011; reusable Win32 integration in P-031; performance/power remains unmeasured |
| Geometry/title bar | Native radius values, DWM constraints, title-bar metrics and snap hit-testing | Actual window frame, rounding, drag/caption/input and scaling behaviour in A-009/A-013/A-033; reusable DWM services in P-031 |
| Icons | Monoline system-icon principles and separate app-icon role | Licensed Nalar family, glyph coverage, render pipeline and app identity in A-044 |
| Commanding/navigation | Shared logical commands, input-agnostic context access, flat/hierarchical structures and back rules | Typed registry, consistent enablement/history, keyboard and UIA behaviour in A-013/A-038/A-032 |
| Dense data | No universal compact mode; simple-column and list/details patterns; date-sensitive WinUI grid limits | Framework choice in A-009, tokens in A-008, control metrics in A-004, grid behaviour in A-015, performance in A-034 |
| Contrast/accessibility | Default text criterion, system-pair semantics, four runtime contrast themes and Win32 system-colour queries | Measured Nalar pairs and real Narrator/UIA/keyboard/theme evidence in A-011/A-032/A-035 |
| Motion/framework | No native motion catalogue or Rust framework selected by this study | A-045 owns motion; A-009 alone selects the framework through G1–G12 and artifact/purity gates |

This reference therefore narrows later design questions without prematurely deciding them. It does not
create `docs/design/design-language.md`, select a UI framework, vendor a font/icon set, or mark any
implementation task complete.

## 9. Source register

All canonical and pinned URLs below were accessed on **2026-12-24**. “Pinned source” links are exact
commit URLs. W29 is intentionally marked as a living page because no public source pin was located.

| ID | Subject | Canonical Microsoft Learn URL | Pinned source | Accessed |
|---|---|---|---|---|
| W01 | Design-guideline index | [learn.microsoft.com/en-us/windows/apps/design/guidelines-overview](https://learn.microsoft.com/en-us/windows/apps/design/guidelines-overview) | [guidelines-overview.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/guidelines-overview.md) | 2026-12-24 |
| W02 | Native typography and type ramp | [learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/typography) | [typography.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/signature-experiences/typography.md) | 2026-12-24 |
| W03 | Effective pixels and breakpoints | [learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design](https://learn.microsoft.com/en-us/windows/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design) | [screen-sizes-and-breakpoints-for-responsive-design.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/layout/screen-sizes-and-breakpoints-for-responsive-design.md) | 2026-12-24 |
| W04 | Responsive techniques | [learn.microsoft.com/en-us/windows/apps/design/layout/responsive-design](https://learn.microsoft.com/en-us/windows/apps/design/layout/responsive-design) | [responsive-design.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/layout/responsive-design.md) | 2026-12-24 |
| W05 | Alignment, margin, padding, gutters | [learn.microsoft.com/en-us/windows/apps/develop/ui/alignment-margin-padding](https://learn.microsoft.com/en-us/windows/apps/develop/ui/alignment-margin-padding) | [alignment-margin-padding.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/alignment-margin-padding.md) | 2026-12-24 |
| W06 | Content layout and spacing | [learn.microsoft.com/en-us/windows/apps/design/basics/content-basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/content-basics) | [content-basics.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/basics/content-basics.md) | 2026-12-24 |
| W07 | App silhouettes | [learn.microsoft.com/en-us/windows/apps/design/basics/app-silhouette](https://learn.microsoft.com/en-us/windows/apps/design/basics/app-silhouette) | [app-silhouette.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/basics/app-silhouette.md) | 2026-12-24 |
| W08 | List/details pattern | [learn.microsoft.com/en-us/windows/apps/develop/ui/controls/list-details](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/list-details) | [list-details.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/list-details.md) | 2026-12-24 |
| W09 | Mica and Mica Alt | [learn.microsoft.com/en-us/windows/apps/design/style/mica](https://learn.microsoft.com/en-us/windows/apps/design/style/mica) | [mica.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/style/mica.md) | 2026-12-24 |
| W10 | Background and in-app Acrylic | [learn.microsoft.com/en-us/windows/apps/design/style/acrylic](https://learn.microsoft.com/en-us/windows/apps/design/style/acrylic) | [acrylic.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/style/acrylic.md) | 2026-12-24 |
| W11 | Geometry and corner radii | [learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry](https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/geometry) | [geometry.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/signature-experiences/geometry.md) | 2026-12-24 |
| W12 | System iconography | [learn.microsoft.com/en-us/windows/apps/design/iconography/](https://learn.microsoft.com/en-us/windows/apps/design/iconography/) | [index.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/iconography/index.md) | 2026-12-24 |
| W13 | Application icons | [learn.microsoft.com/en-us/windows/apps/design/iconography/app-icons](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icons) | [app-icons.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/iconography/app-icons.md) | 2026-12-24 |
| W14 | Title-bar design | [learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design](https://learn.microsoft.com/en-us/windows/apps/design/basics/titlebar-design) | [titlebar-design.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/basics/titlebar-design.md) | 2026-12-24 |
| W15 | Title-bar customization | [learn.microsoft.com/en-us/windows/apps/develop/title-bar](https://learn.microsoft.com/en-us/windows/apps/develop/title-bar) | [title-bar.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/title-bar.md) | 2026-12-24 |
| W16 | Snap Layouts | [learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-snap-layout-menu) | [apply-snap-layout-menu.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/desktop/modernize/ui/apply-snap-layout-menu.md) | 2026-12-24 |
| W17 | Win32 rounded corners | [learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-rounded-corners](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-rounded-corners) | [apply-rounded-corners.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/desktop/modernize/ui/apply-rounded-corners.md) | 2026-12-24 |
| W18 | Win32 Mica integration | [learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-mica-win32](https://learn.microsoft.com/en-us/windows/apps/desktop/modernize/ui/apply-mica-win32) | [apply-mica-win32.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/desktop/modernize/ui/apply-mica-win32.md) | 2026-12-24 |
| W19 | Command surfaces and feedback | [learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/commanding-basics) | [commanding-basics.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/basics/commanding-basics.md) | 2026-12-24 |
| W20 | Shared commands and input | [learn.microsoft.com/en-us/windows/apps/develop/ui/controls/commanding](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/commanding) | [commanding.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/commanding.md) | 2026-12-24 |
| W21 | Navigation structures and history | [learn.microsoft.com/en-us/windows/apps/design/basics/navigation-basics](https://learn.microsoft.com/en-us/windows/apps/design/basics/navigation-basics) | [navigation-basics.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/basics/navigation-basics.md) | 2026-12-24 |
| W22 | Dense LOB productivity design | [learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/design-for-lob](https://learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/design-for-lob) | [design-for-lob.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/get-started/line-of-business/design-for-lob.md) | 2026-12-24 |
| W23 | Tabular data and grid availability | [learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/display-tabular-data](https://learn.microsoft.com/en-us/windows/apps/get-started/line-of-business/display-tabular-data) | [display-tabular-data.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/get-started/line-of-business/display-tabular-data.md) | 2026-12-24 |
| W24 | Contrast themes and system pairs | [learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/high-contrast-themes) | [high-contrast-themes.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/accessibility/high-contrast-themes.md) | 2026-12-24 |
| W25 | Accessible text requirements | [learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessible-text-requirements) | [accessible-text-requirements.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/accessibility/accessible-text-requirements.md) | 2026-12-24 |
| W26 | Accessibility verification | [learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing) | [accessibility-testing.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/design/accessibility/accessibility-testing.md) | 2026-12-24 |
| W27 | Win32 High Contrast parameter | [learn.microsoft.com/en-us/windows/win32/winauto/high-contrast-parameter](https://learn.microsoft.com/en-us/windows/win32/winauto/high-contrast-parameter) | [high-contrast-parameter.md](https://github.com/MicrosoftDocs/win32/blob/dde92a9933ecb63b086044457760d580e9512c0b/desktop-src/WinAuto/high-contrast-parameter.md) | 2026-12-24 |
| W28 | Win32 `GetSysColor` | [learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsyscolor](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getsyscolor) | [nf-winuser-getsyscolor.md](https://github.com/MicrosoftDocs/sdk-api/blob/656e9656bfaef34dd29cd7ee9e1146aec17e924c/sdk-api-src/content/winuser/nf-winuser-getsyscolor.md) | 2026-12-24 |
| W29 | Font redistribution and Segoe UI Variable licensing | [learn.microsoft.com/en-us/typography/fonts/font-faq](https://learn.microsoft.com/en-us/typography/fonts/font-faq) | Living official page; no public source pin located | 2026-12-24 |
