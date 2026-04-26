//! frolic — materialize Nix dev-shell scripts so direnv switches are instant.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod build;
mod daemon;
mod envrc;
mod index;
mod paths;
mod register;
mod registry;
mod status;

#[derive(Parser)]
#[command(
    name = "frolic",
    version,
    about = "Materialize Nix dev-shell scripts for instant direnv switches"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Build (or rebuild) the cached dev-shell script for a repo.
    Build {
        /// Repo path (defaults to current directory).
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Rebuild even if the input hash already matches.
        #[arg(short, long)]
        force: bool,
    },
    /// Run the file-watcher daemon in the foreground.
    ///
    /// On Linux you typically want this under a systemd user unit; on macOS,
    /// a launchd agent. See the README for example unit files.
    Daemon,
    /// Register a repo so the daemon will watch it.
    Register {
        /// Repo path (defaults to current directory).
        #[arg(default_value = ".")]
        path: PathBuf,
        /// Build immediately after registering.
        #[arg(short, long)]
        build: bool,
    },
    Refresh {
        #[arg(short, long, default_value = ".")]
        path: PathBuf,
    },
    /// Show registered repos and the freshness of their caches.
    Status,
    /// Internal: used by use_frolic. Registers the repo and prints the
    /// cache path on stdout, or exits 1 if no cache exists yet.
    #[command(hide = true)]
    Envrc {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Build { path, force } => {
            build::build(&path, force)?;
            Ok(())
        }
        Cmd::Daemon => daemon::run(),
        Cmd::Refresh { path } => {
            build::build(&path, true)?;
            eprintln!("frolic: cache refreshed; press Enter to load new env");
            Ok(())
        }
        Cmd::Register { path, build } => register::run(&path, build),
        Cmd::Status => status::run(),
        Cmd::Envrc { path } => envrc::run(&path),
    }
}
