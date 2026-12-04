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

#[cfg(test)]
mod tests {
    use sqlx::postgres::PgConnectOptions;

    use super::*;

    #[sqlx::test(migrations = false)]
    async fn a_new_database_is_connected_and_migrated(_: PgPoolOptions, options: PgConnectOptions) {
        let pool = connect(options.to_url_lossy().as_str()).await.unwrap();
        migrate(&pool).await.unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn a_duplicate_key_is_a_unique_violation(pool: PgPool) {
        sqlx::query("CREATE TABLE t (k int PRIMARY KEY)")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO t VALUES (1)")
            .execute(&pool)
            .await
            .unwrap();
        let error = sqlx::query("INSERT INTO t VALUES (1)")
            .execute(&pool)
            .await
            .unwrap_err();
        assert!(is_unique_violation(&error));
    }

    /// Foreign keys deliberately left without an index, as "table.column".
    const FOREIGN_KEYS_WITHOUT_INDEX: &[&str] = &[];

    /// Postgres doesn't index the referencing side of a foreign key: without an index, deleting a
    /// parent row and finding its children both scan the whole child table.
    #[sqlx::test(migrator = "MIGRATOR")]
    async fn every_foreign_key_has_an_index(pool: PgPool) {
        let missing = sqlx::query_scalar!(
            r#"SELECT format('%s.%s', c.conrelid::regclass, a.attname) AS "foreign_key!"
               FROM pg_constraint c
               JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1]
               WHERE c.contype = 'f'
                 AND NOT EXISTS (
                     SELECT 1 FROM pg_index i
                     WHERE i.indrelid = c.conrelid
                       AND (i.indkey::int2[])[0:cardinality(c.conkey) - 1] @> c.conkey)
               ORDER BY 1"#
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        let missing: Vec<_> = missing
            .into_iter()
            .filter(|fk| !FOREIGN_KEYS_WITHOUT_INDEX.contains(&fk.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "foreign keys without an index (add one, or list them in FOREIGN_KEYS_WITHOUT_INDEX): {missing:?}"
        );
    }
}
