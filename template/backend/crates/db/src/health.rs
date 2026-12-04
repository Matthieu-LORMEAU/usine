use sqlx::PgExecutor;

pub async fn ping(db: impl PgExecutor<'_>) -> Result<(), sqlx::Error> {
    sqlx::query!("SELECT 1 AS one")
        .fetch_one(db)
        .await
        .map(|_| ())
}
