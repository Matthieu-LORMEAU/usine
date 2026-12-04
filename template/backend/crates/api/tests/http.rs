//! HTTP contract tests for what every route shares: health, request ids.

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use sqlx::PgPool;
use tower::ServiceExt;

fn app(pool: PgPool) -> Router {
    api::router(AppState { pool })
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn health_is_ok_when_the_database_is_reachable(pool: PgPool) {
    let response = app(pool)
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn every_request_gets_a_request_id(pool: PgPool) {
    let response = app(pool)
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(response.headers().contains_key("x-request-id"));
}
