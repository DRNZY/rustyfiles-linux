//! Linux shim for the screen snip (issue 2): the capture plane is a Windows
//! desktop/duplication feature. The `--snip` argument is still recognised so
//! a window is never opened for it; it just captures nothing.

use std::time::Duration;

use gpui_kit::*;

use crate::settings::Settings;
use crate::theme::Palette;

pub const ARG: &str = "--snip";

pub fn is_arg(first: Option<&str>) -> bool {
    first == Some(ARG)
}

pub fn run_standalone(_cx: &mut App) {}

pub fn start_after(_wait: Duration, _cx: &mut App) {}

pub fn start(_cx: &mut App) {}

pub fn active(_cx: &App) -> bool {
    false
}

pub fn cancel(_cx: &mut App) {}

pub fn settings_cards(_p: &Palette, _s: &Settings) -> Vec<AnyElement> {
    Vec::new()
}
