# Rust desktop application reference study

- Task: A-007 (`MASTER_PROMPT.md` C.3f)
- Research date: 2026-12-24 (UTC)
- Status: sourced pattern study; not a Nalar design decision or runtime evaluation
- Related work: A-008 and the existing APP acceptance criteria in C.3–C.6
- Research log: `docs/research/rust-desktop-apps.md`
- Pre-existing shortlist: `docs/research/ui-references.md`

## 1. Scope, method, and evidence classes

This study examines Rerun Viewer, Halloy, libcosmic, COSMIC Files, Zed/GPUI,
Lapce/Floem, and two substantive complex-egui examples: Rerun and GridCraft.
AnovaCraft is inventory-only. `variance` was not studied and supports no claim
here. The purpose is to identify interaction and state-management patterns, not
to rank projects, reproduce their interfaces, or select a UI framework.

The following evidence classes are deliberately separate:

| Class | Meaning | What it does not establish |
|---|---|---|
| **S — pinned source** | A fact read in an identified commit/blob: implementation, manifest, lockfile, test, or repository document | That the behaviour was executed here, that the whole large file was read, or that the pattern is suitable for Nalar |
| **L — living documentation** | Official web documentation fetched on the access date, with its own version/update context | That every page describes one build or that a documented claim was independently reproduced |
| **V — vendor/project claim** | Performance, readiness, compatibility, maturity, or quality wording by the project | Independent runtime, numerical, accessibility, usability, security, or performance evidence |
| **D — derived comparison** | A synthesis across the pinned sources made for this study | A controlled comparison, a benchmark, or an adopted Nalar requirement |
| **N — proposed Nalar question** | An open question for later design/implementation work | A decision, implementation, new ledger task, or change of ownership |

Source IDs in brackets resolve to exact commit URLs in §12. Unless a row says
**L** or **V**, implementation statements below are **S** facts about the named
pin. Numeric pixel values, thresholds, cache sizes, and timeouts are source
constants, not recommended Nalar tokens or measured performance.

### 1.1 Hard boundaries

- No target application was installed, launched, rendered, or interacted with.
  No target test, benchmark, profiler, accessibility audit, usability study,
  numerical check, or performance measurement was run.
- Source tests and benchmark documentation describe what their authors tested or
  intended to measure. They are not independent quality evidence and were not
  executed for this study. Stars, releases, search snippets, and marketing
  wording were not used as quality evidence.
- Large modules were read only in sections relevant to architecture, screen
  composition, density, dock/tab behavior, large-text handling, asynchronous
  invalidation, and performance mechanisms. Fetched-but-unread material supports
  no claim. Actual coverage and exclusions are in the research log.
- This is a clean-room pattern study. No third-party implementation code,
  screenshot, font, icon, dataset, artwork, sample workbook, or other asset is
  copied into this repository. The only schematic below is an original logical
  abstraction, not a reproduction of any application screen.
- A licence to read or reuse code does not grant permission to reuse every
  bundled asset. Root licences, subcrate licences, notices, fonts, artwork, and
  trademarks must be evaluated separately. No legal conclusion is offered.

## 2. Licence and reuse register

| Repository and exact pin | Licence evidence read | Consequence for A-007 |
|---|---|---|
| `rerun-io/rerun` `c026e1ec0e3040cdc3f0190fbb285de40aeec055` | Workspace manifest says `MIT OR Apache-2.0`; both licence texts were fetched [RU02, RU03, RU13] | The shortlist's Apache-only shorthand is incomplete. Patterns only; no code or assets copied. |
| `squidowl/halloy` `292529069f6130a4188d8689b91d7c867da4f5b6` | Workspace manifest says `GPL-3.0-or-later`; GPL text fetched [HA02, HA03] | README/shortlist “GPL-3.0” is less precise. No implementation code, Iosevka font, or Halloy icon font copied. |
| `pop-os/libcosmic` `ea55b4848667f4ade977f81b302cf72e6a99e9b4` | README/licence identify MPL-2.0; source headers carry SPDX MPL-2.0 [CO01, CO02, CO09] | COSMIC trademark terms are separate from the software licence. Patterns only. |
| `pop-os/cosmic-files` `667f8594689b98a51a05e02a57d624f8ad4c6380` | Crate manifest explicitly says `GPL-3.0-only` [CF02, CF04] | This refines README/API “GPLv3” shorthand. No code or assets copied. |
| `zed-industries/zed` `61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5` | README says primarily GPL-3.0-or-later with Apache-2.0 components where marked; both licence texts and command-palette manifest were read [ZE01, ZE02, ZE03, ZE12] | Do not reduce the whole repository to one licence or treat GitHub's `NOASSERTION` API result as the licence analysis. Patterns only. |
| `zed-industries/gpui` `ae352876787d0f3ec39592b7ba8fc6186eb4700e` | README, Apache text, and `crates/gpui/Cargo.toml` identify Apache-2.0; README separately identifies font/artwork terms [GP01, GP03, GP09] | Apache-2.0 for the identified crate does not blanket-cover bundled fonts or example artwork. No asset copied. |
| `lapce/lapce` `570e721a2c2d178754830dc0799a2de3e54daabe` | Workspace manifest and licence identify Apache-2.0 [LA02, LA03] | Patterns only; no implementation or icon/theme asset copied. |
| `lapce/floem` `68540fddb9eef6663293de20aa0b7acf087b5f0a` | Root workspace manifest says MIT, while copied/subcrate material has its own terms: box-tree README identifies Apache-2.0 and focus README identifies Apache-2.0 OR MIT [FL02, FL03, FL05, FL06] | Root MIT is not a blanket grant for every copied source file or asset. The copied Understory pin and actual component terms must travel with any future reuse review. |
| `storytold/gridcraft` `75bd528a468fd42a1ad2855fd82a1d691c35bcec` | README/workspace manifest say `MIT OR Apache-2.0`; NOTICE and ATTRIBUTION separately cover third-party material and ArtCraft trademarks [GR01, GR02, GR03, GR04, GR05, GR10] | Dual licensing does not make trademarks or all bundled fonts/icons/data openly reusable. No asset or sample copied. |
| `anovacraft/AnovaCraft` `ccee63b81aebc988df7393beeff48f0831f0906d` | README says Apache-2.0 OR MIT and points to separate third-party notices; Apache and MIT texts were checked [AN01, AN02, AN03] | Inventory only. The large third-party notice file was not audited; no UX or quality claim is made. |

`variance` remains outside the evidence set; its shortlist licence label was not
re-verified and is not repeated here as fact. Dependency patches are also part
of the studied snapshot, not interchangeable with upstream releases: Halloy
patches iced/iced_core/iced_wgpu to `squidowl/iced` rev
`54e9a825d72517d1251db98ff4af6f26630b3a95` and cosmic-text to
`6336cac13f118d4068ebb150eec142116caed7e8` [HA03]. GridCraft declares
egui/eframe 0.37 but patches the egui family to `storytold/egui` rev
`2bb73d8a200c75634e547460124e6ed1b280547f` [GR10]. Rerun's pinned manifest
declares egui/eframe 0.38.0, wgpu 30.0, DataFusion 54.0, and Arrow 58.4.1 [RU13].

## 3. Rerun Viewer (egui)

### 3.1 Architecture and screen composition

Pinned documentation describes egui/eframe for the viewer UI, wgpu and
`re_renderer` for rendering, Arrow chunks for data, and an in-RAM chunk store
[RU04, RU05, RU06]. Recording data and blueprint chunk/ECS data are separate.
These are architecture facts about the pin, not evidence that Nalar should use
the same storage or renderer.

The local-recording route composes a top bar, a resizable left recordings and
Blueprint panel, bottom Blueprint-inspection/time panels, a right Selection
panel, and a central Viewport. Query results are prepared for blueprint views
before the central viewport is drawn; deferred layout operations are saved back
to the blueprint store afterward [RU32]. Loading is a transient route layer over
stable navigation rather than a second permanent window layout [RU15].

