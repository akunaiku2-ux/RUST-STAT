# WinUI 3 Gallery and Fluent UI control study

- Task: A-004
- Research date: 2026-12-24
- Status: sourced reference study, not a Nalar design decision
- Related work: A-002, A-003, A-008, A-009, A-011, A-015, A-032, A-035, A-044, and A-045

## 1. Scope and evidence rules

This study answers two narrower questions than “what does Fluent look like”: how documented controls
behave, and which sizes their own samples, resources, templates, or styles declare. It reads C#, XAML,
IDL, C++, TypeScript, CSS-in-JS, manifests, and Microsoft Learn for understanding only. No source code,
sample markup, image, font, or icon asset is copied into this repository. Resource names and short
numeric values are facts with attribution; behavioral descriptions are paraphrases.

The evidence classes below are deliberately not merged. A value in one class is not a default in another.

| ID | Evidence class | What it can support | What it cannot support |
|---|---|---|---|
| G | WinUI 3 Gallery sample and catalog | What this sample demonstrates; dimensions explicitly authored in that sample | A control default, a stable API contract, or a successful build/run |
| N | Native WinUI resource, template, IDL, C++, or API specification at the pinned commit | A value or declared behavior in that exact file and style | The winning value after resource merging, or behavior on every Windows App SDK version |
| X | Native `perf2026` resource pair | A static comparison with its ordinary counterpart | Template equivalence, rendering performance, or runtime equivalence |
| R | Fluent UI React v9 source at the pinned commit | A React prop default, hook behavior, CSS declaration, or token reference | A WinUI value, a Web Components value, or a measured browser result |
| W | Fluent UI Web Components 3.3.0 source at the same repository commit | A separate custom-element implementation and its own CSS | React v9 behavior or a shared cross-framework size ramp |
| L | Microsoft Learn guidance and API documentation | Recommended use and version-labelled documented behavior | Proof that every pinned source snapshot implements the same API |
| D | Derived value | Transparent arithmetic from identified source values | An explicit source setter or a measured rendered size |
| P | Proposed Nalar question or decision boundary | Work for a later owned task | Evidence, a selected token, or an implemented control |

XAML lengths below are reported as **XAML units** (normally effective pixels/DIPs in the owning
framework), while web lengths are **CSS px**. The similar unit names do not establish equal physical
size, DPI scaling, font metrics, hit targets, or accessibility. `Width`, `MinWidth`, `MaxWidth`,
`Height`, `MinHeight`, padding, margin, border thickness, glyph size, track size, and sample layout size
are different kinds of measurement. Padding order is left, top, right, bottom where four values are
shown. A minimum is not a fixed size, and a maximum is not a preferred size.

No Gallery or Fluent application was built or run for this study. Documentation alone is not rendering,
DPI, accessibility, runtime, performance, or framework evidence. In particular, source statements about
roles, focus, keyboard handling, or automation are inputs to A-032/A-035 testing, not test results.

### 1.1 Source snapshots, versions, attribution, and licences

All sources were accessed on **2026-12-24**. Commit dates are recorded to expose skew; they do not prove
that a package released on that date contains the commit.

| Class | Exact source pin | Version/context established from the pin |
|---|---|---|
| G | `microsoft/WinUI-Gallery` `4b8855ba14c7c971feefae91abd5d2c86dfd9b5e` (commit dated 2026-12-17) | `standalone.props` selects Windows App SDK `2.7.1-experimental`; Gallery app version `3.1.0.0`; SDK `2.7.1-experimental` |
| N/X | `microsoft/microsoft-ui-xaml` `866683d67164cca7e65686a2268402f10cc0c5f4` (commit dated 2026-12-24) | Native main-branch source, including preview `TableView` and separately named `perf2026` resources; this is not identified here as a stable SDK release |
| R/W | `microsoft/fluentui` `2a7b620d972da33efc97f8f19030cb7d6e41910b` (commit dated 2026-12-23) | React package examples include `@fluentui/react-components` 9.75.3, `@fluentui/react-button` 9.11.4, and `@fluentui/react-theme` 9.2.3; `@fluentui/web-components` is separately versioned 3.3.0 |
| L | `MicrosoftDocs/windows-dev-docs` `9faccce8e799865138ad3d9833c2e553cefeebbc` (commit dated 2026-12-21) | Sparse pinned source under `hub/apps/develop/ui/controls/`; selected live Learn pages were also fetched, as identified in the register |

Gallery, native WinUI, and Fluent UI root licence texts identify MIT. Fluent's root licence also refers
to separate terms for assets at <https://aka.ms/fluentui-assets-license>; no such assets are copied.
The documentation repository has CC-BY-4.0 documentation terms in `LICENSE` and a separate MIT
`LICENSE-CODE`. This document provides source attribution and paraphrases rather than reproducing
Microsoft's examples or artwork. Exact licence links are in section 10.

## 2. Documented native behavior

This matrix describes the pinned native/Learn evidence, not a proposal to reproduce every behavior.
“App-owned” means the application must supply data, validation, commands, or state rather than expecting
the control to invent it.

