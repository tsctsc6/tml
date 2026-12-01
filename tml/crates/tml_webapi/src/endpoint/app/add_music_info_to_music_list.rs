use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use tml_application::usecase::app::add_music_info_to_music_list;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = AddMusicInfoToMusicListRequest)]
pub struct RequestBody {
    pub music_list_id: i64,
    /// hex-encoded music_info_id, 128 bit
    pub music_info_id: String,
}

#[derive(serde::Serialize, utoipa::ToSchema)]
#[schema(as = AddMusicInfoToMusicListData)]
pub struct Data {}

#[utoipa::path(
    post,
    path = "/add_music_info_to_music_list",
    operation_id = "add_music_info_to_music_list",
    tag = "app",
    security(("bearer_auth" = [])),
    request_body = RequestBody,
    responses(
        (status = 200, description = "Add music info to music list result", body = UnitizedResponseBody<Data>),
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

    // Decode hex music_info_id
    let music_info_id = match hex::decode(&request_body.music_info_id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::OK,
                Json(UnitizedResponseBody::failed(Some(
                    "Invalid music_info_id hex".into(),
                ))),
            );
        }
    };

    match add_music_info_to_music_list::handle(
        add_music_info_to_music_list::Request {
            music_list_id: request_body.music_list_id,
            music_info_id: &music_info_id,
            user_id: claims.inner.sub,
        },
        &tml_infrastructure::usecase::app::add_music_info_to_music_list::Repository::new(),
        &tml_infrastructure::tx_context::SeaOrmTxManager::new(state.db),
    )
    .await
    {
        Ok(_) => (StatusCode::OK, Json(UnitizedResponseBody::success(Data {}))),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                add_music_info_to_music_list::Error::RepositoryError(error) => match error {
                    add_music_info_to_music_list::repository::Error::MusicListNotFound => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The music list is not found".into(),
                            ))),
                        );
                    }
                    add_music_info_to_music_list::repository::Error::MusicInfoNotFound => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The music info is not found".into(),
                            ))),
                        );
                    }
                    add_music_info_to_music_list::repository::Error::MusicInfoAlreadyInMusicList => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The music info is already in the music list".into(),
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
                add_music_info_to_music_list::Error::PermissionDenied => {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(UnitizedResponseBody::failed(Some("Permission denied".into()))),
                    );
                },
                _ => {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(UnitizedResponseBody::failed(None)),
                    )
                },
            }
        }
    }
}
