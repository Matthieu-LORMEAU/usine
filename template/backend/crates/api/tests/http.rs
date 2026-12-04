//! HTTP contract tests: status codes, cookies, Problem Details, and the security rules that
//! hold for every route.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers should panic on unexpected input"
)]

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const CSRF: &str = "test-csrf-token";

fn app(pool: PgPool) -> Router {
    api::router(AppState { pool, google: None })
}

/// A request as the Angular app sends it: with the CSRF cookie and the matching header.
fn request(method: Method, uri: &str, body: Option<Value>, session: Option<&str>) -> Request<Body> {
    let mut cookies = format!("XSRF-TOKEN={CSRF}");
    if let Some(session) = session {
        cookies.push_str(&format!("; session={session}"));
    }
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, cookies)
        .header("x-xsrf-token", CSRF)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
        .unwrap()
}

fn session_from(response: &Response) -> Option<String> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find_map(|c| c.strip_prefix("session="))
        .map(|c| c.split(';').next().unwrap_or_default().to_owned())
        .filter(|v| !v.is_empty())
}

async fn json_body(response: Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

async fn register(pool: &PgPool) -> String {
    let body = json!({ "email": "ada@example.com", "password": "correct horse battery" });
    let response = app(pool.clone())
        .oneshot(request(
            Method::POST,
            "/api/auth/register",
            Some(body),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    session_from(&response).unwrap()
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn every_non_public_route_rejects_anonymous_requests(pool: PgPool) {
    let spec = serde_json::to_value(api::openapi()).unwrap();
    let mut checked = 0;
    for (path, operations) in spec["paths"].as_object().unwrap() {
        for (method, operation) in operations.as_object().unwrap() {
            if operation["security"] == json!([{}]) {
                continue; // declared public with `security(())`
            }
            let uri = path_with_dummy_params(path);
            let method = Method::from_bytes(method.to_uppercase().as_bytes()).unwrap();
            let response = app(pool.clone())
                .oneshot(request(method.clone(), &uri, Some(json!({})), None))
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{method} {path} must require a session"
            );
            checked += 1;
        }
    }
    assert!(checked > 0, "no protected routes found");
}

fn path_with_dummy_params(path: &str) -> String {
    path.split('/')
        .map(|part| {
            if part.starts_with('{') {
                "00000000-0000-0000-0000-000000000000"
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn health_is_ok_when_the_database_is_reachable(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(Method::GET, "/api/health", None, None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn registering_signs_the_user_in(pool: PgPool) {
    let session = register(&pool).await;
    let response = app(pool)
        .oneshot(request(Method::GET, "/api/auth/me", None, Some(&session)))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["email"], "ada@example.com");
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn session_cookie_is_http_only_secure_and_same_site(pool: PgPool) {
    let body = json!({ "email": "ada@example.com", "password": "correct horse battery" });
    let response = app(pool)
        .oneshot(request(
            Method::POST,
            "/api/auth/register",
            Some(body),
            None,
        ))
        .await
        .unwrap();
    let cookie = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|c| c.starts_with("session="))
        .unwrap()
        .to_owned();
    for attribute in ["HttpOnly", "Secure", "SameSite=Lax"] {
        assert!(cookie.contains(attribute), "{cookie} lacks {attribute}");
    }
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn taken_email_is_a_409_problem(pool: PgPool) {
    register(&pool).await;
    let body = json!({ "email": "ada@example.com", "password": "correct horse battery" });
    let response = app(pool)
        .oneshot(request(
            Method::POST,
            "/api/auth/register",
            Some(body),
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    let problem = json_body(response).await;
    assert_eq!(problem["status"], 409);
    assert!(problem["detail"].is_string());
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn malformed_json_is_a_problem_too(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(
            Method::POST,
            "/api/auth/login",
            Some(json!({ "email": 1 })),
            None,
        ))
        .await
        .unwrap();
    assert!(response.status().is_client_error());
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn change_without_csrf_header_is_forbidden(pool: PgPool) {
    let response = app(pool)
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/auth/login")
                .header(header::COOKIE, format!("XSRF-TOKEN={CSRF}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({ "email": "a@b.co", "password": "x" }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn logout_ends_the_session(pool: PgPool) {
    let session = register(&pool).await;
    let response = app(pool.clone())
        .oneshot(request(
            Method::POST,
            "/api/auth/logout",
            None,
            Some(&session),
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let after = app(pool)
        .oneshot(request(Method::GET, "/api/auth/me", None, Some(&session)))
        .await
        .unwrap();
    assert_eq!(after.status(), StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn google_sign_in_is_404_when_not_configured(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(Method::GET, "/api/auth/google/start", None, None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

fn app_with_google(pool: PgPool) -> Router {
    let google =
        api::google::GoogleConfig::new("id".into(), "secret".into(), "https://example.com")
            .unwrap();
    api::router(AppState {
        pool,
        google: Some(google),
    })
}

fn redirect_target(response: &Response) -> &str {
    response.headers()[header::LOCATION].to_str().unwrap()
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn google_callback_without_a_started_sign_in_fails_safely(pool: PgPool) {
    let response = app_with_google(pool)
        .oneshot(request(
            Method::GET,
            "/api/auth/google/callback?code=c&state=s",
            None,
            None,
        ))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(redirect_target(&response), "/?login_error=google");
    assert!(session_from(&response).is_none());
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn google_callback_with_a_forged_state_fails_safely(pool: PgPool) {
    let mut forged = request(
        Method::GET,
        "/api/auth/google/callback?code=c&state=attacker",
        None,
        None,
    );
    forged.headers_mut().insert(
        header::COOKIE,
        "google_flow=expected.verifier.nonce".parse().unwrap(),
    );
    let response = app_with_google(pool).oneshot(forged).await.unwrap();
    assert_eq!(redirect_target(&response), "/?login_error=google");
    assert!(session_from(&response).is_none());
}
