//! SQLx queries, checked against the real schema at compile time.
//! Every function takes any executor: `&PgPool` for one statement, `&mut *tx` to take part in
//! a transaction that `app` opens with `pool.begin()`.

pub mod health;
pub mod notes; // example: notes

use std::time::Duration;

pub use sqlx::{Error, PgPool};
use sqlx::{migrate::Migrator, postgres::PgPoolOptions};

pub type Transaction = sqlx::Transaction<'static, sqlx::Postgres>;

/// The migrations in backend/migrations, embedded at compile time.
/// Tests use it with `#[sqlx::test(migrator = "db::MIGRATOR")]`.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

pub async fn connect(url: &str) -> Result<PgPool, Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(url)
        .await
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    MIGRATOR.run(pool).await
}

pub fn is_unique_violation(error: &Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|e| e.is_unique_violation())
}
