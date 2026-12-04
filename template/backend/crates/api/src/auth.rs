use app::auth::SessionToken;
use axum::{
    Json,
    extract::{FromRequestParts, State},
    http::{StatusCode, request::Parts},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use domain::{
    auth::Password,
    users::{Email, UserId},
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{ApiError, AppState, Problem, error::ApiJson};

pub const SESSION_COOKIE: &str = "session";
const SESSION_DAYS: i64 = 30;

/// The signed-in user. Add it as the first argument of every handler that isn't public:
/// requests without a valid session get 401 before the handler runs.
#[derive(Debug, Clone, Copy)]
pub struct AuthUser(pub UserId);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar.get(SESSION_COOKIE).ok_or_else(ApiError::unauthorized)?;
        let user =
            app::auth::session_user(&state.pool, &SessionToken::new(token.value().to_owned()))
                .await?;
        user.map(AuthUser).ok_or_else(ApiError::unauthorized)
    }
}

pub fn session_cookie(token: SessionToken) -> Cookie<'static> {
    Cookie::build((SESSION_COOKIE, token.as_str().to_owned()))
        .path("/api")
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::days(SESSION_DAYS))
        .build()
}

fn removed_session_cookie() -> Cookie<'static> {
    Cookie::build(SESSION_COOKIE).path("/api").build()
}

#[derive(Deserialize, ToSchema)]
pub struct Credentials {
    email: String,
    password: String,
}

#[derive(Serialize, ToSchema)]
pub struct Me {
    id: Uuid,
    email: String,
}

/// Creates a password account and signs it in.
#[utoipa::path(post, path = "/auth/register", tag = "auth", security(()), request_body = Credentials,
    responses((status = 201, description = "Registered and signed in"),
        (status = 409, description = "Email taken", body = Problem),
        (status = 422, description = "Invalid email or password", body = Problem)))]
pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    ApiJson(body): ApiJson<Credentials>,
) -> Result<(StatusCode, CookieJar), ApiError> {
    let unprocessable =
        |e: &dyn std::error::Error| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, e.to_string());
    let email = Email::parse(&body.email).map_err(|e| unprocessable(&e))?;
    let password = Password::parse(body.password).map_err(|e| unprocessable(&e))?;
    let token = app::auth::register(&state.pool, &email, &password).await?;
    Ok((StatusCode::CREATED, jar.add(session_cookie(token))))
}

#[utoipa::path(post, path = "/auth/login", tag = "auth", security(()), request_body = Credentials,
    responses((status = 204, description = "Signed in"),
        (status = 401, description = "Wrong email or password", body = Problem)))]
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    ApiJson(body): ApiJson<Credentials>,
) -> Result<(StatusCode, CookieJar), ApiError> {
    // Malformed input gets the same answer as a wrong password: nothing to learn from it.
    let (Ok(email), Ok(password)) = (Email::parse(&body.email), Password::parse(body.password))
    else {
        return Err(app::auth::AuthError::WrongCredentials.into());
    };
    let token = app::auth::login(&state.pool, &email, &password).await?;
    Ok((StatusCode::NO_CONTENT, jar.add(session_cookie(token))))
}

#[utoipa::path(post, path = "/auth/logout", tag = "auth",
    responses((status = 204, description = "Signed out"), (status = 401, body = Problem)))]
pub async fn logout(
    _user: AuthUser,
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(StatusCode, CookieJar), ApiError> {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        app::auth::logout(&state.pool, &SessionToken::new(cookie.value().to_owned())).await?;
    }
    Ok((StatusCode::NO_CONTENT, jar.remove(removed_session_cookie())))
}

#[utoipa::path(get, path = "/auth/me", tag = "auth",
    responses((status = 200, body = Me), (status = 401, body = Problem)))]
pub async fn me(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Me>, ApiError> {
    let me = app::auth::me(&state.pool, user)
        .await?
        .ok_or_else(ApiError::unauthorized)?;
    Ok(Json(Me {
        id: me.id.0,
        email: me.email,
    }))
}
