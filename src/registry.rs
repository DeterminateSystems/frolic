//! Registry of repos that have been seen by `use_frolic` or registered explicitly.
//!
//! Stored as a newline-delimited file at `$XDG_STATE_HOME/frolic/repos` to make it
//! trivial to inspect, edit, or back up.

use anyhow::Result;
use std::collections::BTreeSet;
use std::fs::{File, read_to_string, rename};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::paths;

pub fn read() -> Result<BTreeSet<PathBuf>> {
    let path = paths::registry_path()?;
    if !path.exists() {
        return Ok(BTreeSet::new());
    }
    let contents = read_to_string(&path)?;
    Ok(contents
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect())
}

/// Add a repo to the registry. Returns `true` if it was newly added.
pub fn add(repo: &Path) -> Result<bool> {
    let canon = canonical(repo);
    let mut set = read()?;
    if set.contains(&canon) {
        return Ok(false);
    }
    set.insert(canon);
    write(&set)?;
    Ok(true)
}

/// Remove a repo from the registry. Returns `true` if it was present.
#[allow(unused)]
pub fn remove(repo: &Path) -> Result<bool> {
    let canon = canonical(repo);
    let mut set = read()?;
    if !set.remove(&canon) {
        return Ok(false);
    }
    write(&set)?;
    Ok(true)
}

fn write(set: &BTreeSet<PathBuf>) -> Result<()> {
    paths::ensure_dirs()?;
    let path = paths::registry_path()?;
    let tmp = path.with_extension("tmp");
    let mut f = File::create(&tmp)?;
    for p in set {
        writeln!(f, "{}", p.display())?;
    }
    f.sync_all()?;
    rename(tmp, path)?;
    Ok(())
}

fn canonical(repo: &Path) -> PathBuf {
    repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf())
}
