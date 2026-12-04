//! "Sign in with Google" (OpenID Connect, authorization code flow with PKCE).
//! The browser only follows redirects; Google's tokens never reach it and are never stored.
//! We keep only Google's stable user id (`sub`) and verified email.

use std::{env, time::Duration};

use app::auth::{GoogleAccount, SessionToken};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Redirect,
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use domain::users::Email;
use openidconnect::{
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet, EndpointNotSet,
    EndpointSet, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope,
    TokenResponse,
    core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata},
    reqwest,
};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{ApiError, AppState, auth::session_cookie};

const FLOW_COOKIE: &str = "google_flow";
const FLOW_PATH: &str = "/api/auth/google";

type BoxError = Box<dyn std::error::Error + Send + Sync>;
type Client = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

#[derive(Clone)]
pub struct GoogleConfig {
    client_id: ClientId,
    client_secret: ClientSecret,
    redirect: RedirectUrl,
    http: reqwest::Client,
}

impl GoogleConfig {
    /// `None` (Google sign-in off) unless GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET and PUBLIC_URL are set.
    pub fn from_env() -> Result<Option<Self>, BoxError> {
        let (Ok(id), Ok(secret), Ok(public_url)) = (
            env::var("GOOGLE_CLIENT_ID"),
            env::var("GOOGLE_CLIENT_SECRET"),
            env::var("PUBLIC_URL"),
        ) else {
            return Ok(None);
        };
        Self::new(id, secret, &public_url).map(Some)
    }

    pub fn new(
        client_id: String,
        client_secret: String,
        public_url: &str,
    ) -> Result<Self, BoxError> {
        let http = reqwest::ClientBuilder::new()
            .redirect(reqwest::redirect::Policy::none()) // no SSRF via redirects
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(Self {
            client_id: ClientId::new(client_id),
            client_secret: ClientSecret::new(client_secret),
            redirect: RedirectUrl::new(format!("{public_url}{FLOW_PATH}/callback"))?,
            http,
        })
    }

    async fn client(&self) -> Result<Client, BoxError> {
        let issuer = IssuerUrl::new("https://accounts.google.com".into())?;
        let metadata = CoreProviderMetadata::discover_async(issuer, &self.http).await?;
        Ok(CoreClient::from_provider_metadata(
            metadata,
            self.client_id.clone(),
            Some(self.client_secret.clone()),
        )
        .set_redirect_uri(self.redirect.clone()))
    }
}

/// Sends the browser to Google's sign-in page.
#[utoipa::path(get, path = "/auth/google/start", tag = "auth", security(()),
    responses((status = 303, description = "Redirect to Google"),
        (status = 404, description = "Google sign-in is not configured", body = crate::Problem)))]
pub async fn start(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<(CookieJar, Redirect), ApiError> {
    let google = state
        .google
        .as_ref()
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "Google sign-in is not configured."))?;
    let client = google.client().await.map_err(ApiError::internal)?;
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (url, csrf, nonce) = client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("email".into()))
        .set_pkce_challenge(challenge)
        .url();
    // The three values are random base64url, so '.' can't occur in them.
    let flow = format!("{}.{}.{}", csrf.secret(), verifier.secret(), nonce.secret());
    let cookie = Cookie::build((FLOW_COOKIE, flow))
        .path(FLOW_PATH)
        .http_only(true)
        .secure(true)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::minutes(10))
        .build();
    Ok((jar.add(cookie), Redirect::to(url.as_str())))
}

#[derive(Deserialize, IntoParams)]
pub struct Callback {
    code: Option<String>,
    state: Option<String>,
}

/// Google sends the browser back here. Ends on the home page, signed in or with `?login_error`.
#[utoipa::path(get, path = "/auth/google/callback", tag = "auth", security(()), params(Callback),
    responses((status = 303, description = "Redirect to the app")))]
pub async fn callback(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(query): Query<Callback>,
) -> (CookieJar, Redirect) {
    let result = finish(&state, &jar, query).await;
    let jar = jar.remove(Cookie::build(FLOW_COOKIE).path(FLOW_PATH));
    match result {
        Ok(token) => (jar.add(session_cookie(token)), Redirect::to("/")),
        Err(error) => {
            tracing::warn!(%error, "Google sign-in failed");
            (jar, Redirect::to("/?login_error=google"))
        }
    }
}

async fn finish(
    state: &AppState,
    jar: &CookieJar,
    query: Callback,
) -> Result<SessionToken, BoxError> {
    let google = state
        .google
        .as_ref()
        .ok_or("Google sign-in is not configured")?;
    let flow = jar.get(FLOW_COOKIE).ok_or("no sign-in in progress")?;
    let mut parts = flow.value().split('.');
    let (Some(csrf), Some(verifier), Some(nonce)) = (parts.next(), parts.next(), parts.next())
    else {
        return Err("malformed flow cookie".into());
    };
    if query.state.as_deref() != Some(csrf) {
        return Err("state mismatch".into());
    }
    // No code: the person cancelled on Google's page.
    let code = query.code.ok_or("no authorization code")?;
    let client = google.client().await?;
    let tokens = client
        .exchange_code(AuthorizationCode::new(code))?
        .set_pkce_verifier(PkceCodeVerifier::new(verifier.to_owned()))
        .request_async(&google.http)
        .await?;
    let id_token = tokens.id_token().ok_or("Google returned no ID token")?;
    let claims = id_token.claims(&client.id_token_verifier(), &Nonce::new(nonce.to_owned()))?;
    let email = claims.email().ok_or("Google returned no email")?;
    let account = GoogleAccount {
        subject: claims.subject().to_string(),
        email: Email::parse(email.as_str())?,
        email_verified: claims.email_verified() == Some(true),
    };
    Ok(app::auth::google_login(&state.pool, account).await?)
}
