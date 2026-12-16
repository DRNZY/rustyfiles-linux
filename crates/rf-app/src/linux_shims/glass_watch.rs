//! Linux shim for the popup glass watch (issue 2): there is no glass engine
//! behind a Linux popup, so every popup keeps its plain fill and the watch
//! settles immediately. `panel_fill` keeps the real values: a popup is never
//! see-through with nothing behind it.

use gpui_kit::*;

pub const RETRY_AFTER_MS: [u64; 3] = [5_000, 30_000, 120_000];

pub fn panel_fill(dark: bool, fallback: bool) -> Hsla {
    let (hexval, a) = match (dark, fallback) {
        (true, true) => (0x1C1C1E, 0.82),
        (false, true) => (0xF5F5F7, 0.86),
        (true, false) => (0x000000, 0.28),
        (false, false) => (0xFFFFFF, 0.45),
    };
    let mut c: Hsla = rgb(hexval).into();
    // no glass on Linux: the plain panel is all there ever is
    c.a = if fallback { 1.0 } else { a };
    c
}

pub fn dock_panel_fill(dark: bool, fallback: bool) -> Hsla {
    panel_fill(dark, fallback)
}

pub struct PopupGlass;

impl PopupGlass {
    pub fn start(_hwnd: isize, _dark: bool) -> PopupGlass {
        PopupGlass
    }

    pub fn start_panel(hwnd: isize, dark: bool) -> PopupGlass {
        Self::start(hwnd, dark)
    }

    pub fn start_panel_thin_rim(hwnd: isize, dark: bool, _rim_cap: f32) -> PopupGlass {
        Self::start(hwnd, dark)
    }

    pub fn start_panel_shaped(hwnd: isize, dark: bool, _shape: [f32; 4], _radius_px: f32) -> PopupGlass {
        Self::start(hwnd, dark)
    }

    pub fn start_dock_panel(hwnd: isize, dark: bool) -> PopupGlass {
        Self::start(hwnd, dark)
    }

    pub fn start_dock_panel_thin_rim(hwnd: isize, dark: bool, _rim_cap: f32) -> PopupGlass {
        Self::start(hwnd, dark)
    }

    pub fn start_dock_panel_shaped(hwnd: isize, dark: bool, _shape: [f32; 4], _radius_px: f32) -> PopupGlass {
        Self::start(hwnd, dark)
    }

    pub fn fallback(&self) -> bool {
        true
    }

    pub fn settled(&self) -> bool {
        true
    }

    pub fn release(&mut self) {}
}

pub fn watch<T: 'static>(_cx: &mut Context<T>, _glass: fn(&mut T) -> Option<&mut PopupGlass>) -> Task<()> {
    Task::ready(())
}
