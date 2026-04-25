//! XDG-aware paths for frolic's state, cache, and GC roots.

use anyhow::{Context, Result};
use std::{fs::create_dir_all, path::PathBuf};

pub fn state_dir() -> Result<PathBuf> {
    let base = dirs::state_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join(".local/state")))
        .context("could not determine XDG state directory")?;
    Ok(base.join("frolic"))
}

pub fn cache_dir() -> Result<PathBuf> {
    let base = dirs::cache_dir().context("could not determine XDG cache directory")?;
    Ok(base.join("frolic"))
}

pub fn registry_path() -> Result<PathBuf> {
    Ok(state_dir()?.join("repos"))
}

pub fn index_path() -> Result<PathBuf> {
    Ok(state_dir()?.join("index.json"))
}

pub fn roots_dir() -> Result<PathBuf> {
    Ok(state_dir()?.join("roots"))
}

pub fn ensure_dirs() -> Result<()> {
    create_dir_all(state_dir()?)?;
    create_dir_all(cache_dir()?)?;
    create_dir_all(roots_dir()?)?;
    Ok(())
}
