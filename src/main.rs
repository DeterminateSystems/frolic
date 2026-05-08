//! Frolic

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod build;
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
    /// Internal: intended for use only by the use_frolic script.
    /// Registers the repo and prints the cache path on stdout,
    /// or exits 1 if no cache exists yet.
    #[command(hide = true)]
    Load {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    /// Show registered repos and the freshness of their caches.
    Status,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Build { path } => {
            build::build(&path)?;
            Ok(())
        }
        Cmd::Status => status::run(),
        Cmd::Load { path } => envrc::run(&path),
    }
}
