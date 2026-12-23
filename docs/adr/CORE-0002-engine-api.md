# CORE-0002: Engine API and method interface

- Status: accepted
- Date: 2026-12-23
- Task: C-002

## Context

A.7.1 fixes the surface of `stat-api`. Protocol P.6 asks AGEN-1 to publish the interface between
the engine and the methods of AGEN-2, and P.14 narrows C-002 to a walking skeleton without any
statistical method.

## Decision

- The method interface lives in `stat-data::method`, because what a method sees is a view of the
  data. `stat-contract` holds only the JSON types. `docs/agent/INTERFACE_METHODS.md` describes it.
- The catalog is built from `contracts/v1/method-registry.json` and the additions file, embedded at
  build time. Every ID is listed; an ID is `implemented` exactly when a method is registered for it.
  A planned entry has a title made from its ID, no description, profiles, slots or verification:
  A.8 gives only IDs and priorities, and the engine invents no texts.
- The generic type guard runs in `stat-api` before `Method::validate`.
- Every job runs on its own thread and is cancelled cooperatively. There is no queue yet, so no job
  reports `queued`.
- What later tasks add answers with a standard code and a message for people: files
  (`E_FILE_FORMAT_UNSUPPORTED`, C-004, C-005, C-033), data operations and column profiles
  (`E_INVALID_REQUEST`, C-006), sample datasets (`E_DATASET_NOT_FOUND`, C-007) and scripts
  (`E_METHOD_NOT_IMPLEMENTED`). Table export (C-007) answers `E_FILE_FORMAT_UNSUPPORTED`. No new
  error codes.
- `git_sha` comes from `NALAR_GIT_SHA`, or else `GITHUB_SHA`, at build time.
- The reference-data test of B.10 fails on any case until P-011 defines the case format, so no case
  is skipped silently.

## Consequences

From the merge of C-002, `rust-core/stat-methods/**` belongs to AGEN-2 (`handover` Issue). Until
C-004 opens files, only tests can add datasets to a session.
