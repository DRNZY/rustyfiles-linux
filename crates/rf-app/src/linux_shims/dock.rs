//! Linux shim for the dock (issue 2): the dock is a Windows taskbar replacement,
//! so on Linux there is no dock process to start, stop or talk to. What remains
//! is the data the settings file keeps (the parts, the dock size, the menu
//! settings) and the no-op lifecycle calls the rest of the app makes. The
//! settings values keep their real names and meanings so a settings file
//! written on Windows reads the same here.

use std::path::Path;

use gpui_kit::*;

use crate::settings::Settings;

pub const ARG: &str = "--dock";

pub fn restart_requested() -> bool {
    false
}

/// No single instance on Linux: the dock process does not exist here.
pub struct InstanceGuard;

pub fn acquire() -> Option<(InstanceGuard, futures::channel::mpsc::UnboundedReceiver<String>)> {
    None
}

pub fn run(_messages: Option<futures::channel::mpsc::UnboundedReceiver<String>>, _cx: &mut App) {}

pub fn toggle_start(_cx: &mut App) -> bool {
    false
}

pub fn toggle_control_centre(_cx: &mut App) -> bool {
    false
}

pub fn toggle_notifications(_cx: &mut App) -> bool {
    false
}

pub fn open_system_menu(_cx: &mut App) -> bool {
    false
}

pub fn open_search(_cx: &mut App) -> bool {
    false
}

pub fn open_app_number(_n: usize, _cx: &mut App) {}

pub fn focus_tray_strip(_cx: &mut App) -> bool {
    false
}

pub fn is_fullscreen(_cx: &App) -> bool {
    false
}

/// The screen edge the dock sits on: the bottom, as always (nothing is reserved).
pub(crate) fn dock_edge(_cx: &App) -> rf_win::dock::layout::DockEdge {
    rf_win::dock::layout::DockEdge::Bottom
}

pub mod control {
    use super::Settings;

    pub const APP: &str = "rustyfiles-dock";

    pub fn is_running() -> bool {
        false
    }

    pub fn sync_process(_s: &Settings) {}

    pub fn stop_for_update() {}

    pub fn stop_now() -> bool {
        false
    }

    pub fn start_early(_s: &Settings) -> bool {
        false
    }

    pub fn tell_main_app(_s: &Settings) {}

    pub fn start_if_wanted(_s: &Settings) {}

    /// The dock menu's settings, as carried between the two processes. Kept
    /// field-for-field with the Windows dock so the encoding is the same.
    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    pub struct MenuSettings {
        status_hidden: Vec<String>,
        show_desktop: bool,
        tray_compact: bool,
        tray_two_rows: bool,
        tray_all_icons: bool,
        autohide: bool,
        lock_icons: bool,
        labels: bool,
        magnify: crate::settings::DockMagnify,
        hide_recycle_bin: bool,
        hide_downloads: bool,
        show_task_manager: bool,
    }

    impl MenuSettings {
        pub fn of(s: &Settings) -> Self {
            Self {
                status_hidden: s.dock_status_hidden.clone(),
                show_desktop: s.dock_show_desktop,
                tray_compact: s.dock_tray_compact,
                tray_two_rows: s.dock_tray_two_rows,
                tray_all_icons: s.dock_tray_all_icons,
                autohide: s.dock_autohide,
                lock_icons: s.dock_lock_icons,
                labels: s.dock_labels,
                magnify: s.dock_magnify,
                hide_recycle_bin: s.dock_hide_recycle_bin,
                hide_downloads: s.dock_hide_downloads,
                show_task_manager: s.dock_show_task_manager,
            }
        }

        pub fn apply(self, s: &mut Settings) {
            s.dock_status_hidden = self.status_hidden;
            s.dock_show_desktop = self.show_desktop;
            s.dock_tray_compact = self.tray_compact;
            s.dock_tray_two_rows = self.tray_two_rows;
            s.dock_tray_all_icons = self.tray_all_icons;
            s.dock_autohide = self.autohide;
            s.dock_lock_icons = self.lock_icons;
            s.dock_labels = self.labels;
            s.dock_magnify = self.magnify;
            s.dock_hide_recycle_bin = self.hide_recycle_bin;
            s.dock_hide_downloads = self.hide_downloads;
            s.dock_show_task_manager = self.show_task_manager;
        }

