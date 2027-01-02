use crate::model::Counter;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostError {
    message: String,
}

impl HostError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

/// Native window creation and Win32 messages stay behind this application boundary.
pub trait HostServices {
    fn run_counter(&mut self, initial: Counter) -> Result<Counter, HostError>;
}

pub fn run_with_host(
    host: &mut dyn HostServices,
    initial: Counter,
) -> Result<Counter, HostError> {
    host.run_counter(initial)
}

pub struct UnavailableHost;

impl HostServices for UnavailableHost {
    fn run_counter(&mut self, _initial: Counter) -> Result<Counter, HostError> {
        Err(HostError::new(
            "the Winsafe native-control prototype is available only on Windows",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Intent, reduce};

    struct FakeHost;

    impl HostServices for FakeHost {
        fn run_counter(&mut self, mut initial: Counter) -> Result<Counter, HostError> {
            reduce(&mut initial, Intent::Increment);
            Ok(initial)
        }
    }

    #[test]
    fn entry_point_depends_on_the_host_contract() {
        let final_counter = run_with_host(&mut FakeHost, Counter::default())
            .expect("fake host applies one reducer intent");
        assert_eq!(crate::model::view_text(&final_counter), "Count: 1");
    }
}
