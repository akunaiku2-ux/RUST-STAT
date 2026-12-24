# Method interface (KIM v1)

The internal interface between the engine (`stat-api`, AGEN-1) and the statistical methods
(AGEN-2), protocol P.6. Published in task C-002 (ADR `CORE-0002`). It changes only by addition: ask
with an Issue labelled `interface-request` and `for:agent1`.

## Crates

| Crate | What it gives methods |
| --- | --- |
| `stat-contract` | The JSON types of A.7: `MethodDescriptor`, `Slot`, `OptionSpec`, `Reference`, `MethodRequest`, `MethodResult` and its blocks, `ValidationReport`, `EngineError`. |
| `stat-data` | `DatasetView` and `ColumnView`; `method::{Method, MethodRegistry, ValidateCx, RunCx, Monitor}`; `testing::DatasetBuilder` (feature `testing`). |
| `stat-methods` | Yours from the C-002 merge on. `stat-api` calls only `register_all(&mut MethodRegistry)`. |

`stat-methods` may depend on further method crates of yours.

## A method

This example only counts rows. It is not a statistical method, and its ID is not in the registry.

```rust
use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Slot, Table, TableColumn,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx};

struct RowCount;

impl Method for RowCount {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new("general.test.row_count", "Jumlah baris", "Row count")
            .with_description("Menghitung baris.", "Counts rows.")
            .with_slot(Slot::new("variables", "Variabel", "Variables").with_count(1, None))
            .with_verification(VerificationLevel::PropertyOnly, &[])
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        _request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        cx.check_cancelled()?;
        let mut table = Table::new("rows", "Rows").with_column(TableColumn::int("n", "N"));
        table.rows.push(vec![cx.data.n_rows().into()]);
        let mut result = MethodResult::new();
        result.push(table);
        Ok(result)
    }
}

pub fn register_all(registry: &mut MethodRegistry) {
    registry.register(RowCount);
}
```

## What the engine does

1. Reads the request and checks the contract version, the method and the dataset.
2. Checks the request against the descriptor (the generic part of the type guard):
   - the profile is in `profiles_supported`, and rows remain after the filter;
   - the request has no unknown roles, and required slots have columns;
   - each slot has `min` to `max` columns, no column twice, only existing columns, and only the
     accepted storage types and levels of measurement (an empty list accepts all);
   - options are known and have the right type, range or choice (`null` only when the default is
     `null`). Missing options get the default of the profile.
3. If nothing is wrong so far, adds the report of your `validate`. `run_method` refuses a request
   with an error.
4. Calls `run` on a thread of its own. A panic becomes `E_INTERNAL`.
5. Sets `contract`, `method_id`, `profile`, `seed`, `engine_version` and `options_effective` of the
   result. Warnings, blocks and references are yours.

## Rules for methods

A test of `stat-api` checks the first three rules for every registered method.

- The ID is in `contracts/v1/method-registry.json` or in your additions file. The catalog takes the
  tier, family and priority from there, and `status` follows registration.
- Titles and descriptions in Indonesian and English, and a `verification` level.
- Slot and option keys are unique, `min <= max`, and every default suits its option under every
  supported profile.
- A loop that can run long calls `cx.check_cancelled()?` at least once a second and reports
  `cx.progress(percent, stage)`; `stage` is a short identifier such as `bootstrap`.
- Random numbers come only from `ChaCha20Rng` seeded with `cx.rng_seed`, and results do not depend
  on `cx.threads`.
- `ColumnView::numeric` gives `NaN` for system- and user-defined missing values, and `cx.data`
  already leaves filtered rows out. The method applies `cx.data.weights()` and
  `cx.data.split_groups()` itself.
- A numerical failure becomes an `E_*` code (A.7.6) with messages in both languages. A number that
  is not finite becomes `null`, explained in a note of its table.

## Result-block additions (Issues #57 and #66)

These additions are optional and additive. Existing producers can continue to emit the original
shape; until they adopt the additions, their result text remains English. Adding the contract fields
does not itself translate a block or change the application formatter.

### Indonesian text overrides

Every `table`, `chart`, `text`, and `model_result` block now accepts an optional `text_id` object.
It maps RFC 6901 JSON pointers, relative to that block, to Indonesian replacement strings. The
original fields carry English text. An absent `text_id` or pointer leaves the original string
unchanged, and selecting English also leaves it unchanged, so changing language does not rerun the
method. An empty map is omitted during serialization and deserializes as an empty map.

