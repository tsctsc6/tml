use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::auth::register;

use crate::{AppState, endpoint::UnitizedResponseBody};

#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = RegisterRequest)]
pub struct RequestBody {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = RegisterData)]
pub struct Data {
    pub id: i64,
}

#[utoipa::path(
    post,
    path = "/register",
    operation_id = "register",
    tag = "auth",
    request_body = RequestBody,
    responses(
        (status = 200, description = "Register result", body = UnitizedResponseBody<Data>),
        (status = 500, description = "Internal server error", body = UnitizedResponseBody<Data>),
    )
)]
#[axum::debug_handler]
pub async fn handle(
    State(state): State<AppState>,
    Json(request_body): Json<RequestBody>,
) -> (StatusCode, Json<UnitizedResponseBody<Data>>) {
    tracing::info!("Received request: {}", request_body.username);
    match register::handle(
        register::Request {
            username: &request_body.username,
            password: &request_body.password,
        },
        &state.password_hasher,
        &tml_infrastructure::usecase::auth::register::Repository::new(state.db),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data { id: response.id })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            if let register::Error::RepositoryError(error) = e {
                if let register::repository::Error::UsernameDuplication = error {
                    return (
                        StatusCode::OK,
                        Json(UnitizedResponseBody::failed(Some(
                            "User already exists".into(),
                        ))),
                    );
                }
            }
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(UnitizedResponseBody::failed(None)),
            )
        }
    }
}
