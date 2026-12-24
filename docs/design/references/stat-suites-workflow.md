# Statistical suite workflow reference

- Task: A-006
- Research date: 2026-12-24
- Status: sourced reference study, not a Nalar design decision
- Related work: A-008, A-009, A-013, A-015–A-018, A-020–A-030, A-032–A-039,
  A-042, A-043, C-004–C-007, P-011–P-013, P-022, and P-023

## 1. Scope and evidence rules

This study compares public documentation for SmartPLS 4, EViews, Stata, and IBM
SPSS Statistics. Its subjects are workflow, terminology, information state, and
window organization. It does not rank statistical correctness, select a method,
reproduce an application, or adopt a vendor interface for Nalar.

The following evidence classes remain separate:

| Class | Meaning in this document | What it cannot prove |
|---|---|---|
| L — living official documentation | A vendor page fetched on the access date; its release label and update metadata are reported separately | That every page describes one build, that the behavior was run here, or that Nalar should copy it |
| M — versioned manual | A manual or help topic tied to a named product release | That an unlabelled feature is present in every edition or later release |
| H — historical documentation | An older manual retained for terminology or comparison across releases | That its window chrome, shortcuts, and capabilities remain current |
| V — vendor statement | A vendor feature, methodology, licence, or compatibility claim | Independent numerical, usability, accessibility, security, or runtime verification |
| D — derived comparison | A cross-source synthesis made for this study | A controlled usability comparison or feature-parity claim |
| N — proposed Nalar question | An open design question for an existing ledger task | An adopted requirement, implementation, or reassignment of task ownership |

### 1.1 Version boundaries

| Product | Evidence used | Boundary applied here |
|---|---|---|
| SmartPLS 4 | Living SmartPLS 4 tutorials, FAQs, functionality pages, and terms fetched on 2026-12-24 [S01–S10] | The pages are not one pinned release. The `4.1.1.5` label is used only for the specific binary-indicator change documented in [S04]. No universal “current SmartPLS build” is inferred. |
| EViews | Help viewer labelled EViews 15 [E01–E12] and a November 2026 commercial/government volume-agreement template [E13] | The help label does not prove that every legacy topic was revised for 15. The licence template is not represented as every customer's agreement. |
| Stata | Stata manuals and living feature pages [T01–T11], a 2025 EULA [T12], and website terms [T13] | A manual screenshot identifies StataNow/MP 19.5, while PDFs carry 2025 copyright and some feature pages carry older update metadata. Frames and change-history markers are identified as StataNow-specific where the source does so; no blanket 19.5 claim is made. |
| IBM SPSS Statistics | Primarily 32.0.0 documentation [I01, I04–I12, I14–I18, I20, I21], with 30.0.0 data-file and Data Editor documentation [I03, I22], 28.0.0 navigation [I02], and a partial 27 Core System guide [I13] for explicitly historical terminology | Version 32.0.0 has general availability 23 April 2026 [I19]; the What's New page separately labels that date as its release date [I07]. Claims from 27/28/30 are not silently promoted to 32. The specifically identified IBM pages [I01, I04, I07, I14] disclose AI-assisted content; that provenance is recorded rather than treated as independent corroboration. |

All version- and licence-sensitive pages were re-fetched on the research date.
Their own “last updated” dates are not substituted for the access date. Fast-changing
claims therefore have a fresh access check even when the underlying page is older
than 90 days.

### 1.2 Attribution, licences, and clean-room boundary

| Product | Public licence/copyright evidence | Consequence for this study |
|---|---|---|
| SmartPLS | Terms updated 3 December 2026 say the software is licensed, not sold; restrict modification and publication, including screenshots in publications without prior written consent; list third-party components under their own licences [S10] | No screenshot or software asset is copied. Third-party component licences are not extended to the SmartPLS application, its documentation, or Nalar. |
| EViews | The specific November 2026 volume template identifies licensed proprietary software and restrictions on copying and derivative works [E13] | Only documentation is paraphrased. The template's client-specific training-works clause is not relied on as permission for this repository. |
| Stata | The 2025 EULA grants object-code software use and restricts documentation reproduction; website terms contain a limited informational copying permission but separately restrict extraction of pictures, icons, and logos [T12, T13] | The narrower clean-room route is used: paraphrase and attribution only, with no manual example, screenshot, icon, logo, or special file copied. The apparent scope difference remains in the conflict register. |
| IBM SPSS Statistics | IBM identifies version 32.0.x as PID 5725-A54 under the International Program License Agreement [I19]; version 32 installation documentation describes authorized-user licensing [I20] | No open-source or asset-reuse permission is inferred from public documentation. No IBM code, screenshot, icon, font, sample dataset, or output table is copied. |

No proprietary or GPL implementation source was read or rewritten. Documentation
and published output tables were eligible evidence under A.9, but this study does
not reproduce vendor output tables or numerical examples. All window schematics
below are original ASCII abstractions, are not to scale, and are not screenshots.
No third-party code, screenshot, icon, font, dataset, artwork, or application asset
is included.

### 1.3 Limits of the evidence

- No SmartPLS, EViews, Stata, or SPSS application was installed or run. No window
  was rendered, shortcut exercised, project opened, import performed, or export
  produced.
- No numerical correctness, usability, accessibility, rendering, performance,
  security, or runtime claim is verified. Vendor statements about reproducibility,
  safety, ease of use, or output quality remain vendor claims.
- Search snippets were used for discovery, not as sole support for substantive
  claims. Fetch failures, navigation-only chunks, redirects, and partial PDF
  coverage are recorded in `docs/research/stat-suites-workflow.md`.
- The SPSS 27 Core System PDF fetch exposed front matter and early chapters, not
  the whole manual. The SPSS 32 Brief Guide fetch covered chunks 0–6 through the
  early data-editor material, not the whole guide. No whole-manual conclusion is
  drawn from either fetch.
- This reference does not select Nalar tokens, framework, file format, shortcut,
  statistical default, or implementation behavior.

## 2. Cross-suite workflow comparison

This is a **derived comparison (D)**, not a usability ranking or a claim that the
products have equivalent statistical coverage.

