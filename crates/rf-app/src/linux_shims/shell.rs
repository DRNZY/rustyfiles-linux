//! Linux shim for our own shell (issue 2): Explorer replacement, taskbar
//! hiding, tray hosting and the keyboard hook are Windows shell features.
//! On Linux rustyfiles is only a window, so every lifecycle call here is a
//! no-op and every question answers "nothing is running".

use gpui_kit::*;

pub use rf_win::shellhost::ShellMode;

pub const ARG: &str = "--shell";

pub fn is_host_arg(first: Option<&str>) -> bool {
    matches!(first, Some(crate::dock::ARG) | Some(ARG))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostInfo {
    pub mode: ShellMode,
    pub requested: Option<ShellMode>,
}

pub mod cover {
    use gpui_kit::*;

    pub fn logical_bounds(rect: rf_core::desktop::geom::Rect, scale: f32) -> (f32, f32, f32, f32) {
        let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        (rect.left as f32 / s, rect.top as f32 / s, rect.width() as f32 / s, rect.height() as f32 / s)
    }

    pub fn logical_bounds_unused(_rect: rf_core::desktop::geom::Rect, _scale: f32) -> (f32, f32, f32, f32) {
        (0.0, 0.0, 0.0, 0.0)
    }

    pub fn is_same_display(_logical: (f32, f32, f32, f32), _m: &rf_win::dock::monitors::MonitorInfo) -> bool {
        false
    }

    pub fn only_these_left<T: PartialEq>(open: &[T], panels: &[T], covers: &[T]) -> bool {
        open.len() == panels.len() && panels.len() == covers.len()
    }

    pub fn window_ids(_cx: &App) -> Vec<WindowId> {
        Vec::new()
    }

    pub fn refresh_dock_windows(_cx: &mut App) {}

    pub fn on_settings(_cx: &mut App) {}

    pub fn recover_explorer_icons() {}

    pub fn shell_changed(_cx: &mut App) {}

    pub fn layout_changed(_cx: &mut App) {}

    pub fn stop(_cx: &mut App) {}
}

pub mod live {
    use gpui_kit::*;

    use super::ShellMode;

    pub fn current() -> Option<ShellMode> {
        None
    }

    pub fn holds_edges() -> bool {
        false
    }

    pub fn start(_cx: &mut App) {}

    pub fn on_shell_changed(_mode: ShellMode, _cx: &mut App) {}

    pub fn layout_changed(_cx: &mut App) {}

    pub fn stop(_cx: &mut App) {}
}

pub mod keylayer {
    use gpui_kit::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Role {
        Dock,
        Main,
    }

    pub fn on_settings(_cx: &mut App) {}

    pub fn watch_main(_cx: &mut App) {}

    pub fn watch(_cx: &mut App, _role: Role) {}

    pub fn shell_changed(_cx: &mut App) {}

    pub fn stop(_cx: &mut App) {}

    pub fn toggle_show_desktop() {}
}

pub mod taskbar_hide {
    use gpui_kit::*;

    pub fn band_changed(_band: Option<i32>, _cx: &App) {}

    pub fn other_bands_changed(_bands: Vec<(String, i32)>, _cx: &App) {}

    pub fn in_force(_cx: &App) -> bool {
        false
    }

    pub fn on_settings(_cx: &mut App) {}

    pub fn goes_first(_cx: &App) -> bool {
        false
    }

    pub fn fault(_cx: &App) -> Option<rf_win::taskbar_hide::Fault> {
        None
    }

    pub fn release_autohide_now() {}

    pub fn stop(_cx: &mut App) {}
}

pub mod theme {
    pub fn watch() {}
}

pub mod timing {
    pub fn mark(_step: &str) {}

    pub fn frame_begin() {}

    pub fn icon_pending(_name: &str) {}

    pub fn frame_done(_items: usize) {}
}

pub mod trayhost {
    use gpui_kit::*;

    pub fn on_settings(_cx: &mut App) {}

    pub fn stop(_cx: &mut App) {}
}

pub mod desktop {
    use gpui_kit::*;

    pub mod args {
        use std::path::PathBuf;

        pub const ARG: &str = "--desktop-preview";
        pub const ENV_DIR: &str = "RUSTYFILES_DESKTOP_DIR";

        #[derive(Clone, Debug, Default)]
        pub struct PreviewArgs {
            pub folder: Option<PathBuf>,
            pub writable: bool,
            pub monitor: Option<usize>,
            pub ignored: Vec<String>,
        }

        pub fn parse(args: &[String], env_dir: Option<&str>) -> PreviewArgs {
            let folder = env_dir.filter(|d| !d.is_empty()).map(PathBuf::from);
            PreviewArgs { folder, writable: args.iter().any(|a| a == "--writable"), monitor: None, ignored: Vec::new() }
        }
    }

    pub mod open {
        pub fn mark(_what: &str) {}
    }

    pub mod typeahead {
        use gpui_kit::*;
        use rf_core::entry::fold_case;

        pub const WINDOW_MS: u64 = 900;

        /// Type-to-select, same rules as the file list (see the Windows
        /// desktop's typeahead): pure, the clock is a parameter.
        #[derive(Debug, Clone, Default)]
        pub struct TypeSelect {
            text: String,
            last_ms: Option<u64>,
        }

        impl TypeSelect {
            pub fn key<T: PartialEq + Clone>(&mut self, ch: &str, now_ms: u64, items: &[(T, String)], cursor: Option<&T>) -> Option<T> {
                if ch.is_empty() || ch.chars().any(char::is_control) || items.is_empty() {
                    return None;
                }
                let fresh = self.last_ms.is_none_or(|t| now_ms.saturating_sub(t) > WINDOW_MS);
                if fresh {
                    self.text.clear();
                }
                self.text.push_str(&fold_case(ch));
                self.last_ms = Some(now_ms);
                let first = self.text.chars().next()?;
                let single_repeat = self.text.chars().count() > 1 && self.text.chars().all(|c| c == first);
                let needle = if single_repeat { first.to_string() } else { self.text.clone() };
                let at = cursor.and_then(|c| items.iter().position(|(id, _)| id == c));
                let n = items.len();
                let start = match at {
                    Some(c) if fresh || single_repeat => c + 1,
                    Some(c) => c,
                    None => 0,
                };
                (0..n).map(|k| &items[(start + k) % n]).find(|(_, name)| fold_case(name).starts_with(&needle)).map(|(id, _)| id.clone())
            }

            pub fn typing(&self, now_ms: u64) -> bool {
                !self.text.is_empty() && self.last_ms.is_some_and(|t| now_ms.saturating_sub(t) <= WINDOW_MS)
            }

            pub fn reset(&mut self) {
                self.text.clear();
                self.last_ms = None;
            }
        }

        pub fn on_settings(_cx: &mut App) {}

        pub fn stop(_cx: &mut App) {}
    }

    pub fn window_open(_cx: &App) -> bool {
        false
    }

    pub fn open_preview(_args: args::PreviewArgs, _cx: &mut App) {}
}

pub mod exits {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Exit {
        AnotherHost,
        StopMessage,
        RestartMessage,
        SwitchOff,
        SessionEnding,
        NoMonitor,
        NoIsland,
        IslandsClosed,
        Panic,
        RunReturned,
    }

    impl Exit {
        pub const ALL: [Exit; 10] = [
            Exit::AnotherHost,
            Exit::StopMessage,
            Exit::RestartMessage,
            Exit::SwitchOff,
            Exit::SessionEnding,
            Exit::NoMonitor,
            Exit::NoIsland,
            Exit::IslandsClosed,
            Exit::Panic,
            Exit::RunReturned,
        ];

        pub fn describe(self) -> &'static str {
            match self {
                Exit::AnotherHost => "another host answered",
                Exit::StopMessage => "stop message",
                Exit::RestartMessage => "restart message",
                Exit::SwitchOff => "dock switch off",
                Exit::SessionEnding => "session ending",
                Exit::NoMonitor => "no monitor",
                Exit::NoIsland => "no island",
                Exit::IslandsClosed => "islands closed",
                Exit::Panic => "panic",
                Exit::RunReturned => "run returned",
            }
        }
    }

    pub fn log_exit(_exit: Exit, _detail: &str) {}

    pub fn after_run() {}

    pub fn on_panic(_info: &std::panic::PanicHookInfo<'_>) {}
}

pub mod autoplay {
    pub fn arrived(_letter: char) {}
}

pub mod startup {
    pub fn run_once_per_sign_in() {}
}

pub mod lost_guard {
    /// There is no shell guard to lose on Linux.
    pub fn restart_if_lost() {}
}

pub mod probe {
    pub const ARG: &str = "--shell-probe";

    pub fn run() -> i32 {
        0
    }
}

pub mod switcher {
    use gpui_kit::*;

    pub const ARG: &str = "--switcher-preview";

    pub fn open_preview(_cx: &mut App) -> bool {
        false
    }
}

/// What the shell host found at its start: on Linux there is no shell
/// window to look at, so the desktop's own shell owns it (Beside).
pub fn note_host_start(_args: &[String]) -> HostInfo {
    HostInfo { mode: ShellMode::Beside, requested: None }
}