| Control family | Documented behavior | Important boundary | Evidence |
|---|---|---|---|
| Button, RepeatButton, ToggleButton, DropDownButton, SplitButton | Button invokes an immediate action; Learn documents Click on release by default and keyboard activation. RepeatButton repeats while held. ToggleButton retains a two-state toggle. DropDownButton opens choices; SplitButton separates an immediate action from additional choices. | Navigation should not be relabelled as an ordinary command. Click mode, command binding, and repeat timing are configuration, not universal defaults inferred from a sample. | L1; G2 |
| CheckBox, RadioButton, ToggleSwitch | Check boxes permit independent and multiple selections. Radio buttons represent mutually exclusive choices. Learn distinguishes a check box for possibly deferred status from a toggle switch for an immediately committed action. | Indeterminate CheckBox represents mixed subordinate states, not a third user choice such as “medium”. A toggle is not a command button. | L2, L3, L4 |
| TextBox / rich text input | Text input supports options such as read-only, multiline, and wrapping; the actual accepted content and validation remain app concerns. | A numeric input, search input, password input, and formatted-text input are not interchangeable merely because they share text metrics. | L5 |
| ComboBox | Presents a selectable list; pinned native resources include editable-text metrics as well as selection-item metrics. | Editable text does not transfer validation or free-form value semantics automatically. Do not infer them from `ComboBoxEditableTextPadding`. | N8; L8 |
| AutoSuggestBox | Displays app-supplied suggestions in response to input; the application owns suggestion generation and the action taken on selection. | It is not evidence of a particular search algorithm, ranking, debounce, or remote service. | L7; G2 |
| NumberBox | Clearing input produces `NaN`. With expression acceptance enabled, Learn documents evaluation on Enter or focus loss. Arrow keys/scroll use `SmallChange`; PageUp/PageDown use `LargeChange`; optional spin buttons step by `SmallChange`. | Pinned IDL defaults include `SmallChange=1`, `LargeChange=10`, hidden spin buttons, wrapping off, and expression acceptance off. Invalid-input policy is configurable; `NaN` is not numeric zero. | N11; L6 |
| SpinButton (React) versus NumberBox | React SpinButton is a separate web input implementation with its own small/medium sizing and button behavior. | Do not map NumberBox expression evaluation, `NaN`, or spin placement modes onto React SpinButton. | N11; R16 |
| ListView, GridView, ItemsView, ListBox | Native item controls support item collections and different selection/invocation models. Pinned `ItemsView.idl` exposes `ItemsSource`, `Layout`, selection, and item-invoked events; invocation is opt-in through `IsItemInvokedEnabled`. | A virtualized item list is not automatically a statistical data grid. `ListViewItem` metrics do not define `ItemsView`, table rows, or frozen columns. | N12, N29; L9, L10 |
| Flyout, MenuFlyout, ContentDialog | Flyouts and menus are transient/light-dismiss surfaces; ContentDialog is modal and returns a dialog result through its buttons. | A menu is not a modeless dialog, and a tooltip is not an interactive menu. Focus return, dismissal, and result handling require runtime testing. | L13, L14 |
| TabView | Supports document-like tabs, selection, add/close UI, and configurable tab width/reordering. Pinned IDL defaults include equal tab width, automatic close-button overlay, add button visible, drag disabled, and reorder enabled. | Gallery page heights and tab widths are sample layout choices. TabView is not a property-sheet or wizard specification by itself. | N16, N17; L12 |
| NavigationView | Supports top-level selection/invocation, back button, pane display modes, and adaptive thresholds. Pinned IDL defaults include `PaneDisplayMode=Auto`, pane open, settings visible, `CompactModeThresholdWidth=641`, and `ExpandedModeThresholdWidth=1008`. | Selection does not prove that navigation occurred; the app owns page and back-stack behavior. Thresholds are XAML units, not CSS media queries. | N24; L11 |
| ProgressBar, ProgressRing | Represent determinate or indeterminate progress according to value/state configuration. | Progress is not a Slider. Gallery widths do not define a default track length, and no throughput or animation performance is inferred. | L16; G2 |
| Slider | Maps pointer/keyboard input to a value within a range; steps and tick marks can constrain or explain values. Learn recommends matching orientation and range direction to context. | Do not use it as a progress indicator. A continuous range is inappropriate when only a few representative values are meaningful. | L17 |
| ToolTip | Learn describes supplemental information shown for hover, focus, or press-and-hold and hidden when that relationship ends. | It is not essential-only documentation, an error dialog, or an interactive surface. Placement and timing still require testing. | L18 |
| InfoBar | Native InfoBar presents informational, warning, error, or success status with optional action/close UI. | It is not interchangeable with React MessageBar: layout, reflow, politeness, and dimensions come from different implementations. | N18; L15; R12 |
| TableView | The sources variously describe virtualized rows, developer-defined columns, sorting/filtering/grouping, frozen leading columns, single selection, resizing, and editing. The exact contract is unresolved; see section 6. | No production grid, editing model, hierarchy depth, frozen-column algorithm, or million-row performance claim is selected here. | G2, G6; N26–N28; L19, L20 |

## 3. Documented React and Web Components behavior

React hooks and Web Components are separate implementations. The table records source behavior only;
it does not assert equivalent accessibility or identical event timing.

| Implementation | Source behavior | Boundary | Evidence |
|---|---|---|---|
| React inputs generally | Components expose controlled and uncontrolled patterns through value/default-value and change callbacks. | A hook pattern is not proof of form integration in Nalar or of a particular Rust state architecture. | R2, R7 |
| React Checkbox, RadioGroup, Switch | Checkbox supports checked/unchecked and `mixed`; RadioGroup coordinates a mutually exclusive set; Switch exposes its own checked state and label positioning. | React Radio has different size variants from Web Components Radio; `mixed` still needs product semantics and accessibility testing. | R4–R6 |
| React Combobox/Listbox | Source handles active descendant, outside click, Escape, option selection, multiselect, and optional freeform input; Listbox has its own popup/inline presentation. | Active-descendant source code is not an accessibility audit. Freeform text needs app-owned validation. | R7 |
| React Menu and Popover | Dismissal and positioning are configurable; menu items support ordinary, checkbox, and radio variants. | Configurable dismissal must not be flattened into one universal light-dismiss rule. | R10, R17 |
| React Dialog | Dialog is modal by default and source implements modal focus management; non-modal behavior is a separate configuration. | Source focus trapping is not a completed keyboard/screen-reader test. | R11 |
| React MessageBar | Defaults include `layout='auto'` and `intent='info'`; source computes politeness from intent unless overridden and can reflow between single-line and multiline layouts. | These behaviors do not make native InfoBar equivalent and do not prove announcement behavior. | R12 |
| React Table/DataGrid | Table has size variants; DataGrid selection is opt-in and resizing/sorting capabilities are optional source features. | React cell heights are not native TableView densities and do not specify a Nalar statistical grid. | R14 |
| Web Components | Custom elements use attributes/properties and their own base classes, styles, form associations, and events. Dialog source defaults to modal unless configured otherwise. | Version 3.3.0 must not be treated as “React v9 rendered as HTML”; see the separate metrics below. | W1–W11 |

