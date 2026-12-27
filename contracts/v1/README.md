# Contract v1 artifacts

The `*.schema.json` files and their fixtures are derived from the serde types in
`rust-core/stat-contract`; do not edit them by hand. The Charter remains the contract authority, and
the Rust types are the derivation source. `method-registry.json` has a separate derivation source:
section A.8 of the master prompt, as documented below.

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

## Method registry

`method-registry.json` is generated from the explicit IDs in A.8 by `cargo xtask registry` (also run
through `cargo xtask status`). It is not a hand-written second registry. The pinned baseline is 882
IDs: 143 P1, 313 P2, and 426 P3, with the per-tier and 56 tier/family counts stated in A.8.
AGEN-2 owns any additive IDs in `method-registry-additions.json`; that file is optional and its
counts are always reported separately from the A.8 baseline.

```text
cargo xtask registry        # derive method-registry.json from A.8
cargo xtask registry-check # check sources, actual list_methods, and derived status blocks
```

`registry-check` runs in `ci-fast` and validates ID syntax, uniqueness, all stated counts, registry
freshness, and additions. It independently registers the methods, calls the public
`stat_api::list_methods()` surface, and rejects missing, extra, or duplicate catalog IDs as well as
priority, tier, family, or status mismatches. Following C-002, `implemented` means that a method is
registered and `planned` means that it is not. This catalog status is not a claim of complete B.8
DoI or release readiness; independent reference data and UI integration remain separate tasks.

The deterministic catalog blocks in `docs/STATUS.md` and `docs/progress/METHODS-STATUS.md` carry
`method-catalog` markers. The same check compares those blocks, including per-ID rows and separate
implemented/planned/addition counts, so stale or hand-edited generated blocks fail CI.
