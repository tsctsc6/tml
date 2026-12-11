pub mod app_state;
pub mod command;
pub mod config;
pub mod endpoint;
pub mod extractor;
pub mod logger;
pub mod manage;
pub mod meilisearch;
pub mod openapi;

use std::{path::Path, process::ExitCode, sync::Arc, time::Duration};

use clap::Parser;
use moka::future::Cache;
use sea_orm::Database;
use tml_infrastructure::paths::AppDirs;
use tml_migration::MigratorTrait;

use crate::{app_state::AppState, command::Cli};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Arc::new(Cli::parse());

    // Resolve application directories based on build mode.
    let app_dirs = AppDirs::resolve();
    if let Err(e) = app_dirs.create_all() {
        eprintln!("Failed to create application directories: {}", e);
        return ExitCode::FAILURE;
    }

    // Commands that don't need full app initialization.
    match &cli.command {
        command::Commands::ExportOpenapi { output } => return export_openapi(output),
        command::Commands::Dir { dir } => return print_dir(dir, &app_dirs),
        _ => {}
    }

    let app_config = match config::init_config(&app_dirs) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    };
    let app_config = Arc::new(app_config);

    match logger::init_logger(&app_config.log_level, &app_dirs) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("{}", e);
            return ExitCode::FAILURE;
        }
    };

    let db = match Database::connect(&app_config.database.connection_string).await {
        Ok(d) => d,
        Err(e) => {
            tracing::error!("{}", e.to_string());
            return ExitCode::FAILURE;
        }
    };
    match tml_migration::Migrator::up(&db, None).await {
        Ok(_) => {}
        Err(e) => {
            tracing::error!("{}", e.to_string());
            return ExitCode::FAILURE;
        }
    };

    let user_id_security_stamp_cache = Cache::builder()
        .max_capacity(app_config.user_id_security_stamp_cache.max_capacity)
        .time_to_live(Duration::from_secs(
            app_config
                .user_id_security_stamp_cache
                .time_to_live_in_second,
        ))
        .build();

    let meilisearch_client = match meilisearch::init(&app_config).await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("{}", e.to_string());
            return ExitCode::FAILURE;
        }
    };

    let jwt_manager = match tml_infrastructure::jwt_manager::JwtManager::try_new(
        &app_config.jwt.secret,
        app_config.jwt.exp_in_seconds,
    ) {
        Ok(j) => j,
        Err(e) => {
            tracing::error!("{}", e.to_string());
            return ExitCode::FAILURE;
        }
    };

    let app_state = AppState {
        app_config: Arc::clone(&app_config),
        app_dirs,
        cli: Arc::clone(&cli),
        password_hasher: tml_infrastructure::password_hasher::PasswordHasher,
        jwt_manager,
        db,
        user_id_security_stamp_cache,
        music_info_provider: tml_infrastructure::music_info_provider::MusicInfoProvider,
        meilisearch_client,
    };

    let result = match &Arc::clone(&cli).command {
        command::Commands::Start => start(app_state).await,
        command::Commands::Manage { command } => manage(command, app_state).await,
        command::Commands::ExportOpenapi { .. } => {
            unreachable!("ExportOpenapi is handled before app initialization")
        }
        command::Commands::Dir { .. } => unreachable!("Dir is handled before app initialization"),
    };

    return result;
}

async fn start(app_state: AppState) -> ExitCode {
    let listening_address = app_state.app_config.listening_address.as_str();
    let listener = match tokio::net::TcpListener::bind(listening_address).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("{}", e.to_string());
            return ExitCode::FAILURE;
        }
    };
    let app = openapi::build_http_router().with_state(app_state);
    match axum::serve(listener, app).await {
        Ok(_) => {}
        Err(e) => {
            tracing::error!("{}", e.to_string());
            return ExitCode::FAILURE;
        }
    };
    ExitCode::SUCCESS
}

async fn manage(command: &command::ManageCommands, app_state: AppState) -> ExitCode {
    let result = match command {
        command::ManageCommands::InitAdmin { username } => {
            manage::init_admin(username, app_state).await
        }
        command::ManageCommands::ResetPassword { username } => {
            manage::reset_password(username, app_state).await
        }
    };
    match result {
        Ok(_) => {}
        Err(e) => {
            tracing::error!("{}", e.to_string());
        }
    }
    ExitCode::SUCCESS
}

fn export_openapi(output: &Path) -> ExitCode {
    // Logger is not initialized when exporting OpenAPI, so use eprintln for errors.

    let (_, openapi) = openapi::build_openapi_router().split_for_parts();
    let json = match openapi.to_pretty_json() {
        Ok(j) => j,
        Err(e) => {
            eprintln!("Failed to serialize OpenAPI specification: {}", e);
            return ExitCode::FAILURE;
        }
    };
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
        && let Err(e) = std::fs::create_dir_all(parent)
    {
        eprintln!("Failed to create output directory: {}", e);
        return ExitCode::FAILURE;
    }
    if let Err(e) = std::fs::write(output, json) {
        eprintln!("Failed to write OpenAPI file {}: {}", output.display(), e);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn print_dir(dir: &command::AppDir, app_dirs: &AppDirs) -> ExitCode {
    let path = match dir {
        command::AppDir::Config => &app_dirs.config_dir,
        command::AppDir::Data => &app_dirs.data_dir,
        command::AppDir::Cache => &app_dirs.cache_dir,
        command::AppDir::Log => &app_dirs.log_dir,
    };
    println!("{}", path.display());
    ExitCode::SUCCESS
}
