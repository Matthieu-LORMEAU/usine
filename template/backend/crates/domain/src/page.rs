/// How many items a list returns: what the request asks for, 20 by default, 1 to 100.
/// Every list endpoint takes one, so no query can return a whole table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limit(u16);

impl Limit {
    pub const DEFAULT: u16 = 20;
    pub const MAX: u16 = 100;

    pub fn new(requested: Option<u16>) -> Self {
        Self(requested.unwrap_or(Self::DEFAULT).clamp(1, Self::MAX))
    }

    pub fn get(self) -> u16 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn missing_limit_gives_the_default() {
        assert_eq!(Limit::new(None).get(), Limit::DEFAULT);
    }

    proptest! {
        #[test]
        fn limit_is_always_between_1_and_the_maximum(requested: Option<u16>) {
            let limit = Limit::new(requested).get();
            prop_assert!((1..=Limit::MAX).contains(&limit));
        }
    }
}
