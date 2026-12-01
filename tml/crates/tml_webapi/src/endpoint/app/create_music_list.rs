use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::app::create_music_list;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = CreateMusicListRequest)]
pub struct RequestBody {
    pub name: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = CreateMusicListData)]
pub struct Data {
    pub id: i64,
}

#[utoipa::path(
    post,
    path = "/create_music_list",
    operation_id = "create_music_list",
    tag = "app",
    security(("bearer_auth" = [])),
    request_body = RequestBody,
    responses(
        (status = 200, description = "Create music list result", body = UnitizedResponseBody<Data>),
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
    if !claims.inner.roles.iter().any(|role| role == "normal-user") {
        return (
            StatusCode::FORBIDDEN,
            Json(UnitizedResponseBody::failed(None)),
        );
    }
    match create_music_list::handle(
        create_music_list::Request {
            name: &request_body.name,
            user_id: claims.inner.sub,
        },
        &tml_infrastructure::usecase::app::create_music_list::Repository::new(state.db),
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
                create_music_list::Error::ValidationError(error) => match error {
                    create_music_list::validation::Error::NameEmpty => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The name is empty".into(),
                            ))),
                        );
                    }
                    create_music_list::validation::Error::NameTooLong => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The name is too long".into(),
                            ))),
                        );
                    }
                },
                create_music_list::Error::RepositoryError(error) => match error {
                    create_music_list::repository::Error::NameDuplication => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The name is already exists".into(),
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