Source defaults include Blueprint expanded above 750 px width, Selection above
1000 px, Timeline above 600 px height, and narrow mode below 600 px [RU17]. The
left panel has a 120 px minimum and default width `min(35% of screen width,
200 px)`; within it, recordings and Blueprint share height with explicit minimums
[RU32]. These values describe Rerun only.

### 3.2 Density and design tokens

`DesignTokens` explicitly separates table and list density. Dense tables use
20 px rows with zero vertical cell margin; spacious tables use 32 px rows and
6 px vertical margin. The current table header is 32 px, view padding is 12 px,
the top bar is 36 px, and viewport/panel title bars are 24 px. List items are
24 px spacious or 20 px compact [RU34]. The source itself notes that not every
token is centralized and that some tables still use a deprecated header height
[RU34].

**Derived consequence (D):** density should be a coherent set of content metrics
(row height, margins, header height, control size, and typography), not a single
“compact” flag. Rerun's fixed values are not proposed as Nalar values.

### 3.3 Dock, tabs, blueprint, and persistence

The viewport uses `egui_tiles`: panes represent views and containers represent
groups. Layout edits become deferred `SetTree` commands; dragging disables
auto-layout, and simplification can prune empty or single-child tabs under
explicit options [RU16]. `ContainerBlueprint` stores container kind, contents,
row/column shares, active tab, visibility, and grid columns in the blueprint
store [RU19]. View titles can dock or form tabs, while hover/selection shares
entity paths and views share the time cursor [RU07, RU08].

Pinned documentation says native layouts persist per application ID, whereas web
layouts do not [RU09]. This platform difference must not be erased in a derived
“layout persistence” claim.

### 3.4 Large text, tables, queries, and caches

**TextLogView.** The pinned implementation uses a dense `egui_table` with
resizable timeline, EntityPath, LogLevel, and Body columns (initial widths
110/120/50/400). Row and header heights derive from tokens. Body cells have fixed
height, show the first line plus ellipsis, and expose the full body on hover;
unavailable bodies display `Loading…` [RU20, RU34]. Navigation uses layout
`RowId`, query key/time, span anchors, previous visible ranges, Free/Recenter/
Seek modes, an initial 100-row query window, overscan protection, and settlement
against the actual viewport [RU21]. Query population matches requested
row/instance identities and preserves gaps for unavailable rows [RU22]. These
are mechanisms, not measured latency or accessibility proof.

**DataframeView.** `prepare` seeks to the requested visible-row start and reads
only that requested range into display data [RU23]. RowId/time columns can be
sticky; column widths use stable IDs so query changes do not unnecessarily reset
them. Row expansion is deliberately keyed by view, selected columns, and query,
so expansion may collapse when the query changes [RU23]. The documentation
covers timeline/range/null/latest-at, column order, and `auto_scroll`; TextLogView
documents column/row/format configuration but not custom columns or
message-content search [RU11, RU12].

**DataFusion tables.** The newer table widget supports Table, Cards, and View
layouts, with blueprint-backed column visibility, filters, sorting, and layout
state [RU24]. Its table path constructs display record batches from query
results; this source section must not be misreported as proof that every query
result is lazily bounded. The `StreamingCacheTableProvider` caches streamed
`RecordBatch` values through NotStarted/Streaming/Complete/Failed states, swaps
in a fresh cache on refresh while old readers continue, and stops streaming when
no consumers remain. It explicitly caches the full table and does not support
filter pushdown [RU25]. It is therefore not evidence of bounded memory.

### 3.5 Performance evidence

The top panel contains frame-time, FPS, memory, and latency diagnostic UI [RU33],
but no diagnostic was run. Vendor performance material mentions a 75% RAM
native default, about 2.3 GiB web default/4 GiB Wasm cap, up to about 10 ms
ingestion/frame, and Puffin/memory/latency tooling [RU10]. All are **V** claims
or documented settings. This study establishes no frame rate, memory ceiling,
ingestion rate, or responsiveness result.

## 4. Halloy (iced)

### 4.1 Architecture and screen composition

`Dashboard` owns main and pop-out `pane_grid` state, a sidebar, an optional
command bar/window, buffer settings, and focus. The main view places the sidebar
on any of four sides and fills the remaining area with a `PaneGrid`; the command
bar is a modal overlay and global shortcuts wrap the resulting base view [HA13].
Each pane owns a buffer, size, title bar, and optional modal. A sensor reports
content resize back to the pane [HA14].

The command bar is an iced combo box over application, version, server, buffer,
configuration, and theme commands. Hovering a theme command emits a preview
event; leaving the bar emits an unfocused event [HA24]. Its double-pass layout
measures command labels to size the popup [HA24]. That is a source mechanism; its
cost with a large command catalogue is an open measurement question, not a
measured defect.

### 4.2 Dock, tabs, restore, and density

Main-window panes support click focus, resize, drag/drop, horizontal/vertical
split, close, maximize, pop-out, and merge. Pane-grid resize/drag interactions
are enabled only for the main window's grid [HA13]. Configuration documents
pane splitting/restoration and sidebar position/order/restoration [HA06, HA07].
Sidebar restoration does not automatically rejoin channels; unread and highlight
indicators are separate [HA07, HA15].

Pane titles use no wrapping and end ellipsis for channel/server/search and other
buffer titles [HA14]. Buffer configuration exposes line spacing, scroll position
on open, backlog separator, nickname/timestamp formatting, condensation, and
redaction/reply behavior [HA08, HA20]. Condensation has `brief`, `detailed`,
`full`, and `summary` modes. Disabled server messages can later be revealed,
while `join_topic="drop"` excludes history [HA08]. Global shortcuts precede
text-input bindings [HA05].

### 4.3 Large-text rendering and history windows

Halloy has two distinct mechanisms that should not be conflated:

1. **Render window.** The scroll view creates widgets only for messages near the
   viewport and uses height spacers for the rest. `BUFFER_PAGES = 3` pages are
   retained on each side, so the ordinary window is sized as seven viewport
   pages (visible plus two times three buffered pages). A scroll-to target can
   union a second window, so this is not a hard widget-count cap. Estimated row
   height comes from font line height plus configured spacing; a revisioned
   height cache replaces estimates after measurement [HA16].
2. **History read window.** Scrolling reports visible history IDs and changes
   among `Top`, `Bottom`, `Around(anchor)`, and `Backlog` limits [HA16].
   `ReadCache` permits at most one read in flight, tags requests with a
   generation, rejects stale completions, distinguishes append-only tail changes
   from dirty windows, and verifies extension boundaries before merging [HA21].
   The model returns only the selected display range and older/newer/loading
   state [HA22].

A new raw read starts at eight times the requested count (minimum one), with
extension and sparse-window adjustments. When the selected coverage is complete,
trimming keeps a four-count margin around that range and shrinks excessive vector
capacity [HA21]. These are source policies, not a
proof of constant total memory: other models, maps, history, and application
state are outside that bound.

For variable-height content, Halloy collects rendered heights and stores them by
key plus row revision [HA16]. `correct_viewport` tracks the top-of-viewport key,
recomputes its offset after layout changes, and suppresses a detected repeating
correction loop [HA16]. This is directly relevant to large-font and wrapping
questions: stable identity and viewport correction matter as much as limiting
widget count.

### 4.4 Font handling and performance evidence

Font configuration controls family, size, weight, stretch, and line height
[HA10]. The width cache is thread-local, keyed by font-size bits, capped at 4096
text entries per size, and cleared when full [HA18]. Default builds can embed
Iosevka and Halloy icons through features [HA03, HA18]; none of those assets is
reused here. Pinned documentation says font changes require restart [HA10].
That conflicts with Nalar's separate live theme/DPI acceptance criterion and is
recorded as a design question, not copied behavior.

No Halloy benchmark or runtime measurement was performed. The virtual render
window, generation checks, and bounded width cache are architectural evidence
only.