## 4. Native size evidence

These are candidates from the **owning pinned dictionary/style**, not a resolved Nalar token sheet.
“Template literal” means the number is written on a template element rather than exposed as the named
resource in the same row. Values can be overridden by apps, themes, input mode, density, or resource
merge order.

| Control/area | Pinned native value and setter kind | Scope and caution | Evidence |
|---|---|---|---|
| Common content/radius | Content font size `14`; control corner radius `4`; overlay corner radius `8` | Resource values in their own dictionaries; not a complete type/radius ramp | N2, N3 |
| Button | Padding `11,5,11,6`; border `1` in Default, Light, and High Contrast control dictionaries; content font uses `ControlContentThemeFontSize` | `DefaultButtonStyle` declares no explicit minimum width/height in the inspected setters | N4 |
| CheckBox | Indicator `20×20`; fallback glyph font `12`; minimum `120×32`; padding `8,5,0,0` | `CheckBoxSize`, `CheckBoxGlyphSize`, `CheckBoxHeight`, and `CheckBoxMinWidth`; animated and fallback glyphs are not interchangeable measurements | N5 |
| RadioButton | Outer ellipse `20×20`; row grid height `32`; minimum width `120`; padding `8,6,0,0`; current control-dictionary glyph `12`, pointer-over `14`, pressed `10` | Template literals and theme resources; generic legacy template differs, see section 6 | N2, N6 |
| ToggleSwitch | Track/outer border `40×20`; knob container `20×20`; inner on/off knob `12×12`; minimum width `48` | Template literals plus `ToggleSwitchThemeMinWidth`; knob container is not the visible inner knob | N7 |
| ComboBox | Minimum `64×32`; popup minimum width `80`, touch `240`; padding `12,5,0,7`; item padding `11,5,11,7`, touch `11,11,11,13` | `ComboBoxThemeMinWidth`, `ComboBoxMinHeight`, popup and item resources; editable-text padding is separate | N8 |
| NumberBox | Minimum width `120`; inline spin-button minimum width `32`; popup spin buttons `36×36` | NumberBox resource/style and template; no universal total height derived | N9, N10 |
| ListViewItem | Default style minimum `88×40`; padding `16,0,12,0` | Another inspected style uses padding `12,0,12,0`; do not merge styles or transfer this to table rows | N12 |
| MenuFlyout | Item minimum height `32`; item padding `11,8,11,9`; narrow `11,4,11,5`; presenter border `1` normally and `2` in High Contrast | Input-mode/narrow state and theme dictionaries matter | N13 |
| FlyoutPresenter | Bounds `96×40` minimum to `456×758` maximum; content padding `16,15,16,17` | Bounds are theme resources used by FlyoutPresenter, not a required sample size | N2, N14 |
| ContentDialog | Bounds `320×184` minimum to `548×756` maximum; padding `24`; border `1` normally and `2` in High Contrast | Control dictionary values; generic legacy padding differs, see section 6 | N2, N15 |
| TabView | Item minimum height `32`, width `100–240`; header font `12`; close/scroll/add buttons `32×24` | TabView item resources; close glyph `16` is a different measurement | N16 |
| InfoBar | Minimum height `48`; title/message font `14`; icon font `16`; close button `38×38`; border `1` normally and `2` in High Contrast | Horizontal/vertical orientation adds different margins and padding | N18 |
| ProgressBar | Minimum height `3`; track height `1`; control radius `1.5`, track radius `0.5` | These do not imply a 3 px visible track in every state/template | N19 |
| ProgressRing | Style width/height `32×32`; minimum `16×16`; stroke thickness `4` | Explicit style setters plus stroke resource; Gallery's `60×60` is separate | N20 |
| Slider | Horizontal height/vertical width `32`; thumb `18×18`; inner thumb `12×12`; track `4` normally and `2` in High Contrast in the control dictionary | Generic legacy track value differs; thumb guidance is not permission to rescale it arbitrarily | N2, N21; L17 |
| ToolTip | Content font `12`; maximum width `320`; padding `9,6,9,8`; border `1` in inspected theme dictionaries | Maximum width is not a fixed popup width | N22 |
| NavigationView | Pane toggle `40×36`; top pane height `48`; left item minimum height `36`; icon-box width `40`; selection indicator `3×16`; open pane length `320`; compact pane length `48` | Lengths come from IDL defaults, other values from resources; adaptive display mode can change the realized pane | N23, N24 |
| CommandBar/AppBarButton | CommandBar dictionary minimum height `64`, compact height `48`; default AppBarButton style width `68` | Generic values and overflow style differ; `AppBarButtonOverflowStyle` sets width `NaN`, not `68` | N2, N25 |
| TableView density | Compact/Standard/Comfortable map to Small/Medium/Large row and group-header minimums `24/32/40`; font `14` at every density; cell padding vertical `2/6/10`, horizontal `12`; resize gripper width `8` | Preview resources only. Standard is the IDL default; custom templates and text can grow rows | N26–N28 |
| TableView columns | Default width `120`, minimum width `20`, maximum width infinity; `CanUserResize=true`, `CanUserSort=true`; table `CanUserResizeColumns=true`, `CanUserSortColumns=true`, `CanUserReorderColumns=false` | IDL defaults in a preview API whose spec has internal conflicts; not a stable grid contract | N26, N27 |