| Concern | SmartPLS 4 | EViews 15 | Stata | SPSS Statistics |
|---|---|---|---|---|
| Primary organizing unit | A selectable workspace folder containing projects, data, models, and reports [S01, S03, S09] | A workfile containing one or more pages; each page holds objects and primarily one structured dataset [E02, E05, E06] | Datasets in memory, optionally multiple frames; Project Manager organizes arbitrary files rather than replacing do-files or datasets [T02, T07] | Open data files in Data Editor windows, with separate syntax and output documents [I01, I13–I15, I18] |
| Data description | Indicator names, scale/min-max setup, missing markers and treatment; raw data or covariance/correlation matrix input [S02, S04, S08] | Observation identifiers, date/frequency structure, sample, series attributes, links, and formulae [E02, E05, E09] | Variable names, labels, value labels, notes, formats, storage types; optional frames [T01, T02, T06] | Cases and variables plus dictionary metadata: type, measurement level, labels, formats, and user-missing definitions [I03–I05, I17] |
| Analysis specification | Draw constructs, indicators, and paths; choose an algorithm and settings [S05–S07] | Open an object and choose views or procedures; issue commands or run a program [E03, E08] | Menus/dialogs, Command window, do-files, and SEM Builder for path diagrams [T01, T05, T08, T11] | Menus/dialogs with OK to run or Paste to syntax; Syntax Editor and Workbook syntax paragraphs [I01, I10, I16, I18] |
| Result organization | Report navigation and a two-report Comparison view; save to project or export Excel/HTML [S01, S05–S07] | Object windows and spools containing frozen output copies, including nested spools [E10–E12] | Results window for analysis output; separate Graph windows; Viewer is primarily help, SMCL, and log viewing [T01, T09, T10] | Classic Viewer or paragraph-based Workbook; pivot-table and chart editing; export selected or all output [I01, I06, I11, I12, I18] |
| Reproducibility evidence | Saved projects/models/reports are documented; these sources do not establish a comprehensive command audit for every GUI action [S01, S05] | Saveable `.prg` programs and Command Capture, but capture has explicit gaps [E04, E08] | History and do-files; dialog and data-editing actions generate commands, a broad vendor claim [T01, T02, T05, T08] | Paste syntax, journal file, optional commands in output log, and runnable Workbook paragraphs [I01, I10, I16] |
| Window organization | Context-sensitive left navigation and right detail area with Project, Data, Modeling, Report, and Comparison modes [S01] | Overlapping multiple-window mode or docked panes, drawers, and tabbed/split object areas [E01, E07] | Main multi-window shell plus Data Editor, Do-file Editor, Viewer, Graph, Project Manager, Variables Manager, and SEM Builder [T01, T05] | Separate Data Editor, Syntax Editor, Viewer, and output-editing windows; Data Editor itself has multiple views [I01, I13–I15, I18] |

## 3. SmartPLS 4

### 3.1 Documented workflow

1. Choose a workspace folder. Documentation describes local and cloud-backed
   folders and copying/closing/reopening a workspace for migration [S03, S09].
2. Create or select a project and import a data file. The import setup can be
   revisited for indicator names, scale types, min/max values, and missing values
   [S01, S02].
3. Create a model from the project toolbar. In Modeling view, drag indicators from
   the left list onto the canvas, name constructs, connect constructs, align
   elements, and open construct settings [S05–S07].
4. Choose Calculate, select an algorithm, adjust its dialog, and request that the
   report open. Tutorials cover PLS-SEM, regression, and CB-SEM; these are different
   methods, not interchangeable labels [S05–S07].
5. Navigate results in Report view, return with Edit, run another procedure such as
   bootstrapping where documented, save the report to the project, or export it to
   Excel or HTML [S05–S07]. Comparison view can show two reports [S01].

### 3.2 Window layout and view semantics

```text
+ Main menu and context-sensitive main toolbar ------------------------------+
| Navigation area (left)          | Detail area (right)                      |
| Project / data / indicators /   | Project information or data settings     |
| report tree, according to mode  | Modeling canvas or report content        |
|                                 | Comparison: two report detail regions    |
+-----------------------------------------------------------------------------+
```

The schematic shows relationships, not pixel geometry. The documentation names
five working-area forms [S01]:

| View | Left navigation | Right detail and workflow meaning |
|---|---|---|
| Project | Projects and files | Project information and links, including sample-project import |
| Data | Data navigation | Information and settings for the selected data file |
| Modeling | Indicators and model navigation | Model canvas, modification tools, and result access |
| Report | Report navigation | Results for the selected report |
| Report Comparison | Report selection | Two reports displayed simultaneously |

The main menu and toolbar are context-sensitive: available actions and toolbar
color change with context [S01]. That is a documented behavior, not evidence that
context sensitivity is usable or accessible.

### 3.3 Terminology and data state

- **Workspace** is a folder selected for projects and files, not merely a saved
  window arrangement [S03, S09].
- **Indicator** is the documentation's term for an item dragged from the left list
  into a model. **Construct** is the named model element formed from indicators.
  These should not be flattened into a generic “column” without preserving their
  model role [S05–S07].
- Tutorials describe default **reflective** measurement arrows and an **Invert
  measurement model** action for **formative** relationships [S05]. Arrow direction
  is therefore semantic model state, not decoration.
- **Modeling canvas** arrangement supports dragging, alignment actions, context
  menus, and an Alt+Shift alignment gesture [S05–S07]. Alignment changes layout;
  it must not be confused with changing paths or estimation settings.
- **Report** is a navigable result document associated with a project. It is not
  synonymous with the editable model [S01, S05].

Import documentation lists CSV, TXT, SAV, XLS, and XLSX. The first row supplies
indicator names. Raw data and covariance/correlation matrix forms have different
requirements: matrix forms use additional `#mean`, `#cases`, and, for correlations,
`#stddev` columns, with the documented AMOS matrix convention [S02]. These are
input-contract facts, not a Nalar file-format decision.

The missing-values page names **None**, **Mean replacement**, **Casewise
deletion**, and **Pairwise deletion** [S08]. Its methodological thresholds and
recommendations are vendor-authored living documentation, not independently
verified evidence or proposed Nalar defaults. A separate FAQ says delimiter,
escape, locale, missing markers/treatment, scales, and standardization can affect
results; it also documents binary-predictor and binary-indicator exceptions,
including a change since 4.1.1.5 [S04]. Those statements are vendor claims, not
numerical verification performed here.

## 4. EViews 15

### 4.1 Documented workflow

1. Create or open a **workfile**. Define its page structure using observation
   identifiers, dates, frequency, and range [E05, E06].
2. Import or paste data. Import offers observation-matching methods, a preview,
   renaming, frequency conversion, resizing, and name-conflict choices [E09].
3. Open objects from the workfile directory. Use **views** to inspect or display an
   object and **procedures** to alter data or create objects [E02, E03].
4. Work interactively in the Command window or save commands in a program. Command
   Capture can export many GUI operations as commands, subject to documented gaps
   [E01, E04, E08].
5. Collect output in a **spool**, rearrange or edit the frozen copies, and save the
   spool or export its contents [E10–E12].

### 4.2 Two documented window modes

Multiple-window mode uses a command/history area, workfile and program windows,
and overlapping object windows in a work area [E01]:

