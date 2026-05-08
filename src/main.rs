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
        /// devShell output to build (defaults to the flake's default devShell)
        #[arg(long)]
        shell: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Build { path, shell } => build::build(&path, shell.as_deref()),
    }
}