## 5. libcosmic and COSMIC Files (iced)

### 5.1 Keep the two pins separate

The libcosmic API study uses `ea55b4848667f4ade977f81b302cf72e6a99e9b4`.
COSMIC Files uses application pin `667f8594689b98a51a05e02a57d624f8ad4c6380`,
whose lockfile resolves its git dependency to libcosmic
`b126d48f19c658ee51058606ef1d65f783c9e74d` [CF10]. The API facts below therefore
describe the first pin; the application's actual resolved dependency is the
second. They are not silently treated as one snapshot.

### 5.2 Application shell and responsive behavior

`Application` separates shared `Core` from application state and exposes header
start/center/end, navigation model/bar, context drawer, dialog, footer, update,
and subscription slots [CO06]. `Core` tracks window size, scale factor,
condensed state, navigation/context visibility, and animation state [CO05].

The condensed breakpoint starts with 280 px navigation + 8 px padding + 360 px
content. When a non-overlay context drawer is present it adds 344 px + 8 px,
then multiplies by scale factor for comparison with window width [CO05]. Context
width is clamped to 344–480 px while reserving content/navigation space. In
condensed mode, opening navigation and the context drawer on the same layer is
explicitly treated as a conflict [CO05].

`ResponsiveContainer` measures content against limits and publishes changed
constraints/size. It stores the last announcement and avoids republishing an
identical pair; its comment also notes that `needs_update` can remain set while
content cannot fit [CO08]. `NavBar` is a scrollable vertical single-select
segmented model with 32 px buttons in this pin [CO09].

### 5.3 Table and text widgets: capability versus placeholder

The table `Model` tracks entities, display order, active state, selection,
indent, sort category/direction, and application data keyed by Rust type. Entity
keys use `slotmap`, so removed generations can invalidate stale IDs [CO10].
`TableView`, however, is explicitly labelled **PLACEHOLDER** and builds header
and item rows from the model [CO11]. It must not be cited as a mature virtualized
data grid.

`TextEditor` wraps iced with font, size, line-height, wrapping, key-binding, and
context-menu controls. Accessibility-tree delegation exists only under the
`a11y` feature [CO12]. Toolkit capability must therefore be checked in the actual
application's feature configuration.

### 5.4 COSMIC Files state, selection, and large names

Each `Tab` owns location/ancestors, scroll offset, size/content/viewport geometry,
edit-location state, history/index, local config and thumbnail config, current
sort, items, selection range/focus, and search context [CF09]. `TabConfig`
local changes are not saved to the main config, while a separate `State` stores
sort names/directions by normalized location [CF05].

Sorted display order is mapped back to internal item indices for range selection;
the source comment explains why linearly selecting internal indices would select
the wrong files after sorting [CF09]. **Derived pattern to evaluate (D):** display
index, stable row identity, and model index should not be interchanged in Nalar.

Filenames insert zero-width wrapping opportunities after `.` and `_`. Grid names
use word-or-glyph wrapping and middle ellipsis limited to three lines; list names
use the same wrapping with a one-line limit [CF07]. Checksum and directory-size
states include calculating, result, and error [CF07]. Directory-size traversal
yields periodically and checksum work uses `spawn_blocking` [CF09].

Thumbnail defaults are four jobs, 2000 MB memory, and 64 MB size [CF05]; a
separate semaphore limits workers to `min(num_cpus, 4)` [CF09]. These are settings
and mechanisms, not measured memory/use time. Keybindings vary by App, Desktop,
and Dialog mode and remain marked TODO for config loading [CF06].

The application manifest sets `default-features = false` for libcosmic and does
not enable `a11y`; it carries the maintainer comment `TODO: a11y feature crashes`
[CF04]. This does **not** mean libcosmic lacks accessibility support. It means
this application configuration does not enable that feature, and the crash note
is an untested maintainer statement. The manual TESTING checklist records no
outcomes [CF03].

## 6. Zed and GPUI

### 6.1 Workspace, dock, panes, and commands

Zed's glossary distinguishes UI-thread `App`, entities, foreground/background
tasks, Center/Pane, left/right/bottom Dock/Panel, and modal Picker/delegate [ZE09].
A `Dock` holds panel entries, active panel index, open/restoration state, and zoom
layer state. Panels can move among left, bottom, and right; size state can hold a
pixel size or flex value and is persisted by panel key [ZE13].

`PaneGroup` is a recursive horizontal/vertical split tree. Its documentation says
panes retain tabs and capabilities across splits and resizing; the implementation
tracks active pane/focus and bounding boxes [ZE14]. This is a different model
from Halloy's pane grid and Rerun's tile tree, so “dock” is not treated as one
universal data structure.

GPUI actions are namespaced with JSON schema/documentation support [GP04]. Key
contexts support identifiers, key/value predicates, descendant relationships,
negation, and and/or composition [GP08]. Entity identity plus `notify()`
invalidates view subtrees; cached views require definite size and entity-backed
invalidation, and duplicate entity identities can collide internal state [GP05].
`UniformList` measures one designated item (index zero by default, with an API
to select another), assumes uniform height, and renders only the visible subset
under bounded scrolling [GP06]. It is not a variable-height grid solution
without additional work.

Zed's palette enumerates context-available actions, remembers previous focus,
performs bounded fuzzy matching in the background, ranks by usage, supports
aliases/interceptors, restores focus before dispatch, and offers change/add-
keybinding and Run controls [ZE07, ZE10]. SQLite history stores command names,
queries, and timestamps with a setting and deletion path [ZE11]. Privacy and
retention remain Nalar questions; no history database was inspected at runtime.

### 6.2 Display map and visible text layout

`DisplayMap` separates buffer content from inlay, fold, hard-tab, soft-wrap,
custom-block, crease, and highlight transforms [ZE15]. Snapshot synchronization
consumes buffer edits through inlay → fold → tab → wrap, then reads blocks. A
source comment requires obtaining the initial buffer snapshot **before**
subscribing, because snapshot synchronization can itself publish edits [ZE15].

Changing font/size, wrap width, or soft-wrap indent invalidates wrapping [ZE15,
ZE16]. `WrapMap` stores transforms in a `SumTree`. A full rewrap is synchronous below
100 total rows and uses a background task at 100 or more; the incremental path
compares pending update passes plus new rows with the same threshold. Initial
rewrap waits up to 5 ms and the update path up to 1 ms before continuing in the
background. Interpolated edits keep a usable snapshot while newer work settles
[ZE16]. The constants describe scheduling policy, not measured frame time.

`EditorElement` computes font metrics from rem size and lays out only its visible
display-row range; `layout_lines` requests highlighted chunks for that range
[ZE17]. Custom inline element widths can feed back into fold/wrap layout and
trigger another prepaint pass [ZE15, ZE17]. This is a concrete invalidation cycle
that Nalar should test rather than assume away.

GPUI `TextSystem` caches font resolution, metrics, raster bounds, and wrapper
data, with fallback stacks and generation invalidation; missing-glyph reports
are queued/deduplicated [GP07]. Documentation recommends background prewarming
because it may be expensive [GP07]. `LineWrapper` caches character widths per
font/size, works with grapheme boundaries, supports start/end/middle truncation,
and keeps an oversized first item intact on its own row [GP10]. Its break
iterator uses ICU's `LineSegmenter::new_for_non_complex_scripts`; that explicit
limitation must not be generalized into full complex-script shaping proof
[GP10]. Source tests exist but were not run.

### 6.3 Performance evidence

Zed profiling documents describe measurements and tools, not results reproduced
here [ZE06]. No Zed/GPUI application, editor, palette, profile, or benchmark was
run. Background rewrapping, visible-row layout, and caches are source mechanisms
only.

## 7. Lapce and Floem

### 7.1 Reactive workspace and local/proxy state

