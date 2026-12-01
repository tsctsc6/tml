use std::collections::HashMap;

use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::app::search_music_info;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct QueryParams {
    pub query: String,
    pub hits_per_page: Option<usize>,
    pub page: Option<usize>,
    pub query_field: Option<QueryField>,
}

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = SearchMusicInfoQueryField)]
pub enum QueryField {
    All,
    Title,
    Artists,
    AlbumTitle,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = SearchMusicInfoMatchRange)]
pub struct MatchRange {
    pub start: usize,
    pub length: usize,
    pub indices: Option<Vec<usize>>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = SearchMusicInfoItem)]
pub struct Item {
    /// hex-encoded, 128 bit
    pub id: String,
    pub title: String,
    pub artists: Vec<String>,
    pub album_title: String,
    #[serde(rename = "_matches_position")]
    pub matches_position: HashMap<String, Vec<MatchRange>>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = SearchMusicInfoData)]
pub struct Data {
    pub hits: Vec<Item>,
    pub page: usize,
    pub total_hits: usize,
    pub total_pages: usize,
}

#[utoipa::path(
    get,
    path = "/search_music_info",
    operation_id = "search_music_info",
    tag = "app",
    security(("bearer_auth" = [])),
    params(QueryParams),
    responses(
        (status = 200, description = "Search music info result", body = UnitizedResponseBody<Data>),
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

    match search_music_info::handle(
        search_music_info::Request {
            query: &query.query,
            hits_per_page: query.hits_per_page,
            page: query.page,
            query_field: match query.query_field {
                Some(f) => match f {
                    QueryField::All => {
                        Some(tml_application::usecase::app::search_music_info::QueryField::All)
                    }
                    QueryField::Title => {
                        Some(tml_application::usecase::app::search_music_info::QueryField::Title)
                    }
                    QueryField::Artists => {
                        Some(tml_application::usecase::app::search_music_info::QueryField::Artists)
                    }
                    QueryField::AlbumTitle => Some(
                        tml_application::usecase::app::search_music_info::QueryField::AlbumTitle,
                    ),
                },
                None => None,
            },
        },
        &tml_infrastructure::search_engine::SearchEngine::new(
            state.meilisearch_client,
            &state.app_config.meilisearch.index_name,
        ),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data {
                hits: response
                    .results
                    .hits
                    .into_iter()
                    .map(|x| Item {
                        id: x.result.id,
                        title: x.result.title,
                        artists: x.result.artists,
                        album_title: x.result.album_title,
                        matches_position: x
                            .matches_position
                            .into_iter()
                            .map(|(k, v)| {
                                (
                                    k,
                                    v.into_iter()
                                        .map(|m| MatchRange {
                                            start: m.start,
                                            length: m.length,
                                            indices: m.indices,
                                        })
                                        .collect(),
                                )
                            })
                            .collect(),
                    })
                    .collect(),
                page: response.results.page,
                total_hits: response.results.total_hits,
                total_pages: response.results.total_pages,
            })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(UnitizedResponseBody::failed(None)),
            )
        }
    }
}
