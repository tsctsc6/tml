use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::mgmt::read_all_storage;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct QueryParams {
    pub page_index: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = ReadAllStorageItem)]
pub struct Item {
    pub id: i64,
    pub name: String,
    pub path: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = ReadAllStorageData)]
pub struct Data {
    pub total: u64,
    pub items: Vec<Item>,
}

#[utoipa::path(
    get,
    path = "/read_all_storage",
    operation_id = "read_all_storage",
    tag = "mgmt",
    security(("bearer_auth" = [])),
    params(QueryParams),
    responses(
        (status = 200, description = "Read all storages result", body = UnitizedResponseBody<Data>),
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
    if !claims.inner.roles.iter().any(|role| role == "admin") {
        return (
            StatusCode::FORBIDDEN,
            Json(UnitizedResponseBody::failed(None)),
        );
    }
    let page_index = query.page_index.unwrap_or(0);
    let page_size = query.page_size.unwrap_or(10);
    match read_all_storage::handle(
        read_all_storage::Request {
            page_index,
            page_size,
        },
        &tml_infrastructure::usecase::mgmt::read_all_storage::Repository::new(state.db),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data {
                total: response.total,
                items: response
                    .items
                    .into_iter()
                    .map(|item| Item {
                        id: item.id,
                        name: item.name,
                        path: item.path,
                    })
                    .collect(),
            })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                read_all_storage::Error::PageSizeOutOfRange => (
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
