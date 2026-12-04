use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoteId(pub Uuid);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: NoteId,
    pub title: NoteTitle,
}

/// A note's title: trimmed, 1 to 200 characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteTitle(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum InvalidTitle {
    #[error("the title must not be empty")]
    Empty,
    #[error("the title must be at most {} characters", NoteTitle::MAX)]
    TooLong,
}

impl NoteTitle {
    pub const MAX: usize = 200;

    pub fn parse(raw: &str) -> Result<Self, InvalidTitle> {
        let title = raw.trim();
        match title.chars().count() {
            0 => Err(InvalidTitle::Empty),
            n if n > Self::MAX => Err(InvalidTitle::TooLong),
            _ => Ok(Self(title.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn title_is_trimmed() {
        assert_eq!(
            NoteTitle::parse("  Groceries ").unwrap().as_str(),
            "Groceries"
        );
    }

    #[test]
    fn blank_title_is_rejected() {
        assert_eq!(NoteTitle::parse(" \t "), Err(InvalidTitle::Empty));
    }

    #[test]
    fn title_longer_than_maximum_is_rejected() {
        assert_eq!(
            NoteTitle::parse(&"é".repeat(NoteTitle::MAX + 1)),
            Err(InvalidTitle::TooLong)
        );
    }

    #[test]
    fn title_length_counts_characters_not_bytes() {
        assert!(NoteTitle::parse(&"é".repeat(NoteTitle::MAX)).is_ok());
    }

    proptest! {
        #[test]
        fn parsing_a_parsed_title_gives_the_same_title(raw in ".{1,250}") {
            if let Ok(title) = NoteTitle::parse(&raw) {
                prop_assert_eq!(NoteTitle::parse(title.as_str()), Ok(title));
            }
        }
    }
}