`WindowTabData` combines palette, main split, file explorer, panels, terminal,
source control, search, rename, progress, proxy, layout rectangles, and shared
`CommonData`; `CommonData` holds focus, keyboard focus/targets, config, commands,
proxy RPC, signals, and window geometry [LA24].
Lapce panels have serializable position/order/active/shown/maximized/size/
section state [LA19]. Workspace state covers local/SSH/WSL and split/panel/
breakpoints [LA07].

`Doc::apply_deltas` updates carets, styles, hints, diagnostics, completion/find
state, breakpoints, syntax edits, and proxy deltas; asynchronous responses use
revision checks [LA20]. This supports the local-UI/proxy pattern beyond the
historical `why-lapce.md` narrative [LA04], but does not prove freedom from races.

### 7.2 Screen composition, dock, and tabs

The workbench composes left panel, a center column containing main split above
bottom panel, and right panel [LA21]. The window tab stacks title, workbench, and
status as its base layer, then completion, hover, code action, rename, palette,
about, and alert overlays [LA21].

Panel containers support drag targets and resize handles. Source defaults are
250 px left/right and 300 px bottom, with 0.5 split ratios [LA19]. Resize logic
uses 150 px side-panel minimums and reserves space for the other side/center;
bottom uses a 100 px minimum and can toggle maximize near the available-height
limit [LA26]. When bottom is maximized, main split is hidden with `Display::None`
[LA21]. These are Lapce constants, not Nalar requirements.

Moving a panel repairs active indices and saves order [LA19]. Editor tabs can
contain Editor, DiffEditor, Settings, ThemeColorSettings, Keymap, and Volt
children. Serializable tab info retains active index/focus/children, and view
info exposes preview/modified state descriptions [LA22]. Tab content is keyed by
child ID; unconfirmed tabs are italic and dirty state changes the close icon
[LA21]. `EditorLocation` carries path, optional position/scroll offset, and
unconfirmed/same-tab controls; saved offsets are clamped to changed text [LA23].
Source tests exist but were not run.

### 7.3 Palette and asynchronous filtering

Palette prefixes select modes (`? / @ # > : <`) [LA08, LA09]. Run/input IDs
reject stale filtering replies, newer requests supersede older ones, and nucleo
matching aborts when the run changes [LA08]. Items carry filter text, score,
match indices, and locations [LA10]. Location-based items can preview; cancel
reloads config after theme/icon preview [LA08]. Page-next/page-previous are TODO,
and huge paste is marked as a possible performance issue in source [LA08, LA12].
Those are maintainer notes, not measurements.

### 7.4 Density, text, and Floem primitives

Lapce defaults include editor font 13 and line-height 1.5; UI font 13, header 36,
status 25, tab minimum width 100, and list line-height 25 [LA30]. Editor font and
UI font accessors clamp to 6–32; UI scale clamps to 0.1–4.0. Header/status height
is at least the UI font size, icon size zero falls back to font size, and palette
width defaults to 500 with a 100 minimum [LA28, LA29]. Editor line height below
5 is treated as a font-size multiplier, otherwise as an absolute value; the
result is rounded to the nearest integer and clamped to at least the font size
to prevent overlap [LA28]. Wrap styles are
none, editor width, and fixed pixel width. `WrapStyle` and its field comment out
wrap-column, while `defaults/settings.toml` still contains `wrap-column = 80`;
this is a source/configuration inconsistency, not evidence of supported wrap-
column behavior [LA28, LA30].

The editor container combines breadcrumbs, gutter/folding, content, sticky-header
space, and find UI [LA27]. Viewport changes update editor state and vertical
scrolling cancels completion; `ensure_visible` accounts for cursor-surrounding
lines and sticky-header height [LA27]. These are relevant to large-font behavior
but were not exercised.

Floem `VirtualList` mounts visible items, supports stable custom keys, index
selection, arrows/Home/End, and AccessKit listbox/option semantics [FL07].
`RopeText` exposes explicit UTF-8/codepoint/grapheme and CRLF boundary helpers
that require tests before reuse [FL08]. Box-tree documentation separates widget
state, spatial geometry, and a future render tree; it is not a layout engine,
uses coarse damage and loose AABBs, and separates hit slop from painted bounds
[FL05]. Focus documentation models navigation intents, spatial candidates,
groups, and pluggable policies [FL06]. Floem's README (**V**) says the project is
still maturing and breaking changes are possible [FL01].

### 7.5 Performance evidence

Floem benchmark source defines headless editor scenarios for scrolling, narrow
viewports, wrap changes, edits above/on screen, font-size changes, and off-screen
layout [FL09]. Dashboard documentation defines 300/3,000-row interaction,
instruction-count, wall-clock, memory, separate interaction checks, and visual-
fingerprint protocols; reported variance is a **V** project claim [FL04]. No
benchmark produced numbers in this study.

## 8. GridCraft (complex egui)

### 8.1 Engine-first command architecture

GridCraft documents an engine-first layered workspace with toolkit dependencies
restricted to layer 6+ [GR06, GR17]. Command metadata includes ID, label, menu,
shortcut, params, enabled, run, journal, and undoable [GR11]. `Session::execute`
is the common command path. It catches command panics and restores workbook and
history snapshots; only the outermost journaled command is recorded, and undo
groups can collapse nested changes into one step [GR18]. These mechanisms are not
a proof that all commands are correct or panic-free.

`DocState` holds `Arc<Workbook>`, calculation state, selection, undo/redo,
saved snapshot, revision, stable document UID, per-sheet selections, and trust
state [GR18]. History stores `Arc<Workbook>` snapshots, estimates retained bytes
while accounting for shared sheets/cells, and applies a 100-entry/128 MiB budget
while always retaining the latest entry, even if that entry exceeds the budget.
Journal caps are 10,000 entries/64 MiB; trimming removes oldest-side entries
toward half the applicable cap and also retains the newest entry [GR18]. These
are budget policies, not a measurement of total process memory.

### 8.2 Screen composition and ribbon density

The root UI draws an optional title bar. Backstage replaces everything below it;
otherwise the window contains ribbon, optional notice, optional formula bar,
optional status bar, sheet tabs, pivot/side panes, and a central grid, followed by
dialog/message/toast overlays [GR19].

The ribbon allocates 34 px when collapsed and 126 px when expanded. Its tab
rectangle is 32 px high and its expanded card is 88 px high, with the remaining
space accounted for by panel margins/allocation [GR21]. Contextual tabs appear only while their object is
selected. The card scrolls horizontally with independent offset per tab; overflow
arrows are 18 px wide and request a scroll step of 60% of visible width, minimum
60 px [GR21]. The source notes that the tab row itself can be wider than a narrow
window [GR21]. That is a large-text/narrow-window risk to test, not a claim that
the whole ribbon is responsive.

### 8.3 Virtual grid, frozen panes, and geometry caches

The worksheet is painted virtually rather than placing a million rows inside a
`ScrollArea`; it implements its own scrollbar and keeps scroll extent stable
during dragging [GR20]. Normal view paints up to four clipped quadrants for
frozen rows/columns [GR20]. `SheetLines` uses cached prefix-sum row/column
geometry, and the grid reuses line and conditional-formatting caches only while
the `Arc<Sheet>` identity is unchanged [GR14, GR20].

Scrolling supports smooth wheel/touch input, zoom, active-cell reveal, RTL
mirroring, and frozen-pane-aware visibility [GR20]. This substantiates a virtual
painting architecture, not the README's performance wording or a 60 fps/million-
row result. No workbook was opened and no frame was rendered.

### 8.4 Formula bar and large text

The formula bar automatically grows to five lines before scrolling. Drag expansion
allows up to 100 lines but caps at half the window and reserves room for status
(26 px), sheet tabs (32 px), column headings, and two grid rows [GR22]. One-line
height is `max(30 px, measured row height + 14 px)`, so larger fonts can increase
the bar instead of clipping every line [GR22]. Name box and action buttons stay
on the first line; the field scrolls, and layout/scroll identity follows cell
identity rather than sheet position [GR22].

