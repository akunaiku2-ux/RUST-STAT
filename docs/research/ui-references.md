# Rust desktop applications as UI references (R-001 topic e)

Date: 2026-12-23. This is the original shortlist; A-007 studies the required
targets within the bounded scope recorded below and writes
`docs/design/references/rust-desktop-apps.md`.

## Queries

- "Rust desktop data analysis app egui spreadsheet grid statistics viewer 2026 open source
  Windows"
- GitHub repository search `statistics desktop egui language:Rust` and `AnovaCraft in:name`

## Sources opened

- Repository metadata and `README.md` or `LICENSE` of each project below

## Shortlist

| Project | UI | Licence | What to study |
|---|---|---|---|
| [Rerun Viewer](https://github.com/rerun-io/rerun) | egui | Apache-2.0 | dense panel layout, theming, large data |
| [GridCraft](https://github.com/storytold/gridcraft) | egui | MIT OR Apache-2.0 | virtualised spreadsheet grid, command system, sample data |
| [AnovaCraft](https://github.com/anovacraft/AnovaCraft) | egui | MIT OR Apache-2.0 | statistics reports as sections, linked brushing between plots and grid |
| [Lapce](https://github.com/lapce/lapce) | Floem | Apache-2.0 | command palette, text performance |
| [Zed](https://github.com/zed-industries/zed) | GPUI | GPL-3.0-or-later, parts Apache-2.0 | command palette, keyboard-first flows |
| [Halloy](https://github.com/squidowl/halloy) | iced | GPL-3.0 | theming, keyboard handling |
| [libcosmic](https://github.com/pop-os/libcosmic), [COSMIC Files](https://github.com/pop-os/cosmic-files) | iced | MPL-2.0, GPL-3.0 | design system, navigation patterns |
| [variance](https://github.com/maximedeprince/variance) | not checked | GPL-3.0 | biostatistics workflows |

GridCraft and AnovaCraft are young (first published in 2026); treat their choices as examples, not
as proof.

## Rules

- GPL, AGPL and MPL sources: study patterns only, copy no code (A.9, `deny.toml`).
- Permissive sources may be quoted only with attribution and only when the code is really needed.

## A-007 reconciliation (2026-12-24)

The licence cells above are R-001 discovery shorthand, not the final A-007 licence
analysis. The pinned manifests, licence texts, lockfiles, and component notices
support these corrections:

- Rerun is `MIT OR Apache-2.0`, not Apache-2.0 only.
- Halloy is `GPL-3.0-or-later`; COSMIC Files is `GPL-3.0-only`; libcosmic is
  MPL-2.0 with separate COSMIC trademark terms.
- Zed is primarily GPL-3.0-or-later with marked Apache-2.0 components. The GPUI
  crate is Apache-2.0, but its fonts and example artwork have separate terms.
- Floem's root MIT label is not blanket permission for copied subcrates or
  assets; the actual component notices must be reviewed separately.
- AnovaCraft is inventory/root-licence evidence only. `variance` was not pinned,
  fetched, or studied, and its shortlist licence label was not re-verified.

Exact pins, blob IDs, component boundaries, and conflicts are in
`docs/design/references/rust-desktop-apps.md` §§2 and 10–12 and
`docs/research/rust-desktop-apps.md`. No third-party code or asset was copied.
No target application, test, benchmark, accessibility audit, or performance
measurement was run.

## Confidence and uncertainties

Exact pin/blob integrity is high for the recorded A-007 inputs. Licence
identification is limited to the artifacts actually read and is not a complete
legal or transitive-dependency audit. Derived quality judgements and runtime
claims are not established; AnovaCraft and `variance` support no substantive UX
conclusion.