### 4.1 Static ordinary versus `perf2026` audit

A local parser compared exact filename pairs under `controls/dev`: ordinary
`*_themeresources.xaml` against `*_themeresources_perf2026.xaml`. At pin N/X it found **40 pairs**,
**330 distinct metric-like keys**, and **1,148 distinct `(key, theme, value)` tuples**. The key set used
names containing width, height, padding, margin, thickness, font size, corner radius, minimum, or
maximum. No key-level value difference was found by that parser.

This is a bounded static audit, not proof that all native resources match. It excludes unpaired files,
does not resolve `StaticResource`/`ThemeResource`, does not compare complete templates or C++ behavior,
and does not establish rendering or performance equivalence. The earlier incomplete scan is not used as
evidence. `perf2026` values therefore remain class X and are not silently substituted into section 4.

## 5. Fluent size evidence

### 5.1 React v9

| Control/area | Pinned React CSS/token evidence | Scope and caution | Evidence |
|---|---|---|---|
| Button defaults | `appearance='secondary'`, `shape='rounded'`, `size='medium'` unless context supplies size | Prop defaults, not dimensions | R2 |
| Button minimum widths | Small `64`; medium/large `96`; icon-only `24/32/40` | CSS `min-width`; icon-only is a distinct variant | R2 |
| Button vertical padding | Small/medium/large `3/5/8`; with-icon overrides `1/5/7` | No explicit root `min-height` or `height` was found in the inspected button styles | R2 |
| Button derived single-line height (D) | `24/32/40` for small/medium/large | Arithmetic only: line heights `16/20/22` + twice vertical padding `3/5/8` + two 1 px borders; see below | R2; A-002 |
| Input and Combobox | Field heights small/medium/large `24/32/40`; Combobox minimum width `250`; Listbox minimum width `160` | Explicit CSS heights/minimums for those slots; not native ComboBox defaults | R3, R7 |
| SpinButton | Heights small/medium `24/32` | Only two inspected size steps; not NumberBox | R16 |
| Checkbox | Indicator medium/large `16/20`; glyph font `12/16` | Indicator and glyph font size are separate | R4 |
| Radio | Indicator fixed `16`; glyph font `12` | Do not import Web Components' large `20` variant | R5 |
| Switch | Medium track `40×20`, thumb `18`; small track `32×16`, thumb `14` | Thumb is track height minus a 2 px source constant; hidden input/label extents differ | R6 |
| Slider | Small thumb/rail/root heights `16/2/24`; medium `20/4/32`; horizontal minimum width and vertical minimum height `120` | Slot-specific CSS variables and minimums, not one total control rectangle | R8 |
| ProgressBar | Thickness medium/large `2/4`; width `100%`; omitted value selects indeterminate styling | Percentage width depends on containing block | R9 |
| MenuItem/MenuPopover | MenuItem minimum height `32`, maximum width `290`; popover width `138–300`, padding `4` | Different slots and constraints | R10 |
| DialogSurface | Maximum width `600`; padding `24`; media-query breakpoints at width `480` and height `359` | Breakpoints are not a fixed dialog size of `480×359` | R11 |
| MessageBar | Minimum height `36`; body maximum width `520` | Auto layout can reflow; minimum is not fixed height | R12 |
| Tooltip | Maximum width `240`; padding `4px 11px 6px 11px` | Literal horizontal `11` differs from Web Components' tokenized `10` | R13 |
| Popover | Padding small/medium/large `12/16/20`; arrow heights `6/8/8` | Surface padding and arrow geometry are separate | R17 |
| React Table | Cell height mapping extra-small `24`, small `34`, medium `44`; default table size medium; flex cells use corresponding minimum heights | Header-cell minimum `32` is separate; these are not row-height guarantees for every layout | R14 |
| TableSelectionCell | `CELL_WIDTH=44`; table layout width `44`, flex layout min/max width `44` | Selection column width, not a general data-cell width | R14 |
| NavDrawer/Nav | Default drawer width `260`; indicator `4×20` | Navigation drawer metrics are not NavigationView pane lengths | R15 |

The Button derivation is explicitly **D**, not an explicit source height. For a single-line, text-only,
border-box root with no wrapping or additional constraints, the arithmetic is:

- small: `16 + 2×3 + 2×1 = 24` CSS px;
- medium: `20 + 2×5 + 2×1 = 32` CSS px;
- large: `22 + 2×8 + 2×1 = 40` CSS px.

The line heights come from A-002's resolved React typography reference. Icons, custom content, wrapping,
user styles, font fallback, zoom, and browser layout can change the result. No equivalent total height is
derived for native XAML controls from padding alone.

### 5.2 Web Components 3.3.0 — separate evidence class

