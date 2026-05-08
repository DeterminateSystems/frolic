use anyhow::Result;
use std::{
    fs::create_dir_all,
    path::{Path, PathBuf},
};

pub fn direnv_dir(repo: &Path) -> PathBuf {
    repo.join(".direnv")
}

pub fn ensure_direnv(repo: &Path) -> Result<()> {
    create_dir_all(direnv_dir(repo))?;
    Ok(())
}
