//! Frolic

use anyhow::{Context, Result, anyhow};
use clap::{Parser, Subcommand};
use std::{
    fs::{read, rename, write},
    path::PathBuf,
};

use crate::{
    build::{cache_paths, input_hash},
    index::{Entry, now_secs},
};

mod build;
mod daemon;
mod envrc;
mod index;
mod paths;
mod registry;
mod status;

#[derive(Parser)]
#[command(
    name = "frolic",
    version,
    about = "❄️⚡ Materialize Nix dev shell scripts for lightning-fast direnv switches"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Add an entry directly to the index
    Add {
        /// Script store path
        script: PathBuf,

        /// Flake path (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Build the cached dev shell script for a flake.
    Build {
        /// Flake path (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Run the file-watcher daemon in the foreground
    ///
    /// On Linux you typically want this under a systemd user unit; on macOS,
    /// you want a launchd agent.
    Daemon,
    /// Force-rebuild the cached dev shell script, bypassing the hash check.
    Refresh {
        #[arg(short, long, default_value = ".")]
        path: PathBuf,
    },
    /// Show registered repos and the freshness of their caches.
    Status,
    /// Internal: intended for use only by the use_frolic script.
    /// Registers the repo and prints the cache path on stdout,
    /// or exits 1 if no cache exists yet.
    #[command(hide = true)]
    Load {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Add { script, path } => {
            let canon = path
                .canonicalize()
                .with_context(|| format!("repo not found: {}", path.display()))?;

            if !canon.join("flake.nix").exists() {
                return Err(anyhow!("no flake.nix in {}", canon.display()));
            }

            paths::ensure_dirs()?;
            let (cache_path, stamp_path, _) = cache_paths(&canon)?;

            let tmp = cache_path.with_extension("sh.tmp");

            let script_bytes =
                read(&script).with_context(|| format!("reading script at {}", script.display()))?;
            write(&tmp, &script_bytes)
                .with_context(|| format!("writing temp cache file at {}", tmp.display()))?;
            rename(&tmp, &cache_path)?;

            // Touch the stamp file last; that's the signal direnv watches for.
            write(&stamp_path, format!("{}\n", now_secs()))?;

            let new_hash = input_hash(&canon)?;

            let entry = Entry {
                cache_path: cache_path.clone(),
                stamp_path,
                input_hash: new_hash,
                built_at: index::now_secs(),
            };

            index::upsert(&canon, entry.clone())?;

            Ok(())
        }
        Cmd::Build { path } => {
            build::build(&path, false)?;
            Ok(())
        }
        Cmd::Daemon => daemon::run(),
        Cmd::Refresh { path } => {
            build::build(&path, true)?;
            eprintln!("frolic: cache refreshed; press Enter to load new env");
            Ok(())
        }
        Cmd::Status => status::run(),
        Cmd::Load { path } => envrc::run(&path),
    }
}
