# Nalar identity and Inter wordmark attribution

The Nalar application mark (the `N`, regression line, data points, and confidence band) is original
vector geometry in `src/mark.rs`. It is rendered by Nalar's Rust code; no prebuilt icon binary is
included.

The `Nalar` wordmark uses outlines from **Inter**, Copyright (c) 2016 The Inter Project Authors
(<https://github.com/rsms/inter>), licensed under **SIL Open Font License 1.1**. The complete licence
is preserved in `LICENSE.Inter.txt` and reproduced in
`app/app-designsystem/THIRD_PARTY_LICENSES.md`. The release-level root notice remains P-014.

- Source file: `docs/font-files/InterVariable.ttf`
- Exact commit: `353b61b9f4430d5f420d56605a6e7993e0941470`
- Font SHA-256: `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf`
- Instance: `wght=600`, `opsz=32`; UPEM 2048
- Shaping: HarfBuzz through uharfbuzz 0.57.0, kerning and ligatures enabled
- Outline conversion: fontTools `SVGPathPen`, absolute coordinates rounded to three decimals
- Wordmark path SHA-256: `3271967d9708bdf6abecebea1238fd5b9bcde7dbd716a7c2e4b40f4581760305`

Only vector coordinates and provenance are stored in Rust source. The TTF and instanced TTF remain
outside the repository. This logotype use does not claim general UI font redistribution, text shaping,
complex-script support, or A-011 completion. Full glyph positions, canvas mapping, and hashes are in
`WORDMARK-PROVENANCE.json`.
