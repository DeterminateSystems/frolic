//! `frolic envrc <path>` is a hidden subcommand called by `use_frolic`.
//!
//! Side-effects: registers the repo (idempotent).
//! Output: prints the absolute cache path on stdout if a cached script exists.
//! Exit status: 0 if cache present (path printed); 1 if no cache yet (cold path).

use anyhow::Result;
use std::path::Path;
use std::process::Command;
use std::{io::Write, process::exit};

use crate::{index, registry};

pub fn run(repo: &Path) -> Result<()> {
    let canon = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());

    // Implicit registration. If newly added, nudge the daemon so that it
    // starts watching this repo's flake files immediately.
    if registry::add(&canon)? {
        let _ = Command::new("pkill")
            .args(["-HUP", "-x", "frolicd"])
            .status();
    }

    if let Some(entry) = index::lookup(&canon)?
        && entry.cache_path.exists()
    {
        // Use raw stdout write to avoid a trailing newline; the bash
        // caller wants exactly the path.
        let mut out = std::io::stdout().lock();
        write!(out, "{}", entry.cache_path.display())?;
        return Ok(());
    }

    exit(1);
}
