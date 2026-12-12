//! `atlas --pick`: opening a file prints its path to stdout and exits, so other
//! programs can use Atlas as a file chooser. Cancel = close the window, no output.

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub fn enable() {
    ACTIVE.store(true, Ordering::Relaxed);
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// In pick mode, print `paths` one per line and exit. Returns false otherwise.
pub fn finish(paths: &[PathBuf]) -> bool {
    if !is_active() || paths.is_empty() {
        return false;
    }
    let mut out = std::io::stdout().lock();
    for path in paths {
        let _ = writeln!(out, "{}", path.display());
    }
    let _ = out.flush();
    std::process::exit(0);
}
