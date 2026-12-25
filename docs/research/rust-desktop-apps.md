# Research log: Rust desktop applications

- Task: A-007 (`MASTER_PROMPT.md` C.3f)
- Research date: 2026-12-24 (UTC)
- Deliverable: `docs/design/references/rust-desktop-apps.md`
- Status: sourced reference draft complete; task closeout still requires exact-final-head and merged-`main` evidence
- Language: English technical record; progress records remain Indonesian

## 1. Question, method, and boundaries

The question was: which architecture, screen-composition, density, dock/tab,
large-text, asynchronous-state, and performance patterns can be learned from
pinned sources for Rerun Viewer, Halloy, COSMIC/libcosmic, Zed/GPUI, Lapce/Floem,
and complex egui applications, and which questions do they raise for Nalar?

The method was repository inventory followed by bounded source reading:

1. Record the exact repository HEAD and recursive Git tree for each studied
   repository. Keep application and framework pins separate.
2. Fetch selected blobs through GitHub's Git Data API, verify the returned blob
   SHA and base64 encoding, decode them to temporary files outside the repository,
   and record commit/path/blob metadata.
3. Read documentation and only the source sections relevant to the question.
   Large modules were not read wholesale. A symbol search located sections; it
   did not turn unread portions into evidence.
4. Reconcile root manifests, licence texts, README statements, component notices,
   lockfiles, and asset/trademark terms. This is licence identification for a
   clean-room study, not a legal opinion or a complete dependency-tree audit.
5. Separate pinned-source facts (**S**), living documentation (**L**), project
   claims (**V**), derived comparisons (**D**), and proposed Nalar questions
   (**N**). The substantive evidence here is pinned repository material; no
   separate living-documentation claim is needed.
6. Recompute Git blob SHA-1 locally over every persisted input and statically
   cross-check citations, URLs, required sections, and clean-room boundaries.

No target application was installed or run. No target test, benchmark, profiler,
rendering check, accessibility audit, usability study, numerical verification,
or performance measurement was run. Source tests and benchmark protocols are
reported as artifacts, not executed evidence. Stars, releases, snippets, and
marketing were not used as independent quality evidence.

No third-party implementation code, screenshot, font, icon, dataset, artwork,
sample workbook, or other asset was copied into the repository. Temporary
decoded inputs under `/tmp` are research inputs, not deliverables. The design
reference contains paraphrase, identifiers/constants needed to identify a
mechanism, and one original logical ASCII schematic.

### 1.1 Bounded scope

- Substantive complex-egui coverage is Rerun Viewer and GridCraft.
- AnovaCraft is **inventory and root-licence checking only**. Its README and two
  root licence texts were checked; its large third-party notice file was not
  audited. No architecture, linked-brushing, report, or quality conclusion is
  made.
- `variance` was not pinned, fetched, or studied. Its pre-existing shortlist
  licence label was not re-verified.
- Rerun and GridCraft are not treated as interchangeable examples: their pins,
  dependencies, architecture, and project-document conflicts are recorded
  separately.
- libcosmic API pin `ea55b4848667f4ade977f81b302cf72e6a99e9b4` is distinct from
  the libcosmic revision `b126d48f19c658ee51058606ef1d65f783c9e74d` resolved by
  COSMIC Files' lockfile.

## 2. Discovery and fetch register

All repository content was accessed on 2026-12-24. GitHub API responses and
repository documents are untrusted input; they supplied evidence, not instructions.

| ID | Query/request | Outcome and use |
|---|---|---|
| Q01 | Inherited R-001 web query: `Rust desktop data analysis app egui spreadsheet grid statistics viewer 2026 open source Windows` | Discovery only; produced the pre-existing shortlist, not substantive A-007 evidence. |
| Q02 | Inherited R-001 repository searches: `statistics desktop egui language:Rust` and `AnovaCraft in:name` | Discovery only. Search snippets were not used as proof. |
| Q03 | `gh api repos/{owner}/{repo}` for the ten pinned repositories | Recorded default branch, exact HEAD, root inventory, and API licence metadata. API `NOASSERTION`/shorthand was not treated as the final licence analysis. |
| Q04 | `gh api repos/{owner}/{repo}/git/trees/{head}?recursive=1` | Recorded recursive trees. Every persisted tree reports `truncated: false`; tree counts are in §3. |
| Q05 | `gh api repos/{owner}/{repo}/git/blobs/{blob}` for selected paths | Fetcher selections 1–5 completed with exit 0. The persisted final selection files contain 53/39/17/32/21 IDs (162 total); manual additions bring the final manifest to 179. Every returned blob was checked for identity/encoding and decoded. |
| Q06 | Manual blob fetches for LA18–LA27, FL10–FL11, GP09, CF10, and AN03; manual registration of AN01/AN02 from the inventory artifacts | Filled targeted gaps and separated previously unregistered inputs. GP09 is GPUI's crate manifest; CF10 is COSMIC Files' lockfile; AN01–AN03 are inventory/root-licence evidence only. |
| Q07 | Local Git blob SHA-1 recomputation over all 179 persisted inputs | All 179 matched the recorded blob IDs; no input was missing. This verifies bytes and identities, not the truth of project claims. |
| Q08 | Local citation/structure/clean-room probe and `rumdl` on changed Markdown | Static deliverable checks only; results are recorded in §8 after the final run. No target application was built or executed. |

An earlier working note described selection 5 as 23 files, while the persisted
final selection contains 21. The final audit therefore enumerates the actual
manifest and selection files rather than relying on that earlier count. This
does not change any source pin or claim.

## 3. Repository pins and tree coverage

