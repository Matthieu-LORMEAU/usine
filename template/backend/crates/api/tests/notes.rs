//! HTTP contract of the notes example: status codes, bodies, Problem Details.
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

fn app(pool: PgPool) -> Router {
    api::router(AppState { pool })
}

fn request(method: Method, uri: &str, body: Option<Value>) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
        .unwrap()
}

async fn json_body(response: Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

async fn create(pool: &PgPool, title: &str) -> Response {
    app(pool.clone())
        .oneshot(request(
            Method::POST,
            "/api/notes",
            Some(json!({ "title": title })),
        ))
        .await
        .unwrap()
}

fn assert_problem(response: &Response, status: StatusCode) {
    assert_eq!(response.status(), status);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn created_note_is_returned_with_its_id(pool: PgPool) {
    let response = create(&pool, " Groceries ").await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let note = json_body(response).await;
    assert_eq!(note["title"], "Groceries");
    assert!(note["id"].is_string());
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn created_note_can_be_fetched_by_id(pool: PgPool) {
    let note = json_body(create(&pool, "Groceries").await).await;
    let uri = format!("/api/notes/{}", note["id"].as_str().unwrap());
    let response = app(pool)
        .oneshot(request(Method::GET, &uri, None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await["title"], "Groceries");
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn blank_title_is_a_422_problem(pool: PgPool) {
    let response = create(&pool, "   ").await;
    assert_problem(&response, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(json_body(response).await["detail"].is_string());
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn taken_title_is_a_409_problem(pool: PgPool) {
    create(&pool, "Groceries").await;
    let response = create(&pool, "Groceries").await;
    assert_problem(&response, StatusCode::CONFLICT);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn unknown_note_is_a_404_problem(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(
            Method::GET,
            "/api/notes/00000000-0000-0000-0000-000000000000",
            None,
        ))
        .await
        .unwrap();
    assert_problem(&response, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn malformed_id_is_a_400_problem(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(Method::GET, "/api/notes/not-a-uuid", None))
        .await
        .unwrap();
    assert_problem(&response, StatusCode::BAD_REQUEST);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn malformed_json_is_a_problem_too(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(
            Method::POST,
            "/api/notes",
            Some(json!({ "title": 1 })),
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
async fn list_honors_the_limit(pool: PgPool) {
    for title in ["first", "second", "third"] {
        create(&pool, title).await;
    }
    let response = app(pool)
        .oneshot(request(Method::GET, "/api/notes?limit=2", None))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(json_body(response).await.as_array().unwrap().len(), 2);
}

#[sqlx::test(migrator = "app::MIGRATOR")]
async fn malformed_query_is_a_400_problem(pool: PgPool) {
    let response = app(pool)
        .oneshot(request(Method::GET, "/api/notes?limit=lots", None))
        .await
        .unwrap();
    assert_problem(&response, StatusCode::BAD_REQUEST);
}
