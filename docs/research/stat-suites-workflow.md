# Research log: statistical suite workflows

- Task: A-006
- Research date: 2026-12-24 (UTC)
- Deliverable: `docs/design/references/stat-suites-workflow.md`
- Status: research complete enough for a sourced reference draft; task closeout still requires the repository's final-SHA and merged-`main` evidence
- Language: English technical record; progress records remain Indonesian

## 1. Question, method, and boundaries

The question was: what workflows, terminology, information states, and window
layouts are described by public documentation for SmartPLS 4, EViews, Stata, and
IBM SPSS Statistics, and what questions—not decisions—do those descriptions raise
for Nalar?

I used multiple web queries per product, opened official vendor documentation and
manuals, and compared the fetched artifacts. Search snippets were discovery aids
only. A snippet was not treated as proof that a whole page says something, and a
version label was never borrowed from a different artifact. Official pages were
preferred over tutorials, forums, and commercial comparisons.

Evidence classes used in the deliverable are:

- **L**: living official documentation, with access date and page metadata kept
  separate from the product release label.
- **M**: versioned manual or help topic.
- **H**: historical documentation retained only for explicitly versioned comparison.
- **V**: vendor claim, including methodology, feature, compatibility, and licence
  statements.
- **D**: derived cross-source comparison.
- **N**: proposed Nalar question, not an adopted requirement.

No application was installed or run. No proprietary or GPL implementation source
was read or rewritten. No third-party code, screenshot, icon, font, dataset,
artwork, or application asset was copied. The ASCII diagrams in the deliverable
are original logical schematics, not vendor screen reproductions. Documentation
and published output tables were eligible under A.9, but no vendor numerical
example or output table is reproduced in this study.

## 2. Query register

All queries were executed on 2026-12-24 unless the outcome explicitly says that a
later fetch was needed. “Discovery” means that the query helped locate a source;
it does not mean that every result was opened or used as evidence.