| Control/area | Pinned Web Components value | Why it must remain separate | Evidence |
|---|---|---|---|
| Button | Explicit minimum heights `24/32/40`; minimum widths `64/96/96`; icon-only widths `24/32/40` | Unlike inspected React Button, these are explicit CSS minimum heights | W2 |
| Checkbox | Indicator `16/20`; checked indicator widths `12/16` | Similar numbers do not prove identical DOM, states, or glyph rendering | W3 |
| Radio | Medium/default `16`, large `20`; checked indicator width is `0.625×` the indicator size | React Radio inspected here has fixed `16` | W3 |
| Switch | Host/track `40×20`; visible indicator `14×14` | No React small `32×16` variant is inferred; host border/padding affect geometry | W4 |
| TextInput | Heights `24/32/40`; maximum width `400` | Attribute is `control-size`; this is not native TextBox or React Input evidence | W5 |
| Slider | Medium thumb/track `20/4`, small `16/2`; horizontal minimum `120×32`; vertical minimum width `32`, minimum height `120` | Broadly similar numbers still have different custom-element slots and behavior | W6 |
| ProgressBar | Host height `2`, large thickness `4`, width `100%` | Separate base element and determinate/indeterminate implementation | W10 |
| Dialog | Surface maximum width `600`; surface padding `0` | React DialogSurface instead declares padding `24`; body content must not be confused with surface padding | W7 |
| MessageBar | Minimum height `36`; width `100%` | Shared minimum does not establish React layout/politeness equivalence | W8 |
| Tooltip | Maximum width `240`; padding `4px <spacingHorizontalMNudge> 6px`, resolved in this study as horizontal `10` | React uses literal horizontal `11`; do not normalize the difference away | W9; A-002 |
| Tablist | Medium default; size-specific block/inline padding tokens; vertical orientation changes layout | Padding tokens are not TabView's fixed `32×24` buttons or React Table cell heights | W11 |

### 5.3 Gallery sample dimensions — class G only

| Sample | Explicit authored dimension | Correct interpretation | Evidence |
|---|---|---|---|
| Button | `MaxWidth=240` | A constraint chosen for those examples, not Button's default or maximum | G4 |
| ProgressBar | `Width=130` (other examples also use `60`) | Sample track layout width | G5 |
| ProgressRing | `Width=60`, `Height=60` | Sample override of the native style's `32×32` | G5; N20 |
| Slider | `Width=200` in a basic example | Sample layout width | G5 |
| ComboBox | `Width=200` in examples | Sample layout width, not `ComboBoxThemeMinWidth` | G5 |
| AutoSuggestBox | `Width=300` | Sample layout width | G5 |
| TableView | Heights `240`, `260`, `280`, `320`, `340`, and `360` occur across examples; basic example also has `MaxWidth=480` | Different demonstrations need different viewports; none is a default row height or required grid size | G6 |
| NavigationView | Multiple embedded samples use `Height=460`; one adaptive example sets `ExpandedModeThresholdWidth=500` | Embedded-sample height and an explicit threshold override, not universal defaults | G7 |
| TabView | Multiple examples use `MinHeight=475`; some tab content uses `Width=150` | Page/content layout choices, not TabView item metrics | G8 |

## 6. Conflicts and unresolved resource/version questions

### 6.1 TableView is not a stable common denominator

The TableView evidence is materially skewed and must remain visible:

| Source | What that source says | Conflict/limit |
|---|---|---|
| Gallery G at `4b8855ba…` | Catalog describes sorting, filtering, grouping, hierarchy, live shaping, resizing, frozen leading columns, single selection, and opt-in editing. Samples use `TableViewTextColumn`, `Binding`, and `IsReadOnly`. | Gallery targets `2.7.1-experimental`; its sample is not proof that the newer native main pin exposes the same API. |
| Learn L at `9faccce8…` | Marks TableView experimental from Windows App SDK `2.5.4-experimental`, says “Don't use them in production apps”, and documents editing, `TableViewTextColumn`, and `TableViewSource`. | Live/page source can describe a different experimental snapshot from native main; experimental APIs may change or be removed. |
| Native IDL N at `866683d6…` | Types are marked `[MUX_PREVIEW]`; defaults include Standard density and Single selection; exposes resize/sort/reorder properties and column width defaults. | No `TableViewTextColumn`, `IsReadOnly`, or `TableViewSource` declaration was found in the pinned TableView IDL. |
| Same-pin native specification N | Background says read-only, no edit mode, and describes resize/reorder as planned; later sections specify `CollectionViewSource`, resizing, and proposed reordering. Appendices say column resize has shipped, reorder is proposed, and `TableViewTextColumn` is absent. | The specification is internally inconsistent in its early summary versus later detail. Later detailed sections cannot be used to erase the contradiction. |
| Native commit `bce46042c5a25a8df1e9f0065e2ba2e6bd66c656` (2026-12-10) | Commit subject records replacement of `TableViewSource` with experimental `CollectionViewSource` data shaping. | This predates the pinned Gallery and Learn snapshots, demonstrating why commit date alone cannot reconcile their APIs. |

**A-004 decision boundary (P):** do not select TableView, React DataGrid, or another control as Nalar's
production statistical grid. A-015 must first choose required behaviors and then verify an exact,
supported version. Editing may be app-owned in a template in one source, but that does not prove a
built-in editing contract in another. No frozen-column algorithm, hierarchy depth, selected grid, or
large-row performance result is asserted.

### 6.2 Duplicate native keys are not a resolved merge

The pinned `generic.xaml` and control dictionaries contain duplicate keys with different values. Examples:

