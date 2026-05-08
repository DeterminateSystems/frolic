use anyhow::Result;
use clap::Parser;

mod build;
mod paths;

#[derive(Parser)]
#[command(
    name = "frolic",
    version,
    about = "❄️⚡ Materialize Nix dev shell scripts for lightning-fast direnv switches"
)]
struct Cli {
    /// devShell output to build (defaults to the flake's default devShell)
    #[arg(default_value = "default")]
    shell: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    build::build(&cli.shell)
}
