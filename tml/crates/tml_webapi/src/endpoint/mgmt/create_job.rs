use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use tml_application::usecase::mgmt::create_job;
use tml_domain::model::mgmt::job;

use crate::{app_state::AppState, endpoint::UnitizedResponseBody, extractor::Claims};

#[derive(Deserialize, Debug, utoipa::ToSchema)]
#[schema(as = CreateJobRequest)]
pub struct RequestBody {
    pub job_type: String,
    pub job_args: Option<serde_json::Value>,
    pub description: Option<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[schema(as = CreateJobData)]
pub struct Data {
    pub id: i64,
}

#[utoipa::path(
    post,
    path = "/create_job",
    operation_id = "create_job",
    tag = "mgmt",
    security(("bearer_auth" = [])),
    request_body = RequestBody,
    responses(
        (status = 200, description = "Create job result", body = UnitizedResponseBody<Data>),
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

    let job_type = match request_body.job_type.as_str() {
        "scan_incremental" => job::JobType::ScanIncremental,
        "build_index" => job::JobType::BuildIndex,
        "update_index" => job::JobType::UpdateIndex,
        "delete_index" => job::JobType::DeleteIndex,
        "rebuild_index" => job::JobType::RebuildIndex,
        _ => {
            return (
                StatusCode::OK,
                Json(UnitizedResponseBody::failed(Some(
                    "Invalid job_type".into(),
                ))),
            );
        }
    };

    let job_args = request_body.job_args.unwrap_or(serde_json::Value::Null);
    let description = request_body.description.unwrap_or_default();

    match create_job::handle(
        create_job::Request {
            job_type: &job_type,
            job_args: &job_args,
            description: &description,
            created_by_id: claims.inner.sub,
        },
        &tml_infrastructure::usecase::mgmt::create_job::Repository::new(state.db.clone()),
        &tml_infrastructure::job_handler::JobHandler::new(
            tml_infrastructure::job_handler::Repository::new(state.db),
            state.music_info_provider,
            state.meilisearch_client,
        ),
        &state.app_config.meilisearch.index_name,
        &state.app_config.scan_extensions,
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
                create_job::Error::ValidationError(error) => match error {
                    create_job::validation::Error::DescriptionTooLong => {
                        return (
                            StatusCode::OK,
                            Json(UnitizedResponseBody::failed(Some(
                                "The description is too long".into(),
                            ))),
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