| ID | Query | Outcome and use |
|---|---|---|
| Q01 | `site:smartpls.com SmartPLS 4 documentation user manual workspace model canvas project data view results report` | Discovery; led to the official first-project, workspace, modeling, and report pages. |
| Q02 | `site:smartpls.com/documentaion SmartPLS 4 user guide modeling workspace data viewport model canvas report` | Misspelled path; zero results. Not used. |
| Q03 | `site:smartpls.com SmartPLS 4 documentation import data project save license proprietary` | Discovery; import, project-save, and terms sources were subsequently fetched. |
| Q04 | `site:eviews.com/help EViews user guide workfile window data page estimate output graph program file` | Discovery; located the EViews help viewer and workfile/object topics. |
| Q05 | `site:eviews.com EViews documentation workspace workfile window command capture output window programming .prg` | Discovery; led to main-window, Command Capture, program, and spool topics. |
| Q06 | `site:eviews.com/help EViews import data workfile save output tables license proprietary` | Discovery; import/spool topics and a licence page were subsequently fetched. |
| Q07 | `site:stata.com/manuals Stata Data Management Reference Manual Data Editor Variables Manager window workspace` | Discovery; led to GSW 6 and GSW 7. |
| Q08 | `site:stata.com Stata features data analysis results viewer do-file editor graph window project workflow` | Discovery; led to living feature pages and the Do-file Editor manual. |
| Q09 | `site:stata.com/manuals Stata User's Guide window components Review window Viewer Data Editor do-file` | Discovery; led to GSU 2, GSU 3, GSU 14, and U 16. |
| Q10 | `site:ibm.com/docs/en/spss-statistics SPSS Statistics Data Editor Variable View Data View Output Viewer syntax editor workflow` | Discovery; official versioned IBM topics were fetched separately. |
| Q11 | `site:ibm.com/docs SPSS Statistics documentation user interface Data Editor Output Viewer Chart Editor Syntax Editor` | Discovery; output and editor topics were compared, with historical material labelled separately. |
| Q12 | `site:ibm.com/docs/en/spss-statistics SPSS Statistics import data save output .sav .spv .sps license proprietary` | Discovery; data-file, import, output, journal, and licence sources were fetched. |
| Q13 | `site:eviews.com/help/EViews_Documentation/ "The Workfile Window" EViews 15` | Zero results. The working help-viewer URL was found through other queries instead. |
| Q14 | `site:eviews.com EViews 15 user guide PDF workfile objects command capture` | Discovery; the EViews 15 help viewer was used rather than treating a search result as a manual. |
| Q15 | `site:eviews.com/help "What is an Object?" "EViews 15"` | Discovery; the object topic was fetched through the help viewer. |
| Q16 | `site:smartpls.com/documentation SmartPLS 4 "Modeling View" "model canvas"` | Discovery; S01 and the modeling tutorials were fetched. |
| Q17 | `site:smartpls.com/documentation SmartPLS 4 "Report View" results comparison project report` | Discovery; S01 and S05–S07 were fetched. |
| Q18 | `site:smartpls.com/documentation SmartPLS 4 data view scale type missing values workspace` | Discovery; S02, S08, and S09 were fetched. |
| Q19 | `site:smartpls.com/documentation SmartPLS 4 model canvas drag draw construct indicators zoom pan` | Discovery; drag/drop, alignment, Connect, and canvas terminology were checked in S05–S07. No unverified zoom/pan claim was added. |
| Q20 | `site:smartpls.com "Terms of Use" SmartPLS documentation screenshots license` | Discovery; S10 was fetched in all three returned chunks. |
| Q21 | `site:smartpls.com SmartPLS 4 user manual PDF documentation file formats .splsm` | Discovery only; no additional pinned PDF or `.splsm` specification was relied on. |
| Q22 | `site:ibm.com/docs/en/spss-statistics/32.0.0 "Syntax Editor" "Chart Editor" "Data Editor"` | Discovery; official output, journal, Workbook, and Brief Guide sources were used instead of snippet-only editor claims. |
| Q23 | `site:ibm.com/docs/en/spss-statistics/32.0.0 "pivot tables" "Viewer" output export .spv` | Discovery; I01, I06, I11, I12, and I18 supplied the substantive output evidence. |
| Q24 | `site:ibm.com/docs/en/spss-statistics/32.0.0 "Data View" "Variable View" measurement level missing values` | Discovery; I04, I05, I14, I15, and I22 were fetched. |
| Q25 | `site:stata.com/manuals/gsw13.pdf "Do-file Editor" autocompletion bookmarks backup` | Discovery; T08 was fetched in chunks 0–4. |
| Q26 | `site:stata.com/manuals/gsu3.pdf "Viewer" help Stata` | Discovery; T09 was fetched in chunks 0–1. |
| Q27 | `site:stata.com/manuals/gsu14.pdf "Graph Editor" record edits graph` | Discovery; T10 and the living Graph Editor feature statement in T05 were kept distinct. |
| Q28 | `site:eviews.com/help/EViews_Documentation "Spool Objects" "Creating a Spool"` | Discovery; E10 and E11 were fetched through the working viewer. |
| Q29 | `site:stata.com/features/overview "SEM Builder" path diagram command` | Discovery; T05 and T11 were fetched; no numerical example was copied. |
| Q30 | `EViews 15 Help "Spool Objects" "Creating a Spool"` | Discovery; canonical help-viewer links were used. |
| Q31 | `site:eviews.com/help/EViews_Documentation/spool "Spool"` | Zero results. Not used. |
| Q32 | `site:eviews.com/help "Managing the Spool" EViews` | Discovery; E11 late chunks were fetched. |
| Q33 | `site:ibm.com/docs/en/spss-statistics/32.0.0?topic= "Data Editor" "two views"` | Discovery; the current three-view page and the versioned 28 two-view page were kept separate. |
| Q34 | `site:ibm.com/docs/en/spss-statistics/32.0.0?topic= "Syntax Editor" "paste" dialog choices` | Discovery; OK/Paste, journal, output-log, and Workbook behavior was checked in I01, I10, I16, and I18. |
| Q35 | `site:ibm.com/docs/en/spss-statistics/32.0.0?topic= "Viewer" "pivot table" editing output` | Discovery; I01, I11, I12, and I18 were fetched. |
| Q36 | `site:ibm.com/docs/en/spss-statistics/32.0.0 "Data Editor" "Data View and Variable View"` | Discovery; I14 and the 30.0.0 comparison page I22 were fetched. |
| Q37 | `site:ibm.com/docs/en/spss-statistics/32.0.0 "Syntax Editor Window"` | Discovery only; no snippet was used as proof of current Syntax Editor chrome. Journal, output-log, Workbook, and Brief Guide evidence was used for the claims made. |
| Q38 | `site:ibm.com/docs/en/SSLVMB_32.0.0/statistics_mainhelp_ddita/spss/base "Data Editor" "Variable View"` | Zero results. Not used. |
| Q39 | `site:eviews.com EViews 15 license agreement copyright documentation` | Discovery; E13 was fetched in chunks 0–1. Later chunks were not needed for the limited licence boundary recorded here. |
| Q40 | `site:stata.com Stata license agreement copyright documentation order` | Discovery; T12 and T13 were fetched. The EULA alias resolved to the 2025 PDF. |
| Q41 | `site:ibm.com SPSS Statistics license agreement Passport Advantage documentation copyright` | Discovery; I19 and I20 were fetched. Passport Advantage and download pages were treated as limited discovery/licence context, not as a full licence review. |
| Q42 | `IBM SPSS Statistics 32 "Using the Syntax Editor" "Syntax Editor Window"` | Discovery only. Third-party tutorial snippets were not used as current IBM proof; official journal/Workbook/Brief Guide pages were fetched instead. |
| Q43 | `IBM SPSS Statistics 32 "Data View" "Variable View" "Data Editor window"` | Discovery only. Official I14 and I22 were fetched; third-party library-guide descriptions were not used as version proof. |
| Q44 | `site:ibm.com "IBM SPSS Statistics 32" "License Information"` | Discovery; the official lifecycle and authorized-user installation pages were fetched. Installation snippets were not sole evidence. |
| Q45 | `site:smartpls.com "Switch Workspace" SmartPLS` | Discovery snippet for the same workspace URL used “File > Switch Workspace” and title-bar placement, while the fetched body used “Files > Choose workspace” and above-project placement. Recorded as conflict X02; not silently normalized. |

