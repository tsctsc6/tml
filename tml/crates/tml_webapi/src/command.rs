use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Start the web API server
    Start,
    /// Manage admin account
    Manage {
        #[command(subcommand)]
        command: ManageCommands,
    },
    /// Export OpenAPI specification to a local JSON file
    ExportOpenapi {
        /// Output file path
        #[arg(short, long, default_value = "openapi.json")]
        output: PathBuf,
    },
}

#[derive(Subcommand, Debug)]
pub enum ManageCommands {
    /// Create a new admin account
    InitAdmin {
        #[arg(short, long)]
        username: String,
    },
    /// Reset password for a new account
    ResetPassword {
        #[arg(short, long)]
        username: String,
    },
}
