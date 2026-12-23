# PLATFORM-0006: Rust purity guard

- Status: accepted
- Date: 2026-12-23 (task P-030)
- Related: A.14, A.16, Issue #12

## Context

A.14.5 asks for `cargo xtask purity src|deps|exe|pkg|all`, without exception lists other than those
the prompt allows. Two points of the prompt need interpretation: A.16 asks for `--locked` releases
(which need a committed `Cargo.lock`, but the `.lock` extension is not in A.14.2), and A.14.3 allows
crates with a `links` key only through an ADR allow list.

## Decision

### `purity src`

- The A.14.2 allow list, plus **one name**: `Cargo.lock`. It is a TOML file written by Cargo, needed
  by `--locked` (A.16) and by the `autofix` synchronisation (P-035).
- A text file is rejected when it contains a NUL byte or starts with `#!/`.
- YAML only under `.github/`; every `run:` must be one `cargo xtask` call; `script:` is rejected.
- Images at most 512 KiB; SVG without `<script`; vendored icons at most 1 MB in total.

### `purity deps`

The `cargo metadata --all-features` graphs for `x86_64-pc-windows-msvc` and
`aarch64-pc-windows-msvc`, merged. Development dependencies are checked too (stricter than asked).

Rejected:

- C, C++ or assembly build helper crates (`cc`, `cmake`, `bindgen`, `pkg-config`, `nasm-rs` and the
  like);
- `.c`, `.cc`, `.cpp`, `.cxx`, `.h`, `.hpp`, `.s`, `.asm` files or prebuilt libraries and binaries
  in the package of a crate that is not a workspace member;
- a `build.rs` that runs a compiler, an assembler or `make`, or reads `CC` or `AR`;
- a `links` key, except in the two cases below.

The `links` allow list:

1. **`windows-rs`** (the explicit A.14.3 exception): the name `windows`, `windows-*` or `windows_*`
   **and** `repository` under `https://github.com/microsoft/windows-rs`. Their import libraries only
   name system DLLs; `purity exe` checks the linked result.
2. **`rayon-core`** (Issue #12): `links = "rayon-core"` only prevents two copies in one graph.
   `rayon-core/build.rs` 1.13.0 only prints `cargo:rerun-if-changed`. The permission holds while the
   build script contains no `rustc-link-lib`, `rustc-link-search` or `rustc-link-arg` and the
   package contains no non-Rust sources or binaries.

A new `links` allow-list entry needs a revision of this ADR with the same evidence.

### `purity exe`

x64 or ARM64, relocations not stripped, GUI subsystem, `HIGH_ENTROPY_VA`, `DYNAMIC_BASE`,
`NX_COMPAT`, `GUARD_CF`, no COM directory. Normal and delay-load imports must be in the system DLL
list; `vcruntime*` or `msvcp*` means the CRT is not static. A resource that starts with `MZ` or `#!`
is rejected. The manifest is required: `PerMonitorV2`, `longPathAware`, `activeCodePage` UTF-8,
`supportedOS` Windows 10/11, `asInvoker`.

**The system DLL list is still provisional** (`SYSTEM_DLLS` in `platform/xtask`): P-010 derives it
from a real binary and revises it through an ADR, and adds the record of binary size and hash
(A.14.5: fail when they change without a record).

### `purity pkg`

Only `Nalar.exe`, `portable.mode`, `LICENSE`, `THIRD_PARTY_LICENSES.txt` and `README-portable.txt`
(D.7). The zip is read by our own code (no zip64 and no encryption; the name in the local header
must equal the one in the central directory); duplicate entries and hidden programs or scripts are
rejected. The installer payload is added in P-036.

## Alternatives

- The `zip` library to read the archive: rejected; only `store` and `deflate` entries need reading,
  and our own reader can refuse deceptive archives.
- An exception list in a configuration file: rejected (A.14.5 forbids it).

## Consequences

- `ci-fast` and `ci-guard` run `purity src` and `purity deps`; `ci-guard` also applies to PRs that
  only change documents.
- `purity exe` and `purity pkg` are first tested with real binaries in P-010 (hello) and P-036
  (installer); `purity all` on `main` is added with the Windows lane (P-009/P-010).
- The source checks are textual heuristics. The last net is `purity exe`, which examines the binary
  that was actually linked.
