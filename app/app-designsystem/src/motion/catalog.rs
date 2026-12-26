//! The normative Nalar motion catalogue.
//!
//! Every C.3c minimum category has a typed entry. The catalogue describes framework-independent
//! behavior; it does not assert that a shell or a framework primitive has already adopted it.

use std::time::Duration;

use super::curve::{
    ACCELERATE_MIN, CubicBezier, DECELERATE_MID, DECELERATE_MIN, EASY_EASE, LINEAR,
};
use super::spring::{MOTION_SPRING, Spring};
use super::token::{
    MOTION_INSTANT, MOTION_LARGE, MOTION_MAXIMUM, MOTION_MICRO, MOTION_PANEL, MOTION_STANDARD,
    RESULT_CARD_DURATION,
};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MotionId {
    WorkspaceChange,
    TabChange,
    PanelOpen,
    PanelClose,
    AccordionExpand,
    AccordionCollapse,
    ControlHover,
    ControlHoverEnd,
    ControlPress,
    ControlRelease,
    ControlFocus,
    ControlFocusLoss,
    ControlSelection,
    MenuOpen,
    MenuClose,
    FlyoutOpen,
    FlyoutClose,
    DialogOpen,
    DialogClose,
    TooltipOpen,
    TooltipClose,
    ListItemAdd,
    ListItemRemove,
    ListItemReorder,
    TabAdd,
    TabRemove,
    TabReorder,
    ProgressDeterminate,
    ProgressIndeterminate,
    InfoBarOpen,
    InfoBarClose,
    ToastOpen,
    ToastClose,
    ResultCardEnter,
    ChartLineDraw,
    CanvasSnap,
    CanvasHighlight,
    ConstructDrag,
    ConstructRelease,
    ShadowChange,
    AnimatedScroll,
}