        pub fn encode(&self) -> String {
            format!("dock-menu-settings:{}", serde_json::to_string(self).unwrap_or_default())
        }

        pub fn decode(msg: &str) -> Option<Self> {
            serde_json::from_str(msg.trim().strip_prefix("dock-menu-settings:")?).ok()
        }
    }
}

pub mod parts {
    use super::Settings;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Part {
        Desktop,
        Taskbar,
        WinKey,
        Switcher,
        TrayHost,
        VolumeKeys,
    }

    impl Part {
        pub const ALL: [Part; 6] = [Part::Desktop, Part::Taskbar, Part::WinKey, Part::Switcher, Part::TrayHost, Part::VolumeKeys];

        pub fn field(self) -> &'static str {
            match self {
                Part::Desktop => "shell_desktop_cover",
                Part::Taskbar => "shell_hide_taskbar",
                Part::WinKey => "shell_win_key",
                Part::Switcher => "shell_own_switcher",
                Part::TrayHost => "shell_tray_host",
                Part::VolumeKeys => "shell_volume_keys",
            }
        }

        pub fn token(self) -> &'static str {
            match self {
                Part::Desktop => "desktop",
                Part::Taskbar => "taskbar",
                Part::WinKey => "winkey",
                Part::Switcher => "switcher",
                Part::TrayHost => "tray",
                Part::VolumeKeys => "volume-keys",
            }
        }

        pub fn from_token(token: &str) -> Option<Part> {
            Part::ALL.into_iter().find(|p| p.token() == token)
        }

        pub fn from_field(name: &str) -> Option<Part> {
            Part::ALL.into_iter().find(|p| p.field() == name)
        }

        pub fn own_value(self, s: &Settings) -> bool {
            match self {
                Part::Desktop => s.shell_desktop_cover,
                Part::Taskbar => s.shell_hide_taskbar,
                Part::WinKey => s.shell_win_key,
                Part::Switcher => s.shell_own_switcher,
                Part::TrayHost => s.shell_tray_host,
                Part::VolumeKeys => s.shell_volume_keys,
            }
        }

        pub fn set_own_value(self, s: &mut Settings, on: bool) {
            match self {
                Part::Desktop => s.shell_desktop_cover = on,
                Part::Taskbar => s.shell_hide_taskbar = on,
                Part::WinKey => s.shell_win_key = on,
                Part::Switcher => s.shell_own_switcher = on,
                Part::TrayHost => s.shell_tray_host = on,
                Part::VolumeKeys => s.shell_volume_keys = on,
            }
        }

        // English in both places: this shim is Linux-only and its strings have
        // no Turkish original yet.
        pub fn label(self) -> &'static str {
            match self {
                Part::Desktop => "desktop",
                Part::Taskbar => "hide the taskbar",
                Part::WinKey => "Windows key",
                Part::Switcher => "Alt+Tab",
                Part::TrayHost => "tray icons",
                Part::VolumeKeys => "volume and media keys",
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Why {
        GuardMissing,
        GuardNotConfirmed,
        GuardLost,
        RecordNotSaved,
        HookRefused,
        NotStarted,
    }

    impl Why {
        pub fn token(self) -> &'static str {
            match self {
                Why::GuardMissing => "guard-missing",
                Why::GuardNotConfirmed => "guard-not-confirmed",
                Why::GuardLost => "guard-lost",
                Why::RecordNotSaved => "record-not-saved",
                Why::HookRefused => "hook-refused",
                Why::NotStarted => "not-started",
            }
        }

        pub fn from_token(token: &str) -> Option<Why> {
            [Why::GuardMissing, Why::GuardNotConfirmed, Why::GuardLost, Why::RecordNotSaved, Why::HookRefused, Why::NotStarted]
                .into_iter()
                .find(|w| w.token() == token)
        }

        pub fn line(self, part: Part) -> String {
            format!("{} could not start", part.label())
        }
    }

    pub fn failure_lines(failures: &[(Part, Why)]) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        for &(part, why) in failures {
            let line = why.line(part);
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
        lines
    }

    pub fn hold_on_as_shell(_s: &mut Settings) {}

    /// No part runs on Linux: there is no shell to cover, hide or hook.
    pub fn runs(_s: &Settings, _part: Part) -> bool {
        false
    }

    pub fn run_flags(_s: &Settings) -> [bool; 6] {
        [false; 6]
    }

    pub fn held_off(_s: &Settings) -> Vec<Part> {
        Vec::new()
    }

    pub fn clear_overrides(_s: &mut Settings) {}

    pub fn held_off_line(_s: &Settings) -> Option<String> {
        None
    }

    pub fn switch_title() -> &'static str {
        "Shell parts"
    }

    pub fn switch_description() -> &'static str {
        "These parts belong to the Windows shell and do not run on Linux"
    }

    pub fn keyboard_warning() -> &'static str {
        ""
    }

    pub fn taskbar_warning() -> &'static str {
        ""
    }

    pub fn desktop_comes_with_the_dock() -> &'static str {
        ""
    }

    pub fn clear_button() -> &'static str {
        "Clear"
    }
}

