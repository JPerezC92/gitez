//! The `gh` configuration directory of one gitez account.
//!
//! Each account gets `~/.config/gh-<alias>`; the folder's `.envrc` points
//! `GH_CONFIG_DIR` at it. Creating the directory is gitez's job; logging in is
//! the user's.

use std::fs;
use std::path::PathBuf;

use color_eyre::eyre::{eyre, Result};

pub fn config_dir(alias: &str) -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| eyre!("Could not locate home directory"))?;
    Ok(home.join(".config").join(format!("gh-{alias}")))
}

/// Create the directory when missing so `gh auth login` writes there.
pub fn ensure_config_dir(alias: &str) -> Result<PathBuf> {
    let path = config_dir(alias)?;
    fs::create_dir_all(&path)?;
    Ok(path)
}
