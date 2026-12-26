# A-044 icon-applicable C.3d review checklist

- Task: A-044 (MASTER_PROMPT C.3b, applicable C.3d items, and C.7)
- Status: **implementation review; owner acceptance remains open**
- Decision record: [APP-0003](../adr/APP-0003-icon-system-and-nalar-identity.md)
- Evidence log: [icon-system research](../research/icon-system.md)

This checklist is deliberately limited to the standalone icon and identity foundation. It does not
turn a headless asset gallery into a production shell, a Windows window, a UIA tree, or a hardware
DPI/accessibility test. A-046 owns general UI enforcement infrastructure; it does not waive the
artifact inspection required from A-044 by C.7.

The corrected `aeb09a2` fast artifact 17905741846 was opened through verified relay 51932374075.
Record head `e13aebd` subsequently passed exact CI 51934488412 and guard 51934490546; its fast artifact
17906369402 was verified through relay 51935768793, independently decoded, and opened as all 11 gallery
PNGs, nine ICO payloads, and separate native row crops. The major N/stems are readable and the points
and band are discernible in the limited agent review. This is not owner approval, accessibility,
realized contrast, hardware-DPI, UIA, performance, or real-window proof. Every later record head needs
its own evidence; the owner visual decision remains open.

## Rubric disposition

| C.3d item | A-044 evidence and honest disposition | Later owner / remaining proof |
| --- | --- | --- |
| Typographic hierarchy | The `Nalar` logotype preserves the pinned Inter outline proportions and provenance. No application text ramp or production typography is claimed. | A-011 tokens and A-013 shell presentation |
| Four-pixel spacing grid | Gallery cell sizes are review-layout constants, not production component spacing tokens. No layout compliance is inferred from them. | A-011/A-013; A-046 `ui-lint` |
| Consistent corner radius | Fluent SVGs remain unmodified. The detailed Nalar mark retains its rounded-square geometry; native 16 px uses a documented stepped optical approximation rather than subpixel curves. | Inspect the actual 16 px artifact; A-011 owns general control radii |
| One icon family | The UI subset is 180 Fluent System Icons SVGs at one exact pin. The original Nalar application mark is brand identity, not a second UI icon family. | A-044 registry/provenance tests |
| Text and component contrast | Brand, monochrome, and explicit high-contrast sample inputs are rendered. Static colours and nonempty pixels are not realized WCAG or Windows-theme proof. | A-032/A-035 realized contrast and host-theme tests |
| Focus and complete states | `IconState` covers the icon renderer's normal/hover/pressed/disabled/selected behaviour. Keyboard focus, empty/loading/error screens, and control-level focus indication are not standalone icon assets. | A-011/A-013/A-032/A-046 |
| Clipping, layout shift, and both densities | Typed usage contracts require labels, tooltips, and accessible names where applicable. No production text layout or density implementation is claimed. | A-013/A-033/A-035 |
| Light, dark, and high contrast | The gallery contains all three sample themes and five identity rows, including monochrome and high contrast. Live host changes are not simulated by a static gallery. | A-013/A-032 live theme and accent proof |
| 100–300% DPI | Deterministic renders and the DPI gallery cover 100/125/150/200/300%. They are not physical-display or mixed-monitor evidence. | A-033/A-035 and P-009 real-window proof |
| C.7 visual snapshots | The gallery writes 13 files, including native-size contact sheets, identity sheets, and a nine-image ICO. Every baseline change requires opening the actual artifact images; zoom is only a locating aid. | A-044 agent inspection, then owner review; A-046 supplies broader enforcement |

## Native-16px inspection protocol

1. Open the actual `nalar.ico` 16 px PNG payload and the native marks in `identity-16.png` and
   `identity-review.png` at 100% scale.
2. Record the major `N`, both vertical stems, the diagonal regression stroke, all four solid data
   points, and the confidence band for brand-light, brand-dark, monochrome, and high-contrast rows.
3. Use nearest-neighbor enlargements only to locate pixels. An enlargement adds no native detail and
   is not independent legibility, accessibility, or owner-approval evidence.
4. Keep A-044 `IN_PROGRESS` until the exact-head images have been inspected, any finding is resolved,
   and the owner visual decision is recorded. Do not transfer inspection from an older head merely
   because its `app/` tree matches.

## Licence and About ownership map

- Fluent's MIT licence, upstream NOTICE, attribution, exact pin, and all 180 asset hashes are beside
  the SVGs and reproduced in `app/app-designsystem/THIRD_PARTY_LICENSES.md`.
- Inter's SIL OFL 1.1 licence, exact font/outline provenance, and attribution are in
  `app/nalar-identity/` and the same third-party notice document.
- `about_notice_data()` supplies both complete notice records, including licence text, to the future
  About screen. **A-013 owns the actual About-screen presentation**; A-044 does not claim that a
  screen exists. P-014 owns dependency-wide/root notice aggregation.