```text
+ EViews frame: menus, command/history, and status ---------------------------+
| Workfile / program / explorer       | Overlapping object windows           |
| windows                             | [object view or procedure output]    |
|                                     | [another object window]              |
+-----------------------------------------------------------------------------+
```

Pane-and-tab mode instead docks workfile, database, and program panes, optionally
in auto-hiding drawers, while object windows become tabs that can be split and
stacked [E07]:

```text
+ EViews frame ---------------------------------------------------------------+
| Docked / floating / drawer       | Tabbed object client area               |
| workfile, database, program panes| [object A | object B]                   |
|                                  | [split or stacked object C]             |
+-----------------------------------------------------------------------------+
```

These are alternative organizations of the same object-centric work, not proof
that one mode is better on small screens. The vendor's small-screen rationale is a
vendor claim [E07].

### 4.3 Workfile, object, view, and procedure terminology

A workfile is a container for objects. Every workfile has one or more **pages**;
a page may be treated like a sub-workfile and primarily holds one dataset [E05].
A dataset is a rectangle of observations on variables, and each observation has
an identifier. That identifier supplies context for dates, lags, and longitudinal
structures [E05].

Multiple pages allow datasets with different native frequencies or levels to
coexist. Page tabs sit at the bottom of the workfile window; the selected tab marks
the active page. Dragging a tab within one workfile reorders pages, whereas the
documented cross-workfile drag copies content [E06]. This distinction matters for
any derived drag-and-drop design.

The Workfile window provides an object directory plus range/sample/filter/order
controls and customizable Details attributes. It also exposes `dblink`, `pagelink`,
and `formula` dependencies. Saved view settings are distinct from real attribute
edits [E02].

An **object** combines data, specification, results, and references. **Views**
normally change display rather than data; **procedures** alter data or create
objects [E03]. “Open,” “view,” “freeze,” and “edit” therefore cannot be treated as
synonyms.

### 4.4 Import is an observation-mapping operation

| Documented import method | Meaning and risk boundary [E09] |
|---|---|
| Dated read | Match source and destination by date, with frequency conversion where required |
| Matched read | Match-merge using source and destination index series; contraction may be needed for many-to-one input |
| Sequential read | Place rows by position into the destination sample without using source structure |
| Append to end | Append rows and remove the existing workfile structure, according to the documentation |
| Create new page | Read the source into a new page rather than the current page |

The import preview changes with the selected method. Name conflicts can be
overwritten, merged, renamed, or cancelled; unmatched observations can cause a
resize prompt or be discarded if the destination range is retained [E09]. External
links can be refreshed, optionally with a before/after comparison. A linked series
is therefore not the same state as an imported value copy.

### 4.5 Programs, capture, and spools

A program is a saveable list of commands that can be run repeatedly; the manual
distinguishes general commands, object commands, functions, and object data
members [E08]. Command Capture can turn GUI operations into exportable commands,
but graph customization and individual cell editing have explicit capture gaps
[E04]. It is incorrect to generalize this into “every GUI action is reproducible.”

A **spool** holds tables, graphs, text, and other spools. Its window has a tree pane
and a main output pane. Output can be added by print redirection, copy/paste, or an
append procedure. The contained objects are frozen copies independent of their
sources; nested spools group output [E10, E11]. Later managing-spool topics document
naming and comments, hiding by object or type, display resizing without changing
native size, indentation, removal with confirmation, extraction of a copy to the
workfile, drag reordering, and flattening a nested spool. Removing an embedded
spool also removes its contents unless they are moved first [E11]. These operations
keep editorial output copies distinct from source objects; they were not run here.
Saving a spool documents CSV, TXT, RTF, PDF, LaTeX, and Markdown choices, with
graphs omitted from CSV or text output [E12].

## 5. Stata

### 5.1 Documented workflow

1. Open or enter a dataset, optionally working with multiple frames in StataNow
   [T02, T06].
2. Browse or edit data and variable properties. Use filtering, hiding, pinning,
   snapshots, and frames to control exposure and context [T02, T06].
3. Choose an analysis through menus/dialogs or the Command window. Dialog actions
   enter History; selected history can be sent to the Do-file Editor [T01, T08].
4. Inspect analysis output in Results, graphs in Graph windows, and help/SMCL/log
   material in Viewer [T01, T09, T10].
5. Save datasets, do-files, graphs, logs, and project-file collections as appropriate.
   Project Manager provides file navigation; it is not a substitute for a do-file
   [T07–T10].

### 5.2 Main window and specialized windows

```text
+ Main Stata window: title bar, menus, toolbar, and status bar ---------------+
| Five persistent window roles (docking and visibility can vary):             |
| History | Results | Command | Variables | Properties                        |
|                                                               |
| Specialized windows: Viewer | Data Editor | Variables Manager | Do-file     |
| Editor | Graph | Graph Editor | Project Manager | SEM Builder               |
+-----------------------------------------------------------------------------+
| Status context: current dataset/frame, working directory, and log state     |
+-----------------------------------------------------------------------------+
```

This is an original logical map, not a spatial reproduction. The manual identifies
the five main windows and the specialized windows, and says the title bar can show
the current dataset and working frame [T01]. The interface feature page supplies
the broader window inventory [T05]. Dialog buttons distinguish OK (issue and
close), Submit (issue and keep open), and Copy command to Clipboard (copy without
issuing) [T01]. The Properties window is locked against changes by default; when
unlocked, its metadata edits generate commands according to the manual [T01].

Specialized windows have different jobs:

| Window | Documented role |
|---|---|
| Data Editor | Live spreadsheet view with distinct edit and browse modes, variable properties, filtering/hiding, pinning, snapshots, and StataNow frame tabs [T02, T06] |
| Variables Manager | Bulk management of names, labels, notes, types, and other metadata for large variable counts [T03, T05] |
| Do-file Editor | Tabbed text editing, execution, syntax highlighting, autocompletion, bookmarks, folding, and backup/recovery [T08] |
| Viewer | Help, community-contributed features, SMCL/log and plain-text viewing, links, tabs, search, and printing [T09] |
| Graph window / Graph Editor | Display, save, print, copy, and export graphs; Graph Editor adds point-and-click editing and recorded edits according to the vendor feature page [T05, T10] |
| Project Manager | Hierarchical organization and opening of arbitrary project files, with groups, filtering, search, and relative or absolute paths [T07] |
| SEM Builder | Saveable/reopenable path diagrams for latent and observed variables, paths, and covariances; estimation generates `sem` or `gsem` according to the vendor [T05, T11] |

### 5.3 Data Editor state is not one Boolean

```text
+ Data Editor: frame tabs and spreadsheet grid -------------------------------+
| Frames              | Variables / Snapshots       | Properties              |
| current/focused     | filter, hide, display order | name/label/type/format/ |
| frame distinction   | and temporary snapshots     | notes/value labels      |
+---------------------+-----------------------------+-------------------------+
| Status: mode, filter, order, observations, variables, and frame context     |
+-----------------------------------------------------------------------------+
```

