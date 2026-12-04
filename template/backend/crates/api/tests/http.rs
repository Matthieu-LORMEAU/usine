//! HTTP contract tests for what every route shares: health, request ids, error shape.

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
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
async fn health_is_a_500_problem_when_the_database_is_unreachable(pool: PgPool) {
    pool.close().await;
    let response = app(pool)
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn every_request_gets_a_request_id(pool: PgPool) {
    let response = app(pool)
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(response.headers().contains_key("x-request-id"));
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn unknown_address_is_a_404_problem(pool: PgPool) {
    let response = app(pool)
        .oneshot(Request::get("/api/nothing").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn wrong_method_is_a_405_problem(pool: PgPool) {
    let response = app(pool)
        .oneshot(Request::delete("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
}
