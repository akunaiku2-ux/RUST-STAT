# Contract v1 JSON Schemas

These files are derived from the serde types in `rust-core/stat-contract`; do not edit them by hand.
The Charter remains the contract authority, and the Rust types are the derivation source.

## Roots and API direction

| Artifact root | Rust type | Schemars direction | Charter |
| --- | --- | --- | --- |
| `dataset-info` | `DatasetInfo` | serialize | A.7.3 |
| `rows-window` | `RowsWindow` | serialize | A.7.3 |
| `method-request` | `MethodRequest` | deserialize | A.7.3 |
| `sem-model` | `SemModel` | deserialize | A.7.3 |
| `method-result` | `MethodResult` | serialize | A.7.3 |
| `model-result` | `ModelResult` | serialize | A.7.3 model-result block |
| `method-catalog` | `Catalog` | serialize | A.7.4 |
| `validation-report` | `ValidationReport` | serialize | A.7.5 |
| `validation-issue` | `Issue` | serialize | A.7.5 issue shape |
| `engine-error` | `EngineError` | serialize | A.7.6 |

Every root has a `<root>.schema.json` in this directory and two files below `fixtures/`:
`<root>.valid.json` and `<root>.invalid.json`. All schemas declare JSON Schema Draft 2020-12.
`MethodResult` includes table, chart, text, and model-result blocks; the separate `ModelResult` root
makes the canvas statistics shape directly consumable as well.

## Generation and drift policy

```text
cargo xtask schemas         # validate a fresh derivation, then write every artifact
cargo xtask schemas-check   # check committed artifacts without writing them
cargo xtask status          # derived documents and schemas through the normal derived-write path
```

`ci-fast` and `ci-guard` always run `schemas-check`. This is deliberately stronger than a delta-only
policy: every run regenerates in memory and compares every committed byte, including after a CORE
source change or a fixture-only edit. Missing files, changed bytes, invalid JSON, and orphan
`.schema.json`/fixture files are findings. Output uses sorted maps, two-space pretty JSON, LF, and a
final newline. Autofix uses the same generator rather than a separate script.

Each check independently performs:

1. Draft 2020-12 metaschema validation and compilation with `boon::Compiler::compile`.
2. Instance validation with `boon::Schemas::validate`: valid fixtures must pass and invalid
   fixtures must fail.
3. Serde round-trip of every valid fixture and deserialization rejection of every invalid fixture.
4. Byte-for-byte freshness comparison against a fresh derivation from `stat-contract`.

The validator uses `boon =0.6.1`. Every schema is registered at a unique in-memory URI with an
offline `UrlLoader` that rejects external references. Self-tests prove that an invalid schema is
rejected by the metaschema and that an external `$ref` reaches the rejecting loader.

## Fixture contract

Valid fixtures are serialized from real Rust values. Each then receives a top-level
`future_field` object as an additive-contract probe: both serde and the generated schema must ignore
that unknown field. This probe concerns **fields**, not permission to invent enum variants, methods,
or error codes.

Invalid fixtures are deterministic mutations of their valid counterparts:

| Root | Mutation |
| --- | --- |
| `dataset-info` | `n_rows = -1` |
| `rows-window` | `row_count = -1` |
| `method-request` | `seed = -1` |
| `sem-model` | `layout.c1.x = "1.5"` |
| `method-result` | first table column `decimals = -1` |
| `model-result` | `node_stats.c1.r2 = "high"` |
| `method-catalog` | first method `priority = "P4"` |
| `validation-report` | first issue `severity = "fatal"` |
| `validation-issue` | `severity = "fatal"` |
| `engine-error` | `code = "E_NOT_A_CODE"` |

The bilingual fixtures contain non-empty Indonesian and English messages and action labels. The
`technical` error field remains diagnostic data; these schemas do not claim that a UI displays it.
