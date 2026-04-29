//! Frolic

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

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
