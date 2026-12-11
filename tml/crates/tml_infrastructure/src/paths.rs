//! Application directory paths based on the `directories` crate.
//!
//! Uses `ProjectDirs` which follows:
//! - **Linux**: XDG Base Directory Specification
//! - **macOS**: Standard Directories guidelines
//! - **Windows**: Known Folder API
//!
//! In **debug** builds, portable mode is always used (everything under a `data/` directory
//! relative to the current working directory). In **release** builds, standard XDG/platform
//! paths are used.

use std::path::PathBuf;

/// Resolved application directories.
#[derive(Debug, Clone)]
pub struct AppDirs {
    /// Configuration files (`config.toml`, etc.).
    pub config_dir: PathBuf,
    /// Persistent data (SQLite database, IPDB cache, etc.).
    pub data_dir: PathBuf,
    /// Ephemeral cache (can be safely deleted).
    pub cache_dir: PathBuf,
    /// Log files (daily rolling).
    pub log_dir: PathBuf,
}

impl AppDirs {
    /// Resolve all application directories.
    ///
    /// In **debug** builds, always uses portable mode under `runtime_data/`.
    /// In **release** builds, uses standard XDG/platform paths via `ProjectDirs`.
    pub fn resolve() -> Self {
        #[cfg(debug_assertions)]
        {
            Self::portable()
        }

        #[cfg(not(debug_assertions))]
        {
            Self::xdg()
        }
    }

    /// Resolve using XDG/platform standard paths via `ProjectDirs`.
    #[cfg(any(not(debug_assertions), test))]
    fn xdg() -> Self {
        let proj_dirs = directories::ProjectDirs::from("", "tsctsc6", "tml")
            .expect("Failed to resolve project directories");

        // On Linux, use XDG_STATE_HOME for logs.
        #[cfg(target_os = "linux")]
        let log_dir = proj_dirs
            .state_dir()
            .map(PathBuf::from)
            .unwrap_or_else(|| proj_dirs.data_local_dir().parent().unwrap().join("log"));

        // On macOS/Windows, use data_local_dir's parent + "/log" to avoid nesting under "data".
        #[cfg(not(target_os = "linux"))]
        let log_dir = proj_dirs
            .data_local_dir()
            .parent()
            .map(|p| p.join("log"))
            .unwrap_or_else(|| proj_dirs.data_local_dir().join("log"));

        AppDirs {
            config_dir: proj_dirs.config_dir().to_path_buf(),
            data_dir: proj_dirs.data_dir().to_path_buf(),
            cache_dir: proj_dirs.cache_dir().to_path_buf(),
            log_dir,
        }
    }

    /// Portable mode: everything under `runtime_data/` relative to the current working directory.
    #[cfg(any(debug_assertions, test))]
    fn portable() -> Self {
        let base = PathBuf::from("runtime_data");
        AppDirs {
            config_dir: base.clone(),
            data_dir: base.clone(),
            cache_dir: base.join("cache"),
            log_dir: base.join("log"),
        }
    }

    /// Ensure all directories exist on disk.
    pub fn create_all(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.config_dir)?;
        std::fs::create_dir_all(&self.data_dir)?;
        std::fs::create_dir_all(&self.cache_dir)?;
        std::fs::create_dir_all(&self.log_dir)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_dir_is_separate_from_data_dir() {
        let dirs = AppDirs::resolve();
        assert_ne!(dirs.log_dir, dirs.data_dir);
    }

    #[test]
    fn print_portable_paths() {
        let dirs = AppDirs::portable();
        println!("=== Resolved portable directory paths ===");
        println!("config_dir : {}", dirs.config_dir.display());
        println!("data_dir   : {}", dirs.data_dir.display());
        println!("cache_dir  : {}", dirs.cache_dir.display());
        println!("log_dir    : {}", dirs.log_dir.display());
    }

    #[test]
    fn print_xdg_paths() {
        let dirs = AppDirs::xdg();
        println!("=== Resolved xdg directory paths ===");
        println!("config_dir : {}", dirs.config_dir.display());
        println!("data_dir   : {}", dirs.data_dir.display());
        println!("cache_dir  : {}", dirs.cache_dir.display());
        println!("log_dir    : {}", dirs.log_dir.display());
    }
}
