use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::mgmt::read_job;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
pub struct QueryParams {
    pub id: i64,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = ReadJobData)]
pub struct Data {
    pub id: i64,
    pub job_type: String,
    pub job_args: serde_json::Value,
    pub status: String,
    pub description: String,
    pub error_message: String,
    pub success: bool,
    pub created_by_id: i64,
    pub created_at: String,
    pub completed_at: Option<String>,
}

fn format_iso8601(dt: &chrono::DateTime<chrono::Utc>) -> String {
    dt.to_rfc3339()
}

fn format_opt_iso8601(dt: &Option<chrono::DateTime<chrono::Utc>>) -> Option<String> {
    dt.as_ref().map(|d| d.to_rfc3339())
}

#[utoipa::path(
    get,
    path = "/read_job",
    operation_id = "read_job",
    tag = "mgmt",
    security(("bearer_auth" = [])),
    params(QueryParams),
    responses(
        (status = 200, description = "Read job result", body = UnitizedResponseBody<Data>),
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

    match read_job::handle(
        read_job::Request { id: query.id },
        &tml_infrastructure::usecase::mgmt::read_job::Repository::new(state.db),
    )
    .await
    {
        Ok(response) => (
            StatusCode::OK,
            Json(UnitizedResponseBody::success(Data {
                id: response.id,
                job_type: format!("{:?}", response.job_type),
                job_args: response.job_args,
                status: format!("{:?}", response.status),
                description: response.description,
                error_message: response.error_message,
                success: response.success,
                created_by_id: response.created_by_id,
                created_at: format_iso8601(&response.created_at),
                completed_at: format_opt_iso8601(&response.completed_at),
            })),
        ),
        Err(e) => {
            tracing::warn!("Error occurred: {}", e);
            match e {
                read_job::Error::RepositoryError(e) => match e {
                    read_job::repository::Error::JobNotFound => (
                        StatusCode::OK,
                        Json(UnitizedResponseBody::failed(Some("Job not found".into()))),
                    ),
                    _ => (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(UnitizedResponseBody::failed(None)),
                    ),
                },
            }
        }
    }
}
