//! `--watch`: poll the modules directory and swap in a fresh module set
//! (with the downloaded modules, when the set has a library source).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use crate::module::load_modules;
use crate::web::SharedModules;

pub struct WatchConfig {
    /// How often the directory is fingerprinted.
    pub poll: Duration,
    /// How long the fingerprint must stay unchanged before reloading.
    pub settle: Duration,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(1),
            settle: Duration::from_millis(300),
        }
    }
}

/// Relative path, size and mtime of everything under the modules directory.
type Fingerprint = Vec<(PathBuf, u64, Option<SystemTime>)>;

fn fingerprint(root: &Path) -> Fingerprint {
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn walk(root: &Path, dir: &Path, out: &mut Fingerprint) {
    // An unreadable or vanished entry just drops out of the fingerprint,
    // which is itself a change worth reloading for.
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let path = e.path();
        let Ok(meta) = e.metadata() else { continue };
        let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
        out.push((rel, meta.len(), meta.modified().ok()));
        // `DirEntry::metadata` does not follow symlinks, so links are never descended.
        if meta.is_dir() {
            walk(root, &path, out);
        }
    }
}

async fn fingerprint_of(dir: &Path) -> Option<Fingerprint> {
    let dir = dir.to_path_buf();
    tokio::task::spawn_blocking(move || fingerprint(&dir))
        .await
        .ok()
}

/// Starts the background poller (the first fingerprint is taken on the
/// calling thread, a quick directory walk). Must be called inside a Tokio runtime.
/// A reload that finds problems is still swapped in, as at startup.
pub fn spawn(modules: Arc<SharedModules>, dir: PathBuf, cfg: WatchConfig) {
    // Taken before the task starts, so an edit made right after `spawn`
    // returns is still seen as a change.
    let mut seen = fingerprint(&dir);
    tokio::spawn(async move {
        // A library still on its first load is not swapped under it: a
        // change made meanwhile is seen by the first poll after it.
        modules.wait_loaded().await;
        loop {
            tokio::time::sleep(cfg.poll).await;
            let Some(mut now) = fingerprint_of(&dir).await else {
                continue;
            };
            if now == seen {
                continue;
            }
            // Debounce: wait until the tree has stopped changing.
            loop {
                tokio::time::sleep(cfg.settle).await;
                let Some(next) = fingerprint_of(&dir).await else {
                    break;
                };
                if next == now {
                    break;
                }
                now = next;
            }
            // The library's own source (downloads included), else `dir` alone.
            let (d, source) = (dir.clone(), modules.source().cloned());
            let Ok((loaded, errors)) = tokio::task::spawn_blocking(move || match source {
                Some(src) => {
                    let lib = src.load();
                    (lib.modules, lib.errors)
                }
                None => load_modules(&d),
            })
            .await
            else {
                continue;
            };
            for d in &errors {
                println!("{d}");
            }
            println!(
                "reloaded {} modules ({} problems)",
                loaded.len(),
                errors.len()
            );
            modules.swap(loaded, errors);
            seen = now;
        }
    });
}