impl MotionId {
    pub const ALL: &'static [Self] = &[
        Self::WorkspaceChange,
        Self::TabChange,
        Self::PanelOpen,
        Self::PanelClose,
        Self::AccordionExpand,
        Self::AccordionCollapse,
        Self::ControlHover,
        Self::ControlHoverEnd,
        Self::ControlPress,
        Self::ControlRelease,
        Self::ControlFocus,
        Self::ControlFocusLoss,
        Self::ControlSelection,
        Self::MenuOpen,
        Self::MenuClose,
        Self::FlyoutOpen,
        Self::FlyoutClose,
        Self::DialogOpen,
        Self::DialogClose,
        Self::TooltipOpen,
        Self::TooltipClose,
        Self::ListItemAdd,
        Self::ListItemRemove,
        Self::ListItemReorder,
        Self::TabAdd,
        Self::TabRemove,
        Self::TabReorder,
        Self::ProgressDeterminate,
        Self::ProgressIndeterminate,
        Self::InfoBarOpen,
        Self::InfoBarClose,
        Self::ToastOpen,
        Self::ToastClose,
        Self::ResultCardEnter,
        Self::ChartLineDraw,
        Self::CanvasSnap,
        Self::CanvasHighlight,
        Self::ConstructDrag,
        Self::ConstructRelease,
        Self::ShadowChange,
        Self::AnimatedScroll,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::WorkspaceChange => "workspace.change",
            Self::TabChange => "tab.change",
            Self::PanelOpen => "panel.open",
            Self::PanelClose => "panel.close",
            Self::AccordionExpand => "accordion.expand",
            Self::AccordionCollapse => "accordion.collapse",
            Self::ControlHover => "control.hover",
            Self::ControlHoverEnd => "control.hover_end",
            Self::ControlPress => "control.press",
            Self::ControlRelease => "control.release",
            Self::ControlFocus => "control.focus",
            Self::ControlFocusLoss => "control.focus_loss",
            Self::ControlSelection => "control.selection",
            Self::MenuOpen => "menu.open",
            Self::MenuClose => "menu.close",
            Self::FlyoutOpen => "flyout.open",
            Self::FlyoutClose => "flyout.close",
            Self::DialogOpen => "dialog.open",
            Self::DialogClose => "dialog.close",
            Self::TooltipOpen => "tooltip.open",
            Self::TooltipClose => "tooltip.close",
            Self::ListItemAdd => "list.item_add",
            Self::ListItemRemove => "list.item_remove",
            Self::ListItemReorder => "list.item_reorder",
            Self::TabAdd => "tab.add",
            Self::TabRemove => "tab.remove",
            Self::TabReorder => "tab.reorder",
            Self::ProgressDeterminate => "progress.determinate",
            Self::ProgressIndeterminate => "progress.indeterminate",
            Self::InfoBarOpen => "infobar.open",
            Self::InfoBarClose => "infobar.close",
            Self::ToastOpen => "toast.open",
            Self::ToastClose => "toast.close",
            Self::ResultCardEnter => "result_card.enter",
            Self::ChartLineDraw => "chart.line_draw",
            Self::CanvasSnap => "canvas.snap",
            Self::CanvasHighlight => "canvas.highlight",
            Self::ConstructDrag => "canvas.construct_drag",
            Self::ConstructRelease => "canvas.construct_release",
            Self::ShadowChange => "shadow.change",
            Self::AnimatedScroll => "scroll.animated",
        }
    }

    pub fn spec(self) -> MotionSpec {
        match self {
            Self::WorkspaceChange => transition(
                self,
                "Explain a top-level destination change with a quick fade, not a large slide.",
                MOTION_PANEL,
                Curve::Cubic(EASY_EASE),
                Property::Opacity,
                State::Hidden,
                State::Visible,
                DamageClass::Viewport,
                Features::NONE,
            ),
            Self::TabChange => transition(
                self,
                "Preserve document identity while the selected tab changes.",
                MOTION_PANEL,
                Curve::Cubic(EASY_EASE),
                Property::Translation,
                State::Hidden,
                State::Visible,
                DamageClass::Tab,
                Features::NONE,
            ),
            Self::PanelOpen => transition(
                self,
                "Show where a panel came from and make its expanded state explicit.",
                MOTION_PANEL,
                Curve::Cubic(EASY_EASE),
                Property::Translation,
                State::Collapsed,
                State::Expanded,
                DamageClass::Panel,
                Features::NONE,
            ),
            Self::PanelClose => exit(
                self,
                "Dismiss a panel without delaying the next statistical task.",
                MOTION_PANEL,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Translation,
                State::Expanded,
                State::Collapsed,
                DamageClass::Panel,
            ),
            Self::AccordionExpand => transition(
                self,
                "Connect the disclosed accordion content to its header.",
                MOTION_STANDARD,
                Curve::Cubic(EASY_EASE),
                Property::Scale,
                State::Collapsed,
                State::Expanded,
                DamageClass::Panel,
                Features::NONE,
            ),
            Self::AccordionCollapse => exit(
                self,
                "Collapse secondary options while keeping every route available.",
                MOTION_STANDARD,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Scale,
                State::Expanded,
                State::Collapsed,
                DamageClass::Panel,
            ),
            Self::ControlHover => transition(
                self,
                "Acknowledge pointer hover on a control.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Opacity,
                State::Rest,
                State::Hovered,
                DamageClass::Control,
                Features::NONE,
            ),
            Self::ControlHoverEnd => exit(
                self,
                "Return a control to rest after hover ends.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Opacity,
                State::Hovered,
                State::Rest,
                DamageClass::Control,
            ),
            Self::ControlPress => transition(
                self,
                "Give immediate pressed feedback without delaying activation.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Scale,
                State::Rest,
                State::Pressed,
                DamageClass::Control,
                Features::NONE,
            ),
            Self::ControlRelease => exit(
                self,
                "Return a pressed control to its resting state.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Scale,
                State::Pressed,
                State::Rest,
                DamageClass::Control,
            ),
            Self::ControlFocus => transition(
                self,
                "Make keyboard focus visible and localized to the focused control.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Opacity,
                State::Rest,
                State::Focused,
                DamageClass::Control,
                Features::NONE,
            ),
            Self::ControlFocusLoss => exit(
                self,
                "Remove transient focus emphasis when focus moves.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Opacity,
                State::Focused,
                State::Rest,
                DamageClass::Control,
            ),
            Self::ControlSelection => transition(
                self,
                "Connect the previous and next selected control states.",
                MOTION_STANDARD,
                Curve::Cubic(EASY_EASE),
                Property::Translation,
                State::Rest,
                State::Selected,
                DamageClass::Control,
                Features::NONE,
            ),
            Self::MenuOpen => transition(
                self,
                "Show the origin and presence of a menu.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Opacity,
                State::Hidden,
                State::Visible,
                DamageClass::Menu,
                Features::NONE,
            ),
            Self::MenuClose => exit(
                self,
                "Dismiss a menu promptly.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Opacity,
                State::Visible,
                State::Hidden,
                DamageClass::Menu,
            ),
            Self::FlyoutOpen => transition(
                self,
                "Connect a flyout to its invoking control.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Translation,
                State::Hidden,
                State::Visible,
                DamageClass::Flyout,
                Features::NONE,
            ),
            Self::FlyoutClose => exit(
                self,
                "Dismiss a flyout without blocking the command route.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Translation,
                State::Visible,
                State::Hidden,
                DamageClass::Flyout,
            ),
            Self::DialogOpen => transition(
                self,
                "Announce a modal state change while preserving a clear dialog focus route.",
                MOTION_STANDARD,
                Curve::Cubic(DECELERATE_MID),
                Property::Opacity,
                State::Hidden,
                State::Visible,
                DamageClass::Dialog,
                Features::NONE,
            ),
            Self::DialogClose => exit(
                self,
                "Close a dialog and return focus without decorative delay.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Opacity,
                State::Visible,
                State::Hidden,
                DamageClass::Dialog,
            ),
            Self::TooltipOpen => transition(
                self,
                "Supplement an control label without making tooltip the only information route.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Opacity,
                State::Hidden,
                State::Visible,
                DamageClass::Tooltip,
                Features::NONE,
            ),
            Self::TooltipClose => exit(
                self,
                "Hide a supplemental tooltip when its relationship ends.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Opacity,
                State::Visible,
                State::Hidden,
                DamageClass::Tooltip,
            ),
            Self::ListItemAdd => transition(
                self,
                "Explain insertion while stable item identity is preserved.",
                MOTION_STANDARD,
                Curve::Cubic(DECELERATE_MID),
                Property::Translation,
                State::Hidden,
                State::Visible,
                DamageClass::ListItem,
                Features::NONE,
            ),
            Self::ListItemRemove => exit(
                self,
                "Explain removal without changing the underlying item identity contract.",
                MOTION_STANDARD,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Translation,
                State::Visible,
                State::Removed,
                DamageClass::ListItem,
            ),
            Self::ListItemReorder => spring(
                self,
                "Settle a released list item into its new stable position.",
                Property::Translation,
                State::Dragging,
                State::Reordered,
                DamageClass::ListItem,
            ),
            Self::TabAdd => transition(
                self,
                "Introduce a new document tab while retaining stable document IDs.",
                MOTION_STANDARD,
                Curve::Cubic(DECELERATE_MID),
                Property::Opacity,
                State::Hidden,
                State::Visible,
                DamageClass::Tab,
                Features::NONE,
            ),
            Self::TabRemove => exit(
                self,
                "Remove a document tab and make the adjacent focus target clear.",
                MOTION_STANDARD,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Opacity,
                State::Visible,
                State::Removed,
                DamageClass::Tab,
            ),
            Self::TabReorder => spring(
                self,
                "Settle a released tab into its reordered position.",
                Property::Translation,
                State::Dragging,
                State::Reordered,
                DamageClass::Tab,
            ),
            Self::ProgressDeterminate => MotionSpec {
                id: self,
                purpose: "Update determinate ring or bar progress immediately; progress is functional, not decoration.",
                duration: MOTION_INSTANT,
                curve: Curve::Discrete,
                property: Property::Progress,
                initial_state: State::Determinate,
                final_state: State::Determinate,
                initial_value: 0.0,
                final_value: 1.0,
                damage: DamageClass::Progress,
                reduced: ReducedBehavior::Instant,
                repeat: Repeat::Once,
                features: Features::NONE,
                essential: true,
            },
            Self::ProgressIndeterminate => MotionSpec {
                id: self,
                purpose: "Show ongoing work with a functional ring or bar indicator and a static reduced-motion alternative.",
                duration: MOTION_MAXIMUM,
                curve: Curve::Cubic(LINEAR),
                property: Property::Progress,
                initial_state: State::Indeterminate,
                final_state: State::Indeterminate,
                initial_value: 0.0,
                final_value: 1.0,
                damage: DamageClass::Progress,
                reduced: ReducedBehavior::StaticIndicator,
                repeat: Repeat::Loop,
                features: Features::INDETERMINATE_ANIMATION,
                essential: false,
            },
            Self::InfoBarOpen => transition(
                self,
                "Present actionable status without hiding the underlying workspace.",
                MOTION_STANDARD,
                Curve::Cubic(DECELERATE_MID),
                Property::Translation,
                State::Hidden,
                State::Visible,
                DamageClass::InfoBar,
                Features::NONE,
            ),
            Self::InfoBarClose => exit(
                self,
                "Dismiss an InfoBar while preserving its persistent equivalent when required.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Translation,
                State::Visible,
                State::Hidden,
                DamageClass::InfoBar,
            ),
            Self::ToastOpen => transition(
                self,
                "Announce non-critical background completion without becoming the sole error route.",
                MOTION_STANDARD,
                Curve::Cubic(DECELERATE_MID),
                Property::Translation,
                State::Hidden,
                State::Visible,
                DamageClass::Toast,
                Features::NONE,
            ),
            Self::ToastClose => exit(
                self,
                "Dismiss a toast promptly and retain the notification centre route.",
                MOTION_MICRO,
                Curve::Cubic(ACCELERATE_MIN),
                Property::Translation,
                State::Visible,
                State::Hidden,
                DamageClass::Toast,
            ),
            Self::ResultCardEnter => MotionSpec {
                id: self,
                purpose: "Reveal related result cards with bounded choreography and no unbounded tail.",
                duration: RESULT_CARD_DURATION,
                curve: Curve::Cubic(DECELERATE_MID),
                property: Property::Opacity,
                initial_state: State::Hidden,
                final_state: State::Visible,
                initial_value: 0.0,
                final_value: 1.0,
                damage: DamageClass::ResultCard,
                reduced: ReducedBehavior::Instant,
                repeat: Repeat::Once,
                features: Features::STAGGER,
                essential: false,
            },
            Self::ChartLineDraw => transition(
                self,
                "Optionally explain chart growth; the data table and final chart remain equivalent.",
                MOTION_LARGE,
                Curve::Cubic(EASY_EASE),
                Property::ChartGrowth,
                State::Undrawn,
                State::Drawn,
                DamageClass::Chart,
                Features::CHART_GROWTH,
            ),
            Self::CanvasSnap => spring(
                self,
                "Settle a released Model Canvas construct into its snapped position.",
                Property::CanvasPosition,
                State::Dragging,
                State::Snapped,
                DamageClass::Canvas,
            ),
            Self::CanvasHighlight => transition(
                self,
                "Highlight a canvas target without removing its label, shape, or keyboard alternative.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Highlight,
                State::Unhighlighted,
                State::Highlighted,
                DamageClass::Canvas,
                Features::NONE,
            ),
            Self::ConstructDrag => MotionSpec {
                id: self,
                purpose: "Follow the pointer directly while dragged; no spring or timer is used.",
                duration: MOTION_INSTANT,
                curve: Curve::Direct,
                property: Property::CanvasPosition,
                initial_state: State::Dragging,
                final_state: State::Dragging,
                initial_value: 0.0,
                final_value: 1.0,
                damage: DamageClass::Canvas,
                reduced: ReducedBehavior::Direct,
                repeat: Repeat::Once,
                features: Features::DIRECT_MANIPULATION,
                essential: true,
            },
            Self::ConstructRelease => spring(
                self,
                "Apply one release command and settle with the accepted spring and release velocity.",
                Property::CanvasPosition,
                State::Dragging,
                State::Released,
                DamageClass::Canvas,
            ),
            Self::ShadowChange => transition(
                self,
                "Change elevation only as optional feedback; solid surfaces remain the fallback.",
                MOTION_MICRO,
                Curve::Cubic(DECELERATE_MIN),
                Property::Shadow,
                State::ShadowRest,
                State::ShadowRaised,
                DamageClass::Control,
                Features::SHADOW_ANIMATION,
            ),
            Self::AnimatedScroll => transition(
                self,
                "Optionally connect a scroll origin and destination; reduced motion jumps directly.",
                MOTION_PANEL,
                Curve::Cubic(EASY_EASE),
                Property::ScrollOffset,
                State::Scrolled,
                State::Scrolled,
                DamageClass::Viewport,
                Features::ANIMATED_SCROLL,
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    Cubic(CubicBezier),
    Spring(Spring),
    Discrete,
    Direct,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Property {
    Opacity,
    Translation,
    Scale,
    Progress,
    ChartGrowth,
    CanvasPosition,
    Highlight,
    Shadow,
    ScrollOffset,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Hidden,
    Visible,
    Collapsed,
    Expanded,
    Rest,
    Hovered,
    Pressed,
    Focused,
    Selected,
    Removed,
    Reordered,
    Dragging,
    Released,
    Determinate,
    Indeterminate,
    Undrawn,
    Drawn,
    Snapped,
    Unhighlighted,
    Highlighted,
    ShadowRest,
    ShadowRaised,
    Scrolled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DamageClass {
    Control,
    Panel,
    Viewport,
    Tab,
    Menu,
    Flyout,
    Dialog,
    Tooltip,
    ListItem,
    Progress,
    InfoBar,
    Toast,
    ResultCard,
    Chart,
    Canvas,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReducedBehavior {
    Instant,
    StaticIndicator,
    Direct,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Repeat {
    Once,
    Loop,
}

/// Features that reduced motion must remove. Direct manipulation is intentionally not included:
/// pointer tracking is input, not a timed animation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Features(u16);

impl Features {
    pub const NONE: Self = Self(0);
    pub const SPRING: Self = Self(1);
    pub const STAGGER: Self = Self(1 << 1);
    pub const ANIMATED_SCROLL: Self = Self(1 << 2);
    pub const SHADOW_ANIMATION: Self = Self(1 << 3);
    pub const CHART_GROWTH: Self = Self(1 << 4);
    pub const INDETERMINATE_ANIMATION: Self = Self(1 << 5);
    pub const DIRECT_MANIPULATION: Self = Self(1 << 6);

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSpec {
    pub id: MotionId,
    pub purpose: &'static str,
    pub duration: Duration,
    pub curve: Curve,
    pub property: Property,
    pub initial_state: State,
    pub final_state: State,
    pub initial_value: f64,
    pub final_value: f64,
    pub damage: DamageClass,
    pub reduced: ReducedBehavior,
    pub repeat: Repeat,
    pub features: Features,
    pub essential: bool,
}

impl MotionSpec {
    pub fn is_spring(self) -> bool {
        matches!(self.curve, Curve::Spring(_))
    }

    pub fn is_direct(self) -> bool {
        matches!(self.curve, Curve::Direct)
    }
}

#[allow(clippy::too_many_arguments)] // A catalogue descriptor intentionally names every semantic field.
const fn transition(
    id: MotionId,
    purpose: &'static str,
    duration: Duration,
    curve: Curve,
    property: Property,
    initial_state: State,
    final_state: State,
    damage: DamageClass,
    features: Features,
) -> MotionSpec {
    MotionSpec {
        id,
        purpose,
        duration,
        curve,
        property,
        initial_state,
        final_state,
        initial_value: 0.0,
        final_value: 1.0,
        damage,
        reduced: ReducedBehavior::Instant,
        repeat: Repeat::Once,
        features,
        essential: false,
    }
}

#[allow(clippy::too_many_arguments)] // Exit descriptors mirror the semantic fields of entrances.
const fn exit(
    id: MotionId,
    purpose: &'static str,
    duration: Duration,
    curve: Curve,
    property: Property,
    initial_state: State,
    final_state: State,
    damage: DamageClass,
) -> MotionSpec {
    MotionSpec {
        initial_value: 1.0,
        final_value: 0.0,
        ..transition(
            id,
            purpose,
            duration,
            curve,
            property,
            initial_state,
            final_state,
            damage,
            Features::NONE,
        )
    }
}

const fn spring(
    id: MotionId,
    purpose: &'static str,
    property: Property,
    initial_state: State,
    final_state: State,
    damage: DamageClass,
) -> MotionSpec {
    MotionSpec {
        features: Features::SPRING,
        ..transition(
            id,
            purpose,
            MOTION_MAXIMUM,
            Curve::Spring(MOTION_SPRING),
            property,
            initial_state,
            final_state,
            damage,
            Features::SPRING,
        )
    }
}

/// Iterate over the complete catalogue in stable declaration order.
pub fn catalog() -> impl Iterator<Item = MotionSpec> {
    MotionId::ALL.iter().copied().map(MotionId::spec)
}

#[cfg(test)]
mod tests {
    use super::super::token::{DurationToken, MOTION_MAXIMUM, RESULT_CARD_TOTAL};
    use super::*;

    #[test]
    fn catalogue_has_unique_ids_and_nonempty_purposes() {
        let specs: Vec<MotionSpec> = catalog().collect();
        assert_eq!(MotionId::ALL.len(), 41, "C.3c catalogue size changed");
        assert_eq!(specs.len(), MotionId::ALL.len());
        for (index, spec) in specs.iter().enumerate() {
            assert_eq!(spec.id, MotionId::ALL[index]);
            assert!(!spec.purpose.trim().is_empty());
            assert!(spec.duration <= MOTION_MAXIMUM);
            assert!(spec.initial_value.is_finite() && spec.final_value.is_finite());
            assert!(!spec.id.as_str().is_empty());
            for previous in &specs[..index] {
                assert_ne!(previous.id, spec.id);
            }
        }
    }

    #[test]
    fn every_minimum_c3c_category_is_present() {
        for id in [
            MotionId::WorkspaceChange,
            MotionId::TabChange,
            MotionId::PanelOpen,
            MotionId::PanelClose,
            MotionId::AccordionExpand,
            MotionId::AccordionCollapse,
            MotionId::ControlHover,
            MotionId::ControlPress,
            MotionId::ControlFocus,
            MotionId::ControlSelection,
            MotionId::MenuOpen,
            MotionId::MenuClose,
            MotionId::FlyoutOpen,
            MotionId::FlyoutClose,
            MotionId::DialogOpen,
            MotionId::DialogClose,
            MotionId::TooltipOpen,
            MotionId::TooltipClose,
            MotionId::ListItemAdd,
            MotionId::ListItemRemove,
            MotionId::ListItemReorder,
            MotionId::TabAdd,
            MotionId::TabRemove,
            MotionId::TabReorder,
            MotionId::ProgressDeterminate,
            MotionId::ProgressIndeterminate,
            MotionId::InfoBarOpen,
            MotionId::InfoBarClose,
            MotionId::ToastOpen,
            MotionId::ToastClose,
            MotionId::ResultCardEnter,
            MotionId::ChartLineDraw,
            MotionId::CanvasSnap,
            MotionId::CanvasHighlight,
            MotionId::ConstructDrag,
            MotionId::ConstructRelease,
        ] {
            assert!(MotionId::ALL.contains(&id), "missing {id:?}");
        }
        for id in [
            MotionId::ProgressDeterminate,
            MotionId::ProgressIndeterminate,
        ] {
            assert!(
                id.spec().purpose.contains("ring or bar"),
                "{id:?} must cover both progress shapes"
            );
        }
    }

    #[test]
    fn spring_is_only_used_for_release_snap_and_reorder() {
        for spec in catalog() {
            if spec.is_spring() {
                assert!(spec.features.contains(Features::SPRING));
                assert_eq!(spec.duration, MOTION_MAXIMUM);
                assert!(matches!(
                    spec.id,
                    MotionId::ListItemReorder
                        | MotionId::TabReorder
                        | MotionId::CanvasSnap
                        | MotionId::ConstructRelease
                ));
            }
        }
        assert!(MotionId::ConstructDrag.spec().is_direct());
        assert!(!MotionId::ConstructDrag.spec().is_spring());
    }

    #[test]
    fn result_card_entry_uses_its_smaller_cap() {
        let spec = MotionId::ResultCardEnter.spec();
        assert_eq!(spec.duration, super::super::token::RESULT_CARD_DURATION);
        assert!(spec.duration + super::super::token::RESULT_CARD_MAX_DELAY <= RESULT_CARD_TOTAL);
        assert!(spec.features.contains(Features::STAGGER));
        assert_eq!(DurationToken::Standard.duration(), MOTION_STANDARD);
    }
}