## 3. Opened sources and actual coverage

The source IDs below are the same IDs used in the design reference. “Full” means
all chunks returned by the fetch tool for that page. For PDFs and the EViews help
viewer, the exact substantive chunk range is stated; navigation chunks and table
of contents entries are not counted as read chapters.

### 3.1 SmartPLS

| ID | Opened URL | Coverage and finding |
|---|---|---|
| S01 | <https://smartpls.com/documentation/tutorials/first-project/> | Full page; also fetched through the `www` alias, which resolved to this canonical page. Two main sections, context-sensitive actions and toolbar color, left Navigation/right Detail areas, and Project/Data/Modeling/Report/Report Comparison forms. |
| S02 | <https://smartpls.com/documentation/tutorials/import-datafiles/> | Full page. CSV, TXT, SAV, XLS/XLSX; revisitable scale/min-max/missing setup; first-line indicator names; raw, covariance, correlation, and AMOS matrix requirements including `#mean`, `#cases`, and `#stddev`. Linked sample files and AMOS pages were not downloaded or followed. |
| S03 | <https://www.smartpls.com/faq/smartpls4/workspace/> | Full fetched body. Workspace is a customer-selected local or cloud folder; current path is shown above projects; fetched instructions say Files > Choose workspace and describe copying/closing/reopening for migration. A Q45 snippet for the same URL conflicts; see X02. |
| S04 | <https://www.smartpls.com/faq/smartpls4/different-results/> | Full page. Vendor explanation of delimiter/escape/locale, missing markers/treatment, scales, standardization, binary predictors, and the specific change since SmartPLS 4.1.1.5 for mean replacement with binary indicators. These are vendor claims, not numerical tests performed here. |
| S05 | <https://smartpls.com/documentation/tutorials/first-pls-path-model/> | Full page. Indicator drag/drop, construct naming, reflective default and Invert measurement model, alignment including Alt+Shift, Connect, Calculate, report navigation, save/export, and bootstrapping workflow. No screenshot or example dataset was copied. |
| S06 | <https://smartpls.com/documentation/tutorials/first-regression-model/> | Full page. Regression canvas, dependent/independent indicator drag/drop, alignment, graphical intercept specification, Calculate, report navigation, and save/export. The vendor page's spelling errors were not reproduced as Nalar terminology. |
| S07 | <https://smartpls.com/documentation/tutorials/first-cb-sem-model/> | Full page. CB-SEM drawing, Connect, alignment, Basic CB-SEM calculation, report navigation, save/export, and bootstrapping workflow. No linked dataset or artwork was downloaded. |
| S08 | <https://smartpls.com/documentation/functionalities/missing-values/> | Chunks 0–1/all. None, Mean replacement, Casewise/listwise deletion, Pairwise deletion, MCAR/MAR/MNAR discussion, vendor thresholds and recommendations. Chunk 0 contains `Amusa and Hossana`; chunk 1 contains `Amusa and Twinomurinzi`; chunk 1 also contains report-template placeholders. See X12. |
| S09 | <https://smartpls.com/documentation/tutorials/first-steps/> | Full page. First-run Select a Workspace folder prompt and local/cloud folder choice. |
| S10 | <https://smartpls.com/terms/> | Chunks 0–2/all; page says last updated 3 December 2026. Clause 3.1 licensed not sold; 3.4 restrictions including screenshots in publications without prior written consent; 4.5 permanent Internet; 7.4 customer responsibility for workspace backup/transfer/deletion; 8.2 third-party components under their own licences. Component licence links were not independently audited. |

### 3.2 EViews

The working canonical pattern was
`https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/<topic>`.
The fetch tool often returned navigation first; only the listed late chunks were
used for substantive claims. The topic index
<https://www.eviews.com/help/all-topics.html> was opened in chunks 1–2 to locate
canonical links, not as evidence for a feature claim.