| Key/area | `generic.xaml` or legacy template | Control dictionary/current style | Required treatment |
|---|---|---|---|
| `AppBarThemeMinHeight` / `AppBarThemeCompactHeight` | `56/40` | CommandBar dictionary `64/48` | Resolve dictionary merge order and SDK applicability before choosing a command-bar height. |
| `SliderTrackThemeHeight` | `2` in inspected generic theme dictionaries | Default/Light `4`, High Contrast `2` in Slider control dictionary | Do not call 2 or 4 the universal track size. |
| `RadioButtonBorderThemeThickness` | `2` in inspected generic themes | `1` in RadioButton control dictionary | Record both; no merge result was executed. |
| Radio check glyph | Legacy generic template literal `10×10` | Current control template uses resource `12`, with state variants `14/10` | Template identity and resource resolution matter. |
| `TextControlBorderThemeThickness` / `TextControlThemePadding` | `2` and `10,3,6,6` in generic | Text-control common resources contain their own values | Do not derive NumberBox/TextBox total size until the owning style is resolved. |
| `ContentDialogPadding` | `24,18,24,24` in generic | `24` in ContentDialog control dictionary | Keep the two paddings attached to their files. |
| `ButtonBorderThemeThickness` | `2` in inspected generic themes | `1` in Button control dictionary themes | Section 4 reports only the named control dictionary, not a merged result. |

**Unresolved (N/P):** the actual resource merge order, target SDK resource set, theme dictionary, and
style based-on chain were not executed. A future native probe must resolve the effective value on a
specific Windows App SDK rather than choosing the newest-looking file.

### 6.3 Cross-framework differences that must not be normalized away

- React Button has no inspected explicit root minimum height; Web Components Button declares `24/32/40`.
  React's `24/32/40` in this document is class D arithmetic, not the same kind of evidence.
- React Radio is fixed `16`; Web Components Radio adds large `20`.
- Native ToggleSwitch has a `20×20` knob container and `12×12` inner knob; React medium uses an `18`
  thumb in a `40×20` track; Web Components uses a `14×14` indicator in a `40×20` host. These are not
  three names for one measured thumb.
- React Tooltip uses horizontal padding `11`; Web Components resolves its corresponding token to `10`.
- React DialogSurface padding is `24`; Web Components Dialog surface padding is `0`.
- React Table extra-small/small/medium cell heights `24/34/44` do not map onto native
  Compact/Standard/Comfortable `24/32/40` without an explicit decision and verification.
- Native NavigationView open/compact lengths `320/48`, React NavDrawer default width `260`, and Gallery
  sample heights are unrelated evidence classes.

## 7. Consequences and open questions for Nalar

The following are **P** boundaries, not selected design tokens or framework decisions:

1. **A-008 — synthesis/tokens:** decide whether Nalar needs semantic control-size roles rather than
   copying platform numbers. Preserve source, version, setter kind, and theme when proposing any token.
   Reconcile this study with A-002 typography/spacing/radius and A-003 native guidance; do not create a
   universal 24/32/40 ramp from coincidental values.
2. **A-009 — framework/G1–G12:** compare candidate framework capabilities through prototypes. This
   document does not select WinUI, React, Web Components, or a Rust wrapper.
3. **A-011 — design system/fonts/materials:** verify actual font metrics, fallback, localization,
   redistribution, materials, and themed resources. Native `14` and React line heights are not a Nalar
   font licence or rendered typography proof.
4. **A-015 — grid behavior:** specify statistical-table requirements independently: numeric alignment,
   sorting, selection, editing, column resizing/reordering, frozen columns, virtualization, empty/loading
   states, and very large data. Then test an exact supported implementation; TableView remains excluded
   as a production assumption while experimental and conflicted.
5. **A-032/A-035 — accessibility:** test keyboard order, focus visibility/return, names and roles,
   mixed states, live-region politeness, reflow, zoom, high contrast/forced colors, touch targets, and
   screen-reader announcements. Source hooks and automation peers are test inputs only.
6. **A-044 — icons:** select and license icons separately. Glyph font sizes and checked-indicator sizes
   here do not approve an icon set or prove optical alignment.
7. **A-045 — motion:** define duration, easing, reduced-motion, and state-transition requirements in
   that task. Template animations and CSS transition declarations were not benchmarked or adopted here.

A useful subsequent prototype should record actual rendered bounding boxes at multiple DPI/zoom levels,
light/dark/high-contrast themes, long Indonesian and English labels, icon-only and wrapping content,
keyboard/touch input, and dense data. Until then, all numbers above remain source references rather
than Nalar acceptance thresholds.

## 8. Verification performed for this study

- Exact Git pins and selected manifests were inspected locally; canonical pinned GitHub links are
  registered below. Selected live Learn pages were fetched on 2026-12-24; un-fetched live links are not
  claimed as live-checked.
- Targeted source reads covered Gallery XAML/C#, native XAML/IDL/C++/specifications, React styles/hooks/
  manifests, and Web Components styles/behavior. Broad truncated output was not treated as absence
  evidence; absence statements are limited to the identified pinned files and searched symbols.
- The corrected static `perf2026` audit reported in section 4.1 was rerun from Git tree paths with theme
  context. It is not a runtime test.
- A local documentation probe checks required sections, evidence labels, exact pins, canonical URLs,
  representative values, conflict warnings, ownership boundaries, and the Button arithmetic. Markdown
  lint and Git whitespace checks are separate pre-PR checks; GitHub CI remains the acceptance gate.

## 9. Canonical guidance register

All URLs in this section were accessed or read from the pinned documentation source on 2026-12-24.
“Live” means the rendered Learn page was fetched; “pin” means the corresponding Markdown source was read
at L. A pin link is authoritative for this study's exact snapshot.

