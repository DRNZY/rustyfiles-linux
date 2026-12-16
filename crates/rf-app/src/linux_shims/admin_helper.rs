//! Linux shim for the elevated helper (issue 2): UAC elevation, the helper's
//! own question and its shared-delete are Windows machinery. On Linux the
//! settings simply never offer the helper, and the scans that would ask it
//! fall back to the unprivileged walk.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use gpui_kit::*;

pub const OFFERED: bool = false;

/// Whether the helper is on: never, since it is not offered here.
pub static ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether turning the helper on would help: never, there is none to turn on.
pub static WOULD_HELP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Whether a set-up helper is older than this build: never, none is set up.
pub static OUTDATED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn check_version() {}

pub fn refresh_state() {}

pub fn note() -> Option<SharedString> {
    None
}

pub fn busy() -> bool {
    false
}

/// The unprivileged tree walk: the helper only ever sped this up.
pub fn fast_tree(root: &Path, cancel: &AtomicBool, progress: &rf_win::diskusage::Progress) -> Option<rf_win::diskusage::DiskTree> {
    rf_win::diskusage::fast_tree(root, cancel, progress)
}

pub fn save_shortcut(_path: &Path, _d: &rf_win::shortcut::Details) -> Result<(), String> {
    Err("shortcuts are not supported on Linux yet".to_string())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedDelete {
    Done,
    Declined,
    Failed,
    Unavailable,
}

pub fn delete_shared(_paths: &[PathBuf]) -> SharedDelete {
    SharedDelete::Unavailable
}

pub fn usb_stop(_letter: char) -> Result<String, String> {
    Err("drive letters do not exist on Linux".to_string())
}

pub fn usb_resume(_device_id: &str) -> Result<(), String> {
    Ok(())
}

pub(crate) fn eject_fake() -> bool {
    false
}

pub fn toggle(_on: bool, _cx: &mut App) {}
