# JASP and jamovi UX reference

- Task: A-005
- Research date: 2026-12-24
- Status: sourced reference study, not a Nalar design decision
- Related work: A-006, A-008, A-009, A-013, A-015, A-016, A-017, A-018, A-019,
  A-020, A-021, A-023, A-027, A-032, A-033, A-034, A-035, A-038, A-039, A-042,
  A-043, A-044, and A-045

## 1. Scope and evidence rules

This study compares documented JASP and jamovi experience patterns for statistical
data editing, analysis setup, live results, annotations, project interchange,
keyboard operation, accessibility, and localization. It does not compare numerical
correctness, select a statistical method, or reproduce either application.

The following evidence classes remain separate:

| Class | Meaning in this document | What it cannot prove |
|---|---|---|
| L — living official documentation | Current page fetched on the access date; documents vendor-described workflows and claims | That the described build was run here, that every page describes one release, or that Nalar implements the pattern |
| P — pinned source | Exact repository commit and blob read through the GitHub API | That a binary was built from that commit or that documentation describes every runtime behavior |
| H — historical documentation | Versioned article or manual retained to explain the origin of a pattern | That the feature, limitation, or shortcut remains unchanged in a current release |
| V — vendor self-report | Accessibility, privacy, security, roadmap, or conformance statement made by the vendor | Independent audit, independent usability evidence, or Nalar conformance |
| D — derived comparison | Cross-source synthesis explicitly identified as this study's interpretation | A measured usability result or a third-party requirement |
| N — proposed Nalar consequence | Question or verification candidate assigned to an existing later task | A selected token, framework, shortcut, file format, or implemented behavior |

### 1.1 Source snapshots and version boundaries

Four repository snapshots were identified for pinned documentation and licence
checks. The application pins are used for attribution and version context only;
no application implementation file was read for this study.