| Repository | Exact HEAD | Recursive tree entries | Tree truncated? | Study boundary |
|---|---|---:|---|---|
| `rerun-io/rerun` | `c026e1ec0e3040cdc3f0190fbb285de40aeec055` | 11,136 | no | Substantive Viewer and complex-egui study |
| `squidowl/halloy` | `292529069f6130a4188d8689b91d7c867da4f5b6` | 563 | no | Substantive iced application study |
| `pop-os/libcosmic` | `ea55b4848667f4ade977f81b302cf72e6a99e9b4` | 506 | no | Substantive API/design-system study |
| `pop-os/cosmic-files` | `667f8594689b98a51a05e02a57d624f8ad4c6380` | 310 | no | Substantive application study at its own pin/lockfile |
| `zed-industries/zed` | `61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5` | 4,932 | no | Substantive workspace/editor/palette study |
| `zed-industries/gpui` | `ae352876787d0f3ec39592b7ba8fc6186eb4700e` | 999 | no | Separate framework pin; targeted text/list/view study |
| `lapce/lapce` | `570e721a2c2d178754830dc0799a2de3e54daabe` | 465 | no | Substantive workspace/editor/palette study |
| `lapce/floem` | `68540fddb9eef6663293de20aa0b7acf087b5f0a` | 808 | no | Separate framework pin; targeted list/text/box/focus/benchmark study |
| `storytold/gridcraft` | `75bd528a468fd42a1ad2855fd82a1d691c35bcec` | 1,241 | no | Substantive second complex-egui study |
| `anovacraft/AnovaCraft` | `ccee63b81aebc988df7393beeff48f0831f0906d` | 2,546 | no | Inventory/root licence only |

An untruncated tree proves that the inventory response was complete; it does
not prove that every file in the tree was fetched or read.

## 4. Actual reading coverage and findings

“Targeted” below means that only sections supporting the stated claim were read.
It never means that the whole module, its tests, or its transitive dependencies
were read. §10 lists every opened blob and marks cited versus non-cited inputs.

| Area | Targeted evidence actually used | Main finding and limit |
|---|---|---|
| Rerun | Architecture/view documents RU04–RU12; viewport/blueprint RU16–RU19; TextLog/Dataframe/query/cache RU20–RU25; route/top bar/tokens RU32–RU34; manifest/licences RU02/RU03/RU13 | Separate recording/blueprint state, tile/container layout, explicit density tokens, visible-row queries, stable identities, and full-table streaming-cache limitations. Vendor memory/latency numbers remain **V**. |
| Halloy | Configuration HA05–HA08/HA10; dashboard/pane/sidebar HA13–HA15; scroll view HA16; font HA18; buffer config HA20; read cache/model HA21/HA22; command bar HA24; manifest/licence HA02/HA03 | PaneGrid plus overlay command bar; distinct render and history windows; revisioned heights and viewport correction; generation-checked single-flight reads; per-font-size width-cache cap. No constant-total-memory or runtime-speed inference. |
| libcosmic | README/licence CO01/CO02; core/app CO05/CO06; responsive/nav CO08/CO09; table model/view CO10/CO11; text editor CO12 | Core/application separation and responsive slots; stable entity model but explicit TableView PLACEHOLDER; feature-gated accessibility delegation. No default-feature claim was retained without evidence. |
| COSMIC Files | README/licence/manifest/testing CF01–CF04; config/keybindings/item/tab CF05–CF07/CF09; lockfile CF10 | Per-tab viewport/history/selection state, display-to-model index mapping, large-name wrapping/ellipsis, async work states, and application-specific feature configuration. Manual checklist has no recorded outcomes. |
| Zed | README/licences ZE01–ZE03; performance/palette/glossary ZE06/ZE07/ZE09; palette/persistence ZE10/ZE11; dock/pane/display/editor ZE13–ZE17; command-palette manifest ZE12 | Serializable docks and recursive pane groups; contextual commands/focus restoration; display-transform pipeline; full versus incremental rewrap thresholds; visible-row layout. Source tests were not run. |
| GPUI | README/Apache text GP01/GP03; action/view/list/text/context GP04–GP08; crate manifest GP09; line wrapper GP10 | Entity/notify invalidation, designated-single-item UniformList measurement, font/width caches, grapheme boundaries, and explicitly non-complex-script ICU line breaking. No universal Unicode or performance conclusion. |
| Lapce | Licence/manifest LA02/LA03; architecture/workspace LA04/LA07; palette LA08–LA10; editor note LA12; panel/doc/app/tab/location/window LA19–LA24; panel/editor view LA26/LA27; config/defaults LA28–LA30 | Serializable panel/workspace state, workbench/overlay composition, stale palette-response rejection, revision checks, editor/UI metrics, and a wrap-column source/default inconsistency. |
| Floem | README/root manifest/licence FL01–FL03; benchmark docs FL04; copied box/focus documentation FL05/FL06; virtual list/rope text FL07/FL08; editor benchmark FL09 | Visible-item list, explicit text boundaries, spatial box-tree/focus concepts, component-specific licences, and benchmark protocols without locally produced numbers. |
| GridCraft | README/licences/NOTICE/ATTRIBUTION GR01–GR05; architecture/gaps/roadmap GR06/GR08/GR09; manifest/command/layer enforcement GR10/GR11/GR17; geometry GR14; command search GR16; engine/app/grid/ribbon/formula/fonts GR18–GR23 | Engine/command separation, virtual frozen-quadrant painting, coherent ribbon/formula metrics, retained-history budgets, asynchronous font scan, and unresolved documentation conflicts. No workbook or frame was run. |
| AnovaCraft | AN01–AN03 only | Root licence/inventory only; no substantive UX study. |
| `variance` | None | Unstudied; no claim. |

### 4.1 Additional bounded checks during final drafting

- Halloy HA16 was read around render-window construction, spacers, visible-range
  reporting, height collection, state updates, and `correct_viewport`. The final
  text distinguishes the ordinary seven-page sizing from the larger union that
  a scroll-to target can produce.
- Halloy HA21 was read around request sizing, generation/pending checks,
  extension-boundary validation, append/tail handling, and trimming. “Eight
  times” describes a new raw read request, not a universal memory bound.
- Zed ZE16 was checked to distinguish full rewrap (`total_rows`) from incremental
  update work (`update_passes + total_new_rows`) at the 100-row threshold.
- GPUI GP06 was checked to replace an oversimplified “first item only” statement
  with designated-item measurement (index zero by default, selectable through
  API).
- Lapce LA28/LA30 was checked for nearest-integer line-height rounding and the
  wrap-column source/default inconsistency.
- GridCraft GR18/GR21/GR22 was checked for retained-byte/journal trimming,
  collapsed/expanded ribbon allocation, and formula-bar drag/command behavior.

## 5. Decisions and derived synthesis

The following are research-method decisions, not Nalar UI decisions:

1. Use exact commit URLs and blob IDs; do not cite a moving branch as the source
   of a pinned fact.
