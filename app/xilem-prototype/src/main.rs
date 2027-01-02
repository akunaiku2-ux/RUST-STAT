use xilem::view::{flex_col, label, text_button};
use xilem::winit::error::EventLoopError;
use xilem::{EventLoop, WidgetView, WindowOptions, Xilem};

#[derive(Debug, Default, PartialEq, Eq)]
struct Counter {
    value: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Intent {
    Increment,
    Decrement,
    Reset,
}

fn reduce(counter: &mut Counter, intent: Intent) {
    match intent {
        Intent::Increment => counter.value = counter.value.saturating_add(1),
        Intent::Decrement => counter.value = counter.value.saturating_sub(1),
        Intent::Reset => counter.value = 0,
    }
}

fn app_logic(counter: &mut Counter) -> impl WidgetView<Counter> + use<> {
    flex_col((
        label(format!("Count: {}", counter.value)),
        text_button("Increment", |counter: &mut Counter| {
            reduce(counter, Intent::Increment);
        }),
        text_button("Decrement", |counter: &mut Counter| {
            reduce(counter, Intent::Decrement);
        }),
        text_button("Reset", |counter: &mut Counter| {
            reduce(counter, Intent::Reset);
        }),
    ))
}

fn main() -> Result<(), EventLoopError> {
    let app = Xilem::new_simple(
        Counter::default(),
        app_logic,
        WindowOptions::new("Nalar — Xilem prototype"),
    );
    app.run_in(EventLoop::with_user_event())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reducer_is_deterministic_and_saturating() {
        let mut counter = Counter { value: i64::MAX };
        reduce(&mut counter, Intent::Increment);
        assert_eq!(counter.value, i64::MAX);

        reduce(&mut counter, Intent::Decrement);
        assert_eq!(counter.value, i64::MAX - 1);

        reduce(&mut counter, Intent::Reset);
        assert_eq!(counter, Counter::default());

        reduce(&mut counter, Intent::Decrement);
        assert_eq!(counter.value, -1);

        counter.value = i64::MIN;
        reduce(&mut counter, Intent::Decrement);
        assert_eq!(counter.value, i64::MIN);
    }
}
