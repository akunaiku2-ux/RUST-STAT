//! Fake platform preference input for headless tests.

use std::cell::Cell;

use app_designsystem::motion::{MotionSourceError, MotionPreferenceSource};

#[derive(Debug)]
pub struct FakeMotionSource {
    value: Cell<Result<bool, MotionSourceError>>,
}

impl FakeMotionSource {
    pub const fn new(enabled: bool) -> Self {
        Self {
            value: Cell::new(Ok(enabled)),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.value.set(Ok(enabled));
    }

    pub fn set_error(&self, error: MotionSourceError) {
        self.value.set(Err(error));
    }
}

impl MotionPreferenceSource for FakeMotionSource {
    fn read(&self) -> Result<bool, MotionSourceError> {
        self.value.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use app_designsystem::motion::{MotionPolicy, SystemMotionPreference};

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
}
