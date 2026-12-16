//! Linux shim for the taskbar-button preview (issue 2): there is no Windows
//! taskbar to preview on. The `--bar-preview` entry point opens nothing.

use gpui_kit::*;

pub fn open(_cx: &mut App) {}
