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

## Tests

Add `stat-data = { path = "../stat-data", features = ["testing"] }` to `[dev-dependencies]` and
build datasets with `DatasetBuilder`. A direct call of `run` with `RunCx::new` skips the engine's
checks and defaults, so set every option in the test request.

Reference cases under `qa/reference-data` get their format with LEDGER task P-011. Until then, add
no `.json` files there: the walker of `stat-api` fails on them rather than skipping them.
