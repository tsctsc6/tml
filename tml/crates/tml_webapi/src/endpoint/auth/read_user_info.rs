use axum::{Json, extract::State, http::StatusCode};
use serde::Serialize;
use tml_application::usecase::auth::read_user_info;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = ReadUserInfoData)]
pub struct Data {
    pub id: i64,
    pub username: String,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub roles: Vec<String>,
}

#[utoipa::path(
    get,
    path = "/read_user_info",
    operation_id = "read_user_info",
    tag = "auth",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Current user info", body = UnitizedResponseBody<Data>),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error", body = UnitizedResponseBody<Data>),
    )
)]
#[axum::debug_handler]
pub async fn handle(
    State(state): State<AppState>,
    claims: Claims,
) -> (StatusCode, Json<UnitizedResponseBody<Data>>) {
    tracing::info!(
        "Received request: read_user_info for user_id={}",
        claims.inner.sub
    );
    match read_user_info::handle(
        read_user_info::Request {
            user_id: claims.inner.sub,
        },
        &tml_infrastructure::usecase::auth::read_user_info::Repository::new(state.db),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data {
                id: response.id,
                username: response.username,
                enabled: response.enabled,
                created_at: response.created_at,
                roles: response.roles,
            })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            #[allow(unreachable_patterns)]
            match e {
                read_user_info::Error::RepositoryError(error) => match error {
                    read_user_info::repository::Error::UserNotFound => (
                        StatusCode::OK,
                        Json(UnitizedResponseBody::failed(Some("User not found".into()))),
                    ),
                    _ => (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(UnitizedResponseBody::failed(None)),
                    ),
                },
                _ => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(UnitizedResponseBody::failed(None)),
                ),
            }
        }
    }
}
