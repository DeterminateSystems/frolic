//! XDG-aware paths for frolic's state, cache, and GC roots.

use anyhow::{Context, Result};
use std::{fs::create_dir_all, path::PathBuf};

const STATE_PATH: &str = ".local/state";
const FROLIC_DIR: &str = "frolic";
const REGISTRY_FILENAME: &str = "repos";
const INDEX_FILENAME: &str = "index.json";
const ROOTS_DIR: &str = "roots";

pub fn state_dir() -> Result<PathBuf> {
    let base = dirs::state_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(STATE_PATH)))
        .context("could not determine XDG state directory")?;
    Ok(base.join(FROLIC_DIR))
}

pub fn cache_dir() -> Result<PathBuf> {
    let base = dirs::cache_dir().context("could not determine XDG cache directory")?;
    Ok(base.join(FROLIC_DIR))
}

pub fn registry_path() -> Result<PathBuf> {
    Ok(state_dir()?.join(REGISTRY_FILENAME))
}

pub fn index_path() -> Result<PathBuf> {
    Ok(state_dir()?.join(INDEX_FILENAME))
}

pub fn roots_dir() -> Result<PathBuf> {
    Ok(state_dir()?.join(ROOTS_DIR))
}

pub fn ensure_dirs() -> Result<()> {
    create_dir_all(state_dir()?)?;
    create_dir_all(cache_dir()?)?;
    create_dir_all(roots_dir()?)?;
    Ok(())
}
