use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

/// RFC 9457 Problem Details: the one error shape every route returns.
#[derive(Debug, Serialize, ToSchema)]
pub struct Problem {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    pub status: u16,
    /// Safe to show to the user.
    pub detail: String,
}

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    detail: String,
}

impl ApiError {
    pub fn new(status: StatusCode, detail: impl Into<String>) -> Self {
        Self {
            status,
            detail: detail.into(),
        }
    }

    pub fn unauthorized() -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "Please sign in.")
    }

    /// Logs the cause; the user only sees a generic message.
    pub fn internal(error: impl std::fmt::Display) -> Self {
        tracing::error!(%error, "internal error");
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Something went wrong. Please try again.",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let problem = Problem {
            kind: "about:blank".into(),
            title: self.status.canonical_reason().unwrap_or("Error").into(),
            status: self.status.as_u16(),
            detail: self.detail,
        };
        (
            self.status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response()
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::new(rejection.status(), rejection.body_text())
    }
}

impl From<app::Internal> for ApiError {
    fn from(e: app::Internal) -> Self {
        Self::internal(e)
    }
}

impl From<app::auth::AuthError> for ApiError {
    fn from(e: app::auth::AuthError) -> Self {
        use app::auth::AuthError;
        match e {
            AuthError::EmailTaken => Self::new(StatusCode::CONFLICT, e.to_string()),
            AuthError::WrongCredentials => Self::new(StatusCode::UNAUTHORIZED, e.to_string()),
            AuthError::UnverifiedGoogleEmail => Self::new(StatusCode::FORBIDDEN, e.to_string()),
            AuthError::Internal(e) => Self::internal(e),
        }
    }
}

/// `Json` whose rejections are Problem Details too. Use it instead of `axum::Json` for bodies.
#[derive(axum::extract::FromRequest)]
#[from_request(via(axum::Json), rejection(ApiError))]
pub struct ApiJson<T>(pub T);