Producers add overrides only for method-generated text. User variable names, user data, identifiers,
keys, numbers, and construct/path IDs are never translation targets. In particular, a table-row
pointer is allowed only for a method-generated string such as `Total`, never for a user-supplied
variable name. Consumers honor only the targets listed below, only when the target exists and is a
JSON string; otherwise they keep the original text. They must not create fields or change structure.

| Block | Translation targets |
| --- | --- |
| `table` | `/title`, `/columns/{i}/label`, `/rows/{r}/{c}` for method-generated string cells, `/notes/{n}` |
| `chart` | `/title`, `/x_axis/label`, `/y_axis/label`, `/series/{i}/name`, `/series/{i}/x/{j}` for method-generated string positions, `/annotations/{i}/label`, `/annotations/{i}/text` |
| `text` | `/markdown` |
| `model_result` | `/flags/notes/{n}` |

Array indices are zero-based. Pointer escapes follow RFC 6901 (`~0` for `~` and `~1` for `/`).
Pointers to IDs, column keys, numeric coordinates, statistic maps, arbitrary flags, and all other
targets are not translation requests. The only coordinate-related exception is a method-generated
JSON string at a chart's `/series/{i}/x/{j}` position. For example:

```json
{
  "type": "table",
  "id": "correlation",
  "title": "Correlation summary",
  "columns": [
    {"key": "statistic", "label": "Statistic", "align": "left", "format": "text"},
    {"key": "r", "label": "Correlation", "align": "right", "format": "num", "decimals": 2, "bounded": true}
  ],
  "rows": [["Total", 0.5]],
  "notes": ["Two-sided test."],
  "text_id": {
    "/title": "Ringkasan korelasi",
    "/columns/0/label": "Statistik",
    "/columns/1/label": "Korelasi",
    "/rows/0/0": "Total",
    "/notes/0": "Uji dua sisi."
  }
}
```

For chart category positions, producers must use the same Indonesian replacement for the same
method-generated source label in every series, and must not add overrides for user-supplied category
names or other user data. Consumers apply an override only when the indexed `x` target exists and is
a JSON string; numeric coordinates and nulls are not eligible targets and keep their original values.
The contract cannot determine the provenance of a string, so the producer boundary is essential.
Consumers that align categories across series must do so **after** applying these overrides, so
repeated labels with the same override remain in the same category. The contract stores the overrides
but does not itself align categories, change the stored result, or rerun the method. For example,
`"x":["All cases",2.0]` can carry `"/series/0/x/0":"Semua kasus"` while the numeric position
`2.0` remains unchanged.

### Canonical chart annotations

`Chart.annotations` remains `Vec<Value>` for compatibility. Its canonical objects are:

```json
[
  {"type": "hline", "y": 0.0, "label": "Zero"},
  {"type": "vline", "x": 2.0, "label": "Start"},
  {"type": "note", "text": "Two points omitted"}
]
```

- `hline` draws a horizontal reference line at the finite JSON number `y`; `label` is a string.
- `vline` draws a vertical reference line at the finite JSON number `x`; `label` is a string.
- `note` explains omitted points or another chart condition; `text` is a string.
- Producers emit every listed field. Renderers ignore unknown annotation types and do not panic on
  malformed annotations. Annotation `type` and coordinates are not translation targets; `label` and
  `text` can be overridden with the block's `text_id` pointers shown above.

### Bounded numeric columns

`TableColumn.bounded` is a boolean with default `false`. It declares that the statistic is bounded by
one **in absolute value** (`abs(value) <= 1`), which supplies the metadata needed by the APA formatter
to omit a leading zero where appropriate. Producers set it for statistics such as `r`, `R²`, and
proportions; they leave it false for unbounded statistics such as `d`, `t`, and `B`.

The flag is independent of `format`, so a `num` column can carry it. It does not redefine the existing
`p` format, validate or clamp values, round them, or change their full-precision JSON representation.
`false` is omitted during serialization, and a missing field deserializes as `false`; existing column
JSON therefore remains unchanged unless a producer opts in. `TableColumn::with_bounded(bool)` is the
optional builder-style setter.

## Tests

Add `stat-data = { path = "../stat-data", features = ["testing"] }` to `[dev-dependencies]` and
build datasets with `DatasetBuilder`. A direct call of `run` with `RunCx::new` skips the engine's
checks and defaults, so set every option in the test request.

Reference cases under `qa/reference-data` get their format with LEDGER task P-011. Until then, add
no `.json` files there: the walker of `stat-api` fails on them rather than skipping them.
