//! The `build` subcommand invokes `nix print-dev-env`, writes the resulting Bash
//! script to the cache, registers a GC root via `--profile`, and updates the
//! Frolic index.
//!
//! Cheap key invalidation: Frolic hash flake.nix + flake.lock and short-circuit if
//! the hash matches what's already in the index. The `refresh` command bypasses this.

use anyhow::{Context, Result, anyhow};
use sha2::{Digest, Sha256};
use std::fs::{read, rename, write};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::index::{self, Entry};
use crate::paths;
use crate::registry;

fn git_root(path: &Path) -> Option<PathBuf> {
    let out = Command::new("git")
        .args([
            "-C",
            &path.to_string_lossy(),
            "rev-parse",
            "--show-toplevel",
        ])
        .output()
        .ok()?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        Some(PathBuf::from(s))
    } else {
        None
    }
}

fn flake_ref(canon: &Path) -> String {
    if let Some(root) = git_root(canon)
        && root != canon
    {
        let rel = canon.strip_prefix(&root).unwrap_or(canon);
        return format!("path:{}?dir={}", root.display(), rel.display());
    }
    format!("path:{}", canon.display())
}

/// Hash the key inputs. Currently only available for `flake.nix` and
/// `flake.lock`.
///
/// Length-prefixed so that `flake.nix="a"` + `flake.lock=""`, for example,
/// can't collide with `flake.nix=""` + `flake.lock="a"`.
pub fn input_hash(repo: &Path) -> Result<String> {
    let mut hasher = Sha256::new();

    if let Ok(bytes) = read(repo.join("flake.lock")) {
        hasher.update(b"flake.lock");
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }

    let mut nix_files: Vec<PathBuf> = walkdir::WalkDir::new(repo)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .filter(|p| p.extension().is_some_and(|e| e == "nix"))
        .filter(|p| !p.components().any(|c| c.as_os_str() == ".git"))
        .collect();

    nix_files.sort();

    for path in nix_files {
        let rel = path.strip_prefix(repo).unwrap_or(&path);
        let bytes = read(&path)?;
        hasher.update(rel.to_string_lossy().as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }

    Ok(hex::encode(hasher.finalize()))
}

/// Short stable identifier for a repo path used as the cache filename.
fn repo_key(repo: &Path) -> String {
    let mut hasher = Sha256::new();
    hasher.update(repo.to_string_lossy().as_bytes());
    hex::encode(&hasher.finalize()[..8])
}

pub fn cache_paths(repo: &Path) -> Result<(PathBuf, PathBuf, PathBuf)> {
    let canon = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let key = repo_key(&canon);
    let cache_path = paths::cache_dir()?.join(format!("{}.sh", key));
    let stamp_path = paths::cache_dir()?.join(format!("{}.stamp", key));
    let profile_path = paths::roots_dir()?.join(key);
    Ok((cache_path, stamp_path, profile_path))
}

pub fn build(repo: &Path, force: bool) -> Result<Entry> {
    let canon = repo
        .canonicalize()
        .with_context(|| format!("repo not found: {}", repo.display()))?;
    if !canon.join("flake.nix").exists() {
        return Err(anyhow!("no flake.nix in {}", canon.display()));
    }

    if registry::add(&canon)? {
        let _ = Command::new("pkill")
            .args(["-HUP", "-x", "frolicd"])
            .status();
    }

    let new_hash = input_hash(&canon)?;

    if !force
        && let Some(existing) = index::lookup(&canon)?
        && existing.input_hash == new_hash
        && existing.cache_path.exists()
    {
        return Ok(existing);
    }

    paths::ensure_dirs()?;
    let (cache_path, stamp_path, profile_path) = cache_paths(&canon)?;

    eprintln!("frolic: building {}", canon.display());

    // `nix print-dev-env --profile` makes Nix create a garbage collection root,
    // just like `nix-direnv` does
    let output = Command::new("nix")
        .arg("print-dev-env")
        .arg("--profile")
        .arg(&profile_path)
        .arg(flake_ref(&canon))
        .output()
        .context("failed to invoke `nix print-dev-env`; is nix installed and on PATH?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!(
            "nix print-dev-env failed (exit {}):\n{}",
            output.status.code().unwrap_or(-1),
            stderr.trim()
        ));
    }

    // Atomic write so a partially flushed file can never be sourced.
    let tmp = cache_path.with_extension("sh.tmp");
    write(&tmp, &output.stdout)
        .with_context(|| format!("writing temp cache file at {}", tmp.display()))?;
    rename(&tmp, &cache_path)?;

    // Touch the stamp file last; that's the signal direnv watches for.
    write(&stamp_path, format!("{}\n", index::now_secs()))?;

    let entry = Entry {
        cache_path: cache_path.clone(),
        stamp_path,
        input_hash: new_hash,
        built_at: index::now_secs(),
    };
    index::upsert(&canon, entry.clone())?;

    eprintln!("frolic: cached -> {}", cache_path.display());
    Ok(entry)
}