Height follows the previous frame's measured line count and animates for 120 ms
when the target changes [GR22]. Drag release restores preview state and emits one
`view.expandFormulaBar` command, so one drag submits one command rather than a
command per pointer update [GR22]. These are useful patterns for multiline statistical input, but animation and reduced-motion
behavior were not tested.

GridCraft command search is much simpler than Zed/Lapce palettes: it filters
enabled commands by ASCII-lowercase substring, takes at most 40 results, supports
keyboard navigation, and uses a 320 px list [GR16]. It should not be described as
fuzzy, contextual, or usage-ranked.

### 8.5 Font discovery and fallbacks

On native targets, GridCraft scans system font directories on a background
thread so the first frame need not wait [GR23]. It caps a scanned font file at
64 MiB and a face at 16 family names. Until the scan completes, the font list
contains only standard names [GR23]. Aliases for the same file/index share font
data; missing bold/italic faces can fall back to regular and be synthesized.
Each role chain ends with egui's default proportional fonts for missing glyphs
[GR23]. Wasm reports no system fonts. System font licences remain separate, and
no font was copied.

### 8.6 Conflicting project documents and performance claims

The pinned README calls GridCraft alpha, estimates about 50% readiness, and says
very large workbooks and text in every script are next work [GR01]. `gaps.md`
contains two consecutive “Missing/Evidence” blocks for non-Latin text: the first
says CJK/Thai/Hebrew fallback landed and Arabic shaping/bidi has focused
regressions; the second still says CJK fallback and complex shaping are missing
and that Arabic/Devanagari UI shaping is absent [GR08]. The roadmap simultaneously
says PDF cannot carry non-Latin text, lists “text in every script” as a beta gate,
and records Arabic PDF work elsewhere [GR08, GR09]. These statements are preserved
as an internal documentation conflict; this study does not choose the newest or
most favorable one as verified fact.

Reported recalc timings, readiness percentages, parity counts, and benchmark
statements are **V** claims [GR01, GR08, GR09]. They were not reproduced and are
not a Nalar baseline.

## 9. Derived cross-application comparison

This table is **D**, a qualitative synthesis of the cited pins, not a usability
ranking.

| Concern | Patterns worth carrying into a Nalar question | Patterns not to generalize |
|---|---|---|
| Architecture | Separate shared shell/core, document/session state, display transforms, and query/cache state; use explicit invalidation and stable identities | Assuming one framework or one tree type fits every workspace |
| Screen composition | Title/command context, navigation, central document/result area, inspectors, status/progress, and overlays have distinct roles | Copying Rerun/Halloy/GridCraft chrome or pixel dimensions |
| Dock/tab behavior | Persist position/order/active/size/focus deliberately; repair indices after moves; distinguish preview, dirty, hidden, maximized, and pop-out states | Assuming restored layout restores data/session authorization or that every platform persists web layout |
| Density | Derive row/header/control metrics from typography and interaction needs; offer coherent comfortable/compact sets | Treating 20/24/32 px source constants as accessibility or Nalar standards |
| Large data | Window queries/rendering by visible range; use stable row IDs, overscan, spacers or prefix geometry, and actual-viewport settlement | Calling a full-table cache bounded, or treating uniform-list single-item measurement as a variable-height solution |
| Large text | Cache measurements by font/size/content revision; invalidate wrap/layout on font/width changes; preserve caret/anchor and complex-script boundaries | Assuming fallback fonts, grapheme iteration, or source tests prove all scripts and 100–300% scaling |
| Async work | Generation/run IDs, cancellation, stale-reply rejection, revisioned snapshots, old-reader consistency, and explicit loading/error/empty states | Claiming race freedom, non-blocking UI, or low memory without execution |
| Commanding | One typed registry can feed menus, shortcuts, palette, enabled state, journaling, and undo metadata; restore focus before dispatch | Treating a simple substring search as equivalent to contextual fuzzy palettes |
| Accessibility | Verify actual feature flags, roles/names, focus order, keyboard operation, and UIA tree in the target application | Inferring application accessibility from toolkit support or maintainer checklists |
| Performance | Define workloads and measure frame time, memory, idle CPU, startup, and interaction on named hardware | Using stars, vendor timings, source tests, or benchmark documentation as independent results |

An original, non-vendor schematic of the recurring separation is:

```text
+ title / menu / contextual command area -------------------------------------+
| navigation | document tabs and split central data/result views | inspector |
|            |                                                  | / context |
+ status / selection / progress / engine state -------------------------------+
         overlays: palette, dialog, menu, message, preview
```

This is **D**, not a proposed final Nalar screen and not traced from any image.

## 10. Conflict and non-equivalence register

| ID | Conflict or non-equivalence | Treatment in this study |
|---|---|---|
| X01 | Rerun shortlist says Apache-2.0; pinned workspace says MIT OR Apache-2.0 [RU13] | Use the precise dual licence; do not repeat Apache-only shorthand. |
| X02 | Halloy shortlist/README shorthand says GPL-3.0; manifest says GPL-3.0-or-later [HA03] | Record `or-later`; no code reuse. |
| X03 | COSMIC Files README says GPLv3; crate manifest says GPL-3.0-only [CF01, CF04] | Record `only`; do not silently broaden it. |
| X04 | libcosmic study HEAD differs from COSMIC Files' locked libcosmic revision [CF10] | Keep API and application dependency facts on separate pins. |
| X05 | Zed/GPUI API metadata can say `NOASSERTION`; Floem root says MIT while components/assets differ [ZE01, GP01, FL02, FL05, FL06] | Use repository manifests, licence texts, README, and component notices; no root-label blanket grant. |
| X06 | GridCraft's two non-Latin gap blocks and roadmap statements conflict about CJK/complex shaping and PDF coverage [GR08, GR09] | Preserve the contradiction; require direct target testing before any script-support claim. |
| X07 | GridCraft README/roadmap report readiness and performance while gaps list large-workbook and correctness limitations [GR01, GR08, GR09] | Treat numbers as vendor claims, not verified quality or Nalar targets. |
| X08 | Rerun streaming cache has refresh/old-reader behavior but explicitly caches the full table without filter pushdown [RU25] | Do not equate streaming or refresh with bounded memory. |
| X09 | Halloy documents restart for font changes [HA10], while Nalar C.3 requires live theme/accent/DPI updates | Raise a Nalar invalidation/relayout question; do not copy restart behavior. |
| X10 | libcosmic has feature-gated a11y delegation [CO12], but COSMIC Files disables default features and does not enable a11y [CF04] | Distinguish toolkit capability from application configuration; maintainer crash TODO is not a test result. |
| X11 | Rerun documents native per-app-ID layout persistence but not web persistence [RU09] | Keep platform persistence scope explicit. |
| X12 | AnovaCraft README describes reports/linked brushing, but only inventory was read [AN01] | No substantive UX, architecture, or quality conclusion. `variance` remains unstudied. |
| X13 | Source tests and benchmark docs exist across Zed/GPUI/Lapce/Floem/GridCraft/Rerun | Record their existence and protocols only; none was run or treated as independent evidence. |
| X14 | Lapce comments out wrap-column in `WrapStyle` and `EditorConfig`, but its default settings still contain `wrap-column = 80` [LA28, LA30] | Record the inconsistency; do not claim wrap-column is active or that the default file proves support. |

## 11. Proposed Nalar questions (N, not decisions)

These questions are inputs to A-008 and later existing APP tasks. They do not
replace C.3–C.6 acceptance criteria, assign implementation, or mark any behavior
as done.

