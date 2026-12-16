//! Linux shim for Seer as the Space previewer (issue 2): Seer is a Windows
//! app reached over WM_COPYDATA, which Linux does not have. Space keeps its
//! own previewer here, and every Seer call is a no-op.

use std::path::{Path, PathBuf};

pub fn toggle(_path: &Path) -> bool {
    false
}

pub fn space(_path: PathBuf) {}

pub fn selection_is(_path: &Path) {}
