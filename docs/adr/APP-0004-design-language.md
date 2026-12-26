# APP-0004: Nalar design-language synthesis

- Status: accepted at design-specification level; implementation unverified
- Date: 2026-12-22
- Task: A-008
- Related: C.3, C.3c, A-009, A-011, A-013, A-015, A-032–A-035, A-038, A-045, A-046,
  APP-0001, APP-0002, APP-0003
- Normative specification: [`docs/design/design-language.md`](../design/design-language.md)
- Evidence log: [`docs/research/design-language.md`](../research/design-language.md)

## Context

A-002 through A-007 produced six bounded design studies. They contain incompatible evidence classes:
Fluent web and native Windows type ramps differ; Fluent radius names do not match pinned React values;
WinUI resources have unresolved merge order; TableView evidence is experimental and internally
inconsistent; statistical products use different document/output/state models; and Rust applications
demonstrate mechanisms without providing Nalar runtime evidence.

C.3 requires A-008 to set a unified language decisively. Deferring every value until framework selection
would not satisfy that requirement. Conversely, copying one platform's resource file would hide known
conflicts and could imply unverified framework, licence, accessibility, or rendering claims.

APP-0001 reserves framework selection for A-009 and APP-0002. APP-0003 reserves icons for A-044. C.3c
also requires motion decisions to be recorded in an ADR and tested by A-045.

## Decision

### 1. Semantic Nalar tokens are authoritative

`app-designsystem` will own semantic colour, typography, spacing, radius, stroke, elevation, density,
layout, and motion tokens. Feature code must not introduce raw design literals. Values in the normative
specification are Nalar decisions unless explicitly labelled as source evidence.

This ADR accepts the specification's D01–D15 decisions and X01–X18 conflict resolutions. It does not
assert that those decisions have been implemented.

### 2. Typography uses native roles and audited OFL fallbacks

Nalar adopts the native Windows type roles, including Caption 12/16, Body 14/20, Body Strong 14/20,
Subtitle 20/28, Title 28/36, and Display 68/92 logical pixels. Subtitle uses 28 rather than the conflicting
web 26 line height.

Installed Segoe UI Variable is preferred when available; its font files are not redistributed. Inter
Variable is the UI fallback and JetBrains Mono is the monospace fallback. Exact pins, licence texts,
blob identities, and SHA-256 hashes are recorded in the specification and research log.

Static audit evidence shows that Inter requires explicit `tnum` for equal digit advances: default Inter
digits were proportional, while `tnum` shaped every digit 0–9 at 1328 units in the audited 2048-unit/em
font. JetBrains Mono shaped all ten digits at 600 units in its audited 1000-unit/em font. Numeric roles
must enable `tnum`; decimal alignment additionally requires formatter/layout rules.

These are font-file observations, not Nalar shaping, rendering, complex-script, or redistribution
completion evidence. A-011 must verify the exact bundled files and notices.

### 3. Colour separates fixed themes, system accent, and contrast themes

Ordinary Light and Dark themes use the original semantic palettes in the specification. Static calculations
passed 148 assertions over the declared fixed pairs after two tertiary-colour corrections. These calculations
are not a WCAG conformance audit.

System accent is accepted only through a validation algorithm. Text, non-text, and filled-control states
must meet their thresholds; otherwise the complete fixed fallback for that role is used. Arbitrary accents
have not been exhaustively tested.

Windows contrast themes use system semantic colour pairs, not the fixed Dark palette. Materials,
transparency, and background images must not reduce contrast. Aquatic, Desert, Dusk, Night sky, custom
colours, and every interaction state remain A-032/A-035 evidence.

### 4. Geometry, layout, and density are explicit

Nalar adopts semantic radii 0/2/4/8 logical pixels, 1 lp ordinary strokes, 2 lp focus/contrast-surface
strokes, and four elevation levels. Mica is optional only for the long-lived window backdrop; background
Acrylic is optional only for transient light-dismiss surfaces. Dense data is never placed directly on a
translucent material. Readable solid surfaces are mandatory fallbacks.

Window breakpoints are exactly `w <= 640`, `640 < w < 1008`, and `w >= 1008` logical pixels. Central
content has separate container rules. Minimum window size is 500 × 360 lp and minimum central content is
360 × 160 lp. These are design choices, not measured snap or renderer behaviour.

Exactly two densities exist. Compact is the initial global density; comfortable is the touch/comfort
alternative. Body typography remains 14/20 in both. Data rows are 40/24 lp, standard controls 32/28 lp,
command bars 40/32 lp, and status bars 28/24 lp. All are minima that can grow with measured text. Touch
uses comfortable spacing and at least 44 × 44 lp targets.