| ID | Question to answer with a Nalar-specific design and test |
|---|---|
| N01 | Which state belongs to application preferences, project/document layout, dataset/query state, selection, and ephemeral cache? What may be persisted, for which platform/profile, with which migration and privacy rules? |
| N02 | How should comfortable and compact density be derived from font metrics, decimal-aligned tabular numbers, control target size, and 100–300% scaling rather than copied pixel constants? |
| N03 | What stable row identity and visible-range query API should the data grid use under sort/filter/edit? How are display indices mapped to model rows, and how do frozen headers, variable heights, overscan, and viewport settlement behave at the existing 1,000,000-row acceptance workload? |
| N04 | Which font/DPI/content/width revisions invalidate measurement, shaping, wrapping, row geometry, and scroll anchoring? What tests cover long unbroken values, CJK, Arabic, Devanagari/Thai, emoji, fallback fonts, and complex-script line breaking? |
| N05 | How do query generation IDs, cancellation, stale-response rejection, snapshot readers, and loading/error/empty states keep the UI responsive without claiming race freedom before stress tests? |
| N06 | What invariants govern dock/tab move, close, split, maximize, pop-out, focus restoration, active-index repair, minimum sizes, and persisted-layout migration? |
| N07 | Can one typed command registry supply menu, toolbar, context menu, shortcut, palette, enabled reason, handler, journal, and undo metadata, with `enumerate_actionable()` coverage as C.3e requires? How should palette ranking and history respect privacy? |
| N08 | Which roles, accessible names, focus order, keyboard paths, and UIA assertions are required for every grid/panel/palette control? How is the actual application feature configuration verified rather than inferred from a toolkit? |
| N09 | What named-hardware protocol will measure cold/warm startup, scroll/sort/filter, font scaling, frame-time distribution, peak/retained memory, and idle CPU? Which results become baselines only after repeated local/CI measurements? |
| N10 | How should multiline formula/option input grow while preserving a minimum visible grid, caret/selection visibility, IME behavior, keyboard operation, and reduced-motion behavior? |
| N11 | How should undo grouping and history/journal budgets account for retained copy-on-write data, large file inputs, secrets, passwords, and user content? What eviction behavior remains understandable to users? |
| N12 | What clean-room review is required before any future code or asset reuse, including component licences, notices, fonts, icons, datasets, and trademarks? Until then, is the pattern-only/no-asset boundary maintained? |

## 12. Source register

All URLs below contain full commit hashes. Blob SHA-1 values and actual reading
coverage are recorded in `docs/research/rust-desktop-apps.md`; temporary fetch
manifests are not deliverables and are not required to read this reference.

Blob IDs below are Git blob SHA-1 values, not commit hashes. Every URL is immutable
at the stated commit.

### Rerun

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| RU02 | `LICENSE-MIT` | `79a5d00638fcea84dd7c039c283838dee7707e77` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/LICENSE-MIT> |
| RU03 | `LICENSE-APACHE` | `11069edd79019f7dafbe3138841cf289209270dd` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/LICENSE-APACHE> |
| RU04 | `ARCHITECTURE.md` | `f37162b6c9626e4a002a20c74e6a8d1bfcca2cf1` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/ARCHITECTURE.md> |
| RU05 | `DESIGN.md` | `73aa9edbf838d9004472344be0cae9bb42f9d8ca` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/DESIGN.md> |
| RU06 | `docs/content/getting-started/how-does-rerun-work.md` | `6f1e83906b1a78061947a935d903ca77a4516411` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/getting-started/how-does-rerun-work.md> |
| RU07 | `docs/content/visualize/organization.md` | `b1127adba5541c30b6bafd2eec5ba9138aadb630` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/organization.md> |
| RU08 | `docs/content/visualize/customize-views.md` | `62275eee736c6d6db49fbe63017b9ada43011716` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/customize-views.md> |
| RU09 | `docs/content/visualize/inspect-recordings.md` | `5fbc1cf391ff7cc00e4443484287c55a4ac6cc58` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/inspect-recordings.md> |
| RU10 | `docs/content/visualize/performance.md` | `286c79a829d15f580b272a8afd5f370e9be3169b` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/performance.md> |
| RU11 | `docs/content/reference/types/views/dataframe_view.md` | `22d28f6d481ed2728a8a6dd50c13517de20fcb93` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/reference/types/views/dataframe_view.md> |
| RU12 | `docs/content/reference/types/views/text_log_view.md` | `d0d08a7a1472d805ea98d28d374ffecd2fb74f12` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/reference/types/views/text_log_view.md> |
| RU13 | `Cargo.toml` | `2b3b1a222c68624378b0d709a47de3d77f66c2de` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/Cargo.toml> |
| RU15 | `crates/top/re_viewer/src/navigation.rs` | `1e15f3000287cc5309952c099c5fc6015d6742f4` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/navigation.rs> |
| RU16 | `crates/panels/re_viewport/src/viewport_ui.rs` | `472e60fcb4e9fbc43c86f1afdbfea5748f3ce91a` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/panels/re_viewport/src/viewport_ui.rs> |
| RU17 | `crates/top/re_viewer/src/app_blueprint.rs` | `6ca0cec3c30a824915be365aa231d0aa322a6426` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/app_blueprint.rs> |
| RU19 | `crates/viewer_support/re_viewport_blueprint/src/container.rs` | `2c8a9cb89b472295e43e94fec7257f950870ff54` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/viewer_support/re_viewport_blueprint/src/container.rs> |
| RU20 | `crates/views/re_view_text_log/src/view_class.rs` | `237db8e37d26ace9fdcb9b165a12ec342ac3ec01` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_text_log/src/view_class.rs> |
| RU21 | `crates/views/re_view_text_log/src/text_log_navigation.rs` | `90b56df84faf41aadc47eff1207f7ef406588ba1` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_text_log/src/text_log_navigation.rs> |
| RU22 | `crates/views/re_view_text_log/src/text_log_query.rs` | `c234ab5c6b2c2af49e5ef57f66dada580d701e45` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_text_log/src/text_log_query.rs> |
| RU23 | `crates/views/re_view_dataframe/src/dataframe_ui.rs` | `a0df69cf20a50f676e9928987fa3bd6dfdbbbb73` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_dataframe/src/dataframe_ui.rs> |
| RU24 | `crates/viewer_support/re_dataframe_ui/src/datafusion_table_widget.rs` | `0bbb3f31e1ee584c313bf8dbfb5ccdd9e0748cbf` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/viewer_support/re_dataframe_ui/src/datafusion_table_widget.rs> |
| RU25 | `crates/viewer_support/re_dataframe_ui/src/streaming_cache.rs` | `32ae42529914b87700d92ae04b1b69459147d6e4` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/viewer_support/re_dataframe_ui/src/streaming_cache.rs> |
| RU32 | `crates/top/re_viewer/src/app/route_ui.rs` | `e1efec3a8198455a28b9863b4de20257654179c8` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/app/route_ui.rs> |
| RU33 | `crates/top/re_viewer/src/ui/top_panel.rs` | `3b6176a7a0f361ced40c308eb4c876135369ecaa` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/ui/top_panel.rs> |
| RU34 | `crates/ui_tools/re_ui/src/design_tokens.rs` | `2d4476ed4c5ff8bf2266566b0df4fde28c097ac7` | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/ui_tools/re_ui/src/design_tokens.rs> |