| ID | Opened URL and coverage | Finding |
|---|---|---|
| E01 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/intro-The_EViews_Window.html> — substantive chunks 84–86 | Main window, Command window/history, F5, Command Capture/Explorer, status line, and overlapping object windows. |
| E02 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/workfile-The_Workfile_Window.html> — chunks 84–88 | Object directory, range/sample/filter/order, Details attributes, links/formulae, and saved views versus attribute edits. |
| E03 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/objects-What_is_an_Object_3f.html> — chunks 83–84 | Objects combine data/specification/results/references; views normally change display, procedures alter data or create objects. |
| E04 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/cbasics-Command_Capture.html> — chunks 83–85 | Exportable GUI commands and explicit graph-customization/individual-cell editing gaps. |
| E05 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/workfile-What_is_a_Workfile_3f.html> — chunks 83–84 | Workfile pages, dataset rectangles, observation identifiers, and date/lag context. |
| E06 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/workfile-Multi-page_Workfiles.html> — chunks 84–86 | Page tabs, native frequencies, identifier-based pages, links, copy/reorder/save behavior. |
| E07 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/intro-Pane_and_Tab_User_Interface.html> — chunks 83–84 | Docked/floating panes, drawers, tabbed/split/stacked object windows, and the alternative to multiple-window mode. |
| E08 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/cprogram-Simple_Programs.html> — chunks 83–84 | Reusable saved command programs (`.PRG`), general/object commands, functions, and data members. |
| E09 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/Basedata-Importing_Data.html> — chunks 85–88 | Dated, matched, sequential, append-to-end, and new-page imports; previews, frequency conversion, resizing, name conflicts, external links, and header attributes. Append-to-end explicitly removes existing workfile structure. |
| E10 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/spools-Spool_Objects.html> — substantive chunk 83; chunk 84 was navigation/footer | Tables/graphs/text/nested spools and output organization. |
| E11 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/spools-Managing_the_Spool.html> — chunks 84–86 fetched | Tree/output panes, print/copy/append, frozen independent copies, nested spools, naming/comments, hiding, display resizing, indentation, removal confirmation, extraction, reordering, and flattening. Earlier navigation chunks were not relied on. |
| E12 | <https://www.eviews.com/help/helpintro.html#page/EViews_Documentation/spools-Saving_a_Spool.html> — substantive chunks 83–84 of 85; both re-fetched in the final audit | Proc/Save spool to disk and CSV/TXT/RTF/PDF/LaTeX/Markdown choices; graphs omitted from CSV/TXT; title/comment and LaTeX document-specification options. Chunk 83 ends mid-sentence and chunk 84 completes it before navigation/footer; earlier chunks were not relied on. |
| E13 | <https://www.eviews.com/general/prices/EViews-Commercial-and-Government-Volume-License-Agreement-2026-11.pdf> — chunks 0–1 of 5 | Specific commercial/government volume template: IHS ownership, licensed software, authorized-use and copying/derivative restrictions, and a client-specific training-works clause. Chunks 2–4 were not needed or relied on; this is not a universal single-user agreement. |

Legacy `/help/content/...` fetches redirected to the home page. Direct
`/help/EViews_Documentation/...` fetches initially returned navigation/TOC chunks.
Those redirects and navigation responses were not cited as full-page proof.

### 3.3 Stata

| ID | Opened URL and coverage | Finding |
|---|---|---|
| T01 | <https://www.stata.com/manuals/gsu2.pdf> — chunks 0–2/all | Five main windows (History, Results, Command, Variables, Properties), specialized-window inventory, current dataset/frame title context, working directory/log status, Variables display ordering, Properties lock and command generation, History errors/filter/export, and dialog OK/Cancel/Submit/Help/Reset/Copy semantics. Screenshot identifies StataNow/MP 19.5; PDF copyright is 1985–2025. |
| T02 | <https://www.stata.com/manuals/gsw6.pdf> — chunks 0–7/all | Live Data Editor, edit versus browse, command-generating edits, display-only hiding/sorting, temporary snapshots, pinning/filtering, and StataNow frames. Focused editor tab versus current working frame is explicit. |
| T03 | <https://www.stata.com/manuals/gsw7.pdf> — chunks 0–1/all | Variables Manager metadata/bulk actions, generated commands, and display sorting that does not reorder the dataset. |
| T04 | <https://www.stata.com/manuals/u16.pdf> — chunks 0–3/all | Do-files, reproducibility and recommended `version` declaration, comments/continuations, stop-on-error and optional `nostop`, logging, batch execution, nesting, arguments, and output suppression. No vendor code example was copied. |
| T05 | <https://www.stata.com/features/overview/graphical-user-interface/> — substantive chunks 1–2; chunk 0 was mostly navigation | Window/tool inventory, SEM Builder-to-`sem`/`gsem` bridge, Graph Editor recording, and the vendor's broad GUI-command claim. |
| T06 | <https://www.stata.com/features/overview/data-editor/> — substantive chunk 1 | Live view, browse, snapshots, clipboard preview, pinning, filtering, and frames; vendor audit claim retained as V. |
| T07 | <https://www.stata.com/features/overview/project-manager/> — substantive chunk 1 | Hierarchical arbitrary files, multiple projects, groups/search/filter, and relative/absolute portable paths. |
| T08 | <https://www.stata.com/manuals/gsw13.pdf> — chunks 0–4/all | Do-file Editor tabs, execution modes, autocompletion, folding, Navigator, permanent/temporary bookmarks, change history, `.stswp` backups, and recovery choices. |
| T09 | <https://www.stata.com/manuals/gsu3.pdf> — chunks 0–1/all | Viewer for help, extensions, logs, SMCL/plain text, links, tabs, search/printing, and command alternatives; separate display of files in Results is described. |
| T10 | <https://www.stata.com/manuals/gsu14.pdf> — chunk 0/all returned | Graph window, rename for multiple graphs, save/print/copy, Graph Editor entry, and reopening a closed open-graph window by reissuing a graph command. |
| T11 | <https://www.stata.com/features/overview/structural-equation-modeling/> — chunks 1–3 | GUI/command path notation and vendor SEM capability claims; examples were not copied. |
| T12 | <https://www.stata.com/order/end-user-license-agreement/> — alias resolved to <https://www.stata.com/order/end-user-license-agreement/19eula2025.pdf>; chunks 0–1 of 4 | 2025 EULA: object-code software grant, documentation-use/reproduction restrictions, ownership, and restrictions on reverse engineering/derivative works. Chunks 2–3 were not relied on. |
| T13 | <https://www.stata.com/terms-of-use/> — chunk 1 of 4 | Website copyright statement grants limited informational document copying with notices, but restricts advertising/publicity and individual extraction of pictures/icons/logos; products and offerings are not licensed by that statement. Other chunks were not relied on. |