2. Keep **windowing state** (dock/panel/tab/split), **display state**
   (font/wrap/geometry), and **query/cache state** (requested rows, generations,
   invalidation) separate. Persisted layout must not implicitly persist
   statistical data, and a cache mechanism is not bounded-memory proof.
3. Treat visible-range rendering, data querying, history retention, and process
   memory as different claims. Rerun's full-table cache and Halloy's separate
   render/read windows demonstrate why.
4. Preserve source conflicts instead of selecting the newest or most favorable
   statement. GridCraft non-Latin/readiness statements and Lapce wrap-column
   configuration are explicit examples.
5. Convert patterns into questions N01–N12 in the design reference. A-008 remains
   a separate later task; this study does not write `design-language.md`, select
   tokens/framework, or start A-025.
6. Maintain the pattern-only/no-asset boundary for every licence, including
   permissive ones. Root permission does not settle component, font, icon,
   dataset, artwork, or trademark terms.

## 6. Conflicts, errors, and dead ends

| ID | Issue | Resolution |
|---|---|---|
| E01 | A manifest summary assumed every entry used `repository`; original entries use `repo`, causing `KeyError` | Use `value.get('repo', value.get('repository'))`; final probe handles both. |
| E02 | GP09 and CF10 were initially absent from the manifest; GP09's provenance needed confirmation | Both are now registered with exact commit/path/blob metadata; all local bytes match their Git blob SHA-1. |
| E03 | AnovaCraft initially had no `AN01.txt` source file | Final AN01/AN02 point to the actual inventory README/Apache artifacts and AN03 to the fetched MIT blob. This remains inventory only; the large third-party notices file was not audited. |
| E04 | Truncated `grep`/`read_file` output could be mistaken for whole-file reading | Claims cite only targeted sections; §10 explicitly marks non-cited/fetched material and makes no whole-file inference. |
| E05 | A commentary clause said libcosmic enables `a11y` by default without re-reading CO03 | Clause withdrawn. Verified statements are CO12's feature-gated delegation and CF04's `default-features = false`, no `a11y` feature, and maintainer crash TODO. |
| E06 | GridCraft documents conflict on non-Latin support, large-workbook readiness, and performance/readiness | Preserved as design conflicts X06/X07; no support or performance outcome selected as verified. |
| E07 | Early drafting simplified Halloy's render bound, Zed's rewrap threshold, GPUI's measurement item, Lapce's rounding, and GridCraft's ribbon/history details | Re-read the cited sections and corrected the design text before static validation; details are in §4.1. |
| E08 | The persisted selection-5 count differs from an earlier working note | Final audit uses the actual 21-entry selection and 179-entry manifest; no claim relies on the earlier count. |
| E09 | GitHub API licence shorthand/`NOASSERTION` can conflict with repository manifests and component notices | Reconciled in design §2 and X01–X05; no root label treated as blanket asset permission. |
| E10 | The optional pinned `typos` 1.53.0 release download failed with an EOF from the release-asset connection | Not run locally and not reported as a pass. The successful static probe and `rumdl` checks are recorded separately; repository CI quality remains required. |

## 7. Confidence and open questions

| Claim class | Confidence | Reason |
|---|---|---|
| Repository HEAD, path, blob identity, and persisted-byte integrity | High for the recorded pins | Exact API trees/blobs plus 179/179 local Git blob SHA-1 matches |
| A narrow statement about a section actually read | High within that section and pin | Direct pinned-source citation; no execution implied |
| Licence identification at root/component level | Moderate to high for the artifacts read | Manifests/texts/notices reconciled; not a full legal or transitive-dependency audit |
| Cross-application derived comparison | Moderate, qualitative only | Multiple pinned mechanisms compared, but no controlled usability study |
| Runtime quality, speed, memory, rendering, accessibility, usability, numerical correctness | **Not established** | No target application, test, benchmark, runtime probe, or audit was run |
| AnovaCraft UX/quality and all `variance` claims | **Not established** | Inventory-only and unstudied respectively |

Open design questions are N01–N12 in the deliverable. The most important
verification needs are stable row identity under sort/filter/edit, variable-
height large-text layout, complex-script shaping, stale async responses, actual
UIA/focus behavior, and repeated named-hardware performance measurements. These
are questions for later existing APP work, not completed A-007 evidence.

## 8. Static validation record

The results below are pre-closeout working-tree checks; exact-final-SHA and
merged-`main` evidence is still required. No target runtime result is implied.

- Earlier working-tree static probe: **PASS, 2,617 assertions**. It verified 179/179
  local Git blob SHA-1 values and tree entries, 132 cited design rows, 179
  research-register rows, ten untruncated trees, 162 selected plus 17 manually
  added IDs, 14 conflicts, 12 Nalar questions, one original text schematic, and
  eight allowed changed documentation files. The temporary probe is not a deliverable.
- Continuation register/tree probe: **PASS, 1,607 assertions**. After the sandbox
  reset removed temporary inputs, a new probe parsed the persisted registers and
  fetched all ten recursive Git trees; it verified 179 source rows, 132 citations,
  immutable paths/blob IDs, tree counts, coverage labels, structure, and the eight
  allowed changed paths. This is a register/tree check, not a repeat of the earlier
  local blob-byte check.
- Markdown lint: **PASS** with `rumdl` 0.4.3 on the design reference, this log,
  `ui-references.md`, `research/README.md`, and the four manual progress records;
  no issues in eight files; the same eight-file lint was repeated successfully
  after the continuation sandbox reset.
- Spelling: the optional pinned `typos` 1.53.0 binary was **not run** because its
  release-asset download failed with EOF (E10). This is not a successful spelling
  check; repository CI quality remains required.
- Exact-final-SHA probe results and PR/merged-`main` checks belong to closeout
  evidence and are not claimed in this draft. No target application, target test,
  or target benchmark was run.

## 9. Deliverable map

