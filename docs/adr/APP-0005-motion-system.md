# APP-0005: Framework-independent motion system

- Status: accepted for the framework-independent foundation; see verification boundary
- Date: 2026-12-22
- Task: A-045
- Related: C.3c, A-009, A-011, A-013, A-032, A-034, A-046, P-031, APP-0001, APP-0004
- Normative catalogue: [`docs/design/motion.md`](../design/motion.md)

## Context

APP-0004 accepts Nalar's duration, curve, spring, reduced-motion, and damage-only rules. C.3c/A-045
must turn those decisions into a complete catalogue and deterministic implementation evidence without
selecting a UI framework early or presenting scheduler counters as hardware measurements.

The application ownership rules also require Windows API calls to remain outside `app-*` crates and
behind host services. A direct `windows` dependency in `app-designsystem` would violate that boundary
even if it compiled.

## Decision

### 1. Preserve APP-0004 tokens and define one typed catalogue

`app-designsystem::motion` owns the accepted 0/100/200/250/300/400 ms tokens, the accepted cubic
curves, and the critical spring (stiffness 400, damping 40, mass 1). It defines 41 stable motion IDs
covering workspace/tab changes; panels/accordions; hover/press/focus/selection; menus/flyouts/dialogs/
tooltips; list/tab add/remove/reorder; determinate/indeterminate progress; InfoBar/toast; result cards;
optional chart growth; Model Canvas snap/highlight/drag/release; shadow changes; and animated scroll.

Result cards use 120 ms each, 20 ms offsets between the first three cards, an 80 ms maximum start
offset, and a 200 ms total envelope. Chart growth uses 300 ms. Direct dragging has no spring or timer;
release/snap/reorder uses release velocity and a 400 ms cap. These values implement APP-0004 rather
than amend it. Later tuning requires an APP-0004 amendment.

The catalogue describes semantic behavior, not rendered component adoption. Framework selection,
real controls, command routing, focus, content, and UIA remain separate tasks.

### 2. Use deterministic curves, springs, and a host-driven scheduler

Cubic Bezier evaluation uses fixed-iteration bisection and exact endpoints. Springs use analytical
critical/under/over-damped solutions with finite-input validation. The scheduler accepts explicit
timestamps and has no wall-clock read, thread, or timer. The host obtains `next_deadline()` and drives
frames. Idle means no active animation and no deadline; an unnecessary idle tick emits no redraw.

Every animation request carries a non-empty logical damage region. Active redraws are limited to that
region. Finite completion emits the exact requested final value. Looping progress requires explicit
cancellation. Direct manipulation emits input-driven damage without creating an animation deadline.

### 3. Make frame-budget degradation explicit runtime policy

The host supplies frame durations to a deterministic monitor with a default 16 ms budget:

- one frame over budget selects `Reduced`, halving effective total duration and delay while retaining
  elapsed time;
- two consecutive over-budget frames select `Off`, settling active optional motion and making new
  optional motion instant;
- four consecutive within-budget frames recover one level (`Off → Reduced → Full`);
- a within-budget frame breaks a consecutive-slow sequence, and an over-budget frame resets recovery.

Settled animations do not restart during recovery. Essential updates and direct input remain functional.
This policy changes runtime behavior only; it never rewrites token constants.

### 4. Fail closed and preserve final states under reduced motion

Windows disabled, the Nalar user option, an unsupported source, or a failed query all select reduced
motion. Non-essential duration, spring, stagger, animated scroll, shadow animation, chart growth, and
indeterminate animation are removed. Determinate values and direct pointer input remain functional;
finite optional motion reaches the same requested final value immediately. Indeterminate work uses a
static indicator and accessible text at the component layer.

Live reduction settles active optional motion without restarting the host or underlying operation.
Turning reduction off does not restart settled work. Real content, focus, command, and accessibility
preservation must be verified in their owning component tasks; scalar scheduler tests are not broad
enforcement proof.

### 5. Keep Windows APIs in the platform crate and events in the host binding

`app-designsystem` defines `MotionPreferenceSource`, `MotionPreferenceRegistration`, and
`MotionPreferenceBinding`. `platform/windows-services` alone depends on pinned `windows = 0.101.0`
and implements the adapter with `UISettings.AnimationsEnabled` plus `AnimationsEnabledChanged`.
Registration returns a token that is removed by `RemoveAnimationsEnabledChanged` on explicit
unregister and best-effort drop.

The binding subscribes before its initial read, re-queries after each event, and orders notifications
with monotonic tickets so stale queries cannot overwrite newer policy. It creates no polling timer.
The host callback must marshal to the UI event loop where required. Subscription failure returns
`Err`; the host must fail closed to reduced motion for subscription or query failure, never silently
treat either as enabled motion.

