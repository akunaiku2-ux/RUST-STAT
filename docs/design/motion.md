# Nalar motion system (C.3c / A-045)

- Normative tokens: [APP-0004](../adr/APP-0004-design-language.md), section 5, and
  [design language](../design/design-language.md), section 10.
- Implementation decisions: [APP-0005](../adr/APP-0005-motion-system.md).
- Scope: framework-independent tokens, catalogue, scheduling, preference ports, Windows adapter,
  and deterministic tests. Framework selection and rendered controls remain A-009/A-011/A-013.

## 1. Evidence boundary

This catalogue is the single semantic source for motion behavior. An entry does **not** assert that
a framework primitive, real window, or shell control already adopts it. The Rust catalogue is
`app/app-designsystem/src/motion/catalog.rs`; its stable declaration order is the order below.

Deterministic tests can prove initial/final samples, deadlines, damage regions, policy transitions,
and the absence of scheduler-requested idle timers/redraws. They cannot prove accessibility, UIA,
content/focus preservation in a real control, rendered frame time, or process CPU. The targets
**frame <= 16 ms** and **idle process CPU <= 1%** remain measurements for A-034 on named hardware;
`IdleEvidence.cpu_percent` is deliberately `None`.

## 2. Accepted tokens — unchanged from APP-0004

| Token | Duration | Use |
|---|---:|---|
| `motion.instant` | 0 ms | Non-animated update and reduced motion |
| `motion.micro` | 100 ms | Hover, press, focus, and small feedback |
| `motion.standard` | 200 ms | Standard entrance, selection, InfoBar |
| `motion.panel` | 250 ms | Workspace, tab, panel, and animated scroll |
| `motion.large` | 300 ms | Large containers and optional chart growth |
| `motion.maximum` | 400 ms | Hard cap for optional motion and springs |

| Curve | Control points `(x1,y1,x2,y2)` | Use |
|---|---|---|
| `decelerate_min` | `(0.33, 0, 0.1, 1)` | Small entrances |
| `decelerate_mid` | `(0, 0, 0, 1)` | Standard entrances |
| `accelerate_min` | `(0.8, 0, 0.78, 1)` | Exits |
| `easy_ease` | `(0.33, 0, 0.67, 1)` | Movement and panel transitions |
| `linear` | `(0, 0, 1, 1)` | Indeterminate progress phase only |

The release/snap/reorder spring is **stiffness 400, damping 40, mass 1**, critically damped because
`2 * sqrt(400 * 1) = 40`. Release velocity is the initial velocity in value units/second. The
scheduler supplies the exact requested final value at the 400 ms cap; this is a deterministic cap,
not a claim about measured feel.

Source guidance is informative, not authority to retune Nalar: Microsoft Windows motion guidance,
`UISettings.AnimationsEnabled` and `AnimationsEnabledChanged` API documentation, Microsoft composition
spring documentation, and the pinned Fluent UI `curves.ts`/`durations.ts` files listed in APP-0005.
Any later Nalar token tuning requires an APP-0004 amendment.

## 3. Complete motion catalogue

“Instant” means the final state is emitted immediately. “Static indicator” means ongoing work keeps
a non-motion indicator and accessible text. “Direct” means pointer input is applied directly without
a spring or animation timer. All optional entries become instant under reduced motion unless a more
specific reduced behavior is shown.

