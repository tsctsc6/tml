use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::mgmt::create_normal_user;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = CreateNormalUserRequest)]
pub struct RequestBody {
    pub username: String,
    pub password: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = CreateNormalUserData)]
pub struct Data {
    pub id: i64,
}

#[utoipa::path(
    post,
    path = "/create_normal_user",
    operation_id = "create_normal_user",
    tag = "mgmt",
    security(("bearer_auth" = [])),
    request_body = RequestBody,
    responses(
        (status = 200, description = "Create normal user result", body = UnitizedResponseBody<Data>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden", body = UnitizedResponseBody<Data>),
        (status = 500, description = "Internal server error", body = UnitizedResponseBody<Data>),
    )
)]
#[axum::debug_handler]
pub async fn handle(
    State(state): State<AppState>,
    claims: Claims,
    Json(request_body): Json<RequestBody>,
) -> (StatusCode, Json<UnitizedResponseBody<Data>>) {
    tracing::info!("Received request: {:?}", request_body);
    if !claims.inner.roles.iter().any(|role| role == "admin") {
        return (
            StatusCode::FORBIDDEN,
            Json(UnitizedResponseBody::failed(None)),
        );
    }

    match create_normal_user::handle(
        create_normal_user::Request {
            username: &request_body.username,
            password: &request_body.password,
        },
        &state.password_hasher,
        &tml_infrastructure::usecase::mgmt::create_normal_user::Repository::new(state.db),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data { id: response.id })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                create_normal_user::Error::ValidationError(error) => match error {
                    create_normal_user::validation::Error::UsernameTooLong => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The username is too long".into(),
                            ))),
                        );
                    }
                    create_normal_user::validation::Error::UsernameTooShort => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The username is too short".into(),
                            ))),
                        );
                    }
                    create_normal_user::validation::Error::PasswordTooShort => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The password is too short".into(),
                            ))),
                        );
                    }
                },
                create_normal_user::Error::RepositoryError(error) => match error {
                    create_normal_user::repository::Error::UsernameDuplication => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "User already exists".into(),
                            ))),
                        );
                    }
                    _ => {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(UnitizedResponseBody::failed(None)),
                        );
                    }
                },
                _ => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(UnitizedResponseBody::failed(None)),
                    );
                }
            }
        }
    }
}
