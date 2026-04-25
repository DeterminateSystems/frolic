//! `frolic register <path>` — explicit registration. Optionally builds immediately
//! so the next `cd` is fast.

use anyhow::{Context, Result, anyhow};
use std::path::Path;
use std::process::Command;

use crate::{build, registry};

pub fn run(path: &Path, build_now: bool) -> Result<()> {
    let canon = path
        .canonicalize()
        .with_context(|| format!("path not found: {}", path.display()))?;
    if !canon.join("flake.nix").exists() {
        return Err(anyhow!("no flake.nix in {}", canon.display()));
    }

    let added = registry::add(&canon)?;
    if added {
        println!("registered {}", canon.display());
    } else {
        println!("already registered: {}", canon.display());
    }

    // Best-effort: nudge the daemon to rescan. Failure is fine; the daemon
    // may not be running, in which case the registry change is picked up
    // next time it starts.
    let _ = Command::new("pkill")
        .args(["-HUP", "-x", "frolicd"])
        .status();

    if build_now {
        build::build(&canon, false)?;
    }
    Ok(())
}