pub mod parts_status {
    use gpui_kit::App;

    use super::parts::Part;

    /// Why a part is not running, as the parts module names it.
    pub use super::parts::Why;

    pub fn note(_part: Part, _why: Option<Why>) {}

    pub fn poll(_cx: &mut App) {}

    pub fn cached() -> Vec<(Part, Why)> {
        Vec::new()
    }

    pub fn start(_cx: &mut App) {}

    pub fn stop() {}
}

pub mod size_pref {
    use std::fmt;

    use serde::de::{self, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    /// Settings -> Dock: how big the dock is, in thousandths of the default.
    /// Same range, names and arithmetic as the Windows dock (500..=1500).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct DockSizePref(u16);

    pub const START: u16 = 850;

    fn clamp(v: u16) -> u16 {
        v.clamp(500, 1500)
    }

    fn legacy_name(permille: u16) -> Option<&'static str> {
        match permille {
            850 => Some("small"),
            1000 => Some("medium"),
            1200 => Some("large"),
            1400 => Some("xlarge"),
            _ => None,
        }
    }

    fn from_legacy_name(name: &str) -> Option<u16> {
        match name {
            "small" => Some(850),
            "medium" => Some(1000),
            "large" => Some(1200),
            "xlarge" => Some(1400),
            _ => None,
        }
    }

    impl Default for DockSizePref {
        fn default() -> Self {
            DockSizePref(START)
        }
    }

    impl DockSizePref {
        pub fn from_permille(permille: u16) -> DockSizePref {
            DockSizePref(clamp(permille))
        }

        pub fn from_number(v: f64) -> DockSizePref {
            if v.is_nan() {
                return DockSizePref::default();
            }
            DockSizePref(clamp((v * 1000.0).round().clamp(500.0, 1500.0) as u16))
        }

        pub fn permille(self) -> u16 {
            self.0
        }

        pub fn factor(self) -> f32 {
            f32::from(self.0) / 1000.0
        }

        pub fn position(self) -> u8 {
            ((self.0.saturating_sub(500)) / 50).min(20) as u8
        }

        pub fn at_position(position: u8) -> DockSizePref {
            DockSizePref(500 + 50 * u16::from(position.min(20)))
        }

        pub fn percent_text(self, turkish: bool) -> String {
            if turkish { format!("%{}", self.0 / 10) } else { format!("{}%", self.0 / 10) }
        }
    }

    pub fn side_permille(same: bool, side_size: u8, dock_size: DockSizePref) -> u16 {
        if same || side_size == 0 { dock_size.permille() } else { clamp(u16::from(side_size) * 10) }
    }

    /// No band is reserved on Linux: no dock island takes screen edge.
    pub fn band_thickness_for(_unit: f32, _side_unit: f32, _vertical: bool, _thin: bool) -> i32 {
        0
    }

    impl Serialize for DockSizePref {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            match legacy_name(self.0) {
                Some(name) => s.serialize_str(name),
                None => s.serialize_f64(f64::from(self.0) / 1000.0),
            }
        }
    }

    struct SizeVisitor;

    impl Visitor<'_> for SizeVisitor {
        type Value = DockSizePref;

        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
            f.write_str("a number from 0.5 to 1.5, or small, medium, large or xlarge")
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<DockSizePref, E> {
            Ok(from_legacy_name(v).map_or_else(DockSizePref::default, DockSizePref))
        }

        fn visit_f64<E: de::Error>(self, v: f64) -> Result<DockSizePref, E> {
            Ok(DockSizePref::from_number(v))
        }

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<DockSizePref, E> {
            Ok(DockSizePref::from_number(v as f64))
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<DockSizePref, E> {
            Ok(DockSizePref::from_number(v as f64))
        }
    }

    impl<'de> Deserialize<'de> for DockSizePref {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            d.deserialize_any(SizeVisitor)
        }
    }
}