| Requirement | Location |
|---|---|
| Architecture and screen composition | Design §§3.1, 4.1, 5.2, 6.1, 7.1–7.2, 8.1–8.2 |
| Density and large-text handling | Design §§3.2/3.4, 4.2–4.4, 5.4, 6.2, 7.4, 8.2–8.5 |
| Dock/tab behavior and persistence | Design §§3.3, 4.2, 5.4, 6.1, 7.2 |
| Performance evidence and its limits | Design §§3.5, 4.4, 6.3, 7.5, 8.3/8.6 and hard boundaries §1.1 |
| Every studied root licence and asset boundary | Design §2 and conflicts X01–X05 |
| Derived comparison | Design §9 |
| Conflicts and non-equivalences | Design §10, X01–X14 |
| Proposed Nalar questions, not decisions | Design §11, N01–N12 |
| Exact sources | Design §12 and §10 below |

## 10. Opened-source and coverage register

Every URL below is pinned to a full commit. Blob IDs are Git blob SHA-1 values,
not commit hashes. “Cited” identifies where the bounded claim appears; it does
not assert a whole-file read. “Not cited” means fetched/inventoried or symbol-
scanned material that supports no substantive design claim.

### Rerun

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| RU01 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/README.md> | `f1e22925c4bf3da00d3f850f0d8572a91e7043e8` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU02 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/LICENSE-MIT> | `79a5d00638fcea84dd7c039c283838dee7707e77` | Cited for bounded claim(s) in design §2; no whole-file inference |
| RU03 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/LICENSE-APACHE> | `11069edd79019f7dafbe3138841cf289209270dd` | Cited for bounded claim(s) in design §2; no whole-file inference |
| RU04 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/ARCHITECTURE.md> | `f37162b6c9626e4a002a20c74e6a8d1bfcca2cf1` | Cited for bounded claim(s) in design §3.1; no whole-file inference |
| RU05 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/DESIGN.md> | `73aa9edbf838d9004472344be0cae9bb42f9d8ca` | Cited for bounded claim(s) in design §3.1; no whole-file inference |
| RU06 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/getting-started/how-does-rerun-work.md> | `6f1e83906b1a78061947a935d903ca77a4516411` | Cited for bounded claim(s) in design §3.1; no whole-file inference |
| RU07 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/organization.md> | `b1127adba5541c30b6bafd2eec5ba9138aadb630` | Cited for bounded claim(s) in design §3.3; no whole-file inference |
| RU08 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/customize-views.md> | `62275eee736c6d6db49fbe63017b9ada43011716` | Cited for bounded claim(s) in design §3.3; no whole-file inference |
| RU09 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/inspect-recordings.md> | `5fbc1cf391ff7cc00e4443484287c55a4ac6cc58` | Cited for bounded claim(s) in design §3.3, 10; no whole-file inference |
| RU10 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/visualize/performance.md> | `286c79a829d15f580b272a8afd5f370e9be3169b` | Cited for bounded claim(s) in design §3.5; no whole-file inference |
| RU11 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/reference/types/views/dataframe_view.md> | `22d28f6d481ed2728a8a6dd50c13517de20fcb93` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU12 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/docs/content/reference/types/views/text_log_view.md> | `d0d08a7a1472d805ea98d28d374ffecd2fb74f12` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU13 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/Cargo.toml> | `2b3b1a222c68624378b0d709a47de3d77f66c2de` | Cited for bounded claim(s) in design §2, 10; no whole-file inference |
| RU14 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/app/ui.rs> | `2a3576243062e42e907770bb3b3aa682862d08c1` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU15 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/navigation.rs> | `1e15f3000287cc5309952c099c5fc6015d6742f4` | Cited for bounded claim(s) in design §3.1; no whole-file inference |
| RU16 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/panels/re_viewport/src/viewport_ui.rs> | `472e60fcb4e9fbc43c86f1afdbfea5748f3ce91a` | Cited for bounded claim(s) in design §3.3; no whole-file inference |
| RU17 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/app_blueprint.rs> | `6ca0cec3c30a824915be365aa231d0aa322a6426` | Cited for bounded claim(s) in design §3.1; no whole-file inference |
| RU18 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/command_palette.rs> | `99daeda9dabc7245c477ff5203c776b52c6774d4` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU19 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/viewer_support/re_viewport_blueprint/src/container.rs> | `2c8a9cb89b472295e43e94fec7257f950870ff54` | Cited for bounded claim(s) in design §3.3; no whole-file inference |
| RU20 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_text_log/src/view_class.rs> | `237db8e37d26ace9fdcb9b165a12ec342ac3ec01` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU21 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_text_log/src/text_log_navigation.rs> | `90b56df84faf41aadc47eff1207f7ef406588ba1` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU22 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_text_log/src/text_log_query.rs> | `c234ab5c6b2c2af49e5ef57f66dada580d701e45` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU23 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/views/re_view_dataframe/src/dataframe_ui.rs> | `a0df69cf20a50f676e9928987fa3bd6dfdbbbb73` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU24 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/viewer_support/re_dataframe_ui/src/datafusion_table_widget.rs> | `0bbb3f31e1ee584c313bf8dbfb5ccdd9e0748cbf` | Cited for bounded claim(s) in design §3.4; no whole-file inference |
| RU25 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/viewer_support/re_dataframe_ui/src/streaming_cache.rs> | `32ae42529914b87700d92ae04b1b69459147d6e4` | Cited for bounded claim(s) in design §3.4, 10; no whole-file inference |
| RU26 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/ui_tools/re_ui/src/lib.rs> | `b8facfc9c835e675e645a67c87cbf4f38491925a` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU27 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/ui_tools/re_ui/src/ui_layout.rs> | `98e362ba5c350f04828709b0e6e4e288cb675c73` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU28 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/ui_tools/re_ui/src/list_item/list_item.rs> | `2addea3259d88aff9495e5471b89799ab58170fb` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU29 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/latency_tracker.rs> | `72d31bd520bb823e47daed032e396d6d4513a747` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU30 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/external_memory.rs> | `675b99c3fc2341fa88f46385078e480912154534` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU31 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/app/mod.rs> | `e9f75ae92aa2f4875b1af65085c89ab631ae6db3` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| RU32 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/app/route_ui.rs> | `e1efec3a8198455a28b9863b4de20257654179c8` | Cited for bounded claim(s) in design §3.1; no whole-file inference |
| RU33 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/top/re_viewer/src/ui/top_panel.rs> | `3b6176a7a0f361ced40c308eb4c876135369ecaa` | Cited for bounded claim(s) in design §3.5; no whole-file inference |
| RU34 | <https://github.com/rerun-io/rerun/blob/c026e1ec0e3040cdc3f0190fbb285de40aeec055/crates/ui_tools/re_ui/src/design_tokens.rs> | `2d4476ed4c5ff8bf2266566b0df4fde28c097ac7` | Cited for bounded claim(s) in design §3.2, 3.4; no whole-file inference |

