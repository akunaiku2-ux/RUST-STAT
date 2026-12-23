# Rust desktop applications as UI references (R-001 topic e)

Date: 2026-12-23. This is only the shortlist; A-007 studies each source and writes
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

## Confidence and uncertainties

Licences come from the repositories: high. Quality judgements are not made yet; A-007 runs or reads
each one before drawing a design conclusion.