| # | Motion ID | Purpose | Duration / curve | Property; initial → final | Damage | Reduced behavior |
|---:|---|---|---|---|---|---|
| 1 | `workspace.change` | Explain a top-level destination change without a large slide. | 250 ms / `easy_ease` | Opacity; Hidden → Visible | Viewport | Instant |
| 2 | `tab.change` | Preserve document identity while selection changes. | 250 ms / `easy_ease` | Translation; Hidden → Visible | Tab | Instant |
| 3 | `panel.open` | Show panel origin and expanded state. | 250 ms / `easy_ease` | Translation; Collapsed → Expanded | Panel | Instant |
| 4 | `panel.close` | Dismiss without delaying the next task. | 250 ms / `accelerate_min` | Translation; Expanded → Collapsed | Panel | Instant |
| 5 | `accordion.expand` | Connect disclosed content to its header. | 200 ms / `easy_ease` | Scale; Collapsed → Expanded | Panel | Instant |
| 6 | `accordion.collapse` | Collapse secondary options while keeping routes available. | 200 ms / `accelerate_min` | Scale; Expanded → Collapsed | Panel | Instant |
| 7 | `control.hover` | Acknowledge pointer hover. | 100 ms / `decelerate_min` | Opacity; Rest → Hovered | Control | Instant |
| 8 | `control.hover_end` | Return to rest after hover. | 100 ms / `accelerate_min` | Opacity; Hovered → Rest | Control | Instant |
| 9 | `control.press` | Give pressed feedback without delaying activation. | 100 ms / `decelerate_min` | Scale; Rest → Pressed | Control | Instant |
| 10 | `control.release` | Return a pressed control to rest. | 100 ms / `accelerate_min` | Scale; Pressed → Rest | Control | Instant |
| 11 | `control.focus` | Localize visible keyboard focus. | 100 ms / `decelerate_min` | Opacity; Rest → Focused | Control | Instant |
| 12 | `control.focus_loss` | Remove transient emphasis when focus moves. | 100 ms / `accelerate_min` | Opacity; Focused → Rest | Control | Instant |
| 13 | `control.selection` | Connect previous and next selected states. | 200 ms / `easy_ease` | Translation; Rest → Selected | Control | Instant |
| 14 | `menu.open` | Show menu origin and presence. | 100 ms / `decelerate_min` | Opacity; Hidden → Visible | Menu | Instant |
| 15 | `menu.close` | Dismiss promptly. | 100 ms / `accelerate_min` | Opacity; Visible → Hidden | Menu | Instant |
| 16 | `flyout.open` | Connect a flyout to its invoking control. | 100 ms / `decelerate_min` | Translation; Hidden → Visible | Flyout | Instant |
| 17 | `flyout.close` | Dismiss without blocking the command route. | 100 ms / `accelerate_min` | Translation; Visible → Hidden | Flyout | Instant |
| 18 | `dialog.open` | Announce modal state while preserving the focus route. | 200 ms / `decelerate_mid` | Opacity; Hidden → Visible | Dialog | Instant |
| 19 | `dialog.close` | Close and return focus without decorative delay. | 100 ms / `accelerate_min` | Opacity; Visible → Hidden | Dialog | Instant |
| 20 | `tooltip.open` | Supplement, never replace, the control label. | 100 ms / `decelerate_min` | Opacity; Hidden → Visible | Tooltip | Instant |
| 21 | `tooltip.close` | Hide the supplement when its relationship ends. | 100 ms / `accelerate_min` | Opacity; Visible → Hidden | Tooltip | Instant |
| 22 | `list.item_add` | Explain insertion while preserving stable identity. | 200 ms / `decelerate_mid` | Translation; Hidden → Visible | List item | Instant |
| 23 | `list.item_remove` | Explain removal without changing identity contracts. | 200 ms / `accelerate_min` | Translation; Visible → Removed | List item | Instant |
| 24 | `list.item_reorder` | Settle a released item into its stable position. | 400 ms cap / spring | Translation; Dragging → Reordered | List item | Instant; no spring |
| 25 | `tab.add` | Introduce a tab while retaining stable document IDs. | 200 ms / `decelerate_mid` | Opacity; Hidden → Visible | Tab | Instant |
| 26 | `tab.remove` | Remove a tab and clarify the adjacent focus target. | 200 ms / `accelerate_min` | Opacity; Visible → Removed | Tab | Instant |
| 27 | `tab.reorder` | Settle a released tab into its reordered position. | 400 ms cap / spring | Translation; Dragging → Reordered | Tab | Instant; no spring |
| 28 | `progress.determinate` | Update functional ring or bar progress immediately. | 0 ms / discrete | Progress; Determinate → Determinate | Progress | Instant; essential update |
| 29 | `progress.indeterminate` | Show ongoing work with a functional ring or bar indicator. | 400 ms loop / `linear` | Progress; Indeterminate → Indeterminate | Progress | Static indicator; cancel animation timer |
| 30 | `infobar.open` | Present actionable status without hiding the workspace. | 200 ms / `decelerate_mid` | Translation; Hidden → Visible | InfoBar | Instant |
| 31 | `infobar.close` | Dismiss while retaining a persistent equivalent when required. | 100 ms / `accelerate_min` | Translation; Visible → Hidden | InfoBar | Instant |
| 32 | `toast.open` | Announce non-critical completion; never the sole error route. | 200 ms / `decelerate_mid` | Translation; Hidden → Visible | Toast | Instant |
| 33 | `toast.close` | Dismiss promptly and retain the notification centre. | 100 ms / `accelerate_min` | Translation; Visible → Hidden | Toast | Instant |
| 34 | `result_card.enter` | Reveal related cards with bounded choreography. | 120 ms / `decelerate_mid` | Opacity; Hidden → Visible | Result card | Instant; no stagger |
| 35 | `chart.line_draw` | Optionally explain growth; table and final chart remain equivalent. | 300 ms / `easy_ease` | Chart growth; Undrawn → Drawn | Chart | Instant; no growth animation |
| 36 | `canvas.snap` | Settle a released Model Canvas construct into position. | 400 ms cap / spring | Canvas position; Dragging → Snapped | Canvas | Instant; no spring |
| 37 | `canvas.highlight` | Highlight without removing label, shape, or keyboard alternative. | 100 ms / `decelerate_min` | Highlight; Unhighlighted → Highlighted | Canvas | Instant |
| 38 | `canvas.construct_drag` | Follow the pointer directly; no spring or timer. | 0 ms / direct | Canvas position; Dragging → Dragging | Canvas | Direct; essential input |
| 39 | `canvas.construct_release` | Apply one release command and settle with release velocity. | 400 ms cap / spring | Canvas position; Dragging → Released | Canvas | Instant; no spring |
| 40 | `shadow.change` | Optional elevation feedback with solid-surface fallback. | 100 ms / `decelerate_min` | Shadow; ShadowRest → ShadowRaised | Control | Instant; no shadow animation |
| 41 | `scroll.animated` | Connect scroll origin and destination. | 250 ms / `easy_ease` | Scroll offset; Scrolled → Scrolled | Viewport | Instant jump; no animated scroll |

