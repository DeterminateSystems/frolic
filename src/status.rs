//! `frolic status` — show registered repos and whether their cache is fresh.
//!
//! "fresh"   = cache exists and input hash matches current flake files.
//! "stale"   = cache exists but flake files have changed; daemon has not caught up.
//! "missing" = entry exists in index but cache file is gone.
//! "unbuilt" = registered but never built.
//! "orphan"  = built once but no longer registered.

use anyhow::Result;
use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::{build, index, registry};

pub fn run() -> Result<()> {
    let registry = registry::read()?;
    let index = index::read()?;

    if registry.is_empty() && index.is_empty() {
        println!(
            "no repos registered; add `use frolic` to a project's .envrc \
             or run `frolic register <path>`"
        );
        return Ok(());
    }

    let mut all: BTreeSet<PathBuf> = registry.iter().cloned().collect();
    all.extend(index.keys().cloned());

    println!("{:<60}  {:<8}  BUILT", "REPO", "STATUS");
    for repo in &all {
        let registered = registry.contains(repo);
        let entry = index.get(repo);
        let status = match (registered, entry) {
            (false, _) => "orphan",
            (true, None) => "unbuilt",
            (true, Some(e)) => {
                if !e.cache_path.exists() {
                    "missing"
                } else {
                    let current = build::input_hash(repo).unwrap_or_default();
                    if current == e.input_hash {
                        "fresh"
                    } else {
                        "stale"
                    }
                }
            }
        };
        let built = entry
            .map(|e| format_age(e.built_at))
            .unwrap_or_else(|| "-".to_string());
        println!("{:<60}  {:<8}  {}", repo.display(), status, built);
    }
    Ok(())
}

fn format_age(built_at: u64) -> String {
    let now = index::now_secs();
    if now < built_at {
        return "future".into();
    }
    let diff = now - built_at;
    if diff < 60 {
        format!("{}s ago", diff)
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86400)
    }
}
