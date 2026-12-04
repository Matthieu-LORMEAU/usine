//! SQLx queries, checked against the real schema at compile time.
//! Every function takes any executor: `&PgPool` for one statement, `&mut *tx` to take part in
//! a transaction that `app` opens with `pool.begin()`.

pub mod health;
pub mod notes; // example: notes

use std::time::Duration;

use sqlx::{
    ConnectOptions,
    migrate::Migrator,
    postgres::{PgConnectOptions, PgPoolOptions},
};
pub use sqlx::{Error, PgPool};

pub type Transaction = sqlx::Transaction<'static, sqlx::Postgres>;

/// The migrations in backend/migrations, embedded at compile time.
/// Tests use it with `#[sqlx::test(migrator = "db::MIGRATOR")]`.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// Queries slower than 200 ms are logged as warnings: a missing index or a query in a loop.
pub async fn connect(url: &str) -> Result<PgPool, Error> {
    let options = url
        .parse::<PgConnectOptions>()?
        .log_slow_statements(log::LevelFilter::Warn, Duration::from_millis(200));
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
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
