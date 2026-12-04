use std::fmt;

use thiserror::Error;

/// How a user proves who they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Password,
    Google,
}

impl Provider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Google => "google",
        }
    }
}

/// A password that meets the length policy. Its `Debug` output never shows the value.
pub struct Password(String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum InvalidPassword {
    #[error("password must be at least {} characters", Password::MIN)]
    TooShort,
    #[error("password must be at most {} characters", Password::MAX)]
    TooLong,
}

impl Password {
    pub const MIN: usize = 12;
    pub const MAX: usize = 128;

    pub fn parse(raw: String) -> Result<Self, InvalidPassword> {
        match raw.chars().count() {
            n if n < Self::MIN => Err(InvalidPassword::TooShort),
            n if n > Self::MAX => Err(InvalidPassword::TooLong),
            _ => Ok(Self(raw)),
        }
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_shorter_than_minimum_is_rejected() {
        assert_eq!(
            Password::parse("a".repeat(Password::MIN - 1)).err(),
            Some(InvalidPassword::TooShort)
        );
    }

    #[test]
    fn password_longer_than_maximum_is_rejected() {
        assert_eq!(
            Password::parse("a".repeat(Password::MAX + 1)).err(),
            Some(InvalidPassword::TooLong)
        );
    }

    #[test]
    fn password_length_counts_characters_not_bytes() {
        assert!(Password::parse("é".repeat(Password::MIN)).is_ok());
    }

    #[test]
    fn password_is_hidden_in_debug_output() {
        let password = Password::parse("correct horse battery".into()).unwrap();
        assert_eq!(format!("{password:?}"), "Password(***)");
    }
}
