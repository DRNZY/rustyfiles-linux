//! Linux shim for the pointer-motion blur (issue 2): it wakes on Windows Raw
//! Input, which Linux does not have. The argument is still recognised so the
//! entry point can exit quietly instead of opening a window for it.

use std::sync::atomic::AtomicBool;

use crate::settings::Settings;

pub fn is_arg(first: Option<&str>) -> bool {
    matches!(first, Some("--cursor-blur"))
}

pub fn run() -> i32 {
    0
}

pub static MAIN_OWNER: AtomicBool = AtomicBool::new(false);

pub fn params(s: &Settings) -> rf_win::cursor_blur::Params {
    rf_win::cursor_blur::Params {
        opacity: s.cursor_blur_opacity,
        length: s.cursor_blur_length,
        min_speed: s.cursor_blur_speed,
        hide: s.cursor_blur_hide,
        ..Default::default()
    }
}

pub fn sync(_s: &Settings) {}
