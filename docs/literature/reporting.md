# Result blocks and method pages (C-015)

- Status: implemented in `rust-core/stat-report`.
- Used by every method. No statistical quantity is computed here.

## Search log (2026-12-24)

| Purpose | Source opened | Verified |
|---|---|---|
| Primary source for APA number rules | APA, [Numbers and Statistics Guide](https://apastyle.apa.org/instructional-aids/numbers-statistics-guide.pdf), 7th edition | leading zeros, decimals by kind of statistic, `p < .001`, exact p in tables |
| Conventions for tables | search extracts of APA, [Table setup](https://apastyle.apa.org/style-grammar-guidelines/tables-figures/tables), and of three library guides | order of notes, blank cell or dash, same decimals within a column |
| Critique of fixed decimals | Cole (2015), Archives of Disease in Childhood 100, 608-609, first of three parts | fixed decimals fail for small scales; two significant digits of the SD; round only when reporting |
| Bibliographic check | Crossref for four works | records added to the bibliography |

Not opened: the APA Publication Manual itself (sections 6.36 and 7.8 to 7.14), the SAMPL guidelines of
Lang and Altman (2015), and Assel and others (2019). The last two agree with `p < 0.001` according to a
secondary source.

## Division of work

A block carries raw numbers, and AGEN-1 formats them (`app-common`, A-012). A method therefore chooses
only the column format and the number of decimals. It never rounds, because an exported or copied table
must keep full precision.

| Rule | Where |
|---|---|
| No leading zero for p, r, proportions; `<.001` for small p | display, AGEN-1 |
| Two decimals for statistics, three for p | `Column::num(.., 2)`, `Column::p` |
| Enough decimals for small scales | `decimals_for` |
| Order of notes: general, specific, probability | `TableBuilder` |
| Blank cell where a value does not apply | `Cell::Blank`, no note |
| Reason where a value could not be computed | `Cell::Undefined`, `Cell::or`, automatic note |

## Decimals

APA suggests two decimals. For a standard deviation of 0.0004 this prints zero. Cole recommends enough
decimals for two significant digits of the standard deviation. The rule here combines both:

```text
decimals = smallest d in 2..12 with  min(spread) * 10^d >= 10
```

`min(spread)` is the smallest positive standard deviation or standard error that belongs to the column. A
column has one number of decimals, so that its digits align. The minimum of two is deliberate: large
values keep decimals that Cole would drop, because analysts compare tables with other software.

## Values that do not exist

JSON has no `NaN` or infinity. The contract (A.7.3) asks for `null` and a reason. The builder writes one
note for each reason, with its columns and rows:

```text
Skewness, Kurtosis (site): the variable is constant.
```

- Rows are named by their words, or by position (`#3`) without any. Five rows are named, the rest are
  counted. No row is named when the reason holds for all of them.
- A number that is not finite and has no reason gets "not defined for these data" or "infinite". A method
  should give the actual reason.
- `-0.0` becomes `0.0`, which would otherwise be printed as `-0.00`.
- A count column with a fraction (weighted cases) becomes a number column with two decimals. Rounding it to
  an integer would misstate the count.

Charts get a note with the number of points that cannot be drawn. A model block has no field for notes, so
its reasons are listed in `flags.notes`.

A mistake of the method itself stops the run with a panic, which the engine reports as `E_INTERNAL`: rows or
series with the wrong length, repeated column keys, words among numbers, or a probability outside 0 to 1.

## Both languages and bounded columns

The shapes come from `docs/agent/INTERFACE_METHODS.md`, "Result-block additions" (Issues #57 and #61).

- Every text of a method is given in both languages. The block carries the English one; the Indonesian one goes to
  `text_id` under the pointer of the text, when it differs. Names from the data are given as `Words::same` or
  `Cell::name`, so they have no translation. A language can be switched without a new calculation.
- `Column::bounded` marks statistics that cannot exceed 1 in absolute value (correlations, proportions, their standard
  errors and limits). The builder refuses larger numbers in such a column.
- Names of positions on an axis (`Positions::Names`) are `Words` as well. Categories made by a method, for example
  "All cases", get the Indonesian text under `/series/{i}/x/{j}`; names from the data are `Words::same` and get none.

## Method pages

`docs/methods/<id>.md` has fixed sections. Title, description, variables, options, references and
verification come from the catalog entry. "When to use it", "Assumptions" and "Output" are written by hand.

- `page::render` rewrites the first kind and keeps the second. Another section of level 2 is an error, so
  that no text is lost. Headings of level 3 are free.
- The test `every_method_has_a_current_page` of `stat-methods` fails when a page is missing, differs from the
  catalog, has an unwritten section, or belongs to no implemented method.
- No local compiler exists (A.3.3), so the failing test prints the correct page as one line of JSON:
  `gh workflow run dev-rust.yml --ref <branch> -f package=stat-methods -f filter=current_page`. The digest
  holds about 34,000 characters, roughly ten pages per run.