The manual supports several distinctions that a single “read-only” flag would
lose [T02, T06]:

- **Browse mode** disables direct grid editing and pasting, but overt menu actions
  and commands can still change the dataset. It is not application-wide read-only
  mode.
- **Hiding variables** and **filtering observations** change the displayed view;
  the manual explicitly says hiding issues no data-changing command. Dragging
  variables in the Variables window changes display order, not dataset order.
- **Sort data** is an overt data operation, unlike display sorting in the Variables
  window [T02, T03].
- **Snapshots** are temporary dataset copies that can be restored, but are deleted
  when Stata exits; they are not permanent version history [T02].
- In StataNow, the **focused frame tab** and the **current working frame** can
  differ. Commands default to the current working frame, while Data Editor actions
  target the focused frame and may add a frame prefix [T02].
- Column widths can persist with a saved dataset, while other display settings have
  their own scope. Tooltips and a resizable cell editor expose truncated strings
  [T02, T06].

### 5.4 History, do-files, results, and Viewer are different artifacts

History contains typed commands and commands created through the GUI, with
unsuccessful commands and error codes shown in red by default. It supports
filtering, resubmission, and sending selected commands to the Do-file Editor [T01].
The Do-file Editor can execute all or part of a file, and its backup behavior
preserves recovery copies after an unclean exit [T08]. The User's Guide recommends
a release `version` declaration in do-files for reproducibility; it also documents
stop-on-error behavior, an optional continue-after-error mode, logging, batch
execution, and nested do-files [T04]. These are documented execution semantics,
not behavior tested here. No vendor example is reproduced here.

Analysis output appears in the **Results window**. **Viewer** is not simply another
name for that output window: it views help, logs, SMCL, and text, and its command
alternatives include help/search/view operations; the manual separately describes
displaying files in Results [T01, T09]. Graph windows are separate again. The Graph
window manual says a closed open graph window can be reopened by reissuing a
drawing command [T10]; Project Manager separately opens saved graph files [T07].
An open window and a saved graph file must not be conflated.

SEM Builder provides a visual path-diagram route that generates `sem`/`gsem`
syntax according to Stata's documentation [T05, T11]. This does not establish
equivalence with SmartPLS's PLS-SEM algorithm or workflow.

## 6. IBM SPSS Statistics

### 6.1 Documented workflow

1. Open or import a data file. Import dialogs expose worksheet/range, variable-name,
   type-inference, delimiter, encoding, and preview choices [I08, I09, I18].
2. Use Data Editor **Over View**, **Data View**, and **Variable View** to inspect the
   dataset summary, cases, and variable dictionary [I14, I15, I18].
3. Define types, measurement levels, labels, formats, and user-missing values.
   Review inferred measurement levels rather than treating storage type as meaning
   [I04, I05, I14, I18].
4. Run a dialog with OK or paste its choices as syntax. Transformations can be
   immediate or pending, depending on settings [I04, I10, I16, I18].
5. Inspect output in Classic Viewer or Workbook, activate tables/charts for editing,
   and save or export all or selected output [I01, I06, I11, I12, I18].

### 6.2 Data Editor and separate working windows

```text
+ Data Editor ----------------------------------------------------------------+
| Over View       | Data View                         | Variable View         |
| dataset summary | rows = cases; columns = variables | rows = variables;     |
| and Update      | values or defined value labels    | columns = attributes  |
+-----------------+-----------------------------------+-----------------------+

  Separate documents/windows: Syntax Editor | Viewer/Workbook | output editors
```

Version 32 documentation names all three Data Editor views. **Over View** gives a
dataset summary and is refreshed with Update after changes; **Data View** shows
values or labels; **Variable View** shows definitions including type, measurement
level, labels, and user-missing values [I14]. The 30 Data Editor page also names
all three views [I22], whereas the 28 navigation topic documents the two
data/dictionary views and keyboard switching [I02]. This illustrates why older
two-view descriptions must remain versioned; it does not establish when Over View
was introduced.

Data View column width affects display, not the variable's defined width [I21].
Variable and value labels can be displayed instead of raw values [I08]. Metadata
are saved with the data file and can be copied from another file; matching value
labels have Replace or Merge choices [I17]. The 30 data-file topic likewise
describes SAV as cases/variables plus dictionary metadata [I03].

For numeric variables, the documented user-missing dialog allows up to three
discrete values or a range plus one discrete value [I05]. The Brief Guide says
empty string fields are empty strings rather than numeric-style system-missing and
that string missing values are case-sensitive [I18]. These are distinct semantics,
not one universal missing sentinel.

### 6.3 Import preview and transformation state

The 32 Brief Guide documents an Excel preview based on the first 200 data rows and
500 columns, while warning that final data type is based on all data and can differ
from the preview [I18]. It also documents conversion of invalid headings to valid
variable names while retaining original headings as labels [I09, I18]. A preview is
therefore evidence about a sample, not proof of the final import schema.

Data Options explains that Compute, Recode, Add Variables, and Add Cases can be
delayed until a command reads the data. With delayed calculation, new variables can
appear without values and Data Editor values cannot be changed while transformations
are pending; Run Pending Transforms or a data-reading procedure resolves them. With
immediate calculation, pasted transformation syntax is followed by `EXECUTE` [I04].
The grid can consequently show pending state rather than final values.

### 6.4 Syntax, journal, output log, and Workbook

These artifacts overlap but are not identical:

- **Paste from a dialog** creates command syntax rather than immediately running
  the dialog's analysis; the Brief Guide shows OK and Paste as distinct choices
  [I18].
- The **journal file** records commands run from a syntax window or generated from
  dialogs, plus errors and warnings. It can be edited, tested, and reused; journaling
  can be turned off and its file/append behavior configured [I16].
- **Copying syntax from the output log** requires Display commands in the log to
  have been selected before the analysis [I10].
- **Workbook** documents (`.spwb`) consist of paragraphs containing syntax,
  procedures, charts, and other output. Syntax paragraphs can be edited and run;
  non-syntax paragraphs support rich-text editing [I01].

These sources do not prove that every direct cell edit or every output-customization
action becomes runnable syntax. No such universal audit claim is made.

### 6.5 Classic Viewer, output editing, and export

Version 32 documentation describes two Viewer modes [I01]:

| Mode | Documented organization |
|---|---|
| Classic (Syntax & Output) | The default classic Viewer; navigate and manipulate output to produce a selected document |
| Workbook | A notebook-like interaction between syntax and corresponding output, organized into paragraphs in `.spwb` documents |