The apparent difference between T12 and T13 is preserved as X10. The study takes
the conservative paraphrase/no-asset route and does not give legal advice.

### 3.4 IBM SPSS Statistics

| ID | Opened URL and coverage | Finding |
|---|---|---|
| I01 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=system-working-output> — full; updated 2026-04-23 | Classic (Syntax & Output) versus Workbook `.spwb`; paragraphs contain syntax/procedures/charts/output; syntax paragraphs edit/run and non-syntax paragraphs rich-text edit. Page discloses AI-assisted content. |
| I02 | <https://www.ibm.com/docs/en/spss-statistics/28.0.0?topic=navigation-navigating-data-editor> — full | Version 28 Data/Variable View keyboard navigation and metadata dialogs; retained as historical/versioned evidence. |
| I03 | <https://www.ibm.com/docs/en/spss-statistics/30.0.0?topic=files-spss-statistics-data> — full; updated 2025-01-15 | SAV dictionary metadata, SAVE/XSAVE/GET, and portable-format name limitations. |
| I04 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=options-data> — full; updated 2026-06-04 | Pending transformations, pasted `EXECUTE`, display versus internal values, RNG, and ordered measurement-level rules. Page discloses AI-assisted content. |
| I05 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=data-missing-values-numeric-variable> — full | Variable View missing definitions/value labels; numeric discrete/range choices. |
| I06 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=applications-exporting-results-pdf> — full | Viewer PDF export, all/selected items, bookmarks, page setup, and documented DPI limits. |
| I07 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=overview-whats-new-in-spss-statistics> — chunks 0–1/all; updated 2026-06-04; re-fetched in the final audit | Version 32 release context explicitly labelled “Released: 23 April 2026” and version-specific output enhancement for selectively restoring hidden columns with Modify Output > Show Column. The page discloses AI-assisted content. Later chunk also mentions passkeys, AI Output Assistant administration, and platform updates; none is treated as runtime verification. I19 remains the explicit general-availability source. |
| I08 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=introduction-opening-data-file> — full; updated 2026-06-04 | SAV/Data View/value-label display. |
| I09 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=data-reading-excel> — full | Excel preview, headings, labels, and type inference. |
| I10 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=syntax-copying-from-output-log> — full | Commands require the opt-in Display commands in the log setting before analysis. |
| I11 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=navigation-navigating-output-viewer> — full | Output-tree keyboard navigation and initial focus. |
| I12 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=tablelooks-edit-create-tablelook> — full; updated 2026-06-04 | TableLook style scope and exclusion of individual cell modifications. |
| I13 | <https://www.ibm.com/docs/en/SSLVMB_27.0.0/pdf/en/IBM_SPSS_Statistics_Core_System_User_Guide.pdf> — chunks 0–14 returned by the tool | Substantive early overview distinguishes Data Editor, Viewer, Pivot Table/Chart/Text Output/Syntax editors, designated versus active windows, recovery/restore points, and version-27 import behavior. Later TOC entries are not evidence that later chapters were read. |
| I14 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=system-data-editor> — full; updated 2026-04-23 | Over View, Data View, Variable View, editing, and Update. Page discloses AI-assisted content. |
| I15 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=navigation-navigating-data-editor> — full; updated 2026-04-23 | Data/Variable View keyboard navigation, Ctrl+T/Command+T switching, metadata dialogs, save, and menu access. |
| I16 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=files-journal-file> — full | Journal records syntax-window and dialog-generated commands plus errors/warnings; editing/reuse and journaling configuration. |
| I17 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=features-copying-data-properties> — full; updated 2026-06-04 | Metadata saved with data, copying variable/file properties, creating matching variables, and Replace/Merge value-label choices. |
| I18 | <https://www.ibm.com/docs/en/SSLVMB_32.0.0/pdf/IBM_SPSS_Statistics_Brief_Guide.pdf> — chunks 0–6 of 7 returned | Version 32 Brief Guide front matter and early chapters: dialog OK/Paste, Viewer outline/double-click editing, Excel preview limits and final-type warning, Data/Variable View, labels, and numeric/string missing semantics. Extraction ended in early Chapter 4 material; this is not whole-guide coverage. |
| I19 | <https://www.ibm.com/support/pages/ibm-spss-statistics320x> — full; updated 2026-05-06 | Product lifecycle: version 32.0.x, PID 5725-A54, International Program License Agreement, general availability 23 April 2026. |
| I20 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=installation-authorized-user-license-instructions-spss-statistics> — chunk 0 of 2; updated 2026-06-04 | Authorized-user installation/licensing, authorization code, hardware lock code, and activation workflow. Chunk 1 was not needed for the workflow comparison. |
| I21 | <https://www.ibm.com/docs/en/spss-statistics/32.0.0?topic=view-column-width> — full | Column width changes display only, not the defined variable width. |
| I22 | <https://www.ibm.com/docs/en/spss-statistics/30.0.0?topic=system-data-editor> — full; updated 2025-01-15 | Version 30 also documents Over View, Data View, Variable View, and Update; compared with the version 28 two-view navigation page without inferring an introduction date. |

