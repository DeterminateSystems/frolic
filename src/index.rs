//! The index is the daemon's persisted promise: "this repo's Bash script lives here."
//!
//! `use_frolic` reads it on every `cd`. The daemon is the only writer and updates
//! atomically (write-then-rename) so that partial states are never visible.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::paths;

const PATH_EXTENSION: &str = "tmp";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    /// Absolute path to the cached bash script.
    pub cache_path: PathBuf,
    /// Sentinel file that we `touch` on rebuild so that direnv re-sources.
    pub stamp_path: PathBuf,
    /// Hex sha256 of (flake.nix, flake.lock) at build time.
    pub input_hash: String,
    /// Unix epoch seconds when the cache was last written.
    pub built_at: u64,
}

pub type Index = BTreeMap<PathBuf, Entry>;

pub fn read() -> Result<Index> {
    let path = paths::index_path()?;
    if !path.exists() {
        return Ok(Index::new());
    }
    let contents = fs::read_to_string(&path)?;
    if contents.trim().is_empty() {
        return Ok(Index::new());
    }
    Ok(serde_json::from_str(&contents)?)
}

pub fn write(idx: &Index) -> Result<()> {
    paths::ensure_dirs()?;
    let path = paths::index_path()?;
    let tmp = path.with_extension(PATH_EXTENSION);
    let s = serde_json::to_string_pretty(idx)?;
    fs::write(&tmp, s)?;
    fs::rename(tmp, path)?;
    Ok(())
}

pub fn upsert(repo: &Path, entry: Entry) -> Result<()> {
    let canon = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let mut idx = read()?;
    idx.insert(canon, entry);
    write(&idx)
}

pub fn lookup(repo: &Path) -> Result<Option<Entry>> {
    let canon = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    Ok(read()?.get(&canon).cloned())
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