### 5. Motion tokens are accepted for A-045 verification

The accepted duration scale is:

| Token | Duration | Primary use |
|---|---:|---|
| `motion.instant` | 0 ms | Reduced motion and non-animated updates |
| `motion.micro` | 100 ms | Hover, press, focus, small entrance/exit |
| `motion.standard` | 200 ms | Standard entrance, selection, InfoBar, result cards |
| `motion.panel` | 250 ms | Panel, workspace, and tab transitions |
| `motion.large` | 300 ms | Large containers and optional chart drawing |
| `motion.maximum` | 400 ms | Hard upper bound for optional animation |

Enter uses `decelerate_min (0.33, 0, 0.1, 1)` or `decelerate_mid (0, 0, 0, 1)` as specified; exit uses
`accelerate_min (0.8, 0, 0.78, 1)`; movement uses `easy_ease (0.33, 0, 0.67, 1)`. Result-card staggering
is bounded to 200 ms total. Direct manipulation has no spring while dragged; release/snap/reorder uses
stiffness 400, damping 40, mass 1, and a 400 ms cap.

Reduced motion changes every non-essential duration to 0 ms and removes spring, stagger, animated scroll,
shadow animation, and chart growth without changing functionality. Animation may request redraw only while
running and only for damaged regions. Idle animation timers and continuous repaint are forbidden.

A-045 owns the full catalogue, deterministic clock, initial/final-state tests, idle evidence, and automatic
frame-budget degradation. Its implementation and runtime-policy record is
[APP-0005](APP-0005-motion-system.md), with the complete catalogue in
[`docs/design/motion.md`](../design/motion.md). Any later tuning requires an amendment to this ADR rather
than a silent token change.

### 6. Shell and custom-canvas boundaries are decided

Nalar uses five workspaces: Data Studio, Analyze & Console, Model Canvas, Output Studio, and Settings.
One typed command registry feeds menus, command bars, context menus, palettes, and shortcuts. Stable
document/row identity and explicit focus restoration are required.

Buttons, inputs, menus, dialogs, tabs, InfoBar, and tooltips are framework-primitive candidates subject to
A-009/A-011 gates. The variable-height statistical grid, vector charts, and Model Canvas are Nalar-owned
custom canvas components. Custom drawing carries custom keyboard, UIA, focus, contrast, and text-alternative
responsibility.

Windowing, display, document/data, query/cache, execution, and result-freshness state remain separate.
Async requests use generation IDs, cancellation, and stale-reply rejection. Layout persistence does not
restore authorization, execute code, or recompute statistics.

## Alternatives considered

1. **Copy Fluent web tokens:** rejected because web/native values and names conflict and web evidence does
   not prove native Windows behaviour.
2. **Copy WinUI resources:** rejected because merge order and several source values remain unresolved and
   TableView is not a stable common denominator.
3. **Defer all tokens to A-009:** rejected because C.3 assigns a decisive synthesis to A-008.
4. **Use one universal control-size ramp:** rejected because identical numbers in different frameworks
   describe different slots and evidence classes.
5. **Assume system accent, dark mode, toolkit accessibility, or vendor performance is sufficient:**
   rejected; each requires separate Nalar verification.

## Consequences

### Positive

- Later tasks receive exact semantic values, conflict resolutions, and ownership boundaries.
- Font and colour claims are reproducible from pinned inputs and static calculations.
- Custom-work and accessibility responsibilities are visible before framework selection.
- Reduced-motion, persistence, async, and performance boundaries are explicit rather than implicit.

### Costs and risks

- Custom grid, charts, and Model Canvas require substantial Rust implementation and accessibility work.
- Inter is not claimed to be metrically compatible with Segoe UI Variable; fallback layout may differ.
- Compact-first density may require adjustment after real usability and accessibility evidence.
- System-accent fallback can intentionally decline an accent that cannot produce valid pairs.
- Optional materials may remain unavailable; solid fallback is a supported design outcome, not a failure
  to implement the specification.
- Static ratios and font shaping can miss renderer, antialiasing, compositing, and script-shaping defects.

## Verification and acceptance boundary

A-008 acceptance covers this ADR, the normative design specification, the research log, static probes,
repository quality guards, exact-head CI/guard, merged-main CI/guard, and final synchronization. LEDGER
and TRACEABILITY record that repository status separately.

This ADR does not mark A-009, A-011, A-013, A-015, A-032–A-035, A-038, A-044, A-045, A-046, or any
runtime/performance/accessibility criterion complete. No third-party code or assets were copied, and no
application or benchmark was run for this decision.
