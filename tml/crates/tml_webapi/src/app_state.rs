use std::sync::Arc;

use moka::future::Cache;
use sea_orm::DatabaseConnection;
use tml_infrastructure::paths::AppDirs;
use tml_migration::prelude::uuid;

use crate::{command::Cli, config::AppConfig};

#[derive(Clone)]
pub struct AppState {
    pub app_config: Arc<AppConfig>,
    pub app_dirs: AppDirs,
    pub cli: Arc<Cli>,
    pub password_hasher: tml_infrastructure::password_hasher::PasswordHasher,
    pub jwt_manager: tml_infrastructure::jwt_manager::JwtManager,
    pub db: DatabaseConnection,
    /// Cache-Aside Pattern
    pub user_id_security_stamp_cache: Cache<i64, Option<uuid::Uuid>>,
    pub music_info_provider: tml_infrastructure::music_info_provider::MusicInfoProvider,
    pub meilisearch_client: meilisearch_sdk::client::Client,
}
