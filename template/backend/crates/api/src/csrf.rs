//! CSRF protection by double-submit: a request that changes data must echo the `XSRF-TOKEN`
//! cookie in the `X-XSRF-TOKEN` header. A cross-site page can't read the cookie, so it can't.
//! Angular's HttpClient does this by itself (same names, its defaults).

use axum::{
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};

use crate::ApiError;

const COOKIE: &str = "XSRF-TOKEN";
const HEADER: &str = "x-xsrf-token";

pub async fn guard(jar: CookieJar, request: Request, next: Next) -> Response {
    let cookie = jar.get(COOKIE).map(|c| c.value().to_owned());
    let safe = matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    );
    if !safe {
        let header = request.headers().get(HEADER).and_then(|v| v.to_str().ok());
        if cookie.is_none() || header != cookie.as_deref() {
            return ApiError::new(
                StatusCode::FORBIDDEN,
                "Missing or invalid CSRF token. Reload the page.",
            )
            .into_response();
        }
    }
    let response = next.run(request).await;
    if cookie.is_some() {
        return response;
    }
    // 122 random bits from the OS. Readable by the page on purpose (that's how it's echoed).
    let value = uuid::Uuid::new_v4().simple().to_string();
    let new = Cookie::build((COOKIE, value))
        .path("/")
        .secure(true)
        .same_site(SameSite::Strict);
    (jar.add(new), response).into_response()
}
