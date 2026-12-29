//! Windows platform services kept outside the application crates.
//!
//! A-045 contributes only the `UISettings` animation-preference adapter. Other `HostServices`
//! remain owned by P-031; this crate does not claim that their implementation is complete.

use app_designsystem::motion::{
    MotionPreferenceListener, MotionPreferenceRegistration, MotionPreferenceSource,
    MotionSourceError,
};

pub mod build_info;
pub mod data;
pub mod hello;

/// Read and subscribe to Windows' global UI-animation preference.
///
/// The implementation uses `UISettings.AnimationsEnabled` and `AnimationsEnabledChanged`, not the
/// unrelated minimize/restore `SPI_GETANIMATION` flag or the capability-restricted IoT controller.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowsMotionSource;

impl WindowsMotionSource {
    pub const fn new() -> Self {
        Self
    }
}

impl MotionPreferenceSource for WindowsMotionSource {
    fn read(&self) -> Result<bool, MotionSourceError> {
        platform::read_animations_enabled()
    }

    fn subscribe(
        &self,
        listener: MotionPreferenceListener,
    ) -> Result<Box<dyn MotionPreferenceRegistration>, MotionSourceError> {
        platform::subscribe(listener)
    }
}

#[cfg(windows)]
mod platform {
    use app_designsystem::motion::{
        MotionPreferenceListener, MotionPreferenceRegistration, MotionSourceError,
    };
    use windows::Foundation::TypedEventHandler;
    use windows::UI::ViewManagement::{UISettings, UISettingsAnimationsEnabledChangedEventArgs};

    pub fn read_animations_enabled() -> Result<bool, MotionSourceError> {
        let settings = UISettings::new().map_err(|_| MotionSourceError::QueryFailed)?;
        settings
            .AnimationsEnabled()
            .map_err(|_| MotionSourceError::QueryFailed)
    }

    pub fn subscribe(
        listener: MotionPreferenceListener,
    ) -> Result<Box<dyn MotionPreferenceRegistration>, MotionSourceError> {
        let settings = UISettings::new().map_err(|_| MotionSourceError::QueryFailed)?;
        let handler =
            TypedEventHandler::<UISettings, UISettingsAnimationsEnabledChangedEventArgs>::new(
                move |_, _| {
                    listener();
                    Ok(())
                },
            );
        let token = settings
            .AnimationsEnabledChanged(&handler)
            .map_err(|_| MotionSourceError::QueryFailed)?;
        Ok(Box::new(WindowsMotionRegistration {
            settings,
            token: Some(token),
        }))
    }

    struct WindowsMotionRegistration {
        settings: UISettings,
        token: Option<i64>,
    }

    impl MotionPreferenceRegistration for WindowsMotionRegistration {
        fn unregister(&mut self) -> Result<(), MotionSourceError> {
            if let Some(token) = self.token {
                self.settings
                    .RemoveAnimationsEnabledChanged(token)
                    .map_err(|_| MotionSourceError::QueryFailed)?;
                self.token = None;
            }
            Ok(())
        }
    }

    impl Drop for WindowsMotionRegistration {
        fn drop(&mut self) {
            let _ = self.unregister();
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use app_designsystem::motion::{
        MotionPreferenceListener, MotionPreferenceRegistration, MotionSourceError,
    };

    pub fn read_animations_enabled() -> Result<bool, MotionSourceError> {
        Err(MotionSourceError::Unsupported)
    }

    pub fn subscribe(
        _listener: MotionPreferenceListener,
    ) -> Result<Box<dyn MotionPreferenceRegistration>, MotionSourceError> {
        Err(MotionSourceError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[cfg(not(windows))]
    #[test]
    fn non_windows_source_is_explicitly_unavailable() {
        let source = WindowsMotionSource::new();
        assert_eq!(source.read(), Err(MotionSourceError::Unsupported));
        assert!(matches!(
            source.subscribe(Arc::new(|| {})),
            Err(MotionSourceError::Unsupported)
        ));
    }

    /// Runner evidence is limited to API query and registration/removal. Delivering a real preference
    /// change requires a separate, reversible OS-session test; this smoke test does not claim it.
    #[cfg(windows)]
    #[test]
    fn windows_query_and_event_registration_are_available() {
        let source = WindowsMotionSource::new();
        source.read().expect("UISettings.AnimationsEnabled query");
        let mut registration = source
            .subscribe(Arc::new(|| {}))
            .expect("AnimationsEnabledChanged registration");
        registration
            .unregister()
            .expect("RemoveAnimationsEnabledChanged");
        registration
            .unregister()
            .expect("repeated removal is harmless");
    }
}
