use anyhow::Result;
use clap::Parser;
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
    /// Flake path (defaults to current directory)
    #[arg(default_value = ".")]
    path: PathBuf,
    /// devShell output to build (defaults to the flake's default devShell)
    #[arg(default_value = "default")]
    shell: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    build::build(&cli.path, &cli.shell)
}