### Halloy

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| HA02 | `LICENSE` | `f288702d2fa16d3cdf0035b15a9fcbc552cd88e7` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/LICENSE> |
| HA03 | `Cargo.toml` | `cc0d8fa91ec2e6bc74fb0d754d70bc04b6c80c30` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/Cargo.toml> |
| HA05 | `docs/configuration/keyboard.md` | `e25b9e15ba0e33694c49c86dca622b733ae0aef1` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/keyboard.md> |
| HA06 | `docs/configuration/pane.md` | `66ecc1e17712b8b23e81e7f15f98e8db7e7f29ba` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/pane.md> |
| HA07 | `docs/configuration/sidebar.md` | `89720aa0bc757372371fa2809820bd04c7896820` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/sidebar.md> |
| HA08 | `docs/configuration/buffer.md` | `27b58a22e1df108fc72b4c9262e8d571d53efb68` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/buffer.md> |
| HA10 | `docs/configuration/font.md` | `6c1bba76850035d62206510e10007adea5614c89` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/font.md> |
| HA13 | `src/screen/dashboard.rs` | `c1a9174bea975372d9d5f509508fa3b6e24322af` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard.rs> |
| HA14 | `src/screen/dashboard/pane.rs` | `76116309fd681a421699ad4b874ed8d6c3c93bc1` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard/pane.rs> |
| HA15 | `src/screen/dashboard/sidebar.rs` | `bc2cc7aaf9b4f0c74da37697651829c237d38d19` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard/sidebar.rs> |
| HA16 | `src/buffer/scroll_view.rs` | `e524690dd4adec599cc924dc56a9a28ea70c0465` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/buffer/scroll_view.rs> |
| HA18 | `src/font.rs` | `a22d9cc2f88c2d65cde18d7e2ab60cbae94df3b7` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/font.rs> |
| HA20 | `data/src/config/buffer.rs` | `aeaee30c7ed404ae534a4984f15e36e174e8dde8` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/config/buffer.rs> |
| HA21 | `data/src/history/storage/cache.rs` | `66a9de9ccdeefd9aaafc3d4e7be04418ffdcecbf` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/history/storage/cache.rs> |
| HA22 | `data/src/history/model.rs` | `b65f4ea652c7e0c39df9cd9a1549634e88b79ffc` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/history/model.rs> |
| HA24 | `src/screen/dashboard/command_bar.rs` | `005702791e0f887328cbf3df4891e4ae1c4d2e3c` | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard/command_bar.rs> |

### libcosmic

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| CO01 | `README.md` | `eb738ea475fa9d1ad07ce883bec0779d2ad07806` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/README.md> |
| CO02 | `LICENSE` | `a612ad9813b006ce81d1ee438dd784da99a54007` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/LICENSE> |
| CO05 | `src/core.rs` | `2f606f357900600084ab3bc4585a09baf02cdcff` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/core.rs> |
| CO06 | `src/app/mod.rs` | `65059c8537d080268d850c65f1e0f7231b788922` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/app/mod.rs> |
| CO08 | `src/widget/responsive_container.rs` | `4560114ce405ed58ca8c6021a11ea0e1de22f247` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/responsive_container.rs> |
| CO09 | `src/widget/nav_bar.rs` | `1d1604631c377888ea93174b4aadf8c7be11d011` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/nav_bar.rs> |
| CO10 | `src/widget/table/model/mod.rs` | `93998f9f55ccc85ac0bdf8c98a12e22c71639624` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/table/model/mod.rs> |
| CO11 | `src/widget/table/widget/standard.rs` | `98fee87ae8768450e028a664f88ce056e4da9df7` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/table/widget/standard.rs> |
| CO12 | `src/widget/text_editor.rs` | `1d303faf45cbd5fb9685b74b34c8c32743b1d151` | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/text_editor.rs> |

### COSMIC Files

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| CF01 | `README.md` | `26857e956cd773340b72d240982e6365d5d8866f` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/README.md> |
| CF02 | `LICENSE` | `f288702d2fa16d3cdf0035b15a9fcbc552cd88e7` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/LICENSE> |
| CF03 | `TESTING.md` | `cb9ead2efd4cc0b9db28cc42d1418e34bd1f4377` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/TESTING.md> |
| CF04 | `Cargo.toml` | `5e8f5c24bee493cfdca5c1d501171b71e6f35041` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/Cargo.toml> |
| CF05 | `src/config.rs` | `0f6ecba52eff7c1a026a85a0d27cc4d280a236d9` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/config.rs> |
| CF06 | `src/key_bind.rs` | `d3ddd59fe00415b3797bac6fcb1d6a8b958f8378` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/key_bind.rs> |
| CF07 | `src/item/mod.rs` | `285ea7fb122c2ba0b2c514477ea0defc1b1af8ad` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/item/mod.rs> |
| CF09 | `src/tab.rs` | `b226b3985ccf4f919aa5ea5ea6e52e7e4594d259` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/tab.rs> |
| CF10 | `Cargo.lock` | `cdfa3b0a6f861b100717b7ff6a44516f024fc37a` | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/Cargo.lock> |

### Zed

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| ZE01 | `README.md` | `d193a3e91f001eb0d30f2ddce96dffb8f71498cd` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/README.md> |
| ZE02 | `LICENSE-GPL` | `cb82534a8de43d8e4b43c47486063bcd22411908` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/LICENSE-GPL> |
| ZE03 | `LICENSE-APACHE` | `461a0fe5ba20a096c281a2686da08fef79f534a3` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/LICENSE-APACHE> |
| ZE06 | `docs/src/performance.md` | `5ecb906289ebe45914c6ca1e96a275390ca8f887` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/performance.md> |
| ZE07 | `docs/src/command-palette.md` | `789e463d9c31da27298558cfe279765740456505` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/command-palette.md> |
| ZE09 | `docs/src/development/glossary.md` | `4b57a30d5bafad0431a8eeafb853586e4f2765dc` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/development/glossary.md> |
| ZE10 | `crates/command_palette/src/command_palette.rs` | `b08fe15656821de1f0ec96ac05c92f0d792ebf4d` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/command_palette/src/command_palette.rs> |
| ZE11 | `crates/command_palette/src/persistence.rs` | `3fb8c83c8335a16259355de84143d281c8839ac8` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/command_palette/src/persistence.rs> |
| ZE12 | `crates/command_palette/Cargo.toml` | `b228c083017e373ef875f49acf2137f90b6fd12b` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/command_palette/Cargo.toml> |
| ZE13 | `crates/workspace/src/dock.rs` | `aba52db7a237c33f96f0c0448971d81b80d195b8` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/workspace/src/dock.rs> |
| ZE14 | `crates/workspace/src/pane_group.rs` | `ebbb1236b4f05f8236817d39ee2c8a541ee6bd39` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/workspace/src/pane_group.rs> |
| ZE15 | `crates/editor/src/display_map.rs` | `0a6430c53f672ce3cdad931044daeff094554910` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/display_map.rs> |
| ZE16 | `crates/editor/src/display_map/wrap_map.rs` | `d37c75af1c9219e25a7f95a24ebb0efb11db2b9d` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/display_map/wrap_map.rs> |
| ZE17 | `crates/editor/src/element.rs` | `39b1c99528beffcae93e62b356db924745a01a8f` | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/element.rs> |

### GPUI

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| GP01 | `README.md` | `b54ace922d5e809edaf399a3d502019758db4be1` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/README.md> |
| GP03 | `LICENSE-APACHE` | `461a0fe5ba20a096c281a2686da08fef79f534a3` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/LICENSE-APACHE> |
| GP04 | `crates/gpui/src/action.rs` | `93c92d08a044addba69dbaafe7f19f7d1aa69aac` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/action.rs> |
| GP05 | `crates/gpui/src/view.rs` | `26f53cc77255543bde1902cda146b1a8c1f39d21` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/view.rs> |
| GP06 | `crates/gpui/src/elements/uniform_list.rs` | `48bc351d9dd014a4ff6975c32be55b861fc9c084` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/elements/uniform_list.rs> |
| GP07 | `crates/gpui/src/text_system.rs` | `331e9852d2654363aa06ab2fa9f2f2eea3958ed1` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/text_system.rs> |
| GP08 | `crates/gpui/src/keymap/context.rs` | `ebbbb6e79724d46762ec84f93194a074273752a8` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/keymap/context.rs> |
| GP09 | `crates/gpui/Cargo.toml` | `d456063ea42ad82b365301794b1ede470d1f4b9c` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/Cargo.toml> |
| GP10 | `crates/gpui/src/text_system/line_wrapper.rs` | `1074614e31d8f6d9e4bcf801582288cd883fada4` | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/text_system/line_wrapper.rs> |

