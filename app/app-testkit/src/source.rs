//! Fake platform preference input and change events for headless tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use app_designsystem::motion::{
    MotionPreferenceListener, MotionPreferenceRegistration, MotionPreferenceSource,
    MotionSourceError,
};

type Listeners = Arc<Mutex<Vec<(u64, MotionPreferenceListener)>>>;

#[derive(Debug)]
pub struct FakeMotionSource {
    value: Mutex<Result<bool, MotionSourceError>>,
    listeners: Listeners,
    next_listener: AtomicU64,
}

impl FakeMotionSource {
    pub fn new(enabled: bool) -> Self {
        Self {
            value: Mutex::new(Ok(enabled)),
            listeners: Arc::new(Mutex::new(Vec::new())),
            next_listener: AtomicU64::new(1),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        *lock_unpoison(&self.value) = Ok(enabled);
    }

    pub fn set_error(&self, error: MotionSourceError) {
        *lock_unpoison(&self.value) = Err(error);
    }

    /// Invoke a snapshot of the registered listeners, mimicking a host preference-change event.
    pub fn emit_changed(&self) {
        let listeners = lock_unpoison(&self.listeners).clone();
        for (_, listener) in listeners {
            listener();
        }
    }

    pub fn listener_count(&self) -> usize {
        lock_unpoison(&self.listeners).len()
    }
}

impl MotionPreferenceSource for FakeMotionSource {
    fn read(&self) -> Result<bool, MotionSourceError> {
        *lock_unpoison(&self.value)
    }

    fn subscribe(
        &self,
        listener: MotionPreferenceListener,
    ) -> Result<Box<dyn MotionPreferenceRegistration>, MotionSourceError> {
        let id = self.next_listener.fetch_add(1, Ordering::Relaxed);
        lock_unpoison(&self.listeners).push((id, listener));
        Ok(Box::new(FakeMotionRegistration {
            listeners: Arc::clone(&self.listeners),
            id: Some(id),
        }))
    }
}

#[derive(Debug)]
struct FakeMotionRegistration {
    listeners: Listeners,
    id: Option<u64>,
}

impl MotionPreferenceRegistration for FakeMotionRegistration {
    fn unregister(&mut self) -> Result<(), MotionSourceError> {
        if let Some(id) = self.id.take() {
            lock_unpoison(&self.listeners).retain(|(candidate, _)| *candidate != id);
        }
        Ok(())
    }
}

impl Drop for FakeMotionRegistration {
    fn drop(&mut self) {
        let _ = self.unregister();
    }
}

fn lock_unpoison<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use app_designsystem::motion::{MotionPolicy, MotionPreferenceBinding, SystemMotionPreference};

    #[test]
    fn fake_can_change_without_a_restart() {
        let source = FakeMotionSource::new(true);
        assert_eq!(
            MotionPolicy::from_source(&source, false).system(),
            SystemMotionPreference::Enabled
        );
        source.set_enabled(false);
        assert!(MotionPolicy::from_source(&source, false).reduced_motion());
        source.set_error(MotionSourceError::QueryFailed);
        assert!(MotionPolicy::from_source(&source, false).reduced_motion());
    }

    #[test]
    fn binding_reads_initial_and_live_changes_then_unregisters() {
        let source = Arc::new(FakeMotionSource::new(true));
        let observed = Arc::new(Mutex::new(Vec::new()));
        let callback_observed = Arc::clone(&observed);
        let mut binding =
            MotionPreferenceBinding::connect(Arc::clone(&source), false, move |policy| {
                lock_unpoison(&callback_observed).push(policy)
            })
            .unwrap();
        assert_eq!(source.listener_count(), 1);
        assert_eq!(lock_unpoison(&observed).len(), 1);
        assert_eq!(
            lock_unpoison(&observed)[0].system(),
            SystemMotionPreference::Enabled
        );

        source.set_enabled(false);
        source.emit_changed();
        assert!(lock_unpoison(&observed).last().unwrap().reduced_motion());

        source.set_error(MotionSourceError::QueryFailed);
        source.emit_changed();
        let policies = lock_unpoison(&observed);
        assert_eq!(
            policies.last().unwrap().system(),
            SystemMotionPreference::Unknown
        );
        assert!(policies.last().unwrap().reduced_motion());
        drop(policies);

        binding.unregister().unwrap();
        binding.unregister().unwrap();
        assert_eq!(source.listener_count(), 0);
        let notification_count = lock_unpoison(&observed).len();
        source.set_enabled(true);
        source.emit_changed();
        assert_eq!(lock_unpoison(&observed).len(), notification_count);
    }

    #[test]
    fn dropping_binding_removes_the_event_registration() {
        let source = Arc::new(FakeMotionSource::new(true));
        {
            let _binding =
                MotionPreferenceBinding::connect(Arc::clone(&source), false, |_| {}).unwrap();
            assert_eq!(source.listener_count(), 1);
        }
        assert_eq!(source.listener_count(), 0);
    }
}