Classic Viewer keyboard documentation places initial focus on the first object of
the last procedure and supports arrow-key movement through the output tree [I11].
The 32 Brief Guide's extracted text shows an output outline and says tables and
charts can be edited by double-clicking them in the Viewer content pane [I18].

The historical 27 manual names Pivot Table Editor, Chart Editor, and Text Output
Editor and distinguishes **designated** from **active** windows [I13]. That
historical terminology is not silently treated as verified 32 chrome. It raises a
question about routing and focus, not proof of current window behavior.

For pivot tables, TableLook stores defined table properties, not individual cell
modifications; editing a look affects the selected table unless reapplied elsewhere
[I12]. PDF export supports all or selected Viewer items, converts the outline to
bookmarks, and exposes page-setup controls [I06]. The version 32 What's new page
also documents selectively restoring hidden output columns through Modify Output >
Show Column [I07]. These are documented capabilities, not rendering or
accessibility tests performed for this study.

## 7. Terminology crosswalk

This crosswalk is **derived (D)**. It prevents false equivalence; it does not
propose a universal replacement vocabulary.

| Concept | Product-specific terms | Boundary to preserve |
|---|---|---|
| Container | SmartPLS workspace/project; EViews workfile/page; Stata dataset/frame/Project Manager; SPSS data/syntax/output documents | A folder, workfile, in-memory dataset, file collection, and output document are different persistence units |
| Multiple datasets | EViews pages; Stata frames; SPSS multiple Data Editor windows | Active page, current working frame, focused frame tab, and active Data Editor are not interchangeable |
| Data item | SmartPLS indicator; EViews series/observation; Stata variable/observation; SPSS variable/case | An indicator's model role is not identical to a generic column or series |
| Meaning and storage | SmartPLS scale setup; EViews series attributes; Stata storage type/labels/formats; SPSS data type/measurement level/dictionary | Storage type, measurement level, display format, label, and missing definition need separate state |
| Display specification | EViews object view; SmartPLS Project/Data/Modeling/Report view; SPSS Data/Variable/Over View | “View” can mean an object display, an application mode, or a tab on one editor |
| Mutation | EViews procedure; Stata edit/sort/generate actions; SPSS transformations/procedures; SmartPLS algorithm calculation | Display filtering, data editing, transformation, and estimation have different effects |
| Row restriction | EViews sample/filter; Stata Data Editor filter and `if`/`in`; SPSS Select Cases/split-file | A visual filter, estimation sample, and case-selection state must not be assumed equivalent |
| Output | SmartPLS report; EViews object output/spool; Stata Results/log/Graph; SPSS Viewer/Workbook | Output identity, freshness, editability, and persistence differ |
| Help viewer | Stata Viewer; SPSS Viewer for statistical output | The same word “Viewer” denotes different primary content in the two products |
| Frozen copy | EViews frozen object/spool entry; Stata temporary snapshot; SPSS restore point/session recovery | Frozen output, temporary data snapshot, and crash recovery are different mechanisms |
| Reusable commands | EViews program/Command Capture; Stata History/do-file; SPSS Paste/Syntax Editor/journal/output log/Workbook | Capture coverage and edit/run semantics are product- and action-specific |
| Path diagram | SmartPLS Modeling canvas; Stata SEM Builder | Visual similarity does not imply the same estimator, model semantics, or command model |

## 8. Conflict and uncertainty register

| ID | Conflict or uncertainty | Treatment in this study |
|---|---|---|
| X01 | SmartPLS pages are living and unpinned; EViews topics sit under a 15 viewer; Stata artifacts mix 19.5 screenshots, 2025 copyright, and older page metadata; SPSS evidence spans 27/28/30/32 | Keep the label on each artifact. Do not declare one universal current version or transfer a feature across releases without a source. |
| X02 | The fetched SmartPLS workspace page describes **Files → Choose workspace** and shows the path above projects [S03], while a discovery snippet for the same canonical URL used **File → Switch Workspace** and title-bar placement; the first-steps page uses **Select a Workspace folder** [S09] | Keep the snippet as an unresolved index/discovery discrepancy, not full-page proof. Do not hard-code a menu label, path location, or migration gesture as verified runtime behavior. |
| X03 | SmartPLS terms restrict the software and screenshots while also listing third-party open-source components [S10] | Do not call every component proprietary or infer reuse permission from a component list. No component source was inspected. |
| X04 | EViews Command Capture has explicit graph/cell gaps, whereas Stata's feature page says everything in its GUI is reflected as a command [E04, T05] | Treat audit coverage as product- and action-specific. Neither statement proves Nalar behavior or complete capture in the other product. |
| X05 | Stata Viewer primarily shows help/SMCL/logs, while SPSS Viewer shows statistical output [T09, I01] | Always qualify “Viewer” by product; do not merge them in a cross-suite component name without a glossary. |
| X06 | Stata browse mode prevents accidental grid edits but not changes from menus or Command window [T02] | Do not describe browse as global read-only mode or a security boundary. |
| X07 | Stata display filtering/hiding/order differs from data sorting, and focused frame differs from current working frame [T02, T03] | Require explicit view-versus-data and focus-versus-command context in any derived design and tests. |
| X08 | SPSS 28 navigation discusses Data and Variable views; SPSS 30 and 32 Data Editor pages also document Over View [I02, I14, I22] | Keep the three-view description versioned to 30/32; do not use it to criticize or describe 28, and do not infer when Over View was introduced. |
| X09 | SPSS 27 designated/active-window terminology was read in a partial historical manual; equivalent current 32 window chrome was not verified [I13] | Use it only as a historical question about routing and focus, not as a current-layout assertion. |
| X10 | Stata website terms permit limited informational copying with notices, while the EULA restricts documentation reproduction and the website terms restrict image extraction [T12, T13] | Preserve the scope difference and choose the conservative no-copy route. This study is not legal advice. |
| X11 | The specifically fetched IBM pages I01, I04, I07, and I14 disclose AI-assisted content [I01, I04, I07, I14] | Treat those pages as vendor documentation with disclosed provenance, not independent corroboration; do not extend the disclosure claim to unread or unmarked pages. Retain page dates and version labels. |
| X12 | SmartPLS missing-value guidance and thresholds are vendor-authored living content with literature citations [S08]. The fetched page contains report-template placeholders (`X%`, `selected method`, and `number observations`) and inconsistent author naming: `Amusa and Hossana` in the body versus `Amusa and Twinomurinzi` in further reading/references | Report options and provenance, preserve the editorial defects, and do not adopt thresholds or claim independent methodological validation. |
| X13 | The EViews licence fetched is a commercial/government volume template, not a universal single-user agreement [E13] | Do not generalize its seat/concurrent terms or rely on its client-specific training-works clause for this repository. |
| X14 | Stata's Graph window discussion concerns reopening an open graph, while Project Manager opens saved graph files [T07, T10] | Distinguish transient window state from persisted graph documents rather than calling the statements a direct contradiction. |
| X15 | Stata's broad GUI-command claim, EViews Command Capture's explicit gaps, and SPSS's opt-in output-log commands and pending transformations describe different audit/state models [T05, E04, I04, I10, I16] | Do not collapse them into one reproducibility feature. Capture coverage, execution state, and output freshness require separate Nalar questions and tests. |
| X16 | SmartPLS terms say the software requires a permanent Internet connection, while its workspace documentation describes a customer-selected local or cloud folder and customer responsibility for backup/transfer/deletion [S03, S09, S10] | Keep licensing/connectivity and data-location claims separate. Neither statement establishes Nalar's offline, portability, backup, or cloud behavior. |

