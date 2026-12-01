use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::app::read_all_music_list;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct QueryParams {
    pub cursor: Option<i64>,
    pub page_size: Option<u64>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = ReadAllMusicListItem)]
pub struct Item {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = ReadAllMusicListData)]
pub struct Data {
    pub items: Vec<Item>,
    pub next_cursor: Option<i64>,
}

#[utoipa::path(
    get,
    path = "/read_all_music_list",
    operation_id = "read_all_music_list",
    tag = "app",
    security(("bearer_auth" = [])),
    params(QueryParams),
    responses(
        (status = 200, description = "Read all music lists result", body = UnitizedResponseBody<Data>),
        (status = 401, description = "Unauthorized"),
        (status = 403, description = "Forbidden", body = UnitizedResponseBody<Data>),
        (status = 500, description = "Internal server error", body = UnitizedResponseBody<Data>),
    )
)]
#[axum::debug_handler]
pub async fn handle(
    State(state): State<AppState>,
    claims: Claims,
    axum::extract::Query(query): axum::extract::Query<QueryParams>,
) -> (StatusCode, Json<UnitizedResponseBody<Data>>) {
    tracing::info!("Received request: {:?}", query);
    if !claims.inner.roles.iter().any(|role| role == "normal-user") {
        return (
            StatusCode::FORBIDDEN,
            Json(UnitizedResponseBody::failed(None)),
        );
    }

    match read_all_music_list::handle(
        read_all_music_list::Request {
            cursor: query.cursor,
            page_size: query.page_size,
            user_id: claims.inner.sub,
        },
        &tml_infrastructure::usecase::app::read_all_music_list::Repository::new(state.db),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data {
                items: response
                    .items
                    .into_iter()
                    .map(|item| Item {
                        id: item.id,
                        name: item.name,
                    })
                    .collect(),
                next_cursor: response.next_cursor,
            })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                read_all_music_list::Error::PageSizeOutOfRange => (
                    StatusCode::OK,
                    Json(UnitizedResponseBody::failed(Some(
                        "Page size out of range".into(),
                    ))),
                ),
                _ => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(UnitizedResponseBody::failed(None)),
                ),
            }
        }
    }
}