### Lapce

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| LA02 | `LICENSE` | `261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/LICENSE> |
| LA03 | `Cargo.toml` | `195d4e559e9eda565cb8e68589bc139960173826` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/Cargo.toml> |
| LA04 | `docs/why-lapce.md` | `8ecfa5c6b6ab23a30dd0b2e8801cabd349134972` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/docs/why-lapce.md> |
| LA07 | `lapce-app/src/workspace.rs` | `7181ac0387d92d816693ee86ad12c2b023899408` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/workspace.rs> |
| LA08 | `lapce-app/src/palette.rs` | `1e59b278ea97bedc513766740098993c12ce35f8` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/palette.rs> |
| LA09 | `lapce-app/src/palette/kind.rs` | `8be63f590b56c714e23c1963939908669617277e` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/palette/kind.rs> |
| LA10 | `lapce-app/src/palette/item.rs` | `bd467fb0feecff150cc06f5023ea233bb216038f` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/palette/item.rs> |
| LA12 | `lapce-app/src/editor.rs` | `f421d9d182af287fec8313fda566345bd1ef3214` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor.rs> |
| LA19 | `lapce-app/src/panel/data.rs` | `903dbc03888198580c609a6cc23b14e0beec801e` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/panel/data.rs> |
| LA20 | `lapce-app/src/doc.rs` | `8cdcf07beee740641c7e026ee51764ce7690a720` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/doc.rs> |
| LA21 | `lapce-app/src/app.rs` | `eebc635d03b5bb90c6e35b6ef16f1a273f35ae73` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/app.rs> |
| LA22 | `lapce-app/src/editor_tab.rs` | `80a95457ba00b4c0557ebbfd9d1430eec7cd29c5` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor_tab.rs> |
| LA23 | `lapce-app/src/editor/location.rs` | `c6c4bc2edea9e55d849d1197e7c4ab958bc50a7f` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor/location.rs> |
| LA24 | `lapce-app/src/window_tab.rs` | `c5e8428a6562e5c5145795f4e93916916f4ae346` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/window_tab.rs> |
| LA26 | `lapce-app/src/panel/view.rs` | `d4f243e4787f0b35ced2bb287334a0fdb60cd8c2` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/panel/view.rs> |
| LA27 | `lapce-app/src/editor/view.rs` | `2b3b4ec6186bc699791eb3d485260bd99e80dcea` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor/view.rs> |
| LA28 | `lapce-app/src/config/editor.rs` | `5d6cb122762bb89a0f9edeae5637dd0e7cbdaa5f` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/config/editor.rs> |
| LA29 | `lapce-app/src/config/ui.rs` | `79b427b0de4ddc0432572d0b2ca802e9a1aea99d` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/config/ui.rs> |
| LA30 | `defaults/settings.toml` | `caa15ac92db55c2d6150e33ef4aed5940c0b945c` | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/defaults/settings.toml> |

### Floem

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| FL01 | `README.md` | `9666ed38e51a06ca73e1b9de562ab404e51f7105` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/README.md> |
| FL02 | `Cargo.toml` | `5a1053b9ff87aa1b4c7bdab644cc5e9d09710de7` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/Cargo.toml> |
| FL03 | `LICENSE` | `69a4a2540310fc84ce2ed6acaff45ef52ee927b7` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/LICENSE> |
| FL04 | `benches/README.md` | `fae34b4e8294d73957ee86051d738dcaeb5cadc3` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/benches/README.md> |
| FL05 | `crates/box_tree/README.md` | `18b1199e1c6a273b27c09a67ca07b399446386a1` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/crates/box_tree/README.md> |
| FL06 | `crates/focus/README.md` | `77de75c1c307def7b056c0bdca6964852f891f25` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/crates/focus/README.md> |
| FL07 | `src/views/virtual_list.rs` | `0187efed2b66f62dc1e55a369eb9068d6307707a` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/src/views/virtual_list.rs> |
| FL08 | `crates/editor_core/src/buffer/rope_text.rs` | `ec96c0024a5a05e0636d112db7eb57adce9df1b8` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/crates/editor_core/src/buffer/rope_text.rs> |
| FL09 | `benches/editor_screen_lines.rs` | `56986350496b167b0994bcca5336220a71f711d8` | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/benches/editor_screen_lines.rs> |

### GridCraft

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| GR01 | `README.md` | `6302ffb3660a38a4c4be843b6e51776439659026` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/README.md> |
| GR02 | `LICENSE-MIT` | `eba4152b77057d8aa93380b1f11a65cdbddf35a5` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/LICENSE-MIT> |
| GR03 | `LICENSE-APACHE` | `f433b1a53f5b830a205fd2df78e2b34974656c7b` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/LICENSE-APACHE> |
| GR04 | `NOTICE` | `f2a3f9492f64895b60f9af00e02bb51f4d346692` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/NOTICE> |
| GR05 | `ATTRIBUTION.md` | `ae273272b6c73149ecf7ebad0ddca77d7de2d40a` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/ATTRIBUTION.md> |
| GR06 | `docs/architecture.md` | `007266fa2ccdb3e339c864aff27334b4a18a8587` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/architecture.md> |
| GR08 | `docs/gaps.md` | `055b209a669a46be34a48a7389f983be86677d45` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/gaps.md> |
| GR09 | `docs/roadmap.md` | `62c38de3af94b5fa8c2a264db3e3eeb59f0306e9` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/roadmap.md> |
| GR10 | `Cargo.toml` | `b79fbd26d7d95954fe1693af27cfb3eeb087d92c` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/Cargo.toml> |
| GR11 | `crates/engine/src/cmd.rs` | `465a7cdec0351475f72b72dbd93c392a19d8fba8` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/engine/src/cmd.rs> |
| GR14 | `crates/ui-egui/src/grid/geo.rs` | `7786f40480e0a6a75dc4b80088eb9e3091f8e81d` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/grid/geo.rs> |
| GR16 | `crates/ui-egui/src/dialogs/command_search.rs` | `f87f69a65c57b7e927894df4e0022be85a575eb7` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/dialogs/command_search.rs> |
| GR17 | `xtask/src/layers.rs` | `9d6e40b744550e5bd86306bdb805cda3232a3f6a` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/xtask/src/layers.rs> |
| GR18 | `crates/engine/src/lib.rs` | `6a79ec8be04bdf81dfdd6588ed529710b90d6906` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/engine/src/lib.rs> |
| GR19 | `crates/ui-egui/src/app.rs` | `af63716391b9813148075f45a816c18d0db445c7` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/app.rs> |
| GR20 | `crates/ui-egui/src/grid/show.rs` | `f0cef2a360fb03287438c7bb3763fc8b718b577b` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/grid/show.rs> |
| GR21 | `crates/ui-egui/src/ribbon.rs` | `d42f912979e0328ce48f60853ae032a1ae3ef4c9` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/ribbon.rs> |
| GR22 | `crates/ui-egui/src/formula_bar.rs` | `181067c7863cdccff5fb3d20f74ff0902dcef497` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/formula_bar.rs> |
| GR23 | `crates/ui-egui/src/fonts.rs` | `9c083bccfc5f56b056a6ae47803165380b80857e` | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/fonts.rs> |

### AnovaCraft inventory

| ID | Pinned path | Git blob SHA-1 | Commit URL |
|---|---|---|---|
| AN01 | `README.md` | `440ce9646fca2d470e95f9162764aa00d857b3c0` | <https://github.com/anovacraft/AnovaCraft/blob/ccee63b81aebc988df7393beeff48f0831f0906d/README.md> |
| AN02 | `LICENSE-APACHE` | `261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64` | <https://github.com/anovacraft/AnovaCraft/blob/ccee63b81aebc988df7393beeff48f0831f0906d/LICENSE-APACHE> |
| AN03 | `LICENSE-MIT` | `6da1a81a7257a58931e9b50b52e5df1968c7308b` | <https://github.com/anovacraft/AnovaCraft/blob/ccee63b81aebc988df7393beeff48f0831f0906d/LICENSE-MIT> |
