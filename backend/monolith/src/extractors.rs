//! Custom axum extractors for authentication and common parameters.

use axum::Json;
use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use ool_auth::jwt::{Claims, decode_token};
use ool_domain::user::UserId;

use crate::state::SharedState;

/// Authenticated user extracted from the `Authorization: Bearer <token>` header.
///
/// Handlers that require authentication should include this as a parameter:
/// ```ignore
/// async fn handler(auth: AuthUser, State(state): State<SharedState>) { ... }
/// ```
#[derive(Debug, Clone)]
pub struct AuthUser {
    /// The authenticated user's ID.
    pub user_id: UserId,
    /// The decoded JWT claims.
    pub claims: Claims,
}

/// Error response when authentication fails.
pub struct AuthRejection {
    status: StatusCode,
    message: String,
}

impl IntoResponse for AuthRejection {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({
                "error": "unauthorized",
                "message": self.message,
            })),
        )
            .into_response()
    }
}

impl FromRequestParts<SharedState> for AuthUser {
    type Rejection = AuthRejection;

    fn from_request_parts(
        parts: &mut Parts,
        state: &SharedState,
    ) -> impl std::future::Future<Output = Result<Self, Self::Rejection>> + Send {
        let state = state.clone();
        let auth_header = parts
            .headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        async move {
            let header_value = auth_header.ok_or_else(|| AuthRejection {
                status: StatusCode::UNAUTHORIZED,
                message: "Missing Authorization header".into(),
            })?;

            let token = header_value
                .strip_prefix("Bearer ")
                .ok_or_else(|| AuthRejection {
                    status: StatusCode::UNAUTHORIZED,
                    message: "Invalid Authorization header format, expected 'Bearer <token>'"
                        .into(),
                })?;

            let claims = decode_token(token, &state.jwt_config).map_err(|e| AuthRejection {
                status: StatusCode::UNAUTHORIZED,
                message: format!("Invalid token: {e}"),
            })?;

            let user_id: uuid::Uuid = claims.sub.parse().map_err(|_| AuthRejection {
                status: StatusCode::UNAUTHORIZED,
                message: "Invalid user ID in token".into(),
            })?;

            Ok(AuthUser {
                user_id: UserId(user_id),
                claims,
            })
        }
    }
}