### 3.1 Bounded choreography and interaction contracts

- The control entries are shared behavior contracts for every control, not evidence that a component
  has adopted them. Likewise, each of the two progress entries covers **both ring and bar** forms:
  `progress.determinate` is the essential instant value update for either shape, while
  `progress.indeterminate` is the optional loop for either shape with a static reduced-motion form.
  Separate shape-specific IDs would duplicate the same timing contract without adding behavior.
- Result-card start offsets are 0/20/40 ms for the first three cards, then 60/80 ms, capped at 80 ms.
  With a 120 ms duration, every card finishes by 200 ms; later cards do not create an unbounded tail.
- Optional chart growth is 300 ms, below the 400 ms maximum. Reduced motion and budget-off show the
  final chart immediately without removing data or commands.
- Pointer-down construct dragging is direct manipulation and creates no animation deadline. Release,
  snap, and reorder alone use the spring. The host command boundary must submit exactly one command
  for one drag release, never one per pointer update; command routing itself belongs to the shell and
  is not proven by the scalar scheduler.
- Menus, dialogs, tooltips, focus, InfoBar/toast, lists, tabs, and canvas entries define motion only.
  Their content, keyboard behavior, accessible names, focus restoration, and command availability
  require separate component/UIA evidence.

## 4. Host-driven scheduling and damage

`MotionScheduler` has no thread, wall-clock read, or timer of its own. The host supplies a timestamp
to `start`, `tick`, `observe_frame`, `set_policy`, and `cancel`. `next_deadline()` is the only timer
request. It returns `None` at rest. A running animation emits redraws only for its non-empty
`DamageRegion`; the scheduler never substitutes a full-window damage rectangle.

Starting a running animation returns its initial sample but no redraw until the host ticks. Finite
completion emits the exact requested final value and removes the deadline. Cancelling looping
progress is explicit. An unnecessary idle `tick` emits no animation redraw and creates no deadline.
Reactive invalidation loops and continuous repaint are forbidden.

