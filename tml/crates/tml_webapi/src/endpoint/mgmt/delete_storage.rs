use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use tml_application::usecase::mgmt::delete_storage;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = DeleteStorageRequest)]
pub struct RequestBody {
    pub id: i64,
}

#[derive(serde::Serialize, utoipa::ToSchema)]
#[schema(as = DeleteStorageData)]
pub struct Data {}

#[utoipa::path(
    post,
    path = "/delete_storage",
    operation_id = "delete_storage",
    tag = "mgmt",
    security(("bearer_auth" = [])),
    request_body = RequestBody,
    responses(
        (status = 200, description = "Delete storage result", body = UnitizedResponseBody<Data>),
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
    match delete_storage::handle(
        delete_storage::Request {
            id: request_body.id,
        },
        &tml_infrastructure::usecase::mgmt::delete_storage::Repository::new(state.db),
    )
    .await
    {
        Ok(_) => (StatusCode::OK, Json(UnitizedResponseBody::success(Data {}))),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                delete_storage::Error::RepositoryError(error) => match error {
                    delete_storage::repository::Error::StorageNotFound => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The storage is not found".into(),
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
            }
        }
    }
}