The adapter does not use `SPI_GETANIMATION` for minimize/restore behavior, conflate it with global or
client-area animation preferences, or select the capability-restricted IoT `UISettingsController`.
Non-Windows sources explicitly report `Unsupported`, which the policy maps to reduced motion.

### 6. Use a manual clock and honestly bounded idle evidence

`app-testkit` provides a manual clock, fake preference source with injectable errors/events, and a
motion harness. Tests cover the full catalogue, initial/final states, reduced motion, live policy,
frame-budget sequences, result-card bounds, damage regions, direct drag, looping cancellation, event
registration removal, and idle scheduler behavior.

`IdleEvidence.cpu_percent` is always `None`. No-deadline/no-redraw counters demonstrate deterministic
scheduler behavior only. They are not process CPU measurements and do not prove the <=1% idle CPU or
<=16 ms frame targets. A-034 owns those measurements on named hardware.

## Alternatives considered

1. **Put `windows-rs` directly in `app-designsystem`:** rejected because it violates the application /
   platform ownership boundary, despite being technically compilable.
2. **Poll `UISettings` on a timer:** rejected because it creates idle work and can miss the required
   event-driven live-update design.
3. **Use `SPI_GETANIMATION` or `UISettingsController`:** rejected because the former concerns
   minimize/restore animation and the latter requires an IoT capability inappropriate to ordinary
   desktop Nalar.
4. **Claim idle CPU from deterministic counters:** rejected because no process or hardware was measured.
5. **Silently shorten accepted tokens when frames are slow:** rejected; degradation is latched runtime
   policy and token tuning requires an APP-0004 amendment.
6. **Treat catalogue entries as rendered component completion:** rejected; A-009/A-011/A-013/A-046
   retain framework, component, real-window, and enforcement evidence.

## Consequences

- Application logic is deterministic and testable on Linux; Windows integration is isolated and can
  be smoke-tested independently on Windows runners.
- Hosts must supply time, frame durations, damage regions, and UI-thread marshalling. The foundation
  does not pretend to be a complete shell or renderer.
- Real preference-change delivery needs a reversible OS-session test. A registration/removal smoke
  test alone is not event-delivery evidence.
- Hardware CPU/frame measurements, accessibility/UIA, rendered controls, and broad UI enforcement
  remain explicitly open in their mapped tasks.

## Source references

- Microsoft Windows motion guidance:
  <https://learn.microsoft.com/en-us/windows/apps/design/signature-experiences/motion>
- `UISettings.AnimationsEnabled`:
  <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.animationsenabled?view=winrt-26100>
- `UISettings.AnimationsEnabledChanged`:
  <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettings.animationsenabledchanged?view=winrt-26100>
- `UISettingsAnimationsEnabledChangedEventArgs`:
  <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.uisettingsanimationsenabledchangedeventargs?view=winrt-26100>
- `UISettingsController` capability boundary:
  <https://learn.microsoft.com/en-us/uwp/api/windows.ui.viewmanagement.core.uisettingscontroller?view=winrt-26100>
- `SystemParametersInfo` / client-area animation distinction:
  <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfoa>
- Microsoft composition spring concepts:
  <https://learn.microsoft.com/en-us/windows/apps/develop/composition/spring-animations>
- Fluent UI source pins (reference only):
  <https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/curves.ts>
  and
  <https://github.com/microsoft/fluentui/blob/2a7b620d972da33efc97f8f19030cb7d6e41910b/packages/tokens/src/global/durations.ts>
- `windows-rs` numeric tag `101`, commit
  `ac9f713f12ba61f08ad93636c7b5d602988b8320`, identifies the `windows`/`windows-sys` 0.101.0 source
  inspected for the exact query, event registration, and removal signatures.

## Verification and acceptance boundary

Acceptance requires exact-head focused Linux and Windows tests, formatting/lint/lockfile/ownership
checks, PR CI/guard, and merged-main evidence recorded in the ledger and journal. Failed intermediate
runs remain history and are not relabelled as passes.

Observed final implementation head `d9b1d95` passed motion 35/35 (`51964815939`), testkit 11/11
(`51964818068`), full CI `51964686769`, and ready guard `51965283346`. PR #99 merged as `d62207c`;
merged-main CI/guard `51966028199`/`51966028172` passed. Sync `49212ce` is tree-identical to that
merged commit. Earlier foundation/adapter evidence is recorded in JOURNAL and the A-045 ledger row.

Even after those checks pass, A-045 acceptance is limited to the framework-independent foundation,
its deterministic tests, documentation, and the Windows API query/registration smoke evidence actually
observed. It does not claim owner approval, accessibility, UIA, hardware/live-DPI, real-window or
resource completion, production framework adoption, real preference-change delivery, measured idle
CPU/frame targets, or broad enforcement. Issue #93 and direct-Azure limitations remain independent
records and are not reassigned to A-045 without evidence.