## 9. Open questions and possible consequences for Nalar

Every row below is **N — proposed question**, not an adopted requirement or a
reassignment of ledger ownership. Existing tasks must decide and prove their own
scope. C-002.4 confers no producer, renderer, formatter, or UI adoption.

The following questions are carried forward explicitly:

- Should execution context remain explicit across SmartPLS project/model/report,
  an EViews workfile page, Stata's focused frame versus current working frame,
  and SPSS's designated versus active windows?
- Should data, dictionary/metadata, model specification, scripts, results, and
  editorial output copies remain separate state rather than one undifferentiated
  document?
- Should Nalar require import previews, destructive-action confirmation,
  Undo/Redo, keyboard alternatives to drag/drop, and honest capture/freshness
  states? What evidence would demonstrate each behavior?

| Area and existing owner | Reference input | Question and evidence still required |
|---|---|---|
| Synthesis and framework — A-008/A-009 | Four different shell models and context-sensitive toolbars | Which shell invariants survive reconciliation with prior design studies and actual Rust framework prototypes? No framework or token is selected here. |
| Shell and large displays — A-013/A-033 | Left/detail modes, overlapping windows, docked panes/drawers, split object tabs, separate editors | How should Nalar preserve document context, focus, routing, saved layouts, reflow, and mixed-DPI behavior without copying vendor chrome? |
| Grid and inspector — A-015/A-016 | Indicator/series/variable distinctions; storage type versus measurement meaning; display width versus defined width | Which metadata and pending/inferred states must be visible in a virtualized grid and accessible inspector? |
| Compute/recode/filter — A-017 and C-006 | View filters versus data sorts, pending SPSS transforms, EViews samples, Stata snapshots | What is the explicit dependency, evaluation, invalidation, Undo/Redo, and confirmation model? Display-only and data-changing operations need separate identities. |
| Import and statistical I/O — A-018/A-039 and C-004/C-005 | Import previews, observation IDs, frequency conversion, name conflicts, linked refresh, SAV dictionary metadata | How should schema mapping, preview limits, destructive choices, provenance, and refresh-versus-copy behavior be shown and tested? No file format is selected by this study. |
| Analysis setup and run — A-020/A-021 | Algorithm dialogs, object procedures, Stata dialog buttons, SPSS OK versus Paste | How should option snapshots, validation, Run/Submit/Copy semantics, cancellation, and stale results be represented? |
| Script console — A-022 | EViews programs/capture gaps, Stata History/do-files, SPSS journal/log/Workbook | Which actions enter a reproducible script, which do not, and how are errors, partial execution, versions, and recovery communicated? |
| Model canvas — A-028–A-030 | SmartPLS indicator/construct/path editing and Stata SEM Builder | How are semantic paths separated from layout/alignment, and how are connect, invert, pan/zoom, and auto-layout made keyboard-accessible and persistent? No estimator equivalence is implied. |
| Output and export — A-023–A-027/A-043 | SmartPLS reports/comparison, EViews frozen spools, Stata Results/Graph, SPSS Classic/Workbook/pivot output | How should stable block identity, frozen versus live output, comparison, annotation, freshness, and accessible export be tested? |
| Commands and input — A-038 | Context menus, drag/drop, Connect tool, dialog Submit/Copy, documented keyboard navigation | Can every essential action have a typed command and non-drag route with context-aware unique shortcuts and predictable focus return? |
| Recovery — A-042 | Stata temporary snapshots and editor backups, SPSS restore points, EViews frozen copies | Which mechanisms are temporary, persistent, user-visible, and recoverable after a crash? They must not be collapsed into one “snapshot” feature. |
| Accessibility and localization — A-032/A-035 and P-022 | Documented keyboard paths, tree navigation, tooltips, value labels, output outlines, and versioned terminology | What UIA names/roles/order, visible focus, non-color cues, text alternatives, reflow, screen-reader behavior, and user-content preservation can be demonstrated? No vendor accessibility claim is imported. |
| Performance — A-034 and P-023 | Live grids, large variable managers, output trees, canvases, and pending transforms | What scheduling, cancellation, memory, idle CPU, and large-data behavior does Nalar actually measure? No vendor performance number is imported. |
| Licence and cleanliness — A-036 | Proprietary documentation and asset restrictions across all four products | Can the implementation remain independently written with documented sources and no third-party code or assets? |
| Numerical verification — P-011–P-013 and method owners | UX documentation is not numerical evidence | Independent reference data and method verification remain separate; this study supplies no correctness badge. |

## 10. Verification performed for this study

- Official pages and manuals were fetched on 2026-12-24. The research log records
  queries, canonical URLs, chunk coverage, redirects, navigation-only responses,
  and failed fetches. Substantive claims cite the source IDs registered below.
- SmartPLS workflow, import, missing-value, workspace, result-difference, and terms
  pages were read as full pages or all returned chunks identified in the log.
  EViews claims use substantive late chunks of the help viewer, not its long
  navigation chunks. Stata PDF claims are limited to the chapters/chunks listed.
- SPSS current claims prefer 32.0.0 pages. The 27 and 28 material is explicitly
  historical/versioned. Partial PDF coverage is not represented as whole-manual
  review.
- The final static structural probe passed 558 assertions. The repository-pinned
  `rumdl` 0.4.3 reported zero findings across the repository, and `git diff --check`
  passed. Exact commands and limits are recorded in the research log.
- Markdown and Git whitespace checks are local prechecks, not substitutes for
  GitHub Actions. Authoritative formatting, typos, guard, and CI results must be
  attached to the exact final head and subsequent merged `main` commit in the
  ledger, journal, and PR evidence.
- This was documentation research only. It produced no application run, rendered-UI
  claim, accessibility conformance claim, numerical verification, or implementation.

## 11. Source register

All sources were accessed on **2026-12-24**. “Full” means all chunks returned by
the fetch tool for that page; PDF coverage is stated separately. Canonical viewer
URLs are registered even when the fetch tool required a late chunk to reach the
article body.

