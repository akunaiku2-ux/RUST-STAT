//! Reduced-motion policy and platform preference input.
//!
//! Unknown platform input fails closed to reduced motion. This is deliberate: an unreadable
//! accessibility preference must not cause an animation to run. Tests can supply an explicit
//! enabled value; production Windows input is provided by the platform `windows-services` crate.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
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

/// A host callback invoked without platform event arguments. The callback re-queries the source,
/// so a failed query follows the same fail-closed path as the initial read.
pub type MotionPreferenceListener = Arc<dyn Fn() + Send + Sync + 'static>;

/// An active OS event registration. Dropping the binding also makes a best-effort removal; hosts
/// that need the removal result call `unregister` explicitly.
pub trait MotionPreferenceRegistration: Send {
    fn unregister(&mut self) -> Result<(), MotionSourceError>;
}

/// A read-only source of the OS animation preference and its optional change event.
///
/// Implementations must not start a timer or a repaint loop. The default subscription is
/// unsupported; platform adapters override it when the OS exposes a change notification.
pub trait MotionPreferenceSource {
    fn read(&self) -> Result<bool, MotionSourceError>;

    fn subscribe(
        &self,
        _listener: MotionPreferenceListener,
    ) -> Result<Box<dyn MotionPreferenceRegistration>, MotionSourceError> {
        Err(MotionSourceError::Unsupported)
    }
}

/// Connects initial and changed OS preferences to a host callback.
///
/// The callback must marshal work onto the host UI event loop when the OS invokes it on another
/// thread. It must not synchronously emit another preference event. Notifications carry monotonic
/// tickets so a slow, stale query cannot overwrite a newer preference. No timer is created.
pub struct MotionPreferenceBinding {
    registration: Option<Box<dyn MotionPreferenceRegistration>>,
}

impl MotionPreferenceBinding {
    pub fn connect<S, F>(
        source: Arc<S>,
        user_reduced_motion: bool,
        on_policy: F,
    ) -> Result<Self, MotionSourceError>
    where
        S: MotionPreferenceSource + Send + Sync + 'static,
        F: Fn(MotionPolicy) + Send + Sync + 'static,
    {
        let notifier = Arc::new(PreferenceNotifier::new(on_policy));
        let event_notifier = Arc::clone(&notifier);
        let event_source = Arc::clone(&source);
        let registration = source.subscribe(Arc::new(move || {
            event_notifier.notify(event_source.as_ref(), user_reduced_motion);
        }))?;
        // Subscribe before the initial read so a change cannot fall into an unobserved gap.
        notifier.notify(source.as_ref(), user_reduced_motion);
        Ok(Self {
            registration: Some(registration),
        })
    }

    pub fn unregister(&mut self) -> Result<(), MotionSourceError> {
        match self.registration.as_mut() {
            Some(registration) => registration.unregister(),
            None => Ok(()),
        }
    }
}

impl Drop for MotionPreferenceBinding {
    fn drop(&mut self) {
        let _ = self.unregister();
    }
}

struct PreferenceNotifier<F> {
    next_ticket: AtomicU64,
    emitted_through: Mutex<u64>,
    on_policy: F,
}

impl<F> PreferenceNotifier<F>
where
    F: Fn(MotionPolicy),
{
    fn new(on_policy: F) -> Self {
        Self {
            next_ticket: AtomicU64::new(0),
            emitted_through: Mutex::new(0),
            on_policy,
        }
    }

    fn notify(&self, source: &dyn MotionPreferenceSource, user_reduced_motion: bool) {
        let ticket = self.next_ticket.fetch_add(1, Ordering::AcqRel) + 1;
        let policy = MotionPolicy::from_source(source, user_reduced_motion);
        let mut emitted = lock_unpoison(&self.emitted_through);
        if ticket > *emitted {
            (self.on_policy)(policy);
            *emitted = ticket;
        }
    }
}

fn lock_unpoison<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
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