pub mod size_slider {
    use gpui_kit::*;

    use crate::settings::Settings;
    use crate::theme::Palette;

    pub fn control(_p: &Palette, _s: &Settings, _cx: &mut App) -> AnyElement {
        div().into_any_element()
    }
}

pub mod side_card {
    use gpui_kit::*;

    use crate::settings::Settings;
    use crate::theme::Palette;

    pub fn card(_p: &Palette, _s: &Settings, _cx: &mut App) -> AnyElement {
        div().into_any_element()
    }
}

pub mod weather_card {
    use gpui_kit::*;

    use crate::settings::Settings;
    use crate::theme::Palette;

    pub fn cards(_p: &Palette, _s: &Settings) -> Vec<AnyElement> {
        Vec::new()
    }
}

pub mod cc_card {
    use gpui_kit::*;

    use crate::settings::Settings;
    use crate::theme::Palette;

    pub(crate) fn card(_p: &Palette, _s: &Settings, _live: bool) -> Div {
        div()
    }
}

pub mod status_card {
    use gpui_kit::*;

    use crate::settings::Settings;
    use crate::theme::Palette;

    pub(crate) fn card(_p: &Palette, _s: &Settings, _live: bool) -> Div {
        div()
    }
}

pub mod actions {
    use std::path::Path;

    pub fn show_in_folder_args(path: &Path) -> Vec<String> {
        vec![path.to_string_lossy().into_owned()]
    }

    pub fn run_rustyfiles(args: Vec<String>) {
        // Opening our own windows from the dock does not exist here; launching
        // the same binary with the folder is the honest subset.
        let exe = std::env::current_exe().unwrap_or_default();
        let _ = std::process::Command::new(exe).args(&args).spawn();
    }
}

pub mod look {
    use crate::theme::Palette;

    pub fn plain() -> bool {
        false
    }

    pub fn set_plain(_on: bool) {}

    pub fn opacity() -> Option<u8> {
        None
    }

    pub fn set_opacity(_v: Option<u8>) {}

    pub fn follows_app_theme() -> bool {
        true
    }

    pub fn set_follows_app_theme(_on: bool) {}

    /// No glass engine on Linux: popups always take the themed surface.
    pub fn popup_no_glass() -> bool {
        true
    }

    pub fn set_popup_no_glass(_on: bool) {}

    pub fn app_theme(system_dark: bool) -> Palette {
        if system_dark { Palette::dark() } else { Palette::light() }
    }

    pub fn solid_bar_rgb(p: &Palette) -> (u32, u32) {
        let c: gpui_kit::Rgba = p.card_bg.into();
        let rgb = ((c.r.clamp(0.0, 1.0) * 255.0).round() as u32) << 16
            | ((c.g.clamp(0.0, 1.0) * 255.0).round() as u32) << 8
            | ((c.b.clamp(0.0, 1.0) * 255.0).round() as u32);
        (rgb, 255)
    }
}

pub mod own_pins {
    use std::path::PathBuf;

    use gpui_kit::App;

    pub fn pin_desktop_path(_path: PathBuf, _is_dir: bool, _name: String, _cx: &mut App) {}

    pub fn pin_desktop_virtual(_kind: rf_core::desktop::virtuals::VirtualKind, _name: String, _cx: &mut App) {}
}

pub mod panel_parts {
    /// Opening a Windows settings page has no Linux twin: hand the URI to the
    /// desktop's opener and let it say no if it wants to.
    pub fn open_uri(uri: &'static str) {
        let _ = std::process::Command::new("xdg-open").arg(uri).spawn();
    }
}

pub mod drop_hint {
    use gpui_kit::App;

    pub fn set(_on: bool, _cx: &mut App) {}

    pub fn is_on(_cx: &App) -> bool {
        false
    }
}

pub mod tray_feed {}

/// The `--show-in-folder` helper the actions module hands out (path only).
pub fn show_in_folder_args(path: &Path) -> Vec<String> {
    actions::show_in_folder_args(path)
}
