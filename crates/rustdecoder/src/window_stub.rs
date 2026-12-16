//! Non-Windows stand-in for the video window (issue 2): the real one is a
//! flip-model swap chain in its own window, which Linux does not have. The
//! types keep the Windows shapes so the viewer compiles unchanged; opening
//! always fails, and the viewer falls back to its other routes.

use std::path::Path;

use crate::{Error, Result};

/// Where the video would be shown, as on Windows.
#[derive(Debug, Clone)]
pub enum Placement {
    TopLevel { title: String, width: u32, height: u32 },
    Popup { owner: isize, x: i32, y: i32, width: u32, height: u32 },
    Child { parent: isize, x: i32, y: i32, width: u32, height: u32 },
    Existing(isize),
}

#[derive(Debug, Clone)]
pub struct WindowOptions {
    pub background: [f32; 4],
    pub audio: bool,
    pub muted: bool,
    pub volume: f32,
    pub looping: bool,
    pub autoplay: bool,
    pub visible: bool,
    pub ring: usize,
}

impl Default for WindowOptions {
    fn default() -> Self {
        WindowOptions { background: [0.0, 0.0, 0.0, 1.0], audio: true, muted: false, volume: 1.0, looping: false, autoplay: true, visible: true, ring: 6 }
    }
}

/// What the render thread knows, for the UI, as on Windows.
#[derive(Debug, Clone, Default)]
pub struct WindowState {
    pub playing: bool,
    pub ended: bool,
    pub position: f64,
    pub duration: f64,
    pub picture: Option<f64>,
    pub audio_position: Option<f64>,
    pub has_audio: bool,
    pub audio_note: String,
    pub presented: u64,
    pub shown: u64,
    pub dropped: u64,
    pub late: u64,
    pub size: (u32, u32),
    pub video_size: (u32, u32),
    pub codec: &'static str,
    pub volume: f32,
    pub muted: bool,
    pub error: Option<String>,
    pub closed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowEvent {
    Click,
    DoubleClick,
    Wheel(i32),
    MouseMove,
    Leave,
    Closed,
}

/// A video window that never opens on this platform.
pub struct VideoWindow;

impl VideoWindow {
    pub fn open(_path: &Path, _place: Placement, _opts: WindowOptions) -> Result<VideoWindow> {
        Err(Error::Unsupported("the GPU video window is Windows-only"))
    }

    pub fn hwnd(&self) -> isize {
        0
    }

    pub fn play(&self) {}
    pub fn pause(&self) {}
    pub fn toggle(&self) {}
    pub fn seek(&self, _t: f64) {}
    pub fn seek_fraction(&self, _f: f64) {}
    pub fn set_volume(&self, _v: f32) {}
    pub fn set_muted(&self, _m: bool) {}
    pub fn set_looping(&self, _l: bool) {}
    pub fn set_background(&self, _rgba: [f32; 4]) {}
    pub fn redraw(&self) {}

    pub fn state(&self) -> WindowState {
        WindowState::default()
    }

    pub fn take_events(&self) -> Vec<WindowEvent> {
        Vec::new()
    }

    pub fn set_rect(&self, _x: i32, _y: i32, _width: u32, _height: u32) {}
    pub fn set_visible(&self, _visible: bool) {}
}
