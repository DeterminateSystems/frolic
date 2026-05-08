use anyhow::{Context, Result, anyhow};
use std::fs::{rename, write};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::paths;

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

fn flake_ref(canon: &Path, shell: &str) -> String {
    let base = if let Some(root) = git_root(canon)
        && root != canon
    {
        let rel = canon.strip_prefix(&root).unwrap_or(canon);
        format!("path:{}?dir={}", root.display(), rel.display())
    } else {
        format!("path:{}", canon.display())
    };
    format!("{}#{}", base, shell)
}

pub fn build(shell: &str) -> Result<()> {
    let pwd = Path::new(".");

    let canon = pwd
        .canonicalize()
        .with_context(|| format!("repo not found: {}", pwd.display()))?;

    if !canon.join("flake.nix").exists() {
        return Err(anyhow!("no flake.nix in {}", canon.display()));
    }

    paths::ensure_direnv(&canon)?;

    let direnv = paths::direnv_dir(&canon);
    let (cache_path, stamp_path, profile_path) = (
        direnv.join(format!("frolic-{}.sh", shell)),
        direnv.join(format!("frolic-{}.stamp", shell)),
        direnv.join(format!("frolic-{}-profile", shell)),
    );

    eprintln!("frolic: building {}", canon.display());

    let output = Command::new("nix")
        .arg("print-dev-env")
        .arg("--profile")
        .arg(&profile_path)
        .arg(flake_ref(&canon, shell))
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

    // Atomic write so a partially flushed file is never sourced.
    let tmp = cache_path.with_extension("sh.tmp");
    write(&tmp, &output.stdout)
        .with_context(|| format!("writing temp cache file at {}", tmp.display()))?;
    rename(&tmp, &cache_path)?;

    // Touch the stamp file last; that's the signal direnv watches for.
    write(&stamp_path, b"")?;

    eprintln!("frolic: cached -> {}", cache_path.display());
    Ok(())
}
