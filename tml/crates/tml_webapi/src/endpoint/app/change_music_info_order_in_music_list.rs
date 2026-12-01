use axum::{Json, extract::State, http::StatusCode};
use serde::Deserialize;
use tml_application::usecase::app::change_music_info_order_in_music_list;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = ChangeMusicInfoOrderInMusicListRequest)]
pub struct RequestBody {
    pub music_list_id: i64,
    /// hex-encoded music_info_id, 128 bit
    pub music_info_id: String,
    /// hex-encoded music_info_id, 128 bit, the previous item of target location
    pub prev_music_info_id: Option<String>,
}

#[derive(serde::Serialize, utoipa::ToSchema)]
#[schema(as = ChangeMusicInfoOrderInMusicListData)]
pub struct Data {}

#[utoipa::path(
    post,
    path = "/change_music_info_order_in_music_list",
    operation_id = "change_music_info_order_in_music_list",
    tag = "app",
    security(("bearer_auth" = [])),
    request_body = RequestBody,
    responses(
        (status = 200, description = "Change music info order result", body = UnitizedResponseBody<Data>),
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

    // Decode hex prev_music_info_id
    let prev_music_info_id = match request_body.prev_music_info_id {
        Some(ref hex_str) => match hex::decode(hex_str) {
            Ok(bytes) => Some(bytes),
            Err(_) => {
                return (
                    StatusCode::OK,
                    Json(UnitizedResponseBody::failed(Some(
                        "Invalid prev_music_info_id hex".into(),
                    ))),
                );
            }
        },
        None => None,
    };

    match change_music_info_order_in_music_list::handle(
        change_music_info_order_in_music_list::Request {
            music_list_id: request_body.music_list_id,
            music_info_id: &music_info_id,
            prev_music_info_id: prev_music_info_id.as_deref(),
            user_id: claims.inner.sub,
        },
        &tml_infrastructure::usecase::app::change_music_info_order_in_music_list::Repository::new(),
        &tml_infrastructure::tx_context::SeaOrmTxManager::new(state.db),
    )
    .await
    {
        Ok(_) => (StatusCode::OK, Json(UnitizedResponseBody::success(Data {}))),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                change_music_info_order_in_music_list::Error::RepositoryError(error) => {
                    match error {
                        change_music_info_order_in_music_list::repository::Error::MusicListNotFound => {
                            return (
                                StatusCode::OK,
                                Json(UnitizedResponseBody::failed(Some(
                                    "The music list is not found".into(),
                                ))),
                            );
                        }
                        change_music_info_order_in_music_list::repository::Error::MusicInfoNotInMusicList => {
                            return (
                                StatusCode::OK,
                                Json(UnitizedResponseBody::failed(Some(
                                    "The music info is not in the music list".into(),
                                ))),
                            );
                        }
                        _ => {
                            return (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                Json(UnitizedResponseBody::failed(None)),
                            );
                        }
                    }
                }
                change_music_info_order_in_music_list::Error::PermissionDenied => {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(UnitizedResponseBody::failed(Some("Permission denied".into()))),
                    );
                }
                change_music_info_order_in_music_list::Error::InvalidReorder => {
                    return (
                        StatusCode::OK,
                        Json(UnitizedResponseBody::failed(Some(
                            "Invalid reorder: cannot place item at the specified position".into(),
                        ))),
                    );
                }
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
