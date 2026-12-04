use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use domain::{
    auth::{Password, Provider},
    users::{Email, UserId},
};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::{Internal, PgPool};

const SESSION_DAYS: i32 = 30;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("this email is already registered")]
    EmailTaken,
    #[error("wrong email or password")]
    WrongCredentials,
    #[error("the Google account has no verified email")]
    UnverifiedGoogleEmail,
    #[error(transparent)]
    Internal(#[from] Internal),
}

impl From<db::Error> for AuthError {
    fn from(e: db::Error) -> Self {
        Self::Internal(e.into())
    }
}

/// The secret a browser holds in its session cookie. Only its hash is stored.
pub struct SessionToken(String);

impl SessionToken {
    pub fn new(cookie_value: String) -> Self {
        Self(cookie_value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn generate() -> Self {
        let bytes: [u8; 32] = rand::random();
        Self(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    fn hash(&self) -> Vec<u8> {
        Sha256::digest(self.0.as_bytes()).to_vec()
    }
}

/// What Google tells us about the person after a successful sign-in.
#[derive(Debug)]
pub struct GoogleAccount {
    pub subject: String,
    pub email: Email,
    pub email_verified: bool,
}

#[derive(Debug)]
pub struct Me {
    pub id: UserId,
    pub email: String,
}

pub async fn register(
    pool: &PgPool,
    email: &Email,
    password: &Password,
) -> Result<SessionToken, AuthError> {
    let hash = hash_password(password).await?;
    let mut tx = pool.begin().await?;
    let user = db::users::insert(&mut *tx, email, false)
        .await
        .map_err(|e| {
            if db::is_unique_violation(&e) {
                AuthError::EmailTaken
            } else {
                e.into()
            }
        })?;
    db::auth::insert_identity(
        &mut *tx,
        user,
        Provider::Password,
        &user.0.to_string(),
        Some(&hash),
    )
    .await?;
    let token = start_session(&mut tx, user).await?;
    tx.commit().await?;
    Ok(token)
}

pub async fn login(
    pool: &PgPool,
    email: &Email,
    password: &Password,
) -> Result<SessionToken, AuthError> {
    let found = db::auth::find_password_hash(pool, email).await?;
    // Verify even for unknown emails, so response time doesn't reveal which emails exist.
    let (user, hash) = match found {
        Some((user, hash)) => (Some(user), hash),
        None => (None, DUMMY_HASH.clone()),
    };
    match (user, verify_password(password, hash).await?) {
        (Some(user), true) => {
            let mut tx = pool.begin().await?;
            let token = start_session(&mut tx, user).await?;
            tx.commit().await?;
            Ok(token)
        }
        _ => Err(AuthError::WrongCredentials),
    }
}

/// Signs in with a Google account, creating or linking the user by verified email.
pub async fn google_login(
    pool: &PgPool,
    account: GoogleAccount,
) -> Result<SessionToken, AuthError> {
    if !account.email_verified {
        return Err(AuthError::UnverifiedGoogleEmail);
    }
    let mut tx = pool.begin().await?;
    let user =
        match db::auth::find_identity_user(&mut *tx, Provider::Google, &account.subject).await? {
            Some(user) => user,
            None => {
                let user = match db::users::find_by_email(&mut *tx, &account.email).await? {
                    Some(existing) => {
                        if !existing.email_verified {
                            // Whoever registered this email never proved they own it; Google just
                            // proved the opposite. Cut them off, or they could share the account.
                            db::auth::delete_password_identity(&mut *tx, existing.id).await?;
                            db::auth::delete_user_sessions(&mut *tx, existing.id).await?;
                            db::users::mark_verified(&mut *tx, existing.id).await?;
                        }
                        existing.id
                    }
                    None => db::users::insert(&mut *tx, &account.email, true).await?,
                };
                db::auth::insert_identity(&mut *tx, user, Provider::Google, &account.subject, None)
                    .await?;
                user
            }
        };
    let token = start_session(&mut tx, user).await?;
    tx.commit().await?;
    Ok(token)
}

pub async fn session_user(pool: &PgPool, token: &SessionToken) -> Result<Option<UserId>, Internal> {
    Ok(db::auth::find_session_user(pool, &token.hash()).await?)
}

pub async fn me(pool: &PgPool, user: UserId) -> Result<Option<Me>, Internal> {
    let found = db::users::find_by_id(pool, user).await?;
    Ok(found.map(|u| Me {
        id: u.id,
        email: u.email,
    }))
}

pub async fn logout(pool: &PgPool, token: &SessionToken) -> Result<(), Internal> {
    Ok(db::auth::delete_session(pool, &token.hash()).await?)
}

pub async fn delete_expired_sessions(pool: &PgPool) -> Result<u64, Internal> {
    Ok(db::auth::delete_expired_sessions(pool).await?)
}

async fn start_session(tx: &mut db::Transaction, user: UserId) -> Result<SessionToken, AuthError> {
    let token = SessionToken::generate();
    db::auth::insert_session(&mut **tx, &token.hash(), user, SESSION_DAYS).await?;
    Ok(token)
}

static DUMMY_HASH: LazyLock<String> = LazyLock::new(|| {
    Argon2::default()
        .hash_password(b"dummy password for timing")
        .map(|h| h.to_string())
        .unwrap_or_default()
});

async fn hash_password(password: &Password) -> Result<String, AuthError> {
    let password = password.expose().to_owned();
    let hashed = tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|h| h.to_string())
    })
    .await
    .map_err(|e| Internal(Box::new(e)))?;
    hashed.map_err(|e| AuthError::Internal(Internal(e.to_string().into())))
}

async fn verify_password(password: &Password, hash: String) -> Result<bool, AuthError> {
    let password = password.expose().to_owned();
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).is_ok_and(|h| {
            Argon2::default()
                .verify_password(password.as_bytes(), &h)
                .is_ok()
        })
    })
    .await
    .map_err(|e| AuthError::Internal(Internal(Box::new(e))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn email(raw: &str) -> Email {
        Email::parse(raw).unwrap()
    }

    fn password() -> Password {
        Password::parse("correct horse battery".into()).unwrap()
    }

    fn google(subject: &str, raw_email: &str) -> GoogleAccount {
        GoogleAccount {
            subject: subject.into(),
            email: email(raw_email),
            email_verified: true,
        }
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn registered_user_can_log_in(pool: PgPool) {
        register(&pool, &email("ada@example.com"), &password())
            .await
            .unwrap();
        let token = login(&pool, &email("ada@example.com"), &password())
            .await
            .unwrap();
        assert!(session_user(&pool, &token).await.unwrap().is_some());
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn taken_email_is_rejected(pool: PgPool) {
        register(&pool, &email("ada@example.com"), &password())
            .await
            .unwrap();
        let again = register(&pool, &email("ada@example.com"), &password()).await;
        assert!(matches!(again, Err(AuthError::EmailTaken)));
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn wrong_password_is_rejected(pool: PgPool) {
        register(&pool, &email("ada@example.com"), &password())
            .await
            .unwrap();
        let other = Password::parse("another long password".into()).unwrap();
        let result = login(&pool, &email("ada@example.com"), &other).await;
        assert!(matches!(result, Err(AuthError::WrongCredentials)));
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn unknown_email_is_rejected_like_a_wrong_password(pool: PgPool) {
        let result = login(&pool, &email("nobody@example.com"), &password()).await;
        assert!(matches!(result, Err(AuthError::WrongCredentials)));
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn logout_ends_the_session(pool: PgPool) {
        let token = register(&pool, &email("ada@example.com"), &password())
            .await
            .unwrap();
        logout(&pool, &token).await.unwrap();
        assert!(session_user(&pool, &token).await.unwrap().is_none());
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn first_google_login_creates_a_verified_user(pool: PgPool) {
        let token = google_login(&pool, google("g-1", "ada@example.com"))
            .await
            .unwrap();
        let user = session_user(&pool, &token).await.unwrap().unwrap();
        let found = db::users::find_by_id(&pool, user).await.unwrap().unwrap();
        assert!(found.email_verified);
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn later_google_logins_reuse_the_same_user(pool: PgPool) {
        let first = google_login(&pool, google("g-1", "ada@example.com"))
            .await
            .unwrap();
        let second = google_login(&pool, google("g-1", "ada@example.com"))
            .await
            .unwrap();
        assert_eq!(
            session_user(&pool, &first).await.unwrap(),
            session_user(&pool, &second).await.unwrap()
        );
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn google_login_takes_over_an_unverified_password_account(pool: PgPool) {
        let squatter = register(&pool, &email("ada@example.com"), &password())
            .await
            .unwrap();
        google_login(&pool, google("g-1", "ada@example.com"))
            .await
            .unwrap();
        assert!(session_user(&pool, &squatter).await.unwrap().is_none());
        let result = login(&pool, &email("ada@example.com"), &password()).await;
        assert!(matches!(result, Err(AuthError::WrongCredentials)));
    }

    #[sqlx::test(migrator = "db::MIGRATOR")]
    async fn unverified_google_email_is_rejected(pool: PgPool) {
        let account = GoogleAccount {
            email_verified: false,
            ..google("g-1", "ada@example.com")
        };
        let result = google_login(&pool, account).await;
        assert!(matches!(result, Err(AuthError::UnverifiedGoogleEmail)));
    }
}
