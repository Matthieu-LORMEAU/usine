//! HTTP layer: routes, OpenAPI. Handlers are thin: parse → app → respond.

mod error;
mod health;
mod notes; // example: notes

use std::time::Duration;

use axum::{Router, http::StatusCode};
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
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
        .layer(TimeoutLayer::with_status_code(StatusCode::REQUEST_TIMEOUT, Duration::from_secs(30)))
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