| ID | Canonical page | Access | Pinned documentation source |
|---|---|---|---|
| L1 | [Buttons](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons) | Live + pin | [buttons.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/buttons.md) |
| L2 | [CheckBox](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/checkbox) | Live + pin | [checkbox.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/checkbox.md) |
| L3 | [RadioButton](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/radio-button) | Pin | [radio-button.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/radio-button.md) |
| L4 | [ToggleSwitch](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/toggles) | Pin | [toggles.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/toggles.md) |
| L5 | [Text controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/text-controls) | Pin | [text-controls.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/text-controls.md) |
| L6 | [NumberBox](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/number-box) | Live + pin | [number-box.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/number-box.md) |
| L7 | [AutoSuggestBox](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/auto-suggest-box) | Pin | [auto-suggest-box.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/auto-suggest-box.md) |
| L8 | [ComboBox](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/combo-box) | Pin | [combo-box.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/combo-box.md) |
| L9 | [ListView and GridView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/listview-and-gridview) | Pin | [listview-and-gridview.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/listview-and-gridview.md) |
| L10 | [ItemsView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/itemsview) | Pin | [itemsview.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/itemsview.md) |
| L11 | [NavigationView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/navigationview) | Pin | [navigationview.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/navigationview.md) |
| L12 | [TabView](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tab-view) | Pin | [tab-view.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/tab-view.md) |
| L13 | [Menus](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus) | Pin | [menus.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/menus.md) |
| L14 | [Dialogs and flyouts](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs) | Pin | [dialogs.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/dialogs-and-flyouts/dialogs.md) |
| L15 | [InfoBar](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/infobar) | Pin | [infobar.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/infobar.md) |
| L16 | [Progress controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/progress-controls) | Pin | [progress-controls.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/progress-controls.md) |
| L17 | [Slider](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/slider) | Pin | [slider.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/slider.md) |
| L18 | [ToolTip](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/tooltips) | Pin | [tooltips.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/tooltips.md) |
| L19 | [TableView guidance](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/table-view) | Live + pin | [table-view.md](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/hub/apps/develop/ui/controls/table-view.md) |
| L20 | [TableView API](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.tabular.tableview?view=windows-app-sdk-2.0-experimental) | Live | Versioned experimental API page; no separate source pin claimed |

## 10. Pinned implementation and licence register

### 10.1 Gallery (G)