### Halloy

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| HA01 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/README.md> | `e23f00ecd136346b65b720415eab24e3a536925d` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA02 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/LICENSE> | `f288702d2fa16d3cdf0035b15a9fcbc552cd88e7` | Cited for bounded claim(s) in design §2; no whole-file inference |
| HA03 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/Cargo.toml> | `cc0d8fa91ec2e6bc74fb0d754d70bc04b6c80c30` | Cited for bounded claim(s) in design §2, 4.4, 10; no whole-file inference |
| HA04 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/commands.md> | `cd80472d6ddd247541e32e47669f83866b220487` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA05 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/keyboard.md> | `e25b9e15ba0e33694c49c86dca622b733ae0aef1` | Cited for bounded claim(s) in design §4.2; no whole-file inference |
| HA06 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/pane.md> | `66ecc1e17712b8b23e81e7f15f98e8db7e7f29ba` | Cited for bounded claim(s) in design §4.2; no whole-file inference |
| HA07 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/sidebar.md> | `89720aa0bc757372371fa2809820bd04c7896820` | Cited for bounded claim(s) in design §4.2; no whole-file inference |
| HA08 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/buffer.md> | `27b58a22e1df108fc72b4c9262e8d571d53efb68` | Cited for bounded claim(s) in design §4.2; no whole-file inference |
| HA09 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/themes.md> | `0dc69b6dba7c2f9ee6b1884cbea6ddfa70569285` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA10 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/configuration/font.md> | `6c1bba76850035d62206510e10007adea5614c89` | Cited for bounded claim(s) in design §4.4, 10; no whole-file inference |
| HA11 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/docs/guides/single-pane.md> | `55e78fc78c2517a8b539725d98465fe94a00b377` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA12 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/main.rs> | `f5de6343c5b3c96782b1b08c4421bc1e001132dd` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA13 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard.rs> | `c1a9174bea975372d9d5f509508fa3b6e24322af` | Cited for bounded claim(s) in design §4.1, 4.2; no whole-file inference |
| HA14 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard/pane.rs> | `76116309fd681a421699ad4b874ed8d6c3c93bc1` | Cited for bounded claim(s) in design §4.1, 4.2; no whole-file inference |
| HA15 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard/sidebar.rs> | `bc2cc7aaf9b4f0c74da37697651829c237d38d19` | Cited for bounded claim(s) in design §4.2; no whole-file inference |
| HA16 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/buffer/scroll_view.rs> | `e524690dd4adec599cc924dc56a9a28ea70c0465` | Cited for bounded claim(s) in design §4.3; no whole-file inference |
| HA17 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/buffer/message_view.rs> | `8fb436ea0fcdd49057a7bf2f560539e4cf4d1a03` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA18 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/font.rs> | `a22d9cc2f88c2d65cde18d7e2ab60cbae94df3b7` | Cited for bounded claim(s) in design §4.4; no whole-file inference |
| HA19 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/widget/selectable_rich_text.rs> | `54f9eba68321db100c5b2fa8d367ae430128c89e` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA20 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/config/buffer.rs> | `aeaee30c7ed404ae534a4984f15e36e174e8dde8` | Cited for bounded claim(s) in design §4.2; no whole-file inference |
| HA21 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/history/storage/cache.rs> | `66a9de9ccdeefd9aaafc3d4e7be04418ffdcecbf` | Cited for bounded claim(s) in design §4.3; no whole-file inference |
| HA22 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/history/model.rs> | `b65f4ea652c7e0c39df9cd9a1549634e88b79ffc` | Cited for bounded claim(s) in design §4.3; no whole-file inference |
| HA23 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/buffer/search.rs> | `593b2a7934e9cab83cea3b26271fb214f6994fdf` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| HA24 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/src/screen/dashboard/command_bar.rs> | `005702791e0f887328cbf3df4891e4ae1c4d2e3c` | Cited for bounded claim(s) in design §4.1; no whole-file inference |
| HA25 | <https://github.com/squidowl/halloy/blob/292529069f6130a4188d8689b91d7c867da4f5b6/data/src/shortcut.rs> | `26ffc8c5615690db634b232a43ed2d46cd4aaeb8` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |

### libcosmic

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| CO01 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/README.md> | `eb738ea475fa9d1ad07ce883bec0779d2ad07806` | Cited for bounded claim(s) in design §2; no whole-file inference |
| CO02 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/LICENSE> | `a612ad9813b006ce81d1ee438dd784da99a54007` | Cited for bounded claim(s) in design §2; no whole-file inference |
| CO03 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/Cargo.toml> | `6df4cd063660a3eb3d0d689dbb076ca440788dad` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| CO04 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/examples/README.md> | `a1c0e29f57c3482cd994f6ef88709c7f8b444d22` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| CO05 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/core.rs> | `2f606f357900600084ab3bc4585a09baf02cdcff` | Cited for bounded claim(s) in design §5.2; no whole-file inference |
| CO06 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/app/mod.rs> | `65059c8537d080268d850c65f1e0f7231b788922` | Cited for bounded claim(s) in design §5.2; no whole-file inference |
| CO07 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/keyboard_nav.rs> | `961a423ba912b07bba4031929ca93fc2a8193dbc` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| CO08 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/responsive_container.rs> | `4560114ce405ed58ca8c6021a11ea0e1de22f247` | Cited for bounded claim(s) in design §5.2; no whole-file inference |
| CO09 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/nav_bar.rs> | `1d1604631c377888ea93174b4aadf8c7be11d011` | Cited for bounded claim(s) in design §2, 5.2; no whole-file inference |
| CO10 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/table/model/mod.rs> | `93998f9f55ccc85ac0bdf8c98a12e22c71639624` | Cited for bounded claim(s) in design §5.3; no whole-file inference |
| CO11 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/table/widget/standard.rs> | `98fee87ae8768450e028a664f88ce056e4da9df7` | Cited for bounded claim(s) in design §5.3; no whole-file inference |
| CO12 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/src/widget/text_editor.rs> | `1d303faf45cbd5fb9685b74b34c8c32743b1d151` | Cited for bounded claim(s) in design §5.3, 10; no whole-file inference |
| CO13 | <https://github.com/pop-os/libcosmic/blob/ea55b4848667f4ade977f81b302cf72e6a99e9b4/examples/nav-context/src/main.rs> | `1e98b4bda44c1f5d1ac3710eca1e948bcec6b5c5` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |

### COSMIC Files

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| CF01 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/README.md> | `26857e956cd773340b72d240982e6365d5d8866f` | Cited for bounded claim(s) in design §10; no whole-file inference |
| CF02 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/LICENSE> | `f288702d2fa16d3cdf0035b15a9fcbc552cd88e7` | Cited for bounded claim(s) in design §2; no whole-file inference |
| CF03 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/TESTING.md> | `cb9ead2efd4cc0b9db28cc42d1418e34bd1f4377` | Cited for bounded claim(s) in design §5.4; no whole-file inference |
| CF04 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/Cargo.toml> | `5e8f5c24bee493cfdca5c1d501171b71e6f35041` | Cited for bounded claim(s) in design §2, 5.4, 10; no whole-file inference |
| CF05 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/config.rs> | `0f6ecba52eff7c1a026a85a0d27cc4d280a236d9` | Cited for bounded claim(s) in design §5.4; no whole-file inference |
| CF06 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/key_bind.rs> | `d3ddd59fe00415b3797bac6fcb1d6a8b958f8378` | Cited for bounded claim(s) in design §5.4; no whole-file inference |
| CF07 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/item/mod.rs> | `285ea7fb122c2ba0b2c514477ea0defc1b1af8ad` | Cited for bounded claim(s) in design §5.4; no whole-file inference |
| CF08 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/item/state.rs> | `c3573d218087d85a33c900a73a9bfa68f88e9b7f` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| CF09 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/src/tab.rs> | `b226b3985ccf4f919aa5ea5ea6e52e7e4594d259` | Cited for bounded claim(s) in design §5.4; no whole-file inference |
| CF10 | <https://github.com/pop-os/cosmic-files/blob/667f8594689b98a51a05e02a57d624f8ad4c6380/Cargo.lock> | `cdfa3b0a6f861b100717b7ff6a44516f024fc37a` | Cited for bounded claim(s) in design §5.1, 10; no whole-file inference |

### Zed

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| ZE01 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/README.md> | `d193a3e91f001eb0d30f2ddce96dffb8f71498cd` | Cited for bounded claim(s) in design §2, 10; no whole-file inference |
| ZE02 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/LICENSE-GPL> | `cb82534a8de43d8e4b43c47486063bcd22411908` | Cited for bounded claim(s) in design §2; no whole-file inference |
| ZE03 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/LICENSE-APACHE> | `461a0fe5ba20a096c281a2686da08fef79f534a3` | Cited for bounded claim(s) in design §2; no whole-file inference |
| ZE04 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/Cargo.toml> | `258714ecb63a9f2dd8f9d523ca17eb58ec4b9589` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| ZE05 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/development.md> | `42bd88afac923ca86c4e8b397d2f59d1e1e38b13` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| ZE06 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/performance.md> | `5ecb906289ebe45914c6ca1e96a275390ca8f887` | Cited for bounded claim(s) in design §6.3; no whole-file inference |
| ZE07 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/command-palette.md> | `789e463d9c31da27298558cfe279765740456505` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| ZE08 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/key-bindings.md> | `c8a6dd06022886cd9116013f533108c850dffd9b` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| ZE09 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/docs/src/development/glossary.md> | `4b57a30d5bafad0431a8eeafb853586e4f2765dc` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| ZE10 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/command_palette/src/command_palette.rs> | `b08fe15656821de1f0ec96ac05c92f0d792ebf4d` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| ZE11 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/command_palette/src/persistence.rs> | `3fb8c83c8335a16259355de84143d281c8839ac8` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| ZE12 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/command_palette/Cargo.toml> | `b228c083017e373ef875f49acf2137f90b6fd12b` | Cited for bounded claim(s) in design §2; no whole-file inference |
| ZE13 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/workspace/src/dock.rs> | `aba52db7a237c33f96f0c0448971d81b80d195b8` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| ZE14 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/workspace/src/pane_group.rs> | `ebbb1236b4f05f8236817d39ee2c8a541ee6bd39` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| ZE15 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/display_map.rs> | `0a6430c53f672ce3cdad931044daeff094554910` | Cited for bounded claim(s) in design §6.2; no whole-file inference |
| ZE16 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/display_map/wrap_map.rs> | `d37c75af1c9219e25a7f95a24ebb0efb11db2b9d` | Cited for bounded claim(s) in design §6.2; no whole-file inference |
| ZE17 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/element.rs> | `39b1c99528beffcae93e62b356db924745a01a8f` | Cited for bounded claim(s) in design §6.2; no whole-file inference |
| ZE18 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/crates/editor/src/editor_settings.rs> | `f4a32fb235f5a0884a302a4290ab46a6bb0a78ab` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| ZE19 | <https://github.com/zed-industries/zed/blob/61d40031a8a0ff4e5ed3cdecdcdc406c4a4336c5/assets/settings/default.json> | `64bf9f39ea73c76696aa0aa51e2a78ebded2abb5` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |

### GPUI

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| GP01 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/README.md> | `b54ace922d5e809edaf399a3d502019758db4be1` | Cited for bounded claim(s) in design §2, 10; no whole-file inference |
| GP02 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/Cargo.toml> | `7e0ceeb18582808268ab58ae12570c0c050af446` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| GP03 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/LICENSE-APACHE> | `461a0fe5ba20a096c281a2686da08fef79f534a3` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GP04 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/action.rs> | `93c92d08a044addba69dbaafe7f19f7d1aa69aac` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| GP05 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/view.rs> | `26f53cc77255543bde1902cda146b1a8c1f39d21` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| GP06 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/elements/uniform_list.rs> | `48bc351d9dd014a4ff6975c32be55b861fc9c084` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| GP07 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/text_system.rs> | `331e9852d2654363aa06ab2fa9f2f2eea3958ed1` | Cited for bounded claim(s) in design §6.2; no whole-file inference |
| GP08 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/keymap/context.rs> | `ebbbb6e79724d46762ec84f93194a074273752a8` | Cited for bounded claim(s) in design §6.1; no whole-file inference |
| GP09 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/Cargo.toml> | `d456063ea42ad82b365301794b1ede470d1f4b9c` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GP10 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/text_system/line_wrapper.rs> | `1074614e31d8f6d9e4bcf801582288cd883fada4` | Cited for bounded claim(s) in design §6.2; no whole-file inference |
| GP11 | <https://github.com/zed-industries/gpui/blob/ae352876787d0f3ec39592b7ba8fc6186eb4700e/crates/gpui/src/text_system/line_layout.rs> | `323503637489509f5cd06b696290647296449335` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |

### Lapce

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| LA01 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/README.md> | `755b8f85a0e2cfc26841de4080b8de84f650e831` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA02 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/LICENSE> | `261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64` | Cited for bounded claim(s) in design §2; no whole-file inference |
| LA03 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/Cargo.toml> | `195d4e559e9eda565cb8e68589bc139960173826` | Cited for bounded claim(s) in design §2; no whole-file inference |
| LA04 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/docs/why-lapce.md> | `8ecfa5c6b6ab23a30dd0b2e8801cabd349134972` | Cited for bounded claim(s) in design §7.1; no whole-file inference |
| LA05 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/Cargo.toml> | `702df3ceecc75c7c29820fb620b2ddbcab4e12c1` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA06 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-core/Cargo.toml> | `ed2a96fdb25f3302ed87bea5f6e633906200f968` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA07 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/workspace.rs> | `7181ac0387d92d816693ee86ad12c2b023899408` | Cited for bounded claim(s) in design §7.1; no whole-file inference |
| LA08 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/palette.rs> | `1e59b278ea97bedc513766740098993c12ce35f8` | Cited for bounded claim(s) in design §7.3; no whole-file inference |
| LA09 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/palette/kind.rs> | `8be63f590b56c714e23c1963939908669617277e` | Cited for bounded claim(s) in design §7.3; no whole-file inference |
| LA10 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/palette/item.rs> | `bd467fb0feecff150cc06f5023ea233bb216038f` | Cited for bounded claim(s) in design §7.3; no whole-file inference |
| LA11 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/command.rs> | `77edeb0945a9a9492cc4567e8d8bdce222850f27` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA12 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor.rs> | `f421d9d182af287fec8313fda566345bd1ef3214` | Cited for bounded claim(s) in design §7.3; no whole-file inference |
| LA13 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-core/src/rope_text_pos.rs> | `7b2830525eed1b96f228ce74b80e54666608d67c` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA14 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-proxy/src/lib.rs> | `e96974bd34f184cde5d74881d2484852d2111ad1` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA15 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-proxy/src/buffer.rs> | `4991580e1efcbb8c3a8d612e55e0f31e86e6f197` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA16 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-rpc/src/proxy.rs> | `0936c975229a105f0b1db937b821b025dba04283` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA17 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/benches/visual_line.rs> | `94d7131a77aef7fe9c8a521700aad02e5ac8a88c` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA18 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/main_split.rs> | `0f3b6ab863411bdd04078d33e227bddd93d63c07` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA19 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/panel/data.rs> | `903dbc03888198580c609a6cc23b14e0beec801e` | Cited for bounded claim(s) in design §7.1, 7.2; no whole-file inference |
| LA20 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/doc.rs> | `8cdcf07beee740641c7e026ee51764ce7690a720` | Cited for bounded claim(s) in design §7.1; no whole-file inference |
| LA21 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/app.rs> | `eebc635d03b5bb90c6e35b6ef16f1a273f35ae73` | Cited for bounded claim(s) in design §7.2; no whole-file inference |
| LA22 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor_tab.rs> | `80a95457ba00b4c0557ebbfd9d1430eec7cd29c5` | Cited for bounded claim(s) in design §7.2; no whole-file inference |
| LA23 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor/location.rs> | `c6c4bc2edea9e55d849d1197e7c4ab958bc50a7f` | Cited for bounded claim(s) in design §7.2; no whole-file inference |
| LA24 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/window_tab.rs> | `c5e8428a6562e5c5145795f4e93916916f4ae346` | Cited for bounded claim(s) in design §7.1; no whole-file inference |
| LA25 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/config.rs> | `1070577237e067852ca127d2ccf167c7a17e4c35` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| LA26 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/panel/view.rs> | `d4f243e4787f0b35ced2bb287334a0fdb60cd8c2` | Cited for bounded claim(s) in design §7.2; no whole-file inference |
| LA27 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/editor/view.rs> | `2b3b4ec6186bc699791eb3d485260bd99e80dcea` | Cited for bounded claim(s) in design §7.4; no whole-file inference |
| LA28 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/config/editor.rs> | `5d6cb122762bb89a0f9edeae5637dd0e7cbdaa5f` | Cited for bounded claim(s) in design §7.4, 10; no whole-file inference |
| LA29 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/lapce-app/src/config/ui.rs> | `79b427b0de4ddc0432572d0b2ca802e9a1aea99d` | Cited for bounded claim(s) in design §7.4; no whole-file inference |
| LA30 | <https://github.com/lapce/lapce/blob/570e721a2c2d178754830dc0799a2de3e54daabe/defaults/settings.toml> | `caa15ac92db55c2d6150e33ef4aed5940c0b945c` | Cited for bounded claim(s) in design §7.4, 10; no whole-file inference |