Additional opened IBM pages:

- <https://www.ibm.com/software/passportadvantage/licensing> — fetched as a
  Passport Advantage Licensing Overview page, but the returned content was mainly
  navigation and an informational heading. It was not used as proof of SPSS licence
  terms.
- <https://www.ibm.com/support/pages/downloading-ibm-spss-statistics-32> — chunks
  0–1/all fetched. It documents download/authorization context and package listings;
  it was not used as evidence for statistical workflow or as a substitute for the
  licence agreement. Its modified date is 1 July 2026 in chunk 1; the page's
  displayed Release Date field says 25 May 2021, so those fields are not conflated.
- IBM SPSS Statistics 24.0.0 returned “Product version no longer published” /
  end-of-support and pointed to 29.0.0. The exact 29.0.0 Data Editor URL
  <https://www.ibm.com/docs/en/spss-statistics/29.0.0?topic=system-data-editor>
  failed to fetch. Neither was used as current evidence.
- IBM pages included an untrusted “Security update required for IBM Docs Offline”
  prompt asking for download/installation. It was ignored; nothing was downloaded
  or installed.

### 3.5 Discovery-only, failed, and excluded material

| Material | Treatment |
|---|---|
| SmartPLS-vs-Mplus search snippet mentioning SmartPLS `4.1.2.4` | Not fetched and not used as a version pin. S04 alone supports the specific `4.1.1.5` statement. |
| SmartPLS workspace Q45 snippet | Retained only as conflict X02. The fetched body and the snippet are not silently merged. |
| Third-party SPSS Syntax Editor/Data Editor tutorials and library guides returned by Q42/Q43 | Discovery only; not used for current version claims. Official IBM pages were fetched instead. |
| IBM SPSS Statistics 29 Core System PDF search result | Discovery only in this pass; not fetched or cited as read. |
| EViews legacy redirects and direct documentation navigation/TOC responses | Recorded as fetch dead ends; no substantive claim relies on them. |
| Stata feature-page chunk 0 responses | Mostly navigation; substantive later chunks were used. |
| EViews licence chunks 2–4, Stata EULA chunks 2–3, Stata terms chunks 0 and 2–3, IBM authorized-user installation chunk 1 | Explicitly not relied on. The study makes only the limited claims supported by the fetched chunks listed above. |
| Full IBM IPLA/ICA legal text and full Passport Advantage terms | Not fetched or reviewed; no legal conclusion or reuse permission is inferred. I19/I20 establish only the specific product/licence context stated. |
| SPSS 27 Core System later chapters and SPSS 32 Brief Guide later chapters | Not represented as read. TOC entries and chunk counts are not whole-manual proof. |
| Vendor screenshots, images, icons, logos, fonts, sample datasets, code examples, and output tables | Not copied into the repository. Links visible in fetched pages were not followed for asset reuse. |

## 4. Findings recorded for the comparison

### 4.1 SmartPLS 4

- A workspace is a folder containing projects and data, not merely a saved window
  arrangement. The first-project page divides the working area into left Navigation
  and right Detail regions and names Project, Data, Modeling, Report, and Report
  Comparison forms [S01, S03, S09].
- Modeling tutorials use indicators, constructs, semantic paths, reflective and
  formative measurement relationships, Connect, Calculate, and report navigation.
  Alignment is a layout operation; the regression tutorial also treats the graphical
  intercept as model specification [S05–S07].
- Import supports documented tabular/statistical formats and distinguishes raw data
  from covariance/correlation matrix input. Missing-value options and scale/setup
  choices can affect results according to vendor documentation [S02, S04, S08].
- The missing-values page is not a clean methodological authority: it contains
  vendor recommendations and thresholds, template placeholders, and inconsistent
  author naming. These defects and the absence of independent verification are
  preserved rather than normalized [S08].
- Terms restrict software modification/publication and specifically mention
  screenshots in publications; they also state permanent Internet and customer
  workspace backup responsibility while listing third-party components under their
  own licences [S10]. No reuse permission is inferred.

### 4.2 EViews 15

- Workfiles contain pages and objects; observation identifiers and dataset structure
  matter. Objects combine data, specification, results, and references, while views
  and procedures have different mutation semantics [E02, E03, E05, E06].
