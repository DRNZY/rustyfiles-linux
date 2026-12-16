//! Linux shim for the USB-stop hotkey (issue 2): drive letters and the
//! Windows hotkey hook do not exist here. The capture action stays reserved
//! so a keymap that names it never fires something else.

use gpui_kit::*;

use crate::settings::Settings;

pub const CAPTURE_ACTION: &str = "@usb-stop";

pub fn sync(_s: &Settings) {}

pub fn resync(_cx: &App) {}

pub fn release_for_capture() {}

pub fn problem() -> Option<rf_win::hotkey::HotkeyError> {
    None
}

pub fn init(_cx: &mut App) {}

pub fn toggle(_cx: &mut App) {}
