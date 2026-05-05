//! Long-running file-watcher daemon.
//!
//! Reads the registry on startup and watches each repo's flake.nix and
//! flake.lock on SIGHUP and rebuilds in the foreground when they change.
//! SIGTERM and SIGINT exit cleanly.

use anyhow::Result;
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebounceEventResult, Debouncer, new_debouncer};
use signal_hook::consts::signal::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use crate::{build, registry};

enum Event {
    Changed(PathBuf),
    Rescan,
    Shutdown,
}

pub fn run() -> Result<()> {
    let (tx, rx) = mpsc::channel::<Event>();

    let watcher_tx = tx.clone();
    let mut debouncer: Debouncer<RecommendedWatcher> =
        new_debouncer(Duration::from_millis(0), move |res: DebounceEventResult| {
            if let Ok(events) = res {
                for ev in events {
                    let _ = watcher_tx.send(Event::Changed(ev.path));
                }
            }
        })?;

    spawn_signal_thread(tx.clone())?;

    let mut watched: HashSet<PathBuf> = HashSet::new();
    sync_repos(&mut debouncer, &mut watched)?;

    let num_watched = watched.len();
    let num_repos = registry::read()?.len();

    eprintln!(
        "frolic daemon: watching {} flake {} across {} {}",
        num_watched,
        if num_watched > 1 { "files" } else { "file" },
        num_repos,
        if num_repos > 1 { "repos" } else { "repo" },
    );

    for ev in rx {
        match ev {
            Event::Changed(path) => {
                let repos = registry::read()?;
                if let Some(repo) = repo_owning(&path, &repos) {
                    eprintln!("frolic daemon: change in {}, rebuilding", repo.display());
                    if let Err(e) = build::build(&repo, true) {
                        eprintln!(
                            "frolic daemon: rebuild of {} failed: {:#}",
                            repo.display(),
                            e
                        );
                    }
                }
            }
            Event::Rescan => {
                eprintln!("frolic daemon: rescanning registry");
                if let Err(e) = sync_repos(&mut debouncer, &mut watched) {
                    eprintln!("frolic daemon: rescan failed: {:#}", e);
                }
            }
            Event::Shutdown => {
                eprintln!("frolic daemon: shutting down");
                break;
            }
        }
    }
    Ok(())
}

fn spawn_signal_thread(tx: Sender<Event>) -> Result<()> {
    let mut sigs = Signals::new([SIGHUP, SIGTERM, SIGINT])?;
    std::thread::spawn(move || {
        for sig in sigs.forever() {
            match sig {
                SIGHUP => {
                    let _ = tx.send(Event::Rescan);
                }
                SIGTERM | SIGINT => {
                    let _ = tx.send(Event::Shutdown);
                    break;
                }
                _ => {}
            }
        }
    });
    Ok(())
}

fn sync_repos(
    debouncer: &mut Debouncer<RecommendedWatcher>,
    watched: &mut HashSet<PathBuf>,
) -> Result<()> {
    let repos = registry::read()?;

    // Drop watches for paths whose repo is no longer registered.
    let stale: Vec<PathBuf> = watched
        .iter()
        .filter(|p| !repos.iter().any(|r| p.starts_with(r)))
        .cloned()
        .collect();
    for p in stale {
        let _ = debouncer.watcher().unwatch(&p);
        watched.remove(&p);
    }

    // Add watches for newly registered repos and trigger an initial build
    // if the cache is missing or stale.
    for repo in &repos {
        if !repo.exists() {
            eprintln!(
                "frolic daemon: skipping {}: directory does not exist",
                repo.display()
            );
            continue;
        }

        // MAYBE: make the file list configurable
        for name in &["flake.nix", "flake.lock"] {
            let p = repo.join(name);
            if p.exists() && !watched.contains(&p) {
                match debouncer.watcher().watch(&p, RecursiveMode::NonRecursive) {
                    Ok(()) => {
                        watched.insert(p);
                    }
                    Err(e) => eprintln!("frolic daemon: cannot watch {}: {}", p.display(), e),
                }
            }
        }
        if let Err(e) = build::build(repo, false) {
            eprintln!(
                "frolic daemon: initial build of {} skipped: {:#}",
                repo.display(),
                e
            );
        }
    }
    Ok(())
}

fn repo_owning(path: &std::path::Path, repos: &BTreeSet<PathBuf>) -> Option<PathBuf> {
    // Find the longest registered repo path that is a prefix of `path`.
    repos
        .iter()
        .filter(|r| path.starts_with(r))
        .max_by_key(|r| r.components().count())
        .cloned()
}
