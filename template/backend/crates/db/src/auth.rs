use domain::{
    auth::Provider,
    users::{Email, UserId},
};
use sqlx::PgExecutor;

pub async fn insert_identity(
    db: impl PgExecutor<'_>,
    user: UserId,
    provider: Provider,
    subject: &str,
    password_hash: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO identities (provider, subject, user_id, password_hash) VALUES ($1, $2, $3, $4)",
        provider.as_str(),
        subject,
        user.0,
        password_hash,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_identity_user(
    db: impl PgExecutor<'_>,
    provider: Provider,
    subject: &str,
) -> Result<Option<UserId>, sqlx::Error> {
    let id = sqlx::query_scalar!(
        "SELECT user_id FROM identities WHERE provider = $1 AND subject = $2",
        provider.as_str(),
        subject,
    )
    .fetch_optional(db)
    .await?;
    Ok(id.map(UserId))
}

/// The user and password hash for a password sign-in, if that email has one.
pub async fn find_password_hash(
    db: impl PgExecutor<'_>,
    email: &Email,
) -> Result<Option<(UserId, String)>, sqlx::Error> {
    let row = sqlx::query!(
        r#"SELECT u.id, i.password_hash AS "password_hash!"
           FROM users u JOIN identities i ON i.user_id = u.id AND i.provider = 'password'
           WHERE u.email = $1"#,
        email.as_str(),
    )
    .fetch_optional(db)
    .await?;
    Ok(row.map(|r| (UserId(r.id), r.password_hash)))
}

pub async fn delete_password_identity(
    db: impl PgExecutor<'_>,
    user: UserId,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM identities WHERE user_id = $1 AND provider = 'password'",
        user.0,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn insert_session(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
    user: UserId,
    lifetime_days: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "INSERT INTO sessions (token_hash, user_id, expires_at)
         VALUES ($1, $2, now() + make_interval(days => $3))",
        token_hash,
        user.0,
        lifetime_days,
    )
    .execute(db)
    .await?;
    Ok(())
}

pub async fn find_session_user(
    db: impl PgExecutor<'_>,
    token_hash: &[u8],
) -> Result<Option<UserId>, sqlx::Error> {
    let id = sqlx::query_scalar!(
        "SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now()",
        token_hash,
    )
    .fetch_optional(db)
    .await?;
    Ok(id.map(UserId))
}

pub async fn delete_session(db: impl PgExecutor<'_>, token_hash: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM sessions WHERE token_hash = $1", token_hash)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_user_sessions(
    db: impl PgExecutor<'_>,
    user: UserId,
) -> Result<(), sqlx::Error> {
    sqlx::query!("DELETE FROM sessions WHERE user_id = $1", user.0)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn delete_expired_sessions(db: impl PgExecutor<'_>) -> Result<u64, sqlx::Error> {
    let done = sqlx::query!("DELETE FROM sessions WHERE expires_at <= now()")
        .execute(db)
        .await?;
    Ok(done.rows_affected())
}