### 11.1 SmartPLS sources

| ID | Subject and coverage | Source |
|---|---|---|
| S01 | First project; context-sensitive menu/toolbar and five working-area forms; L, full | [Create your first project](https://smartpls.com/documentation/tutorials/first-project/) |
| S02 | Import formats, first-row names, scale/min-max/missing setup, raw and AMOS matrix forms; L, full | [Import a Data File](https://smartpls.com/documentation/tutorials/import-datafiles/) |
| S03 | Workspace location, switching, close/copy/reopen migration; L, full | [Managing Workspace and Projects](https://www.smartpls.com/faq/smartpls4/workspace/) |
| S04 | Locale/delimiter/scale/standardization effects and binary exceptions, including 4.1.1.5; L+V, full | [Reasons for Different Results in SmartPLS 4](https://www.smartpls.com/faq/smartpls4/different-results/) |
| S05 | PLS path-model drawing, reflective/formative action, alignment, calculation, report, bootstrapping, export; L, full | [Your First PLS Path Model](https://smartpls.com/documentation/tutorials/first-pls-path-model/) |
| S06 | Regression canvas and intercept as graphical model state, calculation and report; L, full | [Your First Regression Model](https://smartpls.com/documentation/tutorials/first-regression-model/) |
| S07 | CB-SEM drawing, Connect tool, calculation and report; L, full | [Your First CB-SEM Model](https://smartpls.com/documentation/tutorials/first-cb-sem-model/) |
| S08 | Missing markers and None/Mean replacement/Casewise/Pairwise options; vendor methodology; L+V, chunks 0–1 | [Missing Values in SmartPLS](https://smartpls.com/documentation/functionalities/missing-values/) |
| S09 | Initial workspace-folder choice, local/cloud folder; L, full | [Choose a Workspace Folder](https://smartpls.com/documentation/tutorials/first-steps/) |
| S10 | Terms updated 3 December 2026; licensed software, screenshot/publication restriction, internet requirement, third-party components; V, chunks 0–2 | [SmartPLS Terms and Conditions](https://smartpls.com/terms/) |

### 11.2 EViews sources

| ID | Subject and coverage | Source |
|---|---|---|
| E01 | EViews 15 main window, Command window/history, F5 focus toggle, Command Capture/Explorer, status and overlapping object work area; M, substantive chunks 84–86 | [The EViews Window](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/intro-The_EViews_Window.html) |
| E02 | Workfile object directory, range/sample/filter/order, Details attributes, links/formulae, saved views versus attribute edits; M, chunks 84–88 | [Workfile Window](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/workfile-The_Workfile_Window.html) |
| E03 | Object data/specification/results/references; views versus procedures; M, chunks 83–84 | [What is an Object?](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/objects-What_is_an_Object_3f.html) |
| E04 | Command Capture export and graph/custom-cell gaps; M, chunks 83–85 | [Command Capture](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/cbasics-Command_Capture.html) |
| E05 | Workfile container, pages, dataset rectangle, observation identifiers and date/lag context; M, chunks 83–84 | [What is a Workfile?](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/workfile-What_is_a_Workfile_3f.html) |
| E06 | Multi-page datasets, active page tabs, creation/loading/pasting, rename/delete/save/reorder and cross-page access; M, chunks 84–86 | [Multi-page Workfiles](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/workfile-Multi-page_Workfiles.html) |
| E07 | Alternative pane/tab mode, docked/floating panes, drawers, tabbed/split/stacked object windows; M, chunks 83–84 | [Pane and Tab User Interface](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/intro-Pane_and_Tab_User_Interface.html) |
| E08 | Saveable/run-repeatable programs, command categories and `.prg`; M, chunks 83–84 | [Simple Programs](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/cprogram-Simple_Programs.html) |
| E09 | Clipboard links and import methods, preview, frequency conversion, conflicts, resizing, attributes; M, chunks 85–88 | [Importing Data](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/Basedata-Importing_Data.html) |
| E10 | Spool as a collection of tables/graphs/text/spools and management operations; M, substantive chunk 83; chunk 84 was navigation/footer | [Spool Objects](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/spools-Spool_Objects.html) |
| E11 | Tree/output panes, print/copy/append, frozen independent copies, nested spools, naming/comments, hiding, resizing, removal, extraction, reordering, and flattening; M, chunks 84–86 fetched; earlier navigation chunks not relied on | [Managing the Spool](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/spools-Managing_the_Spool.html) |
| E12 | Save spool to CSV/TXT/RTF/PDF/LaTeX/Markdown and graph omission in CSV/TXT; M, substantive chunks 83–84; chunk 84 also contained navigation/footer | [Saving a Spool](https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/spools-Saving_a_Spool.html) |
| E13 | November 2026 commercial/government volume-agreement template; ownership and authorized-use restrictions; V, chunks 0–1 of 5 | [EViews Commercial and Government Volume License Program Agreement](https://www.eviews.com/general/prices/EViews-Commercial-and-Government-Volume-License-Agreement-2026-11.pdf) |

### 11.3 Stata sources

| ID | Subject and coverage | Source |
|---|---|---|
| T01 | `[GSU] 2`: main windows, Variables/Properties, History, dialog OK/Submit/Copy, working directory; M, chunks 0–2; screenshot identifies StataNow/MP 19.5 | [Using the Stata window](https://www.stata.com/manuals/gsu2.pdf) |
| T02 | `[GSW] 6`: Data Editor edit/browse, commands from edits, snapshots, filtering/hiding/order, pinning, StataNow frames; M, chunks 0–7 | [Using the Data Editor](https://www.stata.com/manuals/gsw6.pdf) |
| T03 | `[GSW] 7`: Variables Manager filter/group/sort and bulk metadata; display sorting versus dataset order; M, chunks 0–1 | [Using the Variables Manager](https://www.stata.com/manuals/gsw7.pdf) |
| T04 | `[U] 16`: do-files, reproducibility and recommended release `version` declaration, error handling, logging, batch execution, and nesting; M, chunks 0–3/all | [Do-files](https://www.stata.com/manuals/u16.pdf) |
| T05 | Living interface feature page: main/specialized windows, GUI-command claim, Graph Editor and SEM Builder; L+V, chunks 1–2 | [Stata's interface](https://www.stata.com/features/overview/graphical-user-interface/) |
| T06 | Living Data Editor feature page: live view, audit claim, browse, snapshots, filtering, pinning and StataNow frames; L+V, chunk 1 | [Data Editor](https://www.stata.com/features/overview/data-editor/) |
| T07 | Project Manager arbitrary files, groups, search/filter, relative/absolute paths and portable projects; L+V, chunk 1 | [Project Manager](https://www.stata.com/features/overview/project-manager/) |
| T08 | `[GSW] 13`: Do-file Editor tabs, execute selections, history transfer, bookmarks/folding, StataNow change history and backups; M, chunks 0–4 | [Using the Do-file Editor](https://www.stata.com/manuals/gsw13.pdf) |
| T09 | `[GSU] 3`: Viewer for help, extensions, logs/SMCL/text, links, tabs, search, printing, and command alternatives; M, chunks 0–1/all | [Using the Viewer](https://www.stata.com/manuals/gsu3.pdf) |
| T10 | `[GSU] 14`: separate Graph window, rename/save/print/copy, Graph Editor entry and closed-window behavior; M, chunk 0 | [Graphing data](https://www.stata.com/manuals/gsu14.pdf) |
| T11 | SEM feature page: GUI or command specification and path notation; L+V, chunks 1–3; numerical examples not reused | [Structural equation modeling](https://www.stata.com/features/overview/structural-equation-modeling/) |
| T12 | Stata End-User License Agreement, linked file `19eula2025.pdf`: object-code grant, documentation and ownership restrictions; V, chunks 0–1 of 4 | [EULA alias](https://www.stata.com/order/end-user-license-agreement/) and [fetched PDF](https://www.stata.com/order/end-user-license-agreement/19eula2025.pdf) |
| T13 | Website copyright/terms: limited informational document permission and image/icon/logo extraction restriction; V, chunk 1 | [Terms and conditions of use](https://www.stata.com/terms-of-use/) |

### 11.4 IBM SPSS Statistics sources

| ID | Subject and coverage | Source |
|---|---|---|
| I01 | 32.0.0 Working with output: Classic Viewer and `.spwb` Workbook paragraphs; L, full; updated 2026-04-23 and AI-assisted disclosure | [Working with output](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=system-working-output) |
| I02 | 28.0.0 Data Editor navigation and two-view keyboard workflow; H/L, full; updated 2021-11-09 | [Navigating the Data Editor](https://www.ibm.com/docs/en/spss-statistics/28.0.0?topic=navigation-navigating-data-editor) |
| I03 | 30.0.0 Data Files: SAV cases/variables plus dictionary metadata, SAVE/XSAVE/GET and portable-format limitations; L, full; updated 2025-01-15 | [Data Files](https://www.ibm.com/docs/en/spss-statistics/30.0.0?topic=files-spss-statistics-data) |
| I04 | 32.0.0 Data Options: pending transformations, immediate `EXECUTE`, display format and measurement-level inference; L, full; updated 2026-06-04 | [Data Options](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=options-data) |
| I05 | 32.0.0 numeric user-missing dialog choices and value labels; L, full; updated 2026-04-23 | [Missing Values for a Numeric Variable](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=data-missing-values-numeric-variable) |
| I06 | 32.0.0 export all/selected Viewer items to PDF, bookmarks and page setup; L, full; updated 2026-04-23 | [Exporting Results to PDF](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=applications-exporting-results-pdf) |
| I07 | 32.0.0 What's new, including the 2026-04-23 release date and selective restoration of hidden output columns; L, chunks 0–1/all; updated 2026-06-04 and AI-assisted disclosure | [What's new in IBM SPSS Statistics](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=overview-whats-new-in-spss-statistics) |
| I08 | 32.0.0 opening SAV and toggling value-label display; L, full; updated 2026-06-04 | [Opening a Data File](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=introduction-opening-data-file) |
| I09 | 32.0.0 Excel import preview, heading conversion and type-inference choice; L, full; updated 2026-04-23 | [Reading Excel Data](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=data-reading-excel) |
| I10 | 32.0.0 copying syntax from output log only after enabling command display; L, full; updated 2026-04-23 | [Copying Syntax from the Output Log](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=syntax-copying-from-output-log) |
| I11 | 32.0.0 Classic Viewer output-tree keyboard navigation and initial focus; L, full; updated 2026-04-23 | [Navigating the Output Viewer](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=navigation-navigating-output-viewer) |
| I12 | 32.0.0 TableLook scope and exclusion of individual cell modifications; L, full; updated 2026-06-04 | [To edit or create a TableLook](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=tablelooks-edit-create-tablelook) |
| I13 | 27 Core System User's Guide: window types, designated versus active window, output editors; H, chunks 0–14 returned by the tool, front matter/early chapters only | [IBM SPSS Statistics 27 Core System User's Guide](https://www.ibm.com/docs/en/SSLVMB_27.0.0/pdf/en/IBM_SPSS_Statistics_Core_System_User_Guide.pdf) |
| I14 | 32.0.0 Data Editor: Over View, Data View, Variable View and Update; L, full; updated 2026-04-23 and AI-assisted disclosure | [Data Editor](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=system-data-editor) |
| I15 | 32.0.0 Data Editor keyboard navigation, view switching, metadata dialogs, save and menus; L, full; updated 2026-04-23 | [Navigating the Data Editor](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=navigation-navigating-data-editor) |
| I16 | 32.0.0 journal records dialog/syntax commands and warnings/errors, with configuration and reuse; L, full; updated 2026-04-23 | [Journal File](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=files-journal-file) |
| I17 | 32.0.0 copying dictionary metadata and Replace/Merge value-label choices; L, full; updated 2026-06-04 | [Copying Data Properties](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=features-copying-data-properties) |
| I18 | 32 Brief Guide: dialog OK/Paste, Viewer outline and double-click editing, import preview limits, Data/Variable View and missing semantics; M, chunks 0–6 of 7, early pages only | [IBM SPSS Statistics 32 Brief Guide](https://www.ibm.com/docs/en/SSLVMB_32.0.0/pdf/IBM_SPSS_Statistics_Brief_Guide.pdf) |
| I19 | SPSS Statistics 32.0.x lifecycle: PID 5725-A54, IPLA, general availability 23 April 2026; V/L, full; updated 2026-05-06 | [IBM SPSS Statistics 32.0.x lifecycle](https://www.ibm.com/support/pages/ibm-spss-statistics320x) |
| I20 | 32.0.0 authorized-user installation/licensing and hardware lock code; V/L, chunk 0 of 2; updated 2026-06-04 | [Authorized User License Installation Instructions](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=installation-authorized-user-license-instructions-spss-statistics) |
| I21 | 32.0.0 column width affects display rather than defined variable width; L, full; updated 2026-04-23 | [Column width](https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=view-column-width) |
| I22 | 30.0.0 Data Editor: Over View, Data View, Variable View and Update; L, full; updated 2025-01-15 | [Data Editor](https://www.ibm.com/docs/en/spss-statistics/30.0.0?topic=system-data-editor) |

This register records provenance and attribution; it is not legal advice. No source
code or asset licence is extended to Nalar by this study.