| ID | Exact pinned source |
|---|---|
| G1 | [Repository at `4b8855ba…`](https://github.com/microsoft/WinUI-Gallery/tree/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e) and [MIT licence](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/LICENSE) |
| G2 | [ControlInfoData.json](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/SampleSupport/Data/ControlInfoData.json) |
| G3 | [standalone.props](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/standalone.props) and [app manifest](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Package.appxmanifest) |
| G4 | [ButtonPage.xaml](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Samples/Button/ButtonPage.xaml) |
| G5 | [Sample directory](https://github.com/microsoft/WinUI-Gallery/tree/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Samples), including ProgressBar, ProgressRing, Slider, ComboBox, and AutoSuggestBox pages |
| G6 | [TableViewPage.xaml](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Samples/TableView/TableViewPage.xaml) and [sample directory](https://github.com/microsoft/WinUI-Gallery/tree/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Samples/TableView) |
| G7 | [NavigationViewPage.xaml](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Samples/NavigationView/NavigationViewPage.xaml) |
| G8 | [TabViewPage.xaml](https://github.com/microsoft/WinUI-Gallery/blob/4b8855ba14c7c971feefae91abd5d2c86dfd9b5e/WinUIGallery/Samples/TabView/TabViewPage.xaml) |

### 10.2 Native WinUI (N/X)

Root: [microsoft/microsoft-ui-xaml at `866683d6…`](https://github.com/microsoft/microsoft-ui-xaml/tree/866683d67164cca7e65686a2268402f10cc0c5f4);
[MIT licence](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/LICENSE).
Every path below is relative to that exact tree.

| ID | Exact pinned file or directory |
|---|---|
| N2 | [generic.xaml](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/dxaml/xcp/dxaml/themes/generic.xaml) |
| N3 | [CornerRadius_themeresources.xaml](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/CornerRadius_themeresources.xaml) |
| N4–N7 | [Button](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/Button_themeresources.xaml), [CheckBox](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/CheckBox_themeresources.xaml), [RadioButton](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/RadioButton_themeresources.xaml), and [ToggleSwitch](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml) resources; N4=Button, N5=CheckBox, N6=RadioButton, N7=ToggleSwitch |
| N8 | [ComboBox_themeresources.xaml](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/ComboBox/ComboBox_themeresources.xaml) |
| N9–N11 | [NumberBox resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/NumberBox/NumberBox_themeresources.xaml), [template/styles](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/NumberBox/NumberBox.xaml), and [IDL](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/NumberBox/NumberBox.idl), respectively |
| N12 | [ListViewItem_themeresources.xaml](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/ListViewItem_themeresources.xaml) |
| N13–N15 | [MenuFlyout](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml), [FlyoutPresenter](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/FlyoutPresenter_themeresources.xaml), and [ContentDialog](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/ContentDialog_themeresources.xaml) resources, respectively |
| N16–N17 | [TabView resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/TabView/TabView_themeresources.xaml) and [TabView.idl](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/TabView/TabView.idl) |
| N18 | [InfoBar_themeresources.xaml](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/InfoBar/InfoBar_themeresources.xaml) |
| N19–N20 | [ProgressBar resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/ProgressBar/ProgressBar_themeresources.xaml); [ProgressRing style](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/ProgressRing/ProgressRing.xaml) and [resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/ProgressRing/ProgressRing_themeresources.xaml) |
| N21–N22 | [Slider resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/Slider_themeresources.xaml) and [ToolTip resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/ToolTip_themeresources.xaml) |
| N23–N24 | [NavigationView resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/NavigationView/NavigationView_themeresources.xaml) and [NavigationView.idl](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/NavigationView/NavigationView.idl) |
| N25 | [CommandBar resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/CommandBar_themeresources.xaml) and [AppBarButton resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/CommonStyles/AppBarButton_themeresources.xaml) |
| N26–N28 | [TableView.idl](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/TableView/TableView.idl), [TableView specification](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/docs/api-specs/TableView/TableView-spec.md), and [TableView resources](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/TableView/TableView_themeresources.xaml), respectively |
| N29 | [ItemsView.idl](https://github.com/microsoft/microsoft-ui-xaml/blob/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev/ItemsView/ItemsView.idl) |
| N30 | [`TableViewSource` replacement commit `bce46042…`](https://github.com/microsoft/microsoft-ui-xaml/commit/bce46042c5a25a8df1e9f0065e2ba2e6bd66c656) |
| X | [Native controls directory at the same pin](https://github.com/microsoft/microsoft-ui-xaml/tree/866683d67164cca7e65686a2268402f10cc0c5f4/controls/dev), including ordinary and `*_themeresources_perf2026.xaml` pairs |

### 10.3 Fluent UI React (R) and Web Components (W)

Root: [microsoft/fluentui at `2a7b620d…`](https://github.com/microsoft/fluentui/tree/2a7b620d972da33efc97f8f19030cb7d6e41910b);
[MIT licence and separate asset notice](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/LICENSE).
React paths below are under `packages/react-components/`; Web Components paths are under
`packages/web-components/src/` in that same tree.

| ID | Exact pinned source path |
|---|---|
| R2 | [react-button Button styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-button/library/src/components/Button/useButtonStyles.styles.ts) and [defaults](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-button/library/src/components/Button/useButton.ts) |
| R3 | [react-input Input styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-input/library/src/components/Input/useInputStyles.styles.ts) |
| R4–R6 | [Checkbox styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-checkbox/library/src/components/Checkbox/useCheckboxStyles.styles.ts), [Radio styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-radio/library/src/components/Radio/useRadioStyles.styles.ts), and [Switch styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-switch/library/src/components/Switch/useSwitchStyles.styles.ts), respectively |
| R7 | [react-combobox Combobox styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-combobox/library/src/components/Combobox/useComboboxStyles.styles.ts), [input trigger behavior](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-combobox/library/src/components/Combobox/useInputTriggerSlot.ts), and [Listbox styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-combobox/library/src/components/Listbox/useListboxStyles.styles.ts) |
| R8–R9 | [Slider styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-slider/library/src/components/Slider/useSliderStyles.styles.ts) and [ProgressBar styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-progress/library/src/components/ProgressBar/useProgressBarStyles.styles.ts) |
| R10 | [MenuItem styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-menu/library/src/components/MenuItem/useMenuItemStyles.styles.ts) and [MenuPopover styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-menu/library/src/components/MenuPopover/useMenuPopoverStyles.styles.ts) |
| R11 | [DialogSurface styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-dialog/library/src/components/DialogSurface/useDialogSurfaceStyles.styles.ts) and [dialog constants](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-dialog/library/src/contexts/constants.ts) |
| R12–R13 | [MessageBar behavior](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-message-bar/library/src/components/MessageBar/useMessageBar.ts), [MessageBar styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-message-bar/library/src/components/MessageBar/useMessageBarStyles.styles.ts), and [Tooltip styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-tooltip/library/src/components/Tooltip/useTooltipStyles.styles.ts) |
| R14 | [Table cell styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-table/library/src/components/TableCell/useTableCellStyles.styles.ts), [table defaults](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-table/library/src/components/Table/useTable.ts), and [selection-cell styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-table/library/src/components/TableSelectionCell/useTableSelectionCellStyles.styles.ts) |
| R15 | [Nav shared metrics](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-nav/library/src/components/sharedNavStyles.styles.ts) and [NavDrawer styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-nav/library/src/components/NavDrawer/useNavDrawerStyles.styles.ts) |
| R16 | [SpinButton styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-spinbutton/library/src/components/SpinButton/useSpinButtonStyles.styles.ts) |
| R17 | [react-popover Popover styles](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/react-components/react-popover/library/src/components/PopoverSurface/usePopoverSurfaceStyles.styles.ts) |
| W1 | [Web Components manifest, version 3.3.0](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/package.json) |
| W2–W6 | [Button](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/button/button.styles.ts), [Checkbox](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/checkbox/checkbox.styles.ts), [Radio](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/radio/radio.styles.ts), [Switch](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/switch/switch.styles.ts), [TextInput](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/text-input/text-input.styles.ts), and [Slider](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/slider/slider.styles.ts) styles; W2=Button, W3=Checkbox/Radio, W4=Switch, W5=TextInput, W6=Slider |
| W7–W11 | [Dialog](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/dialog/dialog.styles.ts), [MessageBar](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/message-bar/message-bar.styles.ts), [Tooltip](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/tooltip/tooltip.styles.ts), [ProgressBar](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/progress-bar/progress-bar.styles.ts), and [Tablist](https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/web-components/src/tablist/tablist.styles.ts) styles; W7=Dialog, W8=MessageBar, W9=Tooltip, W10=ProgressBar, W11=Tablist |

### 10.4 Documentation licences (L)

- [Pinned documentation CC-BY-4.0 licence](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/LICENSE)
- [Pinned documentation code MIT licence](https://github.com/MicrosoftDocs/windows-dev-docs/blob/9faccce8e799865138ad3d9833c2e553cefeebbc/LICENSE-CODE)
- [Pinned documentation repository](https://github.com/MicrosoftDocs/windows-dev-docs/tree/9faccce8e799865138ad3d9833c2e553cefeebbc)
