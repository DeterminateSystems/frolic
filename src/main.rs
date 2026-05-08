use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod build;
mod paths;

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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Build { path } => build::build(&path),
    }
}