## 5. Runtime frame-budget policy

This is runtime policy, **not silent token tuning**. The host measures and supplies each frame
duration; the default budget is 16 ms. A frame exactly 16 ms is within budget; a frame over 16 ms is
over budget.

| Observed sequence | Runtime level and effect |
|---|---|
| One over-budget frame | `Reduced`: effective total duration and delay are halved from the original start; elapsed time is retained. |
| Two consecutive over-budget frames | `Off`: active optional motion settles immediately; new optional motion is instant. |
| Four consecutive within-budget frames | Recover one level: `Off → Reduced`, then another four for `Reduced → Full`. |
| Any over-budget frame during recovery | Reset the fast-frame sequence and apply the over-budget rule. |
| Any within-budget frame between slow frames | Break the consecutive-slow sequence. |

Already settled animations are not restarted during recovery. Essential determinate updates and
direct pointer input remain functional. Indeterminate work becomes a static indicator when motion is
off. The token constants in `token.rs` never change.

## 6. Reduced-motion behavior

Windows disabled, Nalar's user reduce-motion option, an unsupported source, or a failed OS query all
produce reduced motion (fail closed). Reduced motion removes non-essential duration, spring, stagger,
animated scroll, shadow animation, chart growth, and indeterminate animation. It does not remove
content, commands, direct manipulation, determinate values, or the requested final state.

Changing the preference live settles active optional motion without restarting the host or the
underlying operation. Turning reduction off does not restart work that already settled. Static
accessible text and a non-motion indicator are component responsibilities and need separate
accessibility evidence.

## 7. Windows and host wiring

The application crate exposes `MotionPreferenceSource`, `MotionPreferenceRegistration`, and
`MotionPreferenceBinding`; it contains no Windows API call. The platform crate
`platform/windows-services` implements the source with:

1. `UISettings::new()` and `UISettings.AnimationsEnabled()` for the initial/current query.
2. `AnimationsEnabledChanged` with a `TypedEventHandler` for change notification.
3. `RemoveAnimationsEnabledChanged(token)` on explicit unregister and best-effort drop.

`MotionPreferenceBinding` subscribes before its initial read, re-queries on every notification, and
uses monotonic tickets so a stale slow query cannot overwrite a newer policy. Subscription failure
is returned as `Err`; it is never converted into “animations enabled”. The host must fail closed to
reduced motion when subscription or query fails. The host callback must marshal work to the UI event
loop when necessary and must not synchronously emit another preference event. No polling timer is
created.

The adapter deliberately does not use `SPI_GETANIMATION` (minimize/restore animation), conflating it
with client-area or global animations, or `UISettingsController.SetAnimationsEnabled` (IoT
`systemManagement` capability). A Windows runner smoke test can establish query and
registration/removal availability; it does not establish delivery of a real user preference change.
That delivery requires a separate reversible OS-session test with before/after restoration.

## 8. Verification map

| Requirement | Deterministic evidence | Separate evidence still required |
|---|---|---|
| Tokens, curves, spring, all 41 catalogue IDs | Unit tests and complete-catalogue harness | Rendered adoption by A-009/A-011/A-013 |
| Initial/final state and exact spring cap | Scheduler and testkit tests | Real-control visual/state tests |
| Reduced motion and live changes | Fake source, failure injection, policy tests | Real Windows preference-change delivery and accessibility |
| Damage-only active redraw and idle scheduler | Region assertions; no-deadline/no-redraw counters | Real renderer damage and reactive-loop inspection |
| Budget reduction/off/recovery | Supplied frame-duration sequences | Named-hardware frame <=16 ms measurement (A-034) |
| Idle behavior | Manual clock and `cpu_percent: None` counters | Named-hardware/process idle CPU <=1% measurement (A-034) |
| Windows query and event token lifecycle | Non-Windows unsupported test; Windows runner smoke test | Reversible real OS-session event-delivery test |

Exact-head run IDs and their limits are recorded in `docs/progress/JOURNAL.md`, the A-045 ledger row,
PR #96/#97/#99, and the closeout acceptance record. A workflow's `success` conclusion is not treated
as test evidence unless its job digest and annotations show the expected tests actually ran.