- The documentation describes overlapping multiple-window mode and an alternative
  docked pane/tab/drawer mode. These are alternative organizations, not a measured
  usability ranking [E01, E07].
- Import is observation mapping with dated, matched, sequential, append-to-end, and
  new-page methods. Preview, frequency conversion, resizing, conflicts, and external
  links are explicit; append-to-end can remove existing workfile structure [E09].
- Programs and Command Capture support reuse but do not justify a universal
  “every GUI action is captured” claim [E04, E08].
- Spools contain frozen output copies and nested spools. Later topics describe
  editorial operations including hiding, resizing, removal confirmation, extraction,
  reordering, and flattening; saving/export choices have format-specific omissions
  [E10–E12].

### 4.3 Stata

- The main interface has five persistent window roles and separate specialized
  windows. Results, Command, History, Variables, Properties, Data Editor, Do-file
  Editor, Viewer, Graph, Project Manager, Variables Manager, and SEM Builder should
  not be collapsed into one generic workspace [T01, T05].
- Data Editor browse mode is not global read-only mode. Display filtering/hiding/
  order differs from data mutation; snapshots are temporary; StataNow focused frame
  and current working frame can differ [T02, T03, T06].
- Dialog OK, Submit, and Copy command to Clipboard have different execution and
  persistence behavior. Properties edits can generate commands when unlocked;
  History includes unsuccessful commands and can feed the Do-file Editor [T01].
- Do-files have documented version, error, logging, batch, nesting, and recovery
  semantics. Results, Viewer, Graph windows, and saved project files are distinct
  artifacts [T04, T07–T10].
- SEM Builder provides a visual route to `sem`/`gsem` according to vendor pages;
  this does not establish equivalence with SmartPLS PLS-SEM [T05, T11].
- The EULA and website terms have different scopes for documentation and images;
  the conservative no-copy boundary is retained [T12, T13].

### 4.4 IBM SPSS Statistics

- Version 30 and 32 Data Editor pages document Over View, Data View, and Variable
  View; version 28 navigation documents Data View and Variable View. The comparison
  does not infer when Over View was introduced [I02, I14, I22].
- SAV data and dictionary metadata are related but distinct. Types, measurement
  levels, labels, formats, column display width, and user-missing definitions have
  different semantics [I03–I05, I08, I17, I21].
- Import previews are bounded samples, not proof of final type inference. Data
  Options distinguishes pending from immediate transformations [I04, I09, I18].
- OK/Paste, Syntax Editor/journal, opt-in output-log commands, and Workbook paragraphs
  are different reproducibility routes. No universal capture claim is made [I01,
  I10, I16, I18].
- Classic Viewer and Workbook are distinct output modes. Output-tree navigation,
  pivot-table/TableLook scope, PDF export, and version-32 selective column restoration
  are documented capabilities, not rendering or accessibility tests [I01, I06,
  I07, I11, I12, I18].
- Historical version-27 designated/active-window terminology raises a routing and
  focus question only; it is not asserted as current version-32 chrome [I13].
- IBM identifies version 32.0.x as PID 5725-A54 under IPLA and documents
  authorized-user licensing. No open-source or asset-reuse permission follows from
  public documentation [I19, I20].

### 4.5 Derived cross-suite results

The deliverable's comparison is D, not a controlled evaluation. The strongest
cross-suite distinctions are:

1. Container and execution context differ: workspace/project, workfile/page,
   dataset/frame/Project Manager, and data/syntax/output documents.
2. Data values, dictionary/metadata, model specification, scripts, results, and
   editorial output copies are separate state in at least one of the products.
3. Display filtering, data mutation, transformation, estimation, frozen output,
   temporary snapshots, and crash recovery are not synonyms.
4. “Viewer” means help/SMCL/log viewing in Stata but statistical output in SPSS.
5. Command capture and reproducibility claims have product- and action-specific
   coverage; SPSS also has opt-in logging and pending transformation state.
6. Visual path diagrams do not establish estimator or model-semantics equivalence.

## 5. Decisions taken for this task

| ID | Decision | Reason and boundary |
|---|---|---|
| D01 | Use official public documentation as the substantive evidence base. | A.3.6 and A.9; snippets and third-party tutorials remain discovery aids. |
| D02 | Keep artifact version labels and chunk coverage attached to every claim. | SmartPLS is living/unpinned; EViews is labelled 15; Stata mixes 19.5 screenshot/2025 manuals/living pages; SPSS spans 27/28/30/32. |
| D03 | Write original ASCII logical schematics only. | Satisfies the clean-room/layout constraint without reproducing vendor screens. |
| D04 | Use paraphrase and attribution with a conservative no-asset/no-code route. | Licence pages differ in scope; no legal advice or reuse permission is inferred. |
| D05 | Do not claim numerical correctness, usability, accessibility, rendering, performance, security, or runtime verification. | No application was installed or run and no independent numerical study was performed. |
| D06 | Convert comparisons into open Nalar questions assigned only to existing ledger owners. | A-006 is a reference study, not authorization to implement or reassign A-007–A-045/C/P tasks. |
| D07 | Preserve conflicts and editorial defects in a register rather than silently choosing a convenient label. | Includes SmartPLS workspace wording, missing-value author/placeholders, Stata licence scope, capture gaps, and SPSS version differences. |
| D08 | Keep A-006 `IN_PROGRESS` until final-SHA PR checks and merged-`main` CI/guard evidence exist. | Repository rules require GitHub evidence for DONE; local static checks are only prechecks. |
| D09 | Do not edit generated status documents manually or touch frozen prompts/AGEN-2 artifacts. | `autofix` owns generated status refresh; APP scope is limited to the permitted design/research/progress paths. |

