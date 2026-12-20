use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};

use eframe::egui;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

/// Watches a single file's parent directory so live reload keeps working
/// even when editors perform atomic saves (delete/rename + recreate).
pub struct FileWatcher {
    _watcher: RecommendedWatcher,
    rx: Receiver<()>,
}

impl FileWatcher {
    /// Starts watching `target_path` by monitoring its parent directory.
    /// Requests an immediate egui repaint whenever a relevant change arrives.
    pub fn new(target_path: &Path, ctx: egui::Context) -> notify::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let target_name = target_path.file_name().map(|n| n.to_os_string());
        let watch_dir = target_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();

        let canonical_target = std::fs::canonicalize(target_path).ok();
        let fallback_target = absolutize_fallback(target_path);

        let mut watcher =
            notify::recommended_watcher(move |res: notify::Result<Event>| {
                let Ok(event) = res else {
                    return;
                };

                if !is_relevant_event_kind(&event.kind) {
                    return;
                }

                let matches_target = event.paths.iter().any(|p| {
                    if let Some(ref canon) = canonical_target {
                        if let Ok(ev_canon) = std::fs::canonicalize(p) {
                            return &ev_canon == canon;
                        }
                    }
                    if p == &fallback_target {
                        return true;
                    }
                    match (&target_name, p.file_name()) {
                        (Some(expected), Some(actual)) => expected == actual,
                        _ => false,
                    }
                });

                if matches_target {
                    let _ = tx.send(());
                    ctx.request_repaint();
                }
            })?;

        watcher.watch(&watch_dir, RecursiveMode::NonRecursive)?;

        Ok(Self {
            _watcher: watcher,
            rx,
        })
    }

    /// Drains pending file-change notifications and returns `true` if at least
    /// one change occurred since the last poll.
    pub fn take_changed(&self) -> bool {
        let mut changed = false;
        while self.rx.try_recv().is_ok() {
            changed = true;
        }
        changed
    }
}

fn is_relevant_event_kind(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    )
}

fn absolutize_fallback(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}
