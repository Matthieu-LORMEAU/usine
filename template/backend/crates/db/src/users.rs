use domain::users::{Email, UserId};
use sqlx::PgExecutor;

pub struct User {
    pub id: UserId,
    pub email: String,
    pub email_verified: bool,
}

/// Fails with a unique violation (see `crate::is_unique_violation`) if the email is taken.
pub async fn insert(
    db: impl PgExecutor<'_>,
    email: &Email,
    verified: bool,
) -> Result<UserId, sqlx::Error> {
    let id = sqlx::query_scalar!(
        "INSERT INTO users (email, email_verified_at)
         VALUES ($1, CASE WHEN $2 THEN now() END)
         RETURNING id",
        email.as_str(),
        verified,
    )
    .fetch_one(db)
    .await?;
    Ok(UserId(id))
}

pub async fn find_by_email(
    db: impl PgExecutor<'_>,
    email: &Email,
) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT id, email, email_verified_at IS NOT NULL AS "verified!" FROM users WHERE email = $1"#,
        email.as_str(),
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| User {
        id: UserId(r.id),
        email: r.email,
        email_verified: r.verified,
    }))
}

pub async fn find_by_id(db: impl PgExecutor<'_>, id: UserId) -> Result<Option<User>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT id, email, email_verified_at IS NOT NULL AS "verified!" FROM users WHERE id = $1"#,
        id.0,
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| User {
        id: UserId(r.id),
        email: r.email,
        email_verified: r.verified,
    }))
}

pub async fn mark_verified(db: impl PgExecutor<'_>, id: UserId) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE users SET email_verified_at = now() WHERE id = $1 AND email_verified_at IS NULL",
        id.0,
    )
    .execute(db)
    .await?;
    Ok(())
}
