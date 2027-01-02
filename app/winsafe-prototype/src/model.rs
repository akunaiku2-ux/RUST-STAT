#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counter {
    value: i64,
}

impl Counter {
    pub(crate) const fn value(&self) -> i64 {
        self.value
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intent {
    Increment,
    Decrement,
    Reset,
}

pub fn reduce(counter: &mut Counter, intent: Intent) {
    match intent {
        Intent::Increment => counter.value = counter.value.saturating_add(1),
        Intent::Decrement => counter.value = counter.value.saturating_sub(1),
        Intent::Reset => counter.value = 0,
    }
}

pub fn view_text(counter: &Counter) -> String {
    format!("Count: {}", counter.value)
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
        assert_eq!(view_text(&counter), format!("Count: {}", i64::MAX - 1));

        reduce(&mut counter, Intent::Reset);
        assert_eq!(counter, Counter::default());

        reduce(&mut counter, Intent::Decrement);
        assert_eq!(counter.value, -1);

        counter.value = i64::MIN;
        reduce(&mut counter, Intent::Decrement);
        assert_eq!(counter.value, i64::MIN);
    }
}
