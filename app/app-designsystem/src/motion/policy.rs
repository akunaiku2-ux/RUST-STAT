//! Reduced-motion policy and platform preference input.
//!
//! Unknown platform input fails closed to reduced motion. This is deliberate: an unreadable
//! accessibility preference must not cause an animation to run. Tests can supply an explicit
//! enabled value; production Windows input is provided by `WindowsMotionSource`.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::time::Duration;

use super::catalog::{Features, MotionSpec, ReducedBehavior};
use super::token::MOTION_INSTANT;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SystemMotionPreference {
    Enabled,
    Disabled,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MotionSourceError {
    Unsupported,
    QueryFailed,
}

impl Display for MotionSourceError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => {
                formatter.write_str("motion preference is unsupported on this platform")
            }
            Self::QueryFailed => formatter.write_str("the OS motion preference query failed"),
        }
    }
}

impl Error for MotionSourceError {}

/// A read-only source of the OS animation preference.
///
/// Implementations must not start a timer or a repaint loop. The host calls `read` at startup and
/// when its platform event indicates a preference change.
pub trait MotionPreferenceSource {
    fn read(&self) -> Result<bool, MotionSourceError>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MotionPolicy {
    system: SystemMotionPreference,
    user_reduced_motion: bool,
}

impl MotionPolicy {
    pub const fn new(system: SystemMotionPreference, user_reduced_motion: bool) -> Self {
        Self {
            system,
            user_reduced_motion,
        }
    }

    pub fn from_source(source: &dyn MotionPreferenceSource, user_reduced_motion: bool) -> Self {
        let system = match source.read() {
            Ok(true) => SystemMotionPreference::Enabled,
            Ok(false) => SystemMotionPreference::Disabled,
            Err(_) => SystemMotionPreference::Unknown,
        };
        Self::new(system, user_reduced_motion)
    }

    pub const fn system(self) -> SystemMotionPreference {
        self.system
    }

    pub const fn user_reduced_motion(self) -> bool {
        self.user_reduced_motion
    }

    /// Windows disabled, the Nalar user option, or an unavailable/failed OS query all reduce motion.
    pub const fn reduced_motion(self) -> bool {
        self.user_reduced_motion || !matches!(self.system, SystemMotionPreference::Enabled)
    }

    pub fn duration(self, duration: Duration) -> Duration {
        if self.reduced_motion() {
            MOTION_INSTANT
        } else {
            duration
        }
    }

    pub fn allows(self, features: Features) -> bool {
        if !self.reduced_motion() {
            return true;
        }
        // Direct pointer tracking remains functional. Every timed/decorative feature is removed.
        let disallowed = Features::SPRING
            .union(Features::STAGGER)
            .union(Features::ANIMATED_SCROLL)
            .union(Features::SHADOW_ANIMATION)
            .union(Features::CHART_GROWTH)
            .union(Features::INDETERMINATE_ANIMATION);
        !features.intersects(disallowed)
    }

    pub fn reduced_behavior(self, spec: MotionSpec) -> Option<ReducedBehavior> {
        self.reduced_motion().then_some(spec.reduced)
    }
}

/// A source useful for embedders that already received a platform value.
#[derive(Clone, Copy, Debug)]
pub struct StaticMotionSource {
    enabled: Result<bool, MotionSourceError>,
}

impl StaticMotionSource {
    pub const fn new(enabled: bool) -> Self {
        Self {
            enabled: Ok(enabled),
        }
    }

    pub const fn unavailable() -> Self {
        Self {
            enabled: Err(MotionSourceError::Unsupported),
        }
    }
}

impl MotionPreferenceSource for StaticMotionSource {
    fn read(&self) -> Result<bool, MotionSourceError> {
        self.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::super::catalog::{MotionId, catalog};
    use super::super::token::MOTION_STANDARD;
    use super::*;

    #[test]
    fn windows_and_user_reduce_requests_are_honored() {
        assert!(!MotionPolicy::new(SystemMotionPreference::Enabled, false).reduced_motion());
        assert!(MotionPolicy::new(SystemMotionPreference::Disabled, false).reduced_motion());
        assert!(MotionPolicy::new(SystemMotionPreference::Enabled, true).reduced_motion());
        assert!(MotionPolicy::new(SystemMotionPreference::Unknown, false).reduced_motion());
    }

    #[test]
    fn source_errors_fail_closed() {
        let policy = MotionPolicy::from_source(&StaticMotionSource::unavailable(), false);
        assert_eq!(policy.system(), SystemMotionPreference::Unknown);
        assert!(policy.reduced_motion());
        assert_eq!(policy.duration(MOTION_STANDARD), Duration::ZERO);
    }

    #[test]
    fn reduced_motion_removes_every_timed_catalog_feature() {
        let policy = MotionPolicy::new(SystemMotionPreference::Disabled, false);
        for spec in catalog() {
            if !spec.essential {
                assert_eq!(
                    policy.duration(spec.duration),
                    Duration::ZERO,
                    "{:?}",
                    spec.id
                );
            }
            if spec.features.contains(Features::SPRING)
                || spec.features.contains(Features::STAGGER)
                || spec.features.contains(Features::ANIMATED_SCROLL)
                || spec.features.contains(Features::SHADOW_ANIMATION)
                || spec.features.contains(Features::CHART_GROWTH)
                || spec.features.contains(Features::INDETERMINATE_ANIMATION)
            {
                assert!(!policy.allows(spec.features), "{:?}", spec.id);
            }
        }
        assert!(policy.allows(MotionId::ConstructDrag.spec().features));
    }

    #[test]
    fn full_motion_allows_catalog_features() {
        let policy = MotionPolicy::new(SystemMotionPreference::Enabled, false);
        for spec in catalog() {
            assert!(policy.allows(spec.features), "{:?}", spec.id);
        }
    }
}
