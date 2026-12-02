use utoipa::{
    Modify, OpenApi,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{app_state::AppState, endpoint};

#[derive(OpenApi)]
#[openapi(
    modifiers(&SecurityAddon),
    components(
        schemas(endpoint::app::search_music_info::QueryField)
    ),
    tags(
        (name = "auth", description = "Authentication endpoints"),
        (name = "mgmt", description = "Management endpoints (admin)"),
        (name = "app", description = "Application endpoints (normal-user)")
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

pub fn build_openapi_router() -> OpenApiRouter<AppState> {
    let auth_routes = OpenApiRouter::new()
        // .routes(routes!(endpoint::auth::register::handle))
        .routes(routes!(endpoint::auth::login::handle))
        .routes(routes!(endpoint::auth::read_user_info::handle))
        .routes(routes!(endpoint::auth::update_user::handle));

    let mgmt_routes = OpenApiRouter::new()
        .routes(routes!(endpoint::mgmt::create_job::handle))
        .routes(routes!(endpoint::mgmt::create_normal_user::handle))
        .routes(routes!(endpoint::mgmt::create_storage::handle))
        .routes(routes!(endpoint::mgmt::update_normal_user::handle))
        .routes(routes!(endpoint::mgmt::update_storage::handle))
        .routes(routes!(endpoint::mgmt::delete_job::handle))
        .routes(routes!(endpoint::mgmt::delete_normal_user::handle))
        .routes(routes!(endpoint::mgmt::delete_storage::handle))
        .routes(routes!(endpoint::mgmt::read_all_storage::handle))
        .routes(routes!(endpoint::mgmt::read_all_normal_user::handle))
        .routes(routes!(endpoint::mgmt::read_all_job::handle))
        .routes(routes!(endpoint::mgmt::read_job::handle));

    let app_routes = OpenApiRouter::new()
        .routes(routes!(endpoint::app::add_music_info_to_music_list::handle))
        .routes(routes!(endpoint::app::create_music_list::handle))
        .routes(routes!(endpoint::app::update_music_list::handle))
        .routes(routes!(endpoint::app::delete_music_list::handle))
        .routes(routes!(endpoint::app::read_all_music_list::handle))
        .routes(routes!(
            endpoint::app::read_all_music_info_from_music_list::handle
        ))
        .routes(routes!(
            endpoint::app::remove_music_info_from_music_list::handle
        ))
        .routes(routes!(
            endpoint::app::change_music_info_order_in_music_list::handle
        ))
        .routes(routes!(endpoint::app::get_music_stream::handle))
        .routes(routes!(endpoint::app::search_music_info::handle));

    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .nest("/api/mgmt", mgmt_routes)
        .nest("/api/auth", auth_routes)
        .nest("/api/app", app_routes)
}

pub fn build_http_router() -> axum::Router<AppState> {
    let (router, _openapi) = build_openapi_router().split_for_parts();
    #[cfg(debug_assertions)]
    let router = {
        let openapi = _openapi;
        router.route(
            "/api/openapi.json",
            axum::routing::get(move || {
                let openapi = openapi.clone();
                async move { axum::Json(openapi) }
            }),
        )
    };
    router.fallback(endpoint::static_file::handle)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::build_openapi_router;

    fn collect_refs(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::String(r)) = map.get("$ref") {
                    out.push(r.clone());
                }
                for v in map.values() {
                    collect_refs(v, out);
                }
            }
            serde_json::Value::Array(arr) => {
                for v in arr {
                    collect_refs(v, out);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn openapi_spec_has_unique_operations_and_valid_schema_refs() {
        let (_, openapi) = build_openapi_router().split_for_parts();
        let json_str = openapi.to_pretty_json().expect("serialize openapi");
        let spec: serde_json::Value = serde_json::from_str(&json_str).expect("parse openapi json");

        let paths = spec["paths"].as_object().expect("paths object");
        assert_eq!(paths.len(), 25);

        let mut operation_ids = HashSet::new();
        for path_item in paths.values() {
            for op in path_item.as_object().expect("path item").values() {
                if let Some(op_id) = op.get("operationId").and_then(|v| v.as_str()) {
                    assert!(
                        operation_ids.insert(op_id.to_string()),
                        "duplicate operationId: {}",
                        op_id
                    );
                }
            }
        }
        assert_eq!(operation_ids.len(), 25);

        let schemas = spec["components"]["schemas"]
            .as_object()
            .expect("components.schemas");
        let mut refs = Vec::new();
        collect_refs(&spec, &mut refs);
        for r in refs {
            if let Some(schema_name) = r.strip_prefix("#/components/schemas/") {
                assert!(
                    schemas.contains_key(schema_name),
                    "dangling schema ref: {}",
                    r
                );
            }
        }
    }
}