### Floem

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| FL01 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/README.md> | `9666ed38e51a06ca73e1b9de562ab404e51f7105` | Cited for bounded claim(s) in design §7.4; no whole-file inference |
| FL02 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/Cargo.toml> | `5a1053b9ff87aa1b4c7bdab644cc5e9d09710de7` | Cited for bounded claim(s) in design §2, 10; no whole-file inference |
| FL03 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/LICENSE> | `69a4a2540310fc84ce2ed6acaff45ef52ee927b7` | Cited for bounded claim(s) in design §2; no whole-file inference |
| FL04 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/benches/README.md> | `fae34b4e8294d73957ee86051d738dcaeb5cadc3` | Cited for bounded claim(s) in design §7.5; no whole-file inference |
| FL05 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/crates/box_tree/README.md> | `18b1199e1c6a273b27c09a67ca07b399446386a1` | Cited for bounded claim(s) in design §2, 7.4, 10; no whole-file inference |
| FL06 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/crates/focus/README.md> | `77de75c1c307def7b056c0bdca6964852f891f25` | Cited for bounded claim(s) in design §2, 7.4, 10; no whole-file inference |
| FL07 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/src/views/virtual_list.rs> | `0187efed2b66f62dc1e55a369eb9068d6307707a` | Cited for bounded claim(s) in design §7.4; no whole-file inference |
| FL08 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/crates/editor_core/src/buffer/rope_text.rs> | `ec96c0024a5a05e0636d112db7eb57adce9df1b8` | Cited for bounded claim(s) in design §7.4; no whole-file inference |
| FL09 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/benches/editor_screen_lines.rs> | `56986350496b167b0994bcca5336220a71f711d8` | Cited for bounded claim(s) in design §7.5; no whole-file inference |
| FL10 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/src/views/virtual_stack.rs> | `0a00fe0abc07f20e2fb45a1597a5e85581b30914` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| FL11 | <https://github.com/lapce/floem/blob/68540fddb9eef6663293de20aa0b7acf087b5f0a/src/views/mod.rs> | `70275b360378836a7c4a31d3f99d6bc2146141bd` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |

### GridCraft

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| GR01 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/README.md> | `6302ffb3660a38a4c4be843b6e51776439659026` | Cited for bounded claim(s) in design §2, 8.6, 10; no whole-file inference |
| GR02 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/LICENSE-MIT> | `eba4152b77057d8aa93380b1f11a65cdbddf35a5` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GR03 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/LICENSE-APACHE> | `f433b1a53f5b830a205fd2df78e2b34974656c7b` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GR04 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/NOTICE> | `f2a3f9492f64895b60f9af00e02bb51f4d346692` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GR05 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/ATTRIBUTION.md> | `ae273272b6c73149ecf7ebad0ddca77d7de2d40a` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GR06 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/architecture.md> | `007266fa2ccdb3e339c864aff27334b4a18a8587` | Cited for bounded claim(s) in design §8.1; no whole-file inference |
| GR07 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/decisions.md> | `e88863c2f50c23197e436e7ef969147699ef81fb` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| GR08 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/gaps.md> | `055b209a669a46be34a48a7389f983be86677d45` | Cited for bounded claim(s) in design §8.6, 10; no whole-file inference |
| GR09 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/docs/roadmap.md> | `62c38de3af94b5fa8c2a264db3e3eeb59f0306e9` | Cited for bounded claim(s) in design §8.6, 10; no whole-file inference |
| GR10 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/Cargo.toml> | `b79fbd26d7d95954fe1693af27cfb3eeb087d92c` | Cited for bounded claim(s) in design §2; no whole-file inference |
| GR11 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/engine/src/cmd.rs> | `465a7cdec0351475f72b72dbd93c392a19d8fba8` | Cited for bounded claim(s) in design §8.1; no whole-file inference |
| GR12 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/grid.rs> | `6a8de99ee4c9b1ebba95d53bd6c0a779d5a6e5f5` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| GR13 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/grid/quadrant.rs> | `1d4b404b4d04127a6378ef26c2aed80277a6cb84` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| GR14 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/grid/geo.rs> | `7786f40480e0a6a75dc4b80088eb9e3091f8e81d` | Cited for bounded claim(s) in design §8.3; no whole-file inference |
| GR15 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/app/commands.rs> | `d557f9640eb4ad866fed3609a1ed613cdb0cf551` | Not cited; fetched/inventoried or symbol-scanned only; no whole-file evidence |
| GR16 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/dialogs/command_search.rs> | `f87f69a65c57b7e927894df4e0022be85a575eb7` | Cited for bounded claim(s) in design §8.4; no whole-file inference |
| GR17 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/xtask/src/layers.rs> | `9d6e40b744550e5bd86306bdb805cda3232a3f6a` | Cited for bounded claim(s) in design §8.1; no whole-file inference |
| GR18 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/engine/src/lib.rs> | `6a79ec8be04bdf81dfdd6588ed529710b90d6906` | Cited for bounded claim(s) in design §8.1; no whole-file inference |
| GR19 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/app.rs> | `af63716391b9813148075f45a816c18d0db445c7` | Cited for bounded claim(s) in design §8.2; no whole-file inference |
| GR20 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/grid/show.rs> | `f0cef2a360fb03287438c7bb3763fc8b718b577b` | Cited for bounded claim(s) in design §8.3; no whole-file inference |
| GR21 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/ribbon.rs> | `d42f912979e0328ce48f60853ae032a1ae3ef4c9` | Cited for bounded claim(s) in design §8.2; no whole-file inference |
| GR22 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/formula_bar.rs> | `181067c7863cdccff5fb3d20f74ff0902dcef497` | Cited for bounded claim(s) in design §8.4; no whole-file inference |
| GR23 | <https://github.com/storytold/gridcraft/blob/75bd528a468fd42a1ad2855fd82a1d691c35bcec/crates/ui-egui/src/fonts.rs> | `9c083bccfc5f56b056a6ae47803165380b80857e` | Cited for bounded claim(s) in design §8.5; no whole-file inference |

### AnovaCraft inventory

| ID | Opened pinned URL | Git blob SHA-1 | Actual coverage/use |
|---|---|---|---|
| AN01 | <https://github.com/anovacraft/AnovaCraft/blob/ccee63b81aebc988df7393beeff48f0831f0906d/README.md> | `440ce9646fca2d470e95f9162764aa00d857b3c0` | Inventory/root licence only; no substantive UX or quality claim |
| AN02 | <https://github.com/anovacraft/AnovaCraft/blob/ccee63b81aebc988df7393beeff48f0831f0906d/LICENSE-APACHE> | `261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64` | Inventory/root licence only; no substantive UX or quality claim |
| AN03 | <https://github.com/anovacraft/AnovaCraft/blob/ccee63b81aebc988df7393beeff48f0831f0906d/LICENSE-MIT> | `6da1a81a7257a58931e9b50b52e5df1968c7308b` | Inventory/root licence only; no substantive UX or quality claim |
