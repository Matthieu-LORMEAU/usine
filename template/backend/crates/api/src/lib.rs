//! HTTP layer: routes, OpenAPI. Handlers are thin: parse → app → respond.

mod error;
mod health;
mod notes; // example: notes

use std::{any::Any, time::Duration};

use axum::{
    BoxError, Router,
    error_handling::HandleErrorLayer,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tower::{ServiceBuilder, timeout::TimeoutLayer};
use tower_http::{
    catch_panic::CatchPanicLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::Level;
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};

pub use error::{ApiError, ApiJson, ApiPath, ApiQuery, Problem};

#[derive(Clone)]
pub struct AppState {
    pub pool: app::PgPool,
}

#[derive(OpenApi)]
struct ApiDoc;

fn routes() -> OpenApiRouter<AppState> {
    let api = OpenApiRouter::new()
        .routes(routes!(notes::create_note, notes::list_notes)) // example: notes
        .routes(routes!(notes::get_note)) // example: notes
        .routes(routes!(health::health));
    OpenApiRouter::with_openapi(ApiDoc::openapi()).nest("/api", api)
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    routes().split_for_parts().1
}

pub fn router(state: AppState) -> Router {
    let (router, _) = routes().split_for_parts();
    router
        .fallback(async || ApiError::new(StatusCode::NOT_FOUND, "Nothing exists at this address."))
        .method_not_allowed_fallback(async || {
            ApiError::new(StatusCode::METHOD_NOT_ALLOWED, "This address doesn't accept this method.")
        })
        .layer(CatchPanicLayer::custom(panic_to_problem))
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(async |_: BoxError| {
                    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "The server took too long. Please try again.")
                }))
                .layer(TimeoutLayer::new(Duration::from_secs(30))),
        )
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(
            // Logs method, path (never the query: it can hold personal data) and request id.
            TraceLayer::new_for_http()
                .make_span_with(|req: &axum::extract::Request| {
                    let id = req
                        .headers()
                        .get("x-request-id")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("-");
                    tracing::info_span!("request", method = %req.method(), path = %req.uri().path(), request_id = %id)
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .with_state(state)
}

/// A panicking handler answers a logged 500 Problem instead of dropping the connection.
fn panic_to_problem(panic: Box<dyn Any + Send>) -> Response {
    let message = panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("non-string payload");
    ApiError::internal(format_args!("panic: {message}")).into_response()
}

#[cfg(test)]
mod tests {
    use axum::{body::to_bytes, http::StatusCode};

    use super::*;

    #[tokio::test]
    async fn a_panic_becomes_a_500_problem_without_its_message() {
        let response = panic_to_problem(Box::new("index out of bounds"));
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body = String::from_utf8_lossy(&body);
        assert!(body.contains("Something went wrong"));
        assert!(!body.contains("index out of bounds"));
    }
}