| Repository | Exact commit and commit date | Use in this study |
|---|---|---|
| `jasp-stats/jasp-desktop` | [`fda07087056fff7dead9e5490eb75d3367d81733`](https://github.com/jasp-stats/jasp-desktop/commit/fda07087056fff7dead9e5490eb75d3367d81733), 2026-12-23T11:27:36Z | Pinned licensing document only; the public JASP website source repository was not located in this pass |
| `jamovi/jamovi` | [`bd354f10ab3b50203f89c91828d606e831041faf`](https://github.com/jamovi/jamovi/commit/bd354f10ab3b50203f89c91828d606e831041faf), 2026-12-24T04:21:33Z, subject `Version 28.23` | Pinned licensing document only; the commit subject is not treated as a marketing release number |
| `jamovi/jamovi-docs` | [`3e1c121366669e0fdf1d47f1d6d30e73b23b8acb`](https://github.com/jamovi/jamovi-docs/commit/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb), 2026-05-21T07:15:43Z | Pinned RST user documentation and its licence; canonical rendered pages were also fetched |
| `jamovi/dev.jamovi.org` | [`52053964ea23b0e02ed1ad3ecb83c772d0ac6ca1`](https://github.com/jamovi/dev.jamovi.org/commit/52053964ea23b0e02ed1ad3ecb83c772d0ac6ca1), 2026-12-23T14:21:23Z | Pinned results-definition documentation only; no module implementation was inspected |

Version labels are deliberately **not** collapsed into one “current version”:

| Artifact | Label carried by that artifact |
|---|---|
| JASP Getting Started/How to Use page family | Site-labelled `0.19.3` in the fetched page metadata recorded for this study |
| JASP March 2026 VPAT | Product `0.96.0`, VPAT 2.5Rev INT, March 2026 |
| JASP FAQ citation | `JASP Team (2026), Version 0.99.0` |
| jamovi accessibility statement | `2.6.15` |
| jamovi desktop and Cloud VPATs | `2.7.38`, report date 17 August 2026 |
| jamovi application commit | Commit subject `Version 28.23`; no equivalence to `2.6.15` or `2.7.38` is inferred |

A living page can change after the access date. A pinned documentation commit can
also be older than the rendered page or the application. Claims below therefore
carry their source ID and evidence class instead of borrowing a version from a
different artifact.

### 1.2 Attribution, licences, and reuse boundary

The pinned [JASP licensing document](https://github.com/jasp-stats/jasp-desktop/blob/fda07087056fff7dead9e5490eb75d3367d81733/Docs/development/jasp-licensing.md)
identifies Desktop source as AGPL3+, Common and Engine source as GPL2+, the GUI
binary as AGPL3, and the engine binary as GPL2. The pinned
[jamovi licence](https://github.com/jamovi/jamovi/blob/bd354f10ab3b50203f89c91828d606e831041faf/LICENSE.md)
identifies electron, client, and server components as AGPL3, common and engine
components as GPL2+, and the separate `jmv` analyses project as GPL2+. These are
source facts, not legal advice or a relicensing of this repository.

The pinned [jamovi-docs licence](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/LICENSE)
is Creative Commons Attribution-ShareAlike 4.0 International. Attribution is to
the jamovi project and the contributors to `jamovi/jamovi-docs`. Changes here are
selection, paraphrase, reorganisation, cross-source comparison, and explicitly
labelled Nalar questions; no endorsement is implied. The `dev.jamovi.org`
repository API returned no licence identifier, so no licence is inferred for that
repository.

No third-party application implementation code, module code, image, font, icon,
or dataset is copied into this repository. Short names, documented shortcuts,
version identifiers, and numerical inference rules are reported as facts with
attribution; the discussion is otherwise paraphrased. JASP and jamovi source
availability does not make their code or assets permissively reusable.

### 1.3 Limits of the evidence

- No JASP or jamovi application was installed or run. No window was rendered, no
  shortcut was exercised, no project file was opened, and no export was produced.
- No usability study, task-time measurement, screen-reader test, contrast
  measurement, DPI test, performance benchmark, security audit, or numerical
  verification was performed.
- Documentation describes intended or reported behavior, not proof of usability.
  Statements such as “user-friendly”, “publication-ready”, or “accessible” remain
  vendor claims unless a separate test is identified.
- The JASP VPAT fetch covered chunks 0–4, through page 30 of 38; pages 31–38 were
  not reviewed. The jamovi desktop VPAT fetch covered chunks 0–5, through page 30
  of 75; the remaining pages were not reviewed. Only chunk 0 of the jamovi Cloud
  VPAT was reviewed. No whole-report conformance conclusion is drawn.
- The separate [JASP verification project](https://jasp-stats.github.io/jasp-verification-project)
  concerns cross-package numerical verification, not UX or usability evidence. It
  is not used to support any interface conclusion here.

## 2. Shared workflow shell and points of difference

### 2.1 Documented common pattern

Both products document a statistical workspace rather than a sequence of isolated
dialogs. The common pattern is: inspect or edit data, choose an analysis, assign
variables and options, see structured results update, select a result to recover
its options, add interpretation, and save or export the work.

| Pattern | JASP evidence | jamovi evidence | Derived boundary |
|---|---|---|---|
| Data and results coexist | Data view plus left options and right results; Edit Data returns to data [J01, L] | Spreadsheet on the left and results on the right [M01, L; M02, P+L] | A shell may use panes or modes, but must preserve context when switching among data, options, and output |
| Live option feedback | Results automatically update as inputs are specified [J01, L] | Results appear and update as options change [M02, P+L] | “Live” does not specify scheduling, cancellation, stale-result handling, or announcement policy |
| Output-to-options navigation | Clicking output restores the options that generated it [J01, L] | Clicking results returns to that analysis, including one created by a colleague [M02, P+L] | Navigation back to options is distinct from rerunning a method or discarding later output |
| Variable assignment | Analysis boxes and variable-type controls support correction and coercion [J01, L] | Variables are dragged into option roles; the descriptive guide also exposes Statistics and Plots tabs [M02, M11] | Drag and drop cannot be the only input route; every role needs a keyboard and command-palette route |
| Progressive disclosure | Modules, teaching analyses, advanced options, drag/R interfaces, and Data Library are documented [J01–J03] | Analysis ribbon, module library, optional syntax mode, and optional Rj editor are documented [M10, M16] | Advanced capability may be revealed progressively, but essential functions and status must remain discoverable |
| Interpretation and sharing | Annotation, reordering, duplication, APA-oriented copying, HTML export, and plot export are documented [J01, J02] | Annotations accompany analyses; tables/plots can be copied and `.omv` saves data, analyses, and results together [M01, M02] | User interpretation, generated output, and exported representations need distinct identities and accessibility checks |

This is a **derived comparison (D)**, not a usability ranking. Neither source set
provides a controlled comparison of learning time, error rate, or user preference.

### 2.2 Important differences

JASP's living getting-started material emphasizes three variable types, import
inference with an asterisk for analysis-driven coercion, a Data Library with both
CSV and annotated project choices, and modules. Its historical articles show
parallel drag-and-drop and R interfaces for filters and computed columns [J01,
J10, J11].

jamovi's pinned manual separates **data type** from **measure type**, distinguishes
raw data variables from computed and transformed variables, documents reusable
transforms, and describes import-update templates that retain a setup while
replacing rows [M03–M09]. These are different information models, not interchangeable
labels for one generic “variable type” dropdown.

## 3. Data semantics, inference, and missing values

### 3.1 JASP inference and coercion are visible state changes

The [JASP Getting Started page](https://jasp-stats.org/getting-started/) documents
Nominal, Ordinal, and Scale types and the following automatic assignment rules
[J01, L]. The scale threshold is configurable; the documented default is 10.

| Input observed after missing-value handling | Documented inferred type |
|---|---|
| Exactly 2 unique integer values | Nominal |
| 3–10 unique integer values | Ordinal |
| 1 or more than 10 unique integer values | Scale |
| Any decimal value | Scale |
| Nonnumeric data with 1–2 or more than 10 unique values | Nominal |
| Nonnumeric data with 3–10 unique values | Ordinal |

The same page documents blank cells, `NaN` (printed as `Nan` on that page), a period, a space, and custom codes as
possible missing-value representations. Manual type changes are possible. Choosing
Scale in the data view can turn nonnumeric values into missing values, while an
analysis can enforce a required type and mark the coercion with an asterisk.

**N candidate:** inference and overrides should be inspectable, and reversible where the
underlying values are preserved, rather than silent truth. A later data-inspector task must decide how to expose the inferred
type, manual override, analysis-required type, coercion, missing sentinel, and the
number of affected cells. These JASP thresholds are evidence about JASP, not proposed
Nalar defaults.

### 3.2 jamovi separates storage and measurement semantics

The pinned [Data Variables documentation](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/data/data_1_overview_data_variables.rst)
defines the following axes [M03, P+L]:

| Axis | Documented values | UX significance |
|---|---|---|
| Data type | Integer, Decimal, Text | Storage and editing constraints; the pinned page says native date/time is not supported at that snapshot |
| Measure type | Continuous, Ordinal, Nominal, ID | Analytical meaning, level handling, ordering, and identifier treatment |
| Missing values | Blank cells plus user-defined numeric rules | Sentinel values such as -99 or 9999 remain real values until explicitly declared missing |
| Levels | Labels, ordering, and retained unused levels | Displayed categories and analysis output can differ from the underlying codes |

The page says some combinations are invalid and gives Text+Continuous and
Decimal+Nominal as examples. It does not provide a complete validity matrix in the
reviewed text. Its percentage example also uses the confusing phrase “Nominal with
an Ordinal measure type”. This study therefore does not invent a full allowed-type
matrix or silently correct that wording; runtime verification would be required.

**N candidate:** A-015/A-016/A-017 should evaluate separate storage and measurement
metadata, explicit invalid combinations, level labels/order, user-missing rules,
and an inspector that explains why an analysis accepts or rejects a variable. No
JASP or jamovi category name automatically becomes a Nalar enum.

## 4. Derived data, filters, and import-update workflows

### 4.1 Keep raw, computed, transformed, and filtered state distinct

jamovi's pinned documentation provides the clearest comparison [M04–M08, P+L]:

| Concept | Documented behavior | Derived design question |
|---|---|---|
| Data variable | Raw column loaded or entered by the user | Can the original value and provenance always be inspected? |
| Computed variable | A formula-derived column, described as suited to one-off calculations | Are formula, inputs, output type, errors, and dependencies visible? |
| Transformed variable | A second column linked to an unchanged source and a reusable transform | Can one rule be shared without overwriting source data, and can impact be reviewed? |
| Recode conditions | Conditions are evaluated in order and the first matching condition wins | Is ordering explicit, deterministic, tested, and explained when conditions overlap? |
| Row function versus V-function | Row functions calculate per row; V-functions calculate over a whole variable and may support grouping | Does the UI expose evaluation scope instead of hiding it in a function prefix? |
| Filter | Includes or excludes rows without deleting them; filters can be toggled | Are inclusion, expression, enabled state, scope, and affected analyses visible without relying on colour? |

JASP's historical 0.9 filtering article describes click, drag-and-drop, and R
filter interfaces, including group-specific filtering [J10, H]. Its historical
0.9.1 computed-column article describes drag-and-drop and R column creators and
shows that generated R can be inspected [J11, H]. These articles explain the
pattern's origin but do not establish current shortcuts, supported functions, or
current limitations.

### 4.2 Filter dependency conflicts must not be normalized away

Two pinned jamovi pages disagree about whole-column statistics in filters:

- The spreadsheet manual shows V-functions in filter expressions and explains that
  separate filters cascade, so a later filter can use only rows allowed by an earlier
  one [M08, P].
- The dedicated filtering page says V-functions cannot be used directly because
  changing the filtered rows would change the statistic and create a circular
  calculation; it recommends freezing the statistic in a computed column first
  [M07, P].
- The dedicated page also calls multiple filters independent and toggleable, which
  does not by itself specify the spreadsheet manual's cascade semantics [M07, P].
The reviewed sources do not establish a publication chronology for these pages, so
this study does not label one as older or newer.

**D conclusion:** “non-destructive filter” is not enough to define behavior. The
dependency graph, evaluation order, grouping scope, cycle handling, and meaning of
multiple filters remain unresolved source questions. See X02 and X03 below.

**N candidate:** A-017/A-021 should require an explicit dependency and invalidation
model, deterministic cycle detection, a visible frozen-statistic alternative, and
tests for overlapping recodes, grouped statistics, toggled filters, chained filters,
and per-analysis scope. This study does not choose either jamovi interpretation.

### 4.3 Import-update is destructive even though filtering is not

The pinned [Updating Data manual](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/usermanual/um_5_updating_data.rst)
documents a different operation [M09, P+L]:

1. Importing into an existing dataset deletes all existing rows.
2. Columns are matched by their original names; existing data and measure types are
   retained, and unmatched new columns are appended.
3. Filters, computed variables, transforms, and analyses then update.
4. Multi-file import stacks rows vertically and adds a `source` column; the manual
   says horizontal combination is unavailable at that snapshot.
5. An `.omt` template contains columns and setup but no rows, and its analysis
   results are blank until data are imported.

**N candidate:** A-018/A-039/A-042 should distinguish open, replace-data import,
append/stack, filter, and template application. Replacement needs explicit
confirmation, schema matching preview, provenance, undo/recovery, and a clear warning
that existing rows will be deleted. A template must not be represented as already
containing results. None of these behaviors is implemented by A-005.

## 5. Analysis state, structured output, projects, and trust

### 5.1 Live results need an explicit state model

Both products promise immediate or automatic updates [J01, M02]. Neither workflow
page specifies the complete state machine needed for a responsive desktop client.

**N candidate:** A-020/A-021/A-023/A-034 should evaluate idle, validating, running,
cancelled, stale, failed, and current states; request versioning; cancellation;
coalescing; dependency-based invalidation; and preservation of the last valid result.
Selecting output to edit options must restore the correct option snapshot without
silently rerunning unrelated analyses. Changing display language must not rerun a
statistical method.

The jamovi desktop VPAT says intermediate analysis changes are not announced because
they can occur at high frequency [M14, V]. That is a vendor design statement, not a
Nalar decision. A-032 must test a polite final-status strategy, actionable errors,
and avoidance of a stream of intermediate live-region announcements.

### 5.2 Structured results and invalidation are separate concerns

The pinned [jamovi results-definition documentation](https://github.com/jamovi/dev.jamovi.org/blob/52053964ea23b0e02ed1ad3ecb83c772d0ac6ca1/src/content/docs/reference/api/results-definition.md)
describes specification `jrs: '1.1'` and Table, Image, Group, Array, Output,
Preformatted, Text, Html, and Svg result elements. It says Notice is created from R
rather than declared in the YAML file. It also documents visibility bindings and
`clearWith` invalidation [D01, P+L].

These are module-authoring facts, not a proposal to adopt YAML, R, or jamovi's
result schema. They suggest two questions for A-023/A-027: which structured block
types Nalar needs, and which option/data dependencies invalidate each block. The
existing Nalar KIM v1 contract remains the authority for current contract work;
A-005 does not modify it or mark AGEN-2 adoption complete.

### 5.3 Projects, templates, syntax, and annotations are not interchangeable

| Artifact or mode | Documented evidence | Boundary for later evaluation |
|---|---|---|
| JASP `.jasp` versus CSV | Data Library offers data-only CSV or a `.jasp` file that also holds analyses and interpretations [J01, L] | Distinguish raw data portability from an annotated, reproducible project |
| jamovi `.omv` | Data, analyses, and results save together [M01, L] | Define versioning, provenance, stored-result freshness, and forward/backward compatibility through tests |
| jamovi `.omt` | Setup and columns without rows; results blank until import [M09, P+L] | Keep template specification separate from data and generated output |
| JASP syntax mode | Historical 0.17/R-syntax articles describe two-way R and GUI editing with Ctrl/Cmd+Enter [J04, J05, H] | Do not treat historical exclusions or shortcuts as current; any two-way editing needs conflict and provenance rules |
| jamovi syntax mode | Produces equivalent R for analyses, but the provided syntax does not include data import [M10, P+L] | “Reproducible syntax” may still omit data acquisition and environment details |
| jamovi Rj | Optional module runs R and returns output to the results panel; system-R sharing can require the same packages [M10, P+L] | Optional code capability must not become a hidden requirement for basic workflows |
| Annotations | Both products place user interpretation alongside generated results [J01, M01, M02] | Preserve authorship, stable identity, language, formatting, and export behavior separately from generated blocks |

**N candidate:** A-018/A-023/A-027/A-042/A-043 should define what is saved, what is
recomputed, what is only cached, and how a recipient can verify freshness. APA-oriented
copying is a documented feature, not proof that every Nalar table, chart, annotation,
or export will satisfy a publication or accessibility requirement.

### 5.4 Modules and file-supplied code cross a trust boundary

The jamovi FAQ says an `.omv` file can contain Rj code, shows an allow-code warning,
and leaves already generated results visible when code execution is declined; those
analyses then do not update [M16, V]. JASP's FAQ describes a Windows sandbox around
R with filesystem and network restrictions [J09, V].

These are vendor statements, not independent audits and not evidence about other
platforms or Nalar. **N candidate:** the existing framework, file, integration, and
licence owners should evaluate default-deny execution for untrusted project code,
visible code inspection and permission, least-privilege filesystem/network access,
module provenance, and clear stale-result labeling. A-005 does not select a sandbox
or declare project files safe.

## 6. Keyboard, accessibility, and localization

### 6.1 JASP reports substantial limitations

The [JASP accessibility statement](https://jasp-stats.org/accessibility/) links the
March 2026 VPAT [J07, J08, L+V]. In the reviewed pages 1–30 of 38, the report identifies
product `0.96.0` and records, among other findings:

- limited or unsupported screen-reader support in relevant criteria;
- only partial keyboard support and keyboard-trap findings;
- missing or incomplete alternative text, name/role/value information, relationships,
  and accessible error information in relevant rows;
- timing and auto-scroll limitations;
- partial plot-contrast and hover/focus-tooltip support; and
- missing keyboard-navigation support documentation in the reviewed Section 508 rows.

The existence of Alt-key tips or keyboard navigation in other JASP articles [J04, H]
must not be rewritten as WCAG conformance or screen-reader support. The VPAT is a
vendor report, only part of it was reviewed, and it says nothing about Nalar.

### 6.2 jamovi's broad statements coexist with partial ratings and a roadmap

The [jamovi accessibility statement](https://www.jamovi.org/accessibility.html) says
most of jamovi `2.6.15` works with NVDA/JAWS and that the entire interface can be
operated by keyboard [M12, V]. The same page lists roadmap items: annotation keyboard
shortcuts for December 2026, plot text descriptions and tagged PDF export for January
2027, while HTML export is described as already tagged. Roadmap dates are plans, not
verified delivered features.

The desktop VPAT for `2.7.38`, dated 17 August 2026, adds nuance in the reviewed pages
1–30 of 75 [M14, V]:

| Topic | Vendor-reported limitation in the reviewed pages |
|---|---|
| Keyboard | Partially Supports because some result-text formatting options are not keyboard accessible |
| Timing | Notifications typically last four seconds; hover extends them, but keyboard/assistive-technology users may lack an equivalent way to extend them |
| Images of text | Partially Supports; tabular alternatives are available where possible, with a Q-Q-plot exception and a recommendation to use an NVDA AI content describer |
| Reflow | Partially Supports; the options panel has a minimum width, requires horizontal scrolling below 600 CSS pixels rather than the stated 320-pixel target, and limits zoom on small screens |
| Multiple ways | Partially Supports; no table of contents for navigating many analysis results |
| Status messages | Intermediate analysis changes are not announced because of their high frequency |

An AI-generated description is not treated here as equivalent to an authored text
alternative or underlying data table. The VPAT's ratings and remarks are reported as
written; this study does not recalculate conformance. Only chunk 0 of the separate
Cloud VPAT was reviewed, so desktop findings are not automatically extended to every
hosted flow [M15, V].

### 6.3 The keyboard guide itself needs conflict testing

The [jamovi keyboard guide](https://www.jamovi.org/accessibility-guide.html) documents
Alt key paths, arrows, Escape, F2, F3, Tab, and a screen-reader focus-mode caveat
[M13, L+V]. It also contains mappings that cannot be copied as one consistent registry:

- the layout overview assigns Variable Setup to Alt+E, while the ribbon reference
  assigns Alt+E to the Edit tab;
- the overview assigns Variable List to Alt+D, while the ribbon reference assigns
  Alt+D to the Data tab and Alt+V to the Variables tab;
- the overview assigns Analysis Options to Alt+LeftArrow, while the frequently-used
  actions table says Edit Analysis Options is Alt+RightArrow; Alt+RightArrow is also
  documented for the Analyses Results List; and
- it tells NVDA/JAWS users to use focus mode (Insert+Space) when focus behavior in
  the spreadsheet or variable list is problematic.

Some entries might be context-dependent or might distinguish a chord from a sequence,
but the page does not resolve every apparent collision. **N candidate:** A-038 must
use one typed command registry with context, enabled state, unique shortcuts, and
tests across menu, toolbar, context menu, palette, and keyboard. A-032/A-035 must
verify focus order and return, visible focus, no traps, non-drag alternatives, and
actual screen-reader behavior rather than copying these bindings.

### 6.4 Localization includes output, not only chrome

JASP's [translation guidelines](https://jasp-stats.org/translation-guidelines/) describe
Weblate components split between QML interface strings and R output strings, glossary
use, introductory statistical terminology, capitalization conventions, formal address,
developer review, weekly file updates, nightly builds, and release inclusion [J06, L].
This is a documented workflow, not evidence that every translation is complete or
correct.

**N candidate:** A-032 should evaluate separate UI and generated-output catalogs,
stable message IDs, glossary review, statistical terminology, plural/formal-address
rules, long Indonesian and English strings, numeric locale, and exported-language
metadata. Variable names, user annotations, and statistical identifiers must not be
translated accidentally. C-002.3 already defines optional per-block `text_id` JSON
pointer mapping while base strings remain English; Issue #61 tracks AGEN-2 adoption,
so this study does not claim bilingual builders, UI, renderer, or formatter support.
Language switching must not rerun methods.

## 7. Conflict and uncertainty register

The following items remain open rather than being resolved by preference:

| ID | Conflict or uncertainty | Treatment in this study |
|---|---|---|
| X01 | JASP pages, FAQ, and VPAT carry `0.19.3`, `0.99.0`, and `0.96.0`; jamovi artifacts carry `2.6.15`, `2.7.38`, and commit subject `28.23` | Cite each artifact's own label and date; do not call any one label the universal current version |
| X02 | jamovi spreadsheet manual shows V-functions in filters; dedicated filtering page prohibits them because of circularity [M07, M08] | Preserve both; require explicit dependency/cycle semantics and runtime evidence before choosing behavior |
| X03 | Spreadsheet manual describes cascading filters; dedicated page describes independent toggleable filters without fully specifying composition [M07, M08] | Do not infer order, independence, or statistic scope; test chained and toggled filters |
| X04 | jamovi keyboard guide contains apparent Alt+D, Alt+E, and arrow-key collisions [M13] | Do not copy bindings; require a context-aware registry and uniqueness tests |
| X05 | Broad jamovi keyboard/screen-reader statements coexist with partial VPAT rows and roadmap items [M12–M14] | Report both; do not convert vendor statements into independent conformance evidence |
| X06 | jamovi Data Variables gives invalid-combination examples but not a full matrix, and its percentage example mixes terminology [M03] | Do not invent the matrix; verify exact accepted combinations in the target implementation |
| X07 | jamovi VPAT marks Timing Adjustable as Supports while noting that keyboard users may be unable to extend notifications [M14] | Preserve the rating and remark together; test an equivalent keyboard mechanism independently |
| X08 | JASP historical syntax/filter/compute articles describe old releases and then-current exclusions [J04, J05, J10, J11] | Use for pattern history only; reverify any current capability before citing it as current |
| X09 | jamovi filtering preserves rows, whereas import into an existing dataset deletes existing rows [M07, M09] | Treat as different commands with different confirmation, undo, and communication requirements |

## 8. Consequences and open decisions for Nalar

Every row below is **N — proposed consequence**, not an adopted requirement or a
reassignment of ledger ownership. Existing tasks must decide and prove their own scope.

| Area and existing owner | Reference input | Evidence still required |
|---|---|---|
| Synthesis and framework — A-008/A-009 | Shared data-options-results workflow; progressive disclosure; no vendor visual metrics adopted | Reconcile with A-002/A-003/A-004 and prototype actual Rust framework capabilities; this study selects neither tokens nor framework |
| Shell and analysis flow — A-013/A-019/A-020/A-021/A-033 | Output-to-options navigation, document context, Guided/Expert possibilities, resizable panes | Context restoration, option snapshots, catalogue search, validation, run/cancel/stale states, saved layouts, reflow, and mixed-DPI tests |
| Grid and inspector — A-015/A-016 | Separate storage/measure semantics, inference, overrides, missing sentinels, level metadata | Virtualized grid plus accessible inspector; explain inferred/coerced/invalid states without silent data loss; test large data in A-034 |
| Compute/recode/filter — A-017 | Raw versus derived columns, reusable transforms, first-match recodes, non-destructive filters, unresolved V-function conflict | Formula keyboard access, dependency graph, cycle detection, evaluation scope/order, impact preview, Undo/Redo, and deterministic tests |
| Import/files/recovery — A-018/A-039/A-042 | Data-only versus project files, destructive replace-import, vertical stacking, source provenance, blank templates | Import preview, explicit replacement confirmation, schema mapping, recovery, project versioning, template-versus-result distinction, and locked/long-path handling |
| Output and export — A-023/A-024/A-025/A-027/A-043 | Structured blocks, annotations, output-to-options links, APA-oriented copying, accessible export concerns | Stable block identity, editorial cards, chart alternatives, freshness, localization, TSV/HTML/PNG/LaTeX/HTML/PDF behavior, and real Office/export tests |
| Commands and input — A-038/A-035 | Documented key-path and shortcut conflicts; drag-and-drop alternatives | One typed registry, unique context-aware shortcuts, command palette, focus return, non-drag routes, and end-to-end keyboard tests |
| Accessibility — A-032/A-035 and P-022 | JASP limitations; jamovi partial ratings, notification/reflow/navigation issues, roadmap, and focus-mode caveat | UIA names/roles/order, visible focus, no traps, status/error announcements, text scaling, high contrast, reflow, plot alternatives, tagged export, and honest Narrator/screen-reader evidence |
| Localization — A-032 | Separate UI/output catalogs and glossary/terminology workflow; existing C-002.3 contract | Exhaustive Indonesian/English messages, stable IDs, pseudo-localization, user-content preservation, export language, and proof that switching language does not recompute |
| Modules and untrusted code — A-009/A-036/A-037/A-039 | Optional module/R capabilities and vendor allow-code/sandbox statements | Threat model, default-deny policy, provenance, inspection/permission UI, least privilege, stale cached results, and licence review; no sandbox selected here |
| Performance — A-034 and P-023 | Live updates and high-frequency intermediate output | Measure scheduling, cancellation, memory, idle CPU, large grids, and chart rendering in Nalar; no vendor performance number is imported |
| Icons and motion — A-044/A-045 | Type/coercion/filter/status indicators and frequently changing output | Licensed Nalar icons, non-colour cues, reduced motion, and restrained status transitions; no third-party asset or animation copied |
| Numerical verification — P-011/P-012/P-013 and AGEN-2 method tasks | JASP verification project is a separate numerical concern | Independent reference data and method verification remain outside A-005; no UX source is numerical correctness evidence |

## 9. Verification performed for this study

- Official live pages were fetched on 2026-12-24. Full-page claims are limited to the
  pages and chunks identified in the source register; search-result snippets were used
  for discovery, not as sole evidence for a substantive claim.
- Exact commit and blob pins were read through the GitHub API. Selected raw pinned
  jamovi RST files, the results-definition Markdown file, and all three registered
  licence documents were downloaded outside Git to `/tmp/a005-sources` for phrase and
  attribution checks. Those temporary files are not a second source of truth.
- The pinned jamovi documentation was checked for the data/measure distinctions,
  first-match recode rule, original-source preservation, blank missing values,
  destructive import-update behavior, blank templates, omitted data-import step in
  syntax mode, and the dedicated filtering page's circularity warning.
- A local documentation probe checks required sections, evidence labels, exact pins,
  canonical URLs, conflict warnings, ownership boundaries, source-register coverage,
  and representative facts against those temporary pinned snapshots. It also rejects
  fenced code blocks and embedded images in this reference. For this source snapshot,
  it passed 361 assertions, recomputed 14 blob SHA-1 values, and checked 31 canonical
  URLs. It must be rerun after any subsequent edit and remains a local precheck, not
  a GitHub Actions acceptance result.
- Markdown lint and Git whitespace checks are separate local prechecks. Authoritative
  Rust compilation, tests, clippy, typos, Markdown, and guard results must come from
  GitHub Actions on the exact final head and subsequent merged `main` commit; their
  run IDs belong in the ledger, journal, and PR evidence rather than being implied here.
- This was documentation research only. It produced no application run, rendered-UI
  claim, accessibility conformance claim, numerical verification, or implementation.

## 10. Source register

All sources below were accessed on **2026-12-24**. “Live” means the rendered page was
fetched; “pin” means the exact source was read at the registered commit. A dash means
no source pin is claimed. Partial PDF coverage is stated explicitly.

### 10.1 JASP sources

| ID | Subject and access | Canonical source | Exact pinned source / blob |
|---|---|---|---|
| J01 | Getting Started; data, inference, missing values, live options; L, full page | [jasp-stats.org/getting-started](https://jasp-stats.org/getting-started/) | — |
| J02 | How to Use; tutorials and export features; L, chunks 0–3 | [jasp-stats.org/how-to-use-jasp](https://jasp-stats.org/how-to-use-jasp/) | — |
| J03 | Goals and teaching-guide design claims; L, full pages | [Our Goals](https://jasp-stats.org/about/) and [teaching guide article](https://jasp-stats.org/2025/04/12/discovering-statistics-using-jasp-a-teaching-guide/) | — |
| J04 | JASP 0.17 keyboard/syntax release article; H, full page | [Introducing JASP 0.17](https://jasp-stats.org/2023/01/26/introducing-jasp-0-17-syntax-mode-keyboard-navigation-acceptance-sampling-and-more/) | — |
| J05 | R syntax mode article; H, full page | [R Syntax Mode in JASP](https://jasp-stats.org/2023/03/06/r-syntax-mode-in-jasp-the-first-button/) | — |
| J06 | Translation components, conventions, and publication flow; L, chunks 0–1 | [Translation guidelines](https://jasp-stats.org/translation-guidelines/) | — |
| J07 | Accessibility statement and March 2026 report link; L, full page | [Accessibility](https://jasp-stats.org/accessibility/) | — |
| J08 | JASP `0.96.0` VPAT; V, chunks 0–4, pages 1–30 of 38 only | [March 2026 VPAT PDF](https://jasp-stats.org/wp-content/uploads/2026/03/VPAT_JASP_2.5R_INT_March2026v2.pdf) | — |
| J09 | FAQ citation `0.99.0`, formats, licence summary, Windows sandbox claims; V/L, full page | [FAQ](https://jasp-stats.org/faq/) | — |
| J10 | JASP 0.9 click/drag/R filters and split-by filtering; H, chunks 0–1 | [How to Filter Your Data in JASP](https://jasp-stats.org/2018/06/27/how-to-filter-your-data-in-jasp/) | — |
| J11 | JASP 0.9.1 drag/R computed columns; H, full page | [How to Compute Columns in JASP](https://jasp-stats.org/2018/12/18/how-to-compute-columns-in-jasp/) | — |
| J12 | Numerical verification scope exclusion; L | [Verification-project article](https://jasp-stats.org/2021/02/03/the-jasp-verification-project/) and [verification site](https://jasp-stats.github.io/jasp-verification-project) | — |

### 10.2 jamovi workflow, accessibility, and developer sources

The jamovi-docs pin for every M02–M11 row is commit
`3e1c121366669e0fdf1d47f1d6d30e73b23b8acb`; D01 uses its own registered commit.

| ID | Subject and access | Canonical source | Exact pinned source | Blob SHA-1 |
|---|---|---|---|---|
| M01 | Getting Started; spreadsheet/results, annotations, `.omv`; L, full page | [jamovi.org/getting-started](https://www.jamovi.org/getting-started.html) | — | — |
| M02 | Analyses; options, live results, output navigation, copying; P+L | [Analyses](https://docs.jamovi.org/usermanual/um_3_analyses.html) | [um_3_analyses.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/usermanual/um_3_analyses.rst) | `a1e80df7f32a1c39bce9935dcda1a9288cab7782` |
| M03 | Data Variables; types, missing values, levels; P+L | [Data Variables](https://docs.jamovi.org/data/data_1_overview_data_variables.html) | [data_1_overview_data_variables.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/data/data_1_overview_data_variables.rst) | `c504856402a2c7a9da0d829d6063272b53156001` |
| M04 | Data overview; raw/computed/transformed/filter distinctions; P+L | [Overview](https://docs.jamovi.org/data/data_overview.html) | [data_overview.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/data/data_overview.rst) | `3843461b1bd94a3ca0eacd1553d6d895a79cdae6` |
| M05 | Computed Variables; one-off formulas; P+L | [Computed Variables](https://docs.jamovi.org/data/data_2_computed_variables.html) | [data_2_computed_variables.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/data/data_2_computed_variables.rst) | `57937efb8c2fbdabe4c16ce0e3d0d1f55f48fe9e` |
| M06 | Transformed Variables; reusable rules and first-match recodes; P+L | [Transformed Variables](https://docs.jamovi.org/data/data_3_transformed_variables.html) | [data_3_transformed_variables.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/data/data_3_transformed_variables.rst) | `6721a67949de20b32a73f2cc7a2b4687e58e10a7` |
| M07 | Filtering; toggles, non-deletion, V-function circularity warning; P+L | [Filtering Data](https://docs.jamovi.org/data/data_6_filtering_data.html) | [data_6_filtering_data.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/data/data_6_filtering_data.rst) | `bb613d5fd07c8081387d5713a2206ac127759bad` |
| M08 | Spreadsheet manual; transforms, V-function filter examples, cascade and column filters; P, chunks 0–2 | [The Spreadsheet](https://docs.jamovi.org/usermanual/um_4_spreadsheet.html) | [um_4_spreadsheet.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/usermanual/um_4_spreadsheet.rst) | `0d35c17fcbe06aebcd8dd06a25325eb175d208f1` |
| M09 | Updating Data; replace-import, stacking, templates; P+L | [Updating Data](https://docs.jamovi.org/usermanual/um_5_updating_data.html) | [um_5_updating_data.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/usermanual/um_5_updating_data.rst) | `ee94b002471c28984bfc3907e4bf61a26ec93f1f` |
| M10 | Combining jamovi and R; syntax, Rj, import omission, package portability; P+L, chunks 0–1 | [Combining jamovi and R](https://docs.jamovi.org/usermanual/um_6_jamovi_and_R.html) | [um_6_jamovi_and_R.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/usermanual/um_6_jamovi_and_R.rst) | `46214ff24f602876f29a4940ac478bcfec521c90` |
| M11 | Descriptive analyses; variable roles, Split by, Statistics/Plots tabs; P+L | [Descriptive analyses](https://docs.jamovi.org/analyses/jg_11_descriptive-analyses.html) | [jg_11_descriptive-analyses.rst](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/analyses/jg_11_descriptive-analyses.rst) | `810e7e494f8095bfe7c41387df72a7265106c6ac` |
| M12 | Accessibility statement `2.6.15` and roadmap; L+V, full page | [Accessibility](https://www.jamovi.org/accessibility.html) | — | — |
| M13 | Keyboard and screen-reader guide, including conflicting mappings; L+V, chunks 0–1 | [Keyboard guide](https://www.jamovi.org/accessibility-guide.html) | — | — |
| M14 | jamovi desktop `2.7.38` VPAT, 17 August 2026; V, chunks 0–5, pages 1–30 of 75 only | [Desktop VPAT PDF](https://www.jamovi.org/VPAT.pdf) | — | — |
| M15 | jamovi Cloud `2.7.38` VPAT; V, chunk 0 through page 6 of 75 only | [Cloud VPAT PDF](https://www.jamovi.org/VPAT-cloud.pdf) | — | — |
| M16 | FAQ; optional R, modules, desktop/Cloud claims, allow-code warning; L+V, full page | [FAQ](https://www.jamovi.org/faq.html) | — | — |
| D01 | Results Definition `jrs: '1.1'`, element types, Notice, visibility and `clearWith`; P+L | [Results Definition](https://dev.jamovi.org/api/results-definition/) | [results-definition.md at `52053964…`](https://github.com/jamovi/dev.jamovi.org/blob/52053964ea23b0e02ed1ad3ecb83c772d0ac6ca1/src/content/docs/reference/api/results-definition.md) | `cd79d87a1ce57f718c5012c67d4862a8a76bfc04` |

### 10.3 Licence register

| ID | Exact pinned licence | Verified content used here |
|---|---|---|
| L01 | [JASP licensing at `fda07087…`](https://github.com/jasp-stats/jasp-desktop/blob/fda07087056fff7dead9e5490eb75d3367d81733/Docs/development/jasp-licensing.md) | Blob `9f41656b9630f36d1ba01cfb8a707cf6d355f426`; component source and binary licence distinctions |
| L02 | [jamovi LICENSE.md at `bd354f10…`](https://github.com/jamovi/jamovi/blob/bd354f10ab3b50203f89c91828d606e831041faf/LICENSE.md) | Blob `2535070667e53aa89806e7e668b6c13ea9806f15`; component licences and separate `jmv` project |
| L03 | [jamovi-docs LICENSE at `3e1c1213…`](https://github.com/jamovi/jamovi-docs/blob/3e1c121366669e0fdf1d47f1d6d30e73b23b8acb/LICENSE) | Blob `795087c264ddd3059b2ab3945a74d11930e7c10e`; Attribution-ShareAlike 4.0 International |

This register records provenance and attribution; it is not legal advice. No source
code or asset licence is extended to Nalar by this study.
