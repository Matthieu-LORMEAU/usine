//! Use cases: coordinate domain rules and db calls, and own the transactions.

pub mod health;
pub mod notes; // example: notes

pub use db::{MIGRATOR, PgPool, connect, migrate};

/// An unexpected failure (database down, a bug). Logged by api, shown to users as a 500.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct Internal(#[from] Box<dyn std::error::Error + Send + Sync>);

impl From<db::Error> for Internal {
    fn from(e: db::Error) -> Self {
        Self(Box::new(e))
    }
}
