//! Linux stand-in for the Windows GPUI platform layer (issue 2).
//!
//! Only the two surfaces rf-app touches exist here: the drag-and-drop hint
//! (which Windows effect the shell will show for a drag) and the hybrid
//! renderer's mode. On Linux GPUI draws with one backend and there is no
//! OLE drag effect to hint at, so every call is a no-op and every question
//! answers with the neutral default. Delete this crate when the real one
//! grows a Linux backend.

use std::sync::atomic::AtomicBool;

/// Smooth scrolling on/off, as the Windows layer keeps it.
pub static SMOOTH_SCROLL: AtomicBool = AtomicBool::new(true);

/// Keep the active (Fluent) look while a menu is open: the Windows layer's
/// switch for leaving the glass look alone during a menu.
pub static KEEP_ACTIVE_LOOK: AtomicBool = AtomicBool::new(false);

/// One look at the two loads and the last frame, as the Settings page shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoadSnapshot {
    pub gpu_percent: Option<f32>,
    pub cpu_percent: Option<f32>,
    pub last_frame_ms: f32,
}

/// Dark frame on/off: the compositor owns the frame on Linux.
pub fn set_frame_dark(_dark: Option<bool>) {}

pub mod dnd_hint {
    // DROPEFFECT values, as the Windows layer uses them.
    pub const NONE: u32 = 0;
    pub const COPY: u32 = 1;
    pub const MOVE: u32 = 2;
    pub const LINK: u32 = 4;

    pub fn set(_effect: u32) {}

    /// The effects the drag source allows: everything, nothing refuses here.
    pub fn allowed() -> u32 {
        COPY | MOVE | LINK
    }

    pub fn right_button() -> bool {
        false
    }

    pub fn set_virtual_reader<F>(_reader: F) {}

    pub fn set_drop_keeper<F>(_keeper: F) {}
}

pub mod hybrid {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum RendererMode {
        Auto,
        Gpu,
        Cpu,
    }

    pub fn mode() -> RendererMode {
        RendererMode::Auto
    }

    pub fn set_mode(_mode: RendererMode) {}

    pub fn switch_count() -> u64 {
        0
    }

    pub fn current_backend_label() -> &'static str {
        "GPU"
    }

    /// No device to time on Linux, so fast start never waits for one.
    pub fn gpu_device_ms() -> Option<u32> {
        None
    }

    pub fn set_fast_start(_asked: bool) {}

    pub fn set_auto_policy(_on: bool) {}

    pub fn watch_load(_on: bool) {}

    pub fn load_snapshot() -> super::LoadSnapshot {
        super::LoadSnapshot::default()
    }
}
