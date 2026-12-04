use axum::{extract::State, http::StatusCode};

use crate::{ApiError, AppState};

/// Liveness and database reachability, for Docker healthchecks and uptime monitoring.
#[utoipa::path(get, path = "/health", tag = "health", security(()),
    responses((status = 204, description = "Healthy"), (status = 500, body = crate::Problem)))]
pub async fn health(State(state): State<AppState>) -> Result<StatusCode, ApiError> {
    app::health::check(&state.pool).await?;
    Ok(StatusCode::NO_CONTENT)
}