## 6. Confidence and remaining uncertainty

| Area | Confidence | Basis and limitation |
|---|---|---|
| Existence and wording of the specifically fetched pages/chunks | High | Direct fetch results are recorded above with URLs and chunk ranges. This is confidence in the evidence artifact, not in the vendor's underlying claim. |
| SmartPLS workflow and terminology as described by the fetched living pages | Moderate–high | Multiple official tutorials/FAQs agree on the main workflow, but there is no single pinned release and the workspace snippet conflicts with the fetched body. |
| EViews 15 workflow and window/object terminology | Moderate–high for the listed help topics | The help viewer is labelled 15, but not every legacy topic was proven revised for 15; navigation chunks were excluded. |
| Stata workflow and Data Editor/do-file distinctions | Moderate–high for the listed manuals/pages | Manual screenshot, copyright, living pages, and StataNow-specific markers are not one uniform release baseline. |
| SPSS current workflow | Moderate–high for version 32 topics; moderate for 30/28 comparison | Current pages are official but several disclose AI-assisted content; historical manual coverage is partial. |
| Cross-version and cross-product comparison | Moderate | It is a derived qualitative synthesis, not a controlled feature-parity or usability study. |
| Licence/copyright boundary | High for the exact fetched clauses; low for any broader legal conclusion | Only identified clauses/templates were read; full agreements and component licences were not audited. This is not legal advice. |
| Numerical correctness, statistical equivalence, usability, accessibility, rendering, performance, security, and runtime behavior | Unassessed | No application run, rendering test, accessibility audit, numerical reference test, or performance measurement was performed. |

## 7. Open questions and next verification

The following remain open and are deliberately not converted into implementation
claims:

- Should Nalar preserve explicit execution context across project/model/report,
  workfile page, Stata focused frame versus current working frame, and SPSS
  designated versus active windows?
- Should data, dictionary/metadata, model specification, scripts, results, and
  editorial output copies be separate state with explicit ownership and persistence?
- Should import previews, destructive-action confirmation, Undo/Redo, keyboard
  alternatives to drag/drop, and honest capture/freshness states be required, and
  what tests would demonstrate them?
- Which documented commands and GUI actions are actually reproducible in each
  product, and which are not? The fetched sources explicitly prevent a universal
  answer.
- What current SPSS window routing corresponds to the historical designated/active
  terminology? The partial version-27 manual does not answer this for version 32.
- Which SmartPLS workspace label/path is current in a particular build? The fetched
  body and search-index snippet conflict; a runtime or newer primary source would
  be needed to resolve it.
- What do the unread portions of the licence agreements and manuals change? They
  are outside the claims made here and must be fetched before making broader legal
  or feature-parity statements.
- What are Nalar's actual framework, accessibility, rendering, performance, and
  numerical properties? These require the existing later tasks and GitHub Actions,
  not this documentation study.

## 8. Local checks and closeout evidence

- Final static probe command: `python3 /tmp/verify-a006.py`; result: **PASS: 558
  assertions**. The probe checked the four product sections, evidence classes,
  derived Nalar questions, X01–X16, Q01–Q45, D01–D09, unique and complete S/E/T/I
  registers, citation resolution, ASCII/text schematic fences, Markdown table
  shape, control characters, trailing whitespace, image markers, placeholders,
  bare URLs, and local-path/credential markers. It is a structural precheck, not
  proof of the vendor claims or a substitute for human semantic review.
- Final lint command: `/tmp/a006-tools/node_modules/.bin/rumdl check --no-cache
  --output-format json .`; pinned version `rumdl 0.4.3`; result: exit 0 and `[]`
  (zero findings across the repository). The temporary npm installation was used
  because direct GitHub release-asset downloads failed in the sandbox. No tool or
  dependency was added to the repository.
- `git diff --check` passed. The base sandbox had no `cargo`, `rustc`, or `typos`
  binary. Rust compilation/tests and authoritative document checks remain for
  GitHub Actions; these local results are not represented as CI evidence.
- Final semantic audit re-fetched E12 chunks 83–84 and I07 chunks 0–1. It narrowed
  X11 to the four pages with an explicitly recorded AI disclosure and kept the
  explicit general-availability claim on I19, with I07 separately labelled as the
  release-date source. Current SPSS Syntax Editor chrome is not inferred from the
  partial historical I13 manual or third-party tutorials.
- Final-SHA PR checks, `autofix`, and merged-`main` `ci`/`ci-guard` run IDs are not
  yet available at this research-log stage. A-006 must not be marked DONE on the
  basis of this log alone.
