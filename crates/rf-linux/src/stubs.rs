//! Clean no-op / data-only Linux stubs for Windows-specific shell, registry, COM, and Explorer modules.
#![allow(dead_code, unused_variables)]

pub mod activate {
    use std::time::Duration;
    pub const ACTIVATION_WAIT: Duration = Duration::from_millis(600);
    pub fn packaged(_aumid: &str, _args: &str) -> anyhow::Result<()> { Ok(()) }
}

pub mod app_icon {
    use std::path::PathBuf;
    pub fn candidates() -> Vec<PathBuf> { Vec::new() }
    pub fn apply(_wanted: Option<&str>) -> usize { 0 }
    pub fn apply_to_windows(_wanted: Option<&str>) -> usize { 0 }
}

pub mod apps_direct {}

pub mod appvolume {
    /// One app's sound level (0.0 to 1.0, and whether muted), as on Windows: there are no per-app audio sessions to
    /// read or turn on Linux yet, so [`nudge`] never produces one.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Level {
        pub volume: f32,
        pub muted: bool,
    }

    impl Level {
        /// The level as the number a volume mixer shows (0 to 100).
        pub fn percent(&self) -> i32 {
            (self.volume.clamp(0.0, 1.0) * 100.0).round() as i32
        }
    }

    /// Turns the app's level by `notches` and returns it now, as on Windows: `None` when the app has no sound session,
    /// which is always here, so nothing is changed and the wheel does nothing.
    pub fn nudge(_app_windows: &[isize], _all_windows: &[isize], _notches: i32) -> Option<Level> { None }

    pub fn wheel_lines() -> u32 { 3 }
    pub fn notches_of_lines(lines: f32, lines_per_notch: u32) -> f32 {
        lines / lines_per_notch.max(1) as f32
    }
}

pub mod bench {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
    pub enum AppKind {
        Rustyfiles,
        Explorer,
        Files,
        FilePilot,
        Arke,
        ExplorerPlusPlus,
        DoubleCommander,
        Sigma,
    }
    impl AppKind {
        pub fn name(self) -> &'static str {
            match self {
                AppKind::Rustyfiles => "rustyfiles",
                AppKind::Explorer => "Explorer",
                AppKind::Files => "Files",
                AppKind::FilePilot => "File Pilot",
                AppKind::Arke => "Arke",
                AppKind::ExplorerPlusPlus => "Explorer++",
                AppKind::DoubleCommander => "Double Commander",
                AppKind::Sigma => "Sigma",
            }
        }
        pub fn titles_its_folder(self) -> bool { true }
        pub fn opens_a_folder(self) -> bool { !matches!(self, AppKind::Sigma) }
    }

    #[derive(Debug, Clone)]
    pub struct App {
        pub kind: AppKind,
        pub exe: PathBuf,
        pub env: Vec<(String, String)>,
    }

    #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
    pub struct OpenResult {
        pub settled_ms: f64,
        pub window_ms: f64,
        pub cpu_ms: f64,
        pub ram: u64,
        pub peak_ram: u64,
        #[serde(default)]
        pub private: u64,
        #[serde(default)]
        pub private_ws: u64,
        pub shared: bool,
        pub timed_out: bool,
        pub changes: Vec<f64>,
        pub process: String,
        #[serde(default, skip_serializing)]
        pub pid: u32,
    }

    #[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
    pub struct Machine {
        pub cpu: String,
        pub cores: u32,
        pub ram_gb: u32,
        pub windows: String,
        pub disk: String,
    }

    #[derive(Debug, Clone)]
    pub struct Picture {
        pub width: u32,
        pub height: u32,
        pub rgba: Vec<u8>,
        pub png: Vec<u8>,
    }

    #[derive(Debug, Clone, Default)]
    pub struct InProcess {
        pub ms: f64,
        pub cpu_ms: f64,
        pub extra_mb: f64,
    }

    pub fn detect() -> Vec<App> { Vec::new() }
    pub fn machine(_test_dir: &Path) -> Machine {
        Machine {
            cpu: String::new(),
            cores: std::thread::available_parallelism().map_or(4, |n| n.get() as u32),
            ram_gb: 0,
            windows: "Linux".into(),
            disk: String::new(),
        }
    }
    pub fn measure_open(_app: &App, _folder: &Path, _timeout: Duration, _cancel: &AtomicBool) -> anyhow::Result<OpenResult> {
        anyhow::bail!("benchmark not supported on Linux")
    }
    pub fn shell_copy_quiet(sources: &[PathBuf], dest_dir: &Path) -> anyhow::Result<()> {
        crate::fileops::shell_copy(sources, dest_dir, 0)
    }
    pub fn render_card(_svg: &str, _scale: f32, _fonts: &'static [&'static [u8]]) -> anyhow::Result<Picture> {
        anyhow::bail!("not supported")
    }
    pub fn close_test_windows() -> usize { 0 }
    pub fn end_process(_pid: u32, _exe: &Path) -> bool { false }
    pub fn exe_version(_exe: &Path) -> Option<String> { None }
    pub fn measure_in_process<T>(f: impl FnOnce() -> T) -> (T, InProcess) {
        let t0 = std::time::Instant::now();
        let v = f();
        (v, InProcess { ms: t0.elapsed().as_secs_f64() * 1000.0, cpu_ms: 0.0, extra_mb: 0.0 })
    }
}

pub mod cert {
    use std::path::Path;
    #[derive(Debug, Clone, Default)]
    pub struct CertInfo {
        pub subject: String,
        pub issuer: String,
        pub not_before: i64,
        pub not_after: i64,
    }
    pub fn info(_path: &Path) -> Option<CertInfo> { None }
}

pub mod compat {
    use std::path::Path;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Mode { Win95, Win98, WinXpSp2, WinXpSp3, Vista, VistaSp1, VistaSp2, Win7, Win8 }
    impl Mode {
        pub const ALL: [Mode; 9] = [Mode::Win95, Mode::Win98, Mode::WinXpSp2, Mode::WinXpSp3, Mode::Vista, Mode::VistaSp1, Mode::VistaSp2, Mode::Win7, Mode::Win8];
        pub fn layer(self) -> &'static str { "" }
        pub fn label(self) -> &'static str { "" }
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Color { C256, C16Bit }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Dpi { Application, System, SystemEnhanced }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct Compat {
        pub mode: Option<Mode>,
        pub color: Option<Color>,
        pub res_640: bool,
        pub disable_fso: bool,
        pub run_as_admin: bool,
        pub register_restart: bool,
        pub legacy_icc: bool,
        pub dpi: Option<Dpi>,
        pub other: Vec<String>,
    }
    pub fn read(_exe: &Path) -> Compat { Compat::default() }
    pub fn read_all_users(_exe: &Path) -> Compat { Compat::default() }
    pub fn write(_exe: &Path, _c: &Compat) -> anyhow::Result<()> { Ok(()) }
}

pub mod ctxmenu {
    use std::path::{Path, PathBuf};
    pub const MAX_DEFERRED: usize = 4;

    #[derive(Clone)]
    pub struct ShellIcon {
        pub width: u32,
        pub height: u32,
        pub bgra: Vec<u8>,
        pub monochrome: bool,
    }

    #[derive(Clone)]
    pub struct ShellItem {
        pub id: u32,
        pub label: String,
        pub hint: Option<String>,
        pub mnemonic: Option<char>,
        pub verb: String,
        pub icon: Option<ShellIcon>,
        pub enabled: bool,
        pub separator: bool,
        pub children: Vec<ShellItem>,
        pub deferred: Option<u8>,
    }

    #[derive(Clone)]
    pub struct ExtraItem {
        pub id: u32,
        pub label: String,
        pub enabled: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum MenuOutcome {
        Dismissed,
        Rename,
        Invoked(String),
        Custom(u32),
        OpenLocation(PathBuf),
        NewFolder,
    }

    #[derive(Clone)]
    pub enum ShellTarget {
        Items(Vec<PathBuf>),
        One(PathBuf),
        Background(PathBuf),
    }

    pub fn parse_label(s: &str) -> (String, Option<String>, Option<char>) {
        (s.replace('&', ""), None, None)
    }
    pub fn build(_owner: isize, _target: &ShellTarget, _extended: bool) -> anyhow::Result<(u64, Vec<ShellItem>)> {
        Ok((0, Vec::new()))
    }
    pub fn build_deferring(_owner: isize, _target: &ShellTarget) -> anyhow::Result<(u64, Vec<ShellItem>)> {
        Ok((0, Vec::new()))
    }
    pub fn fill_deferred(_session: u64) -> anyhow::Result<Vec<(u8, Vec<ShellItem>)>> {
        Ok(Vec::new())
    }
    pub fn invoke(_owner: isize, _session: u64, _id: u32, _screen: (i32, i32)) -> anyhow::Result<MenuOutcome> {
        Ok(MenuOutcome::Dismissed)
    }
    pub fn release(_session: u64) {}
    pub fn invoke_verb(_owner: isize, _target: &ShellTarget, _verb: &str, _screen: (i32, i32)) -> anyhow::Result<()> {
        Ok(())
    }
    pub fn show_for_items(_owner: isize, _paths: &[PathBuf], _pt: (i32, i32), _extended: bool, _extras: &[ExtraItem]) -> anyhow::Result<MenuOutcome> {
        Ok(MenuOutcome::Dismissed)
    }
    pub fn show_for_one(_owner: isize, _path: &Path, _pt: (i32, i32), _extended: bool, _extras: &[ExtraItem]) -> anyhow::Result<MenuOutcome> {
        Ok(MenuOutcome::Dismissed)
    }
    pub fn show_for_background(_owner: isize, _dir: &Path, _pt: (i32, i32), _extended: bool, _extras: &[ExtraItem]) -> anyhow::Result<MenuOutcome> {
        Ok(MenuOutcome::Dismissed)
    }
    pub fn show_simple(_owner: isize, _pt: (i32, i32), _extras: &[ExtraItem]) -> Option<u32> {
        None
    }
}

pub mod default_fm {
    use std::path::PathBuf;

    pub const APP_NAME: &str = "rustyfiles";
    pub const CLASSES: &str = "";

    #[derive(Debug, Clone)]
    pub struct OtherHandler {
        pub command: String,
        pub program: Option<PathBuf>,
        pub program_exists: bool,
    }

    // The default file manager on Linux is the program of `inode/directory` in mimeapps.list, set with `xdg-mime` (issue 2).
    pub const DESKTOP_ID: &str = "com.rustyfiles.linux.desktop";

    fn query() -> Option<String> {
        let out = std::process::Command::new("xdg-mime").args(["query", "default", "inode/directory"]).output().ok()?;
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }
    pub fn is_enabled(_classes: &str) -> bool { query().is_some_and(|d| d == DESKTOP_ID) }

    fn installed_entry() -> bool {
        let mut roots = vec![dirs::data_dir().unwrap_or_default()];
        let sys = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
        roots.extend(sys.split(':').map(PathBuf::from));
        roots.iter().any(|d| d.join("applications").join(DESKTOP_ID).is_file())
    }

    /// The desktop entry, written for this user when no package installed one (a build run from its folder).
    pub fn entry_text(exe: &str) -> String {
        format!(
            "[Desktop Entry]\nType=Application\nName=RustyFiles\nGenericName=File Manager\nExec=\"{exe}\" %U\nIcon=rustyfiles\nTerminal=false\nCategories=System;FileTools;FileManager;Utility;Core;\nMimeType=inode/directory;\nStartupWMClass=com.rustyfiles.linux\n"
        )
    }

    pub fn enable(exe: &str, _classes: &str) -> anyhow::Result<()> {
        if !installed_entry() {
            let dir = dirs::data_dir().ok_or_else(|| anyhow::anyhow!("no data folder"))?.join("applications");
            std::fs::create_dir_all(&dir)?;
            std::fs::write(dir.join(DESKTOP_ID), entry_text(exe))?;
        }
        let ok = std::process::Command::new("xdg-mime")
            .args(["default", DESKTOP_ID, "inode/directory"])
            .status()
            .map_err(|e| anyhow::anyhow!("xdg-mime (xdg-utils) could not be started: {e}"))?
            .success();
        anyhow::ensure!(ok, "xdg-mime could not set the default file manager");
        Ok(())
    }

    /// mimeapps.list without us as the program of `inode/directory`: our name leaves the line, another program's stays, and a
    /// line left empty goes.
    pub fn without_us(text: &str) -> String {
        let mut out = String::new();
        for line in text.lines() {
            if let Some(list) = line.trim().strip_prefix("inode/directory=").filter(|l| l.split(';').any(|d| d == DESKTOP_ID)) {
                let rest: Vec<&str> = list.split(';').filter(|d| !d.is_empty() && *d != DESKTOP_ID).collect();
                if rest.is_empty() {
                    continue;
                }
                out.push_str(&format!("inode/directory={};\n", rest.join(";")));
                continue;
            }
            out.push_str(line);
            out.push('\n');
        }
        out
    }

    pub fn disable(_classes: &str) -> anyhow::Result<()> {
        let Some(path) = dirs::config_dir().map(|d| d.join("mimeapps.list")) else { return Ok(()) };
        let Ok(text) = std::fs::read_to_string(&path) else { return Ok(()) };
        let new = without_us(&text);
        if new != text {
            std::fs::write(&path, new)?;
        }
        Ok(())
    }
    pub fn heal(_exe: &str, _classes: &str) -> bool { false }
    pub fn add_archives(_exe: &str, _classes: &str) -> bool { false }
    pub fn forwarded_recently(_arg: &str) -> bool { false }
    pub fn note_forward(_arg: &str) {}
    pub fn other_folder_handler(_classes: &str) -> Option<OtherHandler> { None }
    pub fn take_over_folders(exe: &str, classes: &str) -> anyhow::Result<()> { enable(exe, classes) }

    /// Whether `arg` names a place of the shell rather than a path (`::{CLSID}...`, `shell:...`), as on Windows: the
    /// same spellings are recognised so such an argument is never mistaken for a folder here either.
    pub fn is_shell_place(arg: &str) -> bool {
        let a = arg.trim().trim_matches('"');
        a.starts_with("::") || a.get(..6).is_some_and(|p| p.eq_ignore_ascii_case("shell:"))
    }

    /// Opens a shell place in Explorer, as on Windows: there is no Explorer to open it in on Linux, so false.
    pub fn open_place_in_explorer(_arg: &str) -> bool { false }
}

pub mod desktop {
    pub mod cover {
        pub fn is_cover(_hwnd: isize) -> bool { false }
        // Giving the foreground to one of our cover windows, as on Windows: there is no cover window of ours on Linux
        // to foreground, so this does nothing.
        pub fn activate(_hwnd: isize) {}
    }
    pub mod binwatch {
        use std::path::PathBuf;
        // The trash folders to watch for the bin's picture, as on Windows: the freedesktop trash is per user under
        // XDG_DATA_HOME and is not watched here yet, so there are none.
        pub fn existing_bin_dirs() -> Vec<PathBuf> { Vec::new() }
    }
    pub mod explorer_icons {
        use std::path::Path;
        // The record file's name, in the settings folder, as on Windows: nothing hides another program's desktop
        // icons on Linux, but the names around it keep the same answers (never hidden, so showing back is a no-op).
        pub const RECORD_FILE: &str = "explorer-icons-hidden.txt";
        pub fn hide(_record: Option<&Path>) {}
        pub fn show_back(_record: Option<&Path>) {}
        pub fn show_back_now() -> bool { false }
        pub fn recover(_record: &Path) {}
    }
    pub mod regnotify {
        use std::sync::Arc;
        pub struct RegWatch;
        pub fn watch_keys_with(_keys: &[&'static str], _subtree: bool, _on_change: Arc<dyn Fn(&'static str) + Send + Sync>) -> RegWatch {
            RegWatch
        }
    }
    pub mod shared_delete {
        pub const ARG: &str = "--delete-shared-desktop";
        pub fn helper_main(_args: &[String]) -> i32 { 0 }

        /// The answer of an elevated delete of the shared desktop items, as on Windows.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Outcome {
            /// Every item is gone.
            Done,
            /// The user said no to the administrator question. Nothing was changed.
            Declined,
            /// The copy could not be started, did not answer in time, or left items.
            Failed,
        }

        // Deleting the Public Desktop's items in an elevated copy, as on Windows: there is no UAC-style prompt or
        // shared desktop folder to elevate against here, so nothing is deleted and the answer is Failed.
        pub fn delete_elevated(_paths: &[std::path::PathBuf]) -> Outcome { Outcome::Failed }
    }
}

pub mod desktop_colour {
    use std::path::Path;
    pub fn give_back(_dir: &Path) -> bool { false }
}

pub mod dialog_reg {
    pub const CLASSES: &str = "";
    pub const DLL_NAME: &str = "rustyfiles_dialog.so";
    pub fn is_enabled(_classes: &str) -> bool { false }
    pub fn any_ours(_classes: &str) -> bool { false }
    pub fn enable(_dll: &str, _classes: &str) -> anyhow::Result<()> { Ok(()) }
    pub fn disable(_classes: &str) -> anyhow::Result<()> { Ok(()) }
    pub fn point_to(_dll: &str, _classes: &str) -> bool { false }
    pub fn drop_dangling(_classes: &str) -> bool { false }
    pub fn registered_paths(_classes: &str) -> Vec<String> { Vec::new() }
}

pub mod dnd {
    use std::path::{Path, PathBuf};
    use crate::fileops::Transfer;
    pub fn default_transfer(sources: &[PathBuf], dest_dir: &Path, ctrl: bool, shift: bool) -> Transfer {
        if ctrl && !shift {
            return Transfer::Copy;
        }
        if shift && !ctrl {
            return Transfer::Move;
        }
        use std::os::unix::fs::MetadataExt;
        let same_dev = sources.first().and_then(|s| std::fs::metadata(s).ok()).zip(std::fs::metadata(dest_dir).ok())
            .is_some_and(|(a, b)| a.dev() == b.dev());
        if same_dev { Transfer::Move } else { Transfer::Copy }
    }
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct DropEffect(pub u32);
    pub fn drag_asked() {}
    pub fn our_drag_running() -> bool { false }
    pub fn drag_out(_owner: isize, _ui_thread: u32, _paths: &[PathBuf]) -> anyhow::Result<DropEffect> { Ok(DropEffect(0)) }
    pub fn drag_out_copy_only(_owner: isize, _ui_thread: u32, _paths: &[PathBuf]) -> anyhow::Result<DropEffect> { Ok(DropEffect(0)) }
    pub fn is_invalid_drop(sources: &[PathBuf], dest: &Path) -> bool {
        if sources.is_empty() {
            return true;
        }
        sources.iter().any(|s| dest == s || dest.starts_with(s) || s.parent() == Some(dest))
    }
    pub fn is_invalid_drop_as(sources: &[PathBuf], dest: &Path, kind: Transfer) -> bool {
        if sources.is_empty() {
            return true;
        }
        if sources.iter().any(|s| dest == s || dest.starts_with(s)) {
            return true;
        }
        kind == Transfer::Move && sources.iter().all(|s| s.parent() == Some(dest))
    }
    pub fn set_plain_drag(_mode: u8) {}
    pub fn sweep_drag_images() {}
    /// Runs a modal drag whose files are extracted on a background thread, as on Windows: there is no OLE drag to
    /// start on Linux, so the extraction handle is joined (its files are discarded, never dropped into anything) and
    /// an extraction failure is reported, as a failed drag would be.
    pub fn drag_out_deferred(
        _owner: isize,
        _ui_thread: u32,
        ready: std::thread::JoinHandle<anyhow::Result<Vec<PathBuf>>>,
    ) -> anyhow::Result<DropEffect> {
        match ready.join() {
            Ok(Ok(_paths)) => Ok(DropEffect(0)),
            Ok(Err(e)) => Err(e),
            Err(_) => Err(anyhow::anyhow!("the drag extraction thread panicked")),
        }
    }
}

pub mod dock {
    pub fn foreground_root() -> isize { 0 }

    pub mod island {
        use super::layout::Rect;
        pub fn make_island(_hwnd: isize) -> anyhow::Result<()> { Ok(()) }
        pub fn make_popup(_hwnd: isize) -> anyhow::Result<()> { Ok(()) }
        pub fn place(_hwnd: isize, _r: Rect) -> bool { false }
        pub fn raise(_hwnd: isize) {}
        pub fn is_above(_above: isize, _below: isize) -> bool { false }
        pub fn set_visible(_hwnd: isize, _visible: bool) {}
        pub fn rect(_hwnd: isize) -> Option<Rect> { None }
    }

    pub mod startlist {
        use std::cmp::Ordering;
        pub fn compare(a: &str, b: &str, _turkish: bool) -> Ordering {
            a.to_lowercase().cmp(&b.to_lowercase())
        }
    }

    pub mod layout {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum DockEdge { #[default] Bottom, Top, Left, Right }
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
        pub struct Rect { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
        impl Rect {
            pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
                Rect { left, top, right, bottom }
            }
            pub const fn from_xywh(x: i32, y: i32, w: i32, h: i32) -> Rect {
                Rect { left: x, top: y, right: x + w, bottom: y + h }
            }
            pub const fn width(&self) -> i32 {
                self.right - self.left
            }
            pub const fn height(&self) -> i32 {
                self.bottom - self.top
            }
            pub fn contains(&self, x: i32, y: i32) -> bool {
                x >= self.left && x < self.right && y >= self.top && y < self.bottom
            }
        }
        pub fn set_radius(_r: f32) {}

        /// The space between Start and the apps when centred together, logical px (the least gap 8 plus the middle
        /// island's reserve 40, as on Windows), unless the user chose another.
        pub const LEFT_CENTRE_SPACE: f32 = 48.0;
        /// The islands' corner radius in logical px when nothing else is chosen.
        pub const DEFAULT_RADIUS: f32 = 24.0;

        /// Converts between screen coordinates and the dock's along-edge/inward axes, as on Windows: the right (and
        /// left) edge's along-edge coordinate is screen Y, the bottom (and top) is screen X. Its own inverse.
        pub fn edge_axes(rect: Rect, edge: DockEdge) -> Rect {
            match edge {
                DockEdge::Bottom | DockEdge::Top => rect,
                DockEdge::Right | DockEdge::Left => Rect::new(rect.top, rect.left, rect.bottom, rect.right),
            }
        }

        /// Logical px to device px, as on Windows (round half up).
        pub fn px(logical: f32, scale: f32) -> i32 {
            (logical * scale).round() as i32
        }

        /// The width of the middle island for these item sizes (logical px, icons only, in order) and this many thin
        /// separators, as on Windows: padding 12 on both sides, the items, a 1px separator each and a 10px gap
        /// between every two neighbouring items.
        pub fn middle_width(icon_sizes: &[f32], separators: usize) -> f32 {
            const DOCK_PADDING: f32 = 12.0;
            const ICON_GAP: f32 = 10.0;
            const SEPARATOR_WIDTH: f32 = 1.0;
            let items = icon_sizes.len() + separators;
            if items == 0 {
                return 2.0 * DOCK_PADDING;
            }
            2.0 * DOCK_PADDING + icon_sizes.iter().sum::<f32>() + separators as f32 * SEPARATOR_WIDTH + (items - 1) as f32 * ICON_GAP
        }
    }
    pub mod magnify {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum Strength { Off, Subtle, #[default] Full }
    }
    pub mod monitors {
        use super::layout::Rect;

        /// The primary monitor as the dock sees it, device px, as on Windows.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct MonitorInfo {
            pub handle: isize,
            pub rect: Rect,
            pub work: Rect,
            pub dpi: u32,
        }

        impl MonitorInfo {
            /// Device px per logical px.
            pub fn scale(&self) -> f32 {
                self.dpi as f32 / 96.0
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
        #[serde(rename_all = "lowercase")]
        pub enum AppsWhere { #[default] Everywhere, WindowMonitor }
        pub fn monitor_of_window(_hwnd: isize) -> Option<isize> { None }
    }
    pub mod monitors_info {
        // (kept for symmetry with the Windows module's home; the type itself
        // lives in `monitors` below, as rf-win's dock::system has it)
    }
    pub mod thin {
        /// How long the pointer must rest within [`INTENT_SLACK`] for intent.
        pub const INTENT_MS: u64 = 50;
        /// The rest area's half-width in logical px, as on Windows.
        pub const INTENT_SLACK: f32 = 5.0;

        #[derive(Debug, Clone, Default)]
        pub struct Intent {
            rest: Option<(i32, i32, u64)>,
        }

        impl Intent {
            /// One look at the pointer, as on Windows: true once it has kept
            /// within `slack` px of one place for [`INTENT_MS`].
            pub fn inside(&mut self, now: u64, x: i32, y: i32, slack: i32) -> bool {
                match self.rest {
                    Some((rx, ry, since)) if (x - rx).abs() <= slack && (y - ry).abs() <= slack => now.saturating_sub(since) >= INTENT_MS,
                    _ => {
                        self.rest = Some((x, y, now));
                        false
                    }
                }
            }

            pub fn outside(&mut self) {
                self.rest = None;
            }
        }

        pub fn reserved_thickness(_unit: f32, _thin: bool) -> i32 {
            0
        }
    }
    pub mod fullscreen {
        /// A capture overlay in front: there is no such window on Linux.
        pub fn is_capture_overlay(_hwnd: isize) -> bool { false }
        pub fn set_ignored_apps(_list: &str) {}
    }
    pub mod dragkeys {
        pub fn escape_down() -> bool { false }
    }
    pub mod startapps {
        /// Launching a Start-menu app goes through the desktop file here; the
        /// stub only needs the call to exist for the search window.
        pub fn launch(app: &crate::apps::App) -> anyhow::Result<()> {
            let _ = app;
            Ok(())
        }
    }
    pub mod panel {
        use super::layout::Rect;
        pub fn any_button_down() -> bool { false }
        pub fn cursor() -> Option<(i32, i32)> { None }
        pub fn menu_orphaned(_outside: bool, _front_is_ours: bool, _ms: u64) -> bool { false }
        pub fn show_at(_hwnd: isize, _r: Rect) -> bool { false }
        pub fn hide(_hwnd: isize) {}
    }
    pub mod preview {
        pub fn set_size(_scale: f32) {}
    }
    pub mod spring {
        pub fn curve_with(t: f32, _bounce: f32) -> f32 {
            let x = t.clamp(0.0, 1.0);
            1.0 - (1.0 - x).powi(3)
        }
    }
    pub mod startrecent {
        use std::path::PathBuf;
        pub fn recent_dir() -> Option<PathBuf> { None }
        pub fn recent_tracking_on() -> bool { false }
    }
    pub mod startuser {
        pub fn current_sid() -> Option<String> { None }
    }
    pub mod status_order {
        pub const DEFAULT: &[&str] = &[];
    }
}

pub mod engine_guard {
    use std::time::Duration;

    /// The kinds of operation the shell engine does for the app, as on Windows: the same names so the app's sentences
    /// for these failures ("nothing was changed", "the rest was done") match theirs word for word.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Op {
        Rename,
        PermanentDelete,
        RecycleDelete,
        Copy,
        Move,
        /// Restoring items from the Recycle Bin (also what undoing a delete does).
        RestoreFromBin,
        /// Deleting items inside the Recycle Bin for good.
        DeleteFromBin,
    }

    impl Op {
        /// For the English message.
        pub fn what(self) -> &'static str {
            match self {
                Op::Rename => "Renaming",
                Op::PermanentDelete => "Deleting some of these items",
                Op::RecycleDelete => "Moving to the Recycle Bin",
                Op::Copy => "This copy",
                Op::Move => "This move",
                Op::RestoreFromBin => "Restoring from the Recycle Bin",
                Op::DeleteFromBin => "Deleting in the Recycle Bin",
            }
        }
    }

    /// The operation needs the Windows shell and no shell is running. Nothing was changed. (Typed here too, so an
    /// error raised with this type reads the same in the app on Linux; Linux's own engine never raises it.)
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct NoShellEngine {
        pub op: Op,
    }

    impl std::fmt::Display for NoShellEngine {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{} needs the Windows shell (Explorer), and no shell is running. Nothing was changed.", self.op.what())
        }
    }

    impl std::error::Error for NoShellEngine {}

    /// Part of an operation was done and the rest could not be: raised AFTER something was changed, so it never says
    /// "nothing was changed" (as on Windows).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct PartlyDone {
        pub op: Op,
        /// How many top-level items are left (`None`: not counted).
        pub left: Option<usize>,
    }

    impl std::fmt::Display for PartlyDone {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let items = match self.left {
                Some(1) => "1 item".to_string(),
                Some(n) => format!("{n} items"),
                None => "Some items".to_string(),
            };
            match self.op {
                Op::Copy | Op::Move => {
                    let verb = if self.op == Op::Copy { "copied" } else { "moved" };
                    write!(f, "{items} could not be {verb} because that needs the Windows shell (Explorer), and no shell is running. Everything else was done.")
                }
                _ => write!(f, "{items} could not be deleted (locked, read-only or access denied); the rest was deleted. No shell is running to show details."),
            }
        }
    }

    impl std::error::Error for PartlyDone {}

    /// The shell engine did not start working within the limit.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct EngineStalled {
        pub op: Op,
        pub waited: Duration,
    }

    impl std::fmt::Display for EngineStalled {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(
                f,
                "The Windows file engine did not start within {} s ({}). Explorer may have closed or hung; the operation may still finish, look at the engine's own window.",
                self.waited.as_secs(),
                self.op.what()
            )
        }
    }

    impl std::error::Error for EngineStalled {}

    pub fn shell_present() -> bool { true }
    pub fn not_run_without_shell(_name: &str) -> bool { false }
}

pub mod ethernet {}

pub mod everything {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    pub fn available() -> bool { false }
    pub fn folder_sizes(_dirs: &[PathBuf]) -> HashMap<PathBuf, u64> { HashMap::new() }
    pub fn forget(_parent: &Path) {}
    /// Searches Everything for `pattern`, as on Windows: Everything does not run on Linux, so no hits (the app falls
    /// back to its own index, as it does when Everything is absent there).
    pub fn search(_pattern: &str, _dirs_only: bool, _max: usize) -> Vec<(PathBuf, bool)> { Vec::new() }
}

pub mod explorer_catch {
    use std::path::PathBuf;
    use std::time::Duration;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Caught {
        pub folder: PathBuf,
        pub selected: Option<PathBuf>,
    }

    pub fn set(_on: bool, _cb: impl Fn(Caught) + Send + 'static) {}
    pub fn quiet_for(_d: Duration) {}
    pub fn args_for(_c: &Caught) -> Vec<String> { Vec::new() }
}

pub mod extpin {}

pub mod folder_custom {
    use std::path::Path;
    #[derive(Debug, Clone, Default)]
    pub struct FolderIcon {
        pub file: String,
        pub index: i32,
    }
    pub fn expand_env(s: &str) -> String { s.to_string() }
    pub fn folder_icon(_dir: &Path) -> Option<(String, i32)> { None }
    pub fn folder_icon_info(_dir: &Path) -> Option<FolderIcon> { None }
    pub fn pick_icon(_owner: isize, _file: &str, _index: i32) -> Option<(String, i32)> { None }
    pub fn set_folder_icon(_dir: &Path, _icon: Option<(&str, i32)>) -> anyhow::Result<()> { Ok(()) }

    /// Whether `icon` sits on another computer than `from` (a `//server/share/...` path whose server/share is not the
    /// folder's own), as on Windows: an icon there would make the reader sign in to that host merely for looking at the
    /// folder, so it is told apart. A plain local path is never on another computer.
    pub fn icon_on_another_computer(icon: &Path, from: Option<&Path>) -> bool {
        fn remote_root(p: &Path) -> Option<String> {
            let s = p.to_string_lossy().replace('\\', "/");
            let rest = s.strip_prefix("//")?;
            let mut parts = rest.split('/').filter(|p| !p.is_empty());
            Some(format!("//{}/{}", parts.next()?, parts.next()?))
        }
        match remote_root(icon) {
            None => false,
            Some(root) => root.is_empty() || from.and_then(remote_root).is_none_or(|own| own != root),
        }
    }
}

pub mod ftp {
    use std::path::Path;
    pub fn is_ftp(p: &Path) -> bool {
        let s = p.to_string_lossy().to_ascii_lowercase();
        s.starts_with("ftp://") || s.starts_with("ftps://")
    }
    pub fn is_remote(p: &Path) -> bool {
        is_ftp(p) || crate::sftp::is_sftp(p)
    }
    pub fn list(_url: &str) -> anyhow::Result<Vec<rf_core::Entry>> { anyhow::bail!("FTP not enabled yet") }
    pub fn download(_url: &str, _dest: &Path) -> anyhow::Result<()> { anyhow::bail!("FTP not enabled yet") }
    pub fn download_into(_url: &str, _is_dir: bool, _dest_dir: &Path) -> std::io::Result<std::path::PathBuf> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "FTP not enabled yet"))
    }
    pub fn upload(_src: &Path, _url: &str) -> anyhow::Result<()> { anyhow::bail!("FTP not enabled yet") }
    pub fn upload_tree(_src: &Path, _url: &str) -> anyhow::Result<()> { anyhow::bail!("FTP not enabled yet") }
    pub fn delete(_url: &str, _is_dir: bool) -> anyhow::Result<()> { anyhow::bail!("FTP not enabled yet") }
    pub fn make_dir(_url: &str, _name: &str) -> anyhow::Result<()> { anyhow::bail!("FTP not enabled yet") }
    pub fn rename(_url: &str, _new_name: &str) -> anyhow::Result<()> { anyhow::bail!("FTP not enabled yet") }
    pub fn wininet_message(e: &anyhow::Error) -> String { e.to_string() }
}

pub mod glass {
    /// How many lenses a window can have at once (slots 0 to 7).
    pub const MAX_LENSES: usize = 8;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub enum CaptureMode { #[default] Off, Session, Affinity, Legacy }
    #[derive(Debug, Clone, PartialEq, Eq, Default)]
    pub enum GlassState { #[default] Off, Starting, Running, Failed(String) }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct LookParams {
        pub frost: f32,
        pub tint: f32,
        pub refraction: f32,
        pub saturation: f32,
    }
    impl LookParams {
        pub const DEFAULT: Self = Self { frost: 0.0, tint: 0.0, refraction: 0.0, saturation: 1.0 };
    }
    /// A soft drop shadow drawn outside a glass shape, as on Windows (CSS px lengths). Nothing draws it here.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Shadow {
        pub opacity: f32,
        pub dy: f32,
        pub blur: f32,
    }

    impl Shadow {
        /// The dock's shadow: black at 26 % at the outline, moved 4 px down, gone 22 px from the outline.
        pub const SOFT: Shadow = Shadow { opacity: 0.26, dy: 4.0, blur: 22.0 };

        /// The same with numbers that cannot hurt; `None` for one that would draw nothing.
        pub fn sanitized(self) -> Option<Shadow> {
            let ok = self.opacity.is_finite() && self.dy.is_finite() && self.blur.is_finite();
            (ok && self.opacity > 0.0 && self.blur > 0.0).then_some(Shadow { opacity: self.opacity.min(1.0), ..self })
        }
    }

    /// What a window's glass looks like beyond the theme, as on Windows: how it is cut (`shape`, `radius_px`,
    /// `cut_corners`) and which tint (`dark`). Nothing draws it here; the fields are the caller's to build and read.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GlassOptions {
        pub dark: bool,
        pub radius_px: Option<f32>,
        pub cut_corners: bool,
        pub shape: Option<[f32; 4]>,
        pub shadow: Option<Shadow>,
    }

    impl GlassOptions {
        /// An ordinary window: exactly what `attach(hwnd, dark)` does.
        pub const fn window(dark: bool) -> GlassOptions {
            GlassOptions { dark, radius_px: None, cut_corners: false, shape: None, shadow: None }
        }

        /// The same options with a radius that cannot hurt: a non-number radius is "the system's", a negative one a
        /// square corner, a shape that is not a number an empty one.
        pub fn sanitized(self) -> GlassOptions {
            let radius_px = match self.radius_px {
                Some(r) if !r.is_finite() => None,
                Some(r) => Some(r.max(0.0)),
                None => None,
            };
            let shape = self.shape.map(|s| if s.iter().all(|v| v.is_finite()) { [s[0], s[1], s[2].max(0.0), s[3].max(0.0)] } else { [0.0; 4] });
            let shadow = self.shadow.and_then(Shadow::sanitized);
            GlassOptions { radius_px, shape, shadow, ..self }
        }
    }

    /// Per-frame shader modifiers for a glass window, as on Windows: per-edge rim intensity and an optional clip.
    /// Nothing draws it here; the fields are the caller's to set and compare.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct GlassEffects {
        pub rim_edges: [f32; 4],
        pub clip_rect: Option<[f32; 4]>,
        pub opacity: f32,
        pub acrylic: f32,
        pub blur_under: f32,
        pub blur_under_dark: f32,
    }

    impl Default for GlassEffects {
        fn default() -> Self {
            Self { rim_edges: [1.0; 4], clip_rect: None, opacity: 1.0, acrylic: 0.0, blur_under: 0.0, blur_under_dark: 0.0 }
        }
    }

    impl GlassEffects {
        pub fn sanitized(self) -> Self {
            let rim_edges = self.rim_edges.map(|v| if v.is_finite() { v.clamp(0.0, 1.0) } else { 1.0 });
            let clip_rect = self.clip_rect.filter(|c| c.iter().all(|v| v.is_finite())).map(|c| [c[0].max(0.0), c[1].max(0.0), c[2].max(0.0), c[3].max(0.0)]);
            let opacity = if self.opacity.is_finite() { self.opacity.clamp(0.0, 1.0) } else { 1.0 };
            let acrylic = if self.acrylic.is_finite() { self.acrylic.clamp(0.0, 1.0) } else { 0.0 };
            let blur_under = if self.blur_under.is_finite() { self.blur_under.clamp(0.0, 1.0) } else { 0.0 };
            let blur_under_dark = if blur_under > 0.0 && self.blur_under_dark.is_finite() { self.blur_under_dark.clamp(0.0, 1.0) } else { 0.0 };
            Self { rim_edges, clip_rect, opacity, acrylic, blur_under, blur_under_dark }
        }
    }

    /// A lens: a piece of clear glass on a window's glass (the selection pill of a list), as on Windows. All
    /// coordinates are device px relative to the window's client area. Nothing draws it here.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct LensSpec {
        pub key: u64,
        pub rect: [f32; 4],
        pub clip: [f32; 4],
        pub radius: f32,
    }

    pub fn capture_mode() -> CaptureMode { CaptureMode::Off }
    pub fn state(_hwnd: isize) -> GlassState { GlassState::Off }
    // The glass engine does not run on Linux: attaching never starts, and every setter below is a no-op, so callers
    // keep their fallback (Mica-like) drawing exactly as they do for a failed engine on Windows.
    pub fn attach(_hwnd: isize, _dark: bool) -> bool { false }
    pub fn attach_with(_hwnd: isize, _opts: GlassOptions) -> bool { false }
    pub fn set_options(_hwnd: isize, _opts: GlassOptions) {}
    pub fn set_effects(_hwnd: isize, _effects: GlassEffects) {}
    pub fn set_lens(_hwnd: isize, _slot: u8, _lens: Option<LensSpec>, _animate: bool) {}
    pub fn set_rim_cap(_hwnd: isize, _cap: Option<f32>) {}
    pub fn set_tint_opacity_override(_opacity: Option<f32>) {}
    pub fn exclude_from_capture(_hwnd: isize, _on: bool) {}
    pub fn lift_leftover_exclusion(_hwnd: isize) {}
    pub fn backdrop_luma(_hwnd: isize) -> Option<f32> { None }
    pub fn present_seq(_hwnd: isize) -> u64 { 0 }
    pub fn detach(_hwnd: isize) {}
    pub fn set_dark(_hwnd: isize, _dark: bool) {}
    pub fn set_look(_look: LookParams) {}
    pub fn set_freezable(_hwnd: isize, _on: bool) {}
    pub fn set_freeze_when_behind(_on: bool) {}
    pub fn set_flat_maximized(_on: bool) {}
    pub fn pointer_over(_hwnd: isize) {}
}

pub mod hotkey {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum HotkeyError {
        Invalid,
        Taken,
    }
    impl std::fmt::Display for HotkeyError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{self:?}")
        }
    }
    impl std::error::Error for HotkeyError {}
    pub fn set_handler(_f: impl Fn() + Send + 'static) {}
    pub fn set(_keys: Option<&str>) -> Result<(), HotkeyError> { Ok(()) }
    // The second hotkey (the USB stop/resume shortcut), as on Windows: there is no global-press thread here, so the
    // handler is accepted and forgotten and registering always answers Ok, which keeps the caller's "held" state simple.
    pub fn set_second_handler(_f: impl Fn() + Send + 'static) {}
    pub fn set_second(_keys: Option<&str>) -> Result<(), HotkeyError> { Ok(()) }
}

pub mod indexer {
    use std::path::{Path, PathBuf};
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum State { Building, Ready, Failed }
    pub fn start(_roots: Vec<PathBuf>, _dir: PathBuf) {}
    pub fn stop() {}
    pub fn status() -> Vec<(PathBuf, State, usize, usize)> { Vec::new() }
    pub fn local_roots(_hard_drives: bool) -> Vec<PathBuf> { Vec::new() }
    pub fn network_roots() -> Vec<PathBuf> { Vec::new() }
    pub fn roots_for_letters(_letters: &[String]) -> Vec<PathBuf> { Vec::new() }
    pub fn running() -> bool { false }
    pub fn search(_query: &str, _under: &Path, _include_hidden: bool, _max: usize) -> Option<Vec<PathBuf>> { None }
    pub fn search_ranked(_query: &str, _under: &Path, _include_hidden: bool, _max: usize, _rank: &(dyn Fn(&str) -> Option<i32> + Sync)) -> Option<Vec<(i32, PathBuf)>> { None }
    pub fn release_drive(_letter: char) -> usize { 0 }
    /// Entries listed so far by each running build, as on Windows: no build runs here, so the settings' status line
    /// shows no count, as it does for a finished build there.
    pub fn entries_so_far() -> Vec<(PathBuf, usize)> { Vec::new() }
    /// [`search_ranked`] with folder flags and optional folder-only filtering, as on Windows: `None` while no index
    /// is ready, which is always here, so callers fall back to their other search.
    pub fn search_ranked_entries(
        _pattern: &str,
        _under: &Path,
        _include_hidden: bool,
        _dirs_only: bool,
        _max: usize,
        _rank: &(dyn Fn(&str) -> Option<i32> + Sync),
    ) -> Option<Vec<(i32, PathBuf, bool)>> {
        None
    }
}

pub mod inputlang {
    pub const SETTINGS_ARG: &str = "--ime-settings";
    pub fn settings_helper_main(_args: &[String]) -> i32 { 0 }
}

pub mod internet_shortcut {
    use std::path::Path;
    #[derive(Debug, Clone, Default)]
    pub struct InternetShortcut {
        pub url: String,
    }
    pub fn read(path: &Path) -> Result<InternetShortcut, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        for line in txt.lines() {
            if let Some(u) = line.trim().strip_prefix("URL=") {
                return Ok(InternetShortcut { url: u.trim().to_string() });
            }
        }
        Ok(InternetShortcut::default())
    }
    pub fn save(path: &Path, _shortcut: &InternetShortcut, url: &str) -> Result<InternetShortcut, String> {
        std::fs::write(path, format!("[InternetShortcut]\nURL={url}\n")).map_err(|e| e.to_string())?;
        Ok(InternetShortcut { url: url.to_string() })
    }
}

pub mod journal {}

pub mod jumplist {
    use std::path::{Path, PathBuf};
    pub const NEW_WINDOW_ARG: &str = "--new-window";
    pub type Category = (String, Vec<(String, PathBuf)>);
    pub fn set(_exe: &Path, _tasks: &[(&str, &str)], _categories: &[Category]) -> anyhow::Result<()> { Ok(()) }
}

pub mod jumplists {}

pub mod keys {
    pub fn shift_down() -> bool { false }
    pub fn ctrl_down() -> bool { false }
    pub fn alt_down() -> bool { false }
    pub fn left_button_down() -> bool { false }
    pub fn shifted_char(_vk: u16) -> Option<String> { None }
}

pub mod libraries {
    use std::path::PathBuf;
    #[derive(Debug, Clone)]
    pub struct Library {
        pub file: PathBuf,
        pub name: String,
        pub folders: Vec<PathBuf>,
        pub default_save: Option<PathBuf>,
    }
    pub fn list() -> Vec<Library> { Vec::new() }
    pub fn load(_path: &std::path::Path) -> Option<Library> { None }
}

pub mod localized {
    use std::path::{Path, PathBuf};
    pub fn expand_env(s: &str) -> String { s.to_string() }
    pub fn is_network(p: &Path) -> bool { crate::drives::is_network_path(p) }
    pub fn is_known(_p: &Path) -> bool { false }
    pub fn folder_label(_p: &Path, _attrs: Option<u32>) -> Option<std::sync::Arc<str>> { None }
    pub fn label_if_known(_p: &Path) -> Option<std::sync::Arc<str>> { None }
    pub fn warm<I: IntoIterator<Item = PathBuf>>(_dirs: I) -> usize { 0 }
}

pub mod menu_theme {
    pub fn set_wanted(_dark: Option<bool>) {}
}

pub mod mft {}

pub mod nameindex {
    use std::path::PathBuf;
    pub fn default_excluded_names() -> &'static [&'static str] {
        &[".git", "node_modules", "target", ".cache", "__pycache__"]
    }
    pub fn set_excluded(_dirs: &[PathBuf]) {}
}

pub mod neighbours {
    pub const ARG: &str = "--open-with-folder";
    pub fn helper_main() -> i32 { 0 }
    pub fn opens_in_packaged_app(_p: &std::path::Path) -> bool { false }
    pub fn sort_property(_k: rf_core::sort::SortKey) -> &'static str { "" }
    pub fn launch(_file: &std::path::Path, _prop: &str, _all: bool) -> anyhow::Result<()> { Ok(()) }
}

pub mod netprobe {}

pub mod network {
    use std::path::{Path, PathBuf};
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LinkType { Wifi, Ethernet, Other }
    #[derive(Debug, Clone)]
    pub struct Share {
        pub name: String,
        pub remark: String,
        pub printer: bool,
    }
    pub fn server_root(_p: &Path) -> Option<String> { None }
    pub fn shares(_server: &str) -> std::io::Result<Vec<Share>> { Ok(Vec::new()) }
    /// The link toward the outside and its rate in Mbit/s, as on Windows: the interface of the default route
    /// (/proc/net/route), Wi-Fi when it has a `wireless` folder in sysfs (its transmit rate from `iw`), else Ethernet's
    /// `speed`. Issue 2: Ferry's speed estimate had no link to start from on Linux.
    pub fn lan_link() -> Option<(LinkType, u32)> {
        let routes = std::fs::read_to_string("/proc/net/route").ok()?;
        let iface = default_route(&routes)?;
        let sys = Path::new("/sys/class/net").join(&iface);
        if sys.join("wireless").exists() {
            let out = std::process::Command::new("iw").args(["dev", &iface, "link"]).output().ok()?;
            return wifi_rate(&String::from_utf8_lossy(&out.stdout)).map(|m| (LinkType::Wifi, m));
        }
        let mbps = std::fs::read_to_string(sys.join("speed")).ok()?.trim().parse::<i64>().ok().filter(|m| *m > 0)?;
        let kind = if sys.join("device").exists() { LinkType::Ethernet } else { LinkType::Other };
        Some((kind, mbps.min(i64::from(u32::MAX)) as u32))
    }
    /// The interface of the first default route (destination 0.0.0.0) in /proc/net/route's text.
    fn default_route(table: &str) -> Option<String> {
        table.lines().skip(1).map(|l| l.split_whitespace().collect::<Vec<_>>()).find(|f| f.len() > 2 && f[1] == "00000000").map(|f| f[0].to_string())
    }
    /// "tx bitrate: 135.0 MBit/s ..." in `iw dev <if> link`'s text, in whole Mbit/s.
    fn wifi_rate(text: &str) -> Option<u32> {
        let rest = text.lines().find_map(|l| l.trim().strip_prefix("tx bitrate:"))?;
        let m = rest.split_whitespace().next()?.parse::<f32>().ok()?;
        (m >= 1.).then_some(m as u32)
    }
    #[cfg(test)]
    #[test]
    fn the_link_is_read_from_the_route_table_and_iw() {
        let table = "Iface\tDestination\tGateway\tFlags\nwlp3s0\t0044A8C0\t00000000\t0001\nwlp3s0\t00000000\t0144A8C0\t0003\n";
        assert_eq!(default_route(table).as_deref(), Some("wlp3s0"));
        assert_eq!(default_route("Iface\tDestination\n"), None);
        assert_eq!(wifi_rate("Connected to x\n\trx bitrate: 150.0 MBit/s\n\ttx bitrate: 135.0 MBit/s MCS 6\n"), Some(135));
        assert_eq!(wifi_rate("Not connected.\n"), None);
    }
    /// Where a folder that the network refused for lack of a sign-in can be signed in to, as on Windows.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum SignInPlace {
        /// `Z:`: the drive's remembered connection is made again, asking for the name and password.
        Drive(char),
        /// `\\server\share`: a connection to the share, asking for the name and password.
        Share(String),
    }

    /// The share a UNC-like path (`//server/share/...`) is in, or the letter of a drive path (`Z:...`), as on
    /// Windows: network sign-in itself is not done on Linux (see [`sign_in`]), but the place a refused folder is in
    /// is still named the same way.
    pub fn sign_in_place(path: &Path) -> Option<SignInPlace> {
        let s = path.to_string_lossy().replace('\\', "/");
        if let Some(rest) = s.strip_prefix("//") {
            let mut parts = rest.split('/').filter(|p| !p.is_empty());
            let (server, share) = (parts.next()?, parts.next()?);
            if server == "?" || server == "." {
                return None;
            }
            return Some(SignInPlace::Share(format!("//{server}/{share}")));
        }
        let b = s.as_bytes();
        (b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| SignInPlace::Drive(b[0].to_ascii_uppercase() as char))
    }

    /// Whether the folder at `path` should ask for a sign-in after an error, as on Windows: false here, because there
    /// is no Windows network sign-in window to ask with (see [`sign_in`]).
    pub fn sign_in_wanted(_path: &Path, _text: &str) -> bool { false }

    /// Windows' own sign-in window for `place`, as on Windows: not available on Linux, so never connected.
    pub fn sign_in(_place: &SignInPlace) -> bool { false }

    pub fn network_shortcuts() -> Vec<(String, PathBuf)> { Vec::new() }
    pub fn map_drive_dialog(_owner: isize) {}
    pub fn disconnect_drive_dialog(_owner: isize) {}
}

pub mod overlays {
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    pub fn indexes(_dir: &Path, _names: Vec<String>, _cancel: Arc<AtomicBool>) -> Vec<(String, i32)> { Vec::new() }
    pub fn picture(_index: i32, _size: u32) -> Option<crate::thumbs::Bgra> { None }
}

pub mod pkgverbs {
    use std::path::PathBuf;
    #[derive(Debug, Clone)]
    pub struct IconSpec {
        pub path: PathBuf,
        pub index: Option<i32>,
    }
    #[derive(Debug, Clone)]
    pub struct Shown {
        pub id: usize,
        pub title: String,
        pub icon: Option<IconSpec>,
        pub enabled: bool,
        pub sub: Vec<Shown>,
    }
    pub fn for_items(_paths: &[PathBuf], _background: bool) -> Vec<Shown> { Vec::new() }
    pub fn invoke(_id: usize) -> anyhow::Result<()> { Ok(()) }
    pub fn load_icon(_spec: &IconSpec, _size: u32) -> Option<crate::thumbs::Bgra> { None }
}

pub mod press_activate {
    pub fn install(_hwnd: isize) {}
    pub fn press_on_item() {}
}

pub mod preview_host {
    use std::path::Path;
    #[derive(Debug, Clone, Copy, Default)]
    pub struct Colors { pub background: u32, pub text: u32 }
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct MediaState {
        pub playing: bool,
        pub position: f64,
        pub duration: f64,
    }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MediaEvent { Playing(bool), DoubleClick }
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum HandlerLookup {
        Found(u32),
        None,
        EmptyKey { ext: String },
        Unregistered { ext: String, clsid: String },
    }
    pub fn handler_for(_path: &Path) -> Option<u32> { None }
    pub fn lookup_handler(_path: &Path) -> HandlerLookup { HandlerLookup::None }
    pub fn is_playable(_path: &Path) -> bool { false }
    pub fn mf_decodes(_codec: &str) -> bool { false }
    pub fn begin_show(_hwnd: isize) -> u64 { 0 }
    pub fn show_gen(_epoch: u64, _hwnd: isize, _path: &Path, _rect: Rect, _colors: &Colors) -> bool { false }
    pub fn reposition(_rect: Rect) {}
    pub fn hide() {}
    pub fn release_paths(_paths: &[std::path::PathBuf], _limit: std::time::Duration) -> bool { true }
    pub fn detach_for_hide() {}
    pub fn detach_from(_hwnd: isize) {}
    pub fn set_media_events(_cb: impl Fn(MediaEvent) + Send + 'static) {}
    pub fn media_play(_hwnd: isize, _path: &Path, _rect: Option<Rect>) {}
    pub fn media_play_from(_hwnd: isize, _path: &Path, _rect: Option<Rect>, _from: Option<f64>) {}
    pub fn media_pause() {}
    pub fn media_toggle() -> Option<bool> { None }
    pub fn media_seek(_fraction: f64) {}
    pub fn media_reposition(_rect: Rect) {}
    pub fn media_state() -> Option<MediaState> { None }

    /// A rectangle in screen pixels (left, top, right, bottom exclusive), mirroring Windows' `RECT` field for field:
    /// the holes a tooltip cuts in the hosted preview are given in this shape, as they are there.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    // No preview host window is made on Linux: `host_exists` is always false (so a caller does not start the preview
    // thread for a tooltip), and sound and holes have nothing to act on.
    pub fn host_exists() -> bool { false }
    pub fn media_set_sound(_volume: f32, _muted: bool) {}
    pub fn set_holes(_holes: Vec<Rect>) {}
}

pub mod propcols {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    use std::time::Duration;
    use rf_core::propcols::{PropCell, PropKind};

    /// The folder comment column's name, as on Windows.
    pub const COMMENT: &str = "System.Comment";

    #[derive(Debug, Clone)]
    pub struct PropInfo {
        pub canonical: String,
        pub display: String,
        pub kind: PropKind,
        pub default_width: u16,
        pub multiple: bool,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Listing { Viewable, Column }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ReadFail { Timeout, Unavailable, OnlineOnly }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BatchEnd { Finished, Cancelled, Stalled }

    pub trait PropSource: Send + Sync {
        fn read(&self, path: &Path, names: &[Arc<str>]) -> Result<Vec<PropCell>, ReadFail>;
    }

    pub struct SystemSource;
    impl SystemSource {
        pub fn new(_limit: Duration) -> Self { Self }
        pub fn with_flags(_limit: Duration, _flags: i32) -> Self { Self }
    }
    impl PropSource for SystemSource {
        fn read(&self, _path: &Path, _names: &[Arc<str>]) -> Result<Vec<PropCell>, ReadFail> {
            Err(ReadFail::Unavailable)
        }
    }

    #[derive(Debug, Clone)]
    pub struct QueueJob {
        pub path: PathBuf,
        pub size: u64,
        pub modified_ms: i64,
    }

    pub struct Done {
        pub job: QueueJob,
        pub names: Arc<[Arc<str>]>,
        pub result: Result<Vec<PropCell>, ReadFail>,
    }

    pub struct ReadQueue;
    impl ReadQueue {
        pub fn new(_src: Arc<dyn PropSource>, _sink: impl Fn(Done) + Send + Sync + 'static) -> Self { Self }
        pub fn replace(&self, _names: Arc<[Arc<str>]>, _jobs: Vec<QueueJob>) {}
        pub fn clear(&self) {}
        pub fn waiting(&self) -> usize { 0 }
        pub fn paused(&self) -> bool { false }
    }

    pub fn list_properties(_which: Listing) -> Vec<PropInfo> { Vec::new() }
    pub fn describe(names: &[Arc<str>]) -> Vec<Option<PropInfo>> { vec![None; names.len()] }
    pub fn read_batch<T>(
        _src: &dyn PropSource,
        _jobs: impl IntoIterator<Item = (T, PathBuf)>,
        _names: &[Arc<str>],
        _cancel: &AtomicBool,
        _on_result: impl FnMut(T, Result<Vec<PropCell>, ReadFail>),
    ) -> BatchEnd {
        BatchEnd::Finished
    }
}

pub mod props {
    use std::path::Path;
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct Editable {
        pub title: String,
        pub subject: String,
        pub tags: String,
        pub comment: String,
        pub authors: String,
    }
    pub fn media_props(_path: &Path) -> Vec<(&'static str, String)> { Vec::new() }
    pub fn editable(_path: &Path) -> Option<Editable> { None }
    pub fn set_editable(_path: &Path, _old: &Editable, _new: &Editable) -> anyhow::Result<()> { Ok(()) }
}

pub mod recycle_settings {
    pub struct SystemBinSettings;
    impl rf_core::recycle_bin::BinSettingsStore for SystemBinSettings {
        fn read(&self) -> anyhow::Result<rf_core::recycle_bin::BinSettings> {
            Ok(rf_core::recycle_bin::BinSettings {
                volumes: Vec::new(),
                confirm_delete: false,
                confirm_locked: true,
            })
        }
        fn write(&self, _changes: &rf_core::recycle_bin::Changes) -> anyhow::Result<()> {
            Ok(())
        }
    }
}

pub mod removal {
    pub fn start(_on_eject: impl Fn(char, std::sync::mpsc::Sender<()>) + Send + 'static) {}
}

pub mod scrollbars {
    pub fn always_shown() -> bool { false }
}

pub mod security {
    use std::ffi::CStr;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::path::Path;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Right { Full, Modify, ReadExecute, List, Read, Write, Special }
    pub const RIGHTS: [Right; 7] = [Right::Full, Right::Modify, Right::ReadExecute, Right::List, Right::Read, Right::Write, Right::Special];
    #[derive(Debug, Clone, Default)]
    pub struct Entry {
        pub name: String,
        pub sid: String,
        pub allow: u32,
        pub deny: u32,
    }
    #[derive(Debug, Clone, Default)]
    pub struct Security {
        pub owner: Option<String>,
        pub group: Option<String>,
        pub uid: u32,
        pub gid: u32,
        pub mode: u32,
        pub entries: Vec<Entry>,
        pub null_dacl: bool,
        pub protected: bool,
    }

    fn user_name(uid: u32) -> String {
        unsafe {
            let pw = libc::getpwuid(uid as libc::uid_t);
            if !pw.is_null() && !(*pw).pw_name.is_null() {
                if let Ok(s) = CStr::from_ptr((*pw).pw_name).to_str() {
                    return format!("{s} ({uid})");
                }
            }
        }
        format!("uid:{uid}")
    }

    fn group_name(gid: u32) -> String {
        unsafe {
            let gr = libc::getgrgid(gid as libc::gid_t);
            if !gr.is_null() && !(*gr).gr_name.is_null() {
                if let Ok(s) = CStr::from_ptr((*gr).gr_name).to_str() {
                    return format!("{s} ({gid})");
                }
            }
        }
        format!("gid:{gid}")
    }

    /// Formats a POSIX mode bitmask as e.g. `rwxr-xr-x (0755)`.
    pub fn format_mode(mode: u32) -> String {
        let bits = mode & 0o7777;
        let mut s = String::with_capacity(9);
        for shift in [6, 3, 0] {
            s.push(if bits & (4 << shift) != 0 { 'r' } else { '-' });
            s.push(if bits & (2 << shift) != 0 { 'w' } else { '-' });
            s.push(if bits & (1 << shift) != 0 { 'x' } else { '-' });
        }
        format!("{s} ({bits:04o})")
    }

    pub fn read(path: &Path) -> anyhow::Result<Security> {
        let m = std::fs::metadata(path)?;
        let uid = m.uid();
        let gid = m.gid();
        let mode = m.mode() & 0o7777;
        Ok(Security {
            owner: Some(user_name(uid)),
            group: Some(group_name(gid)),
            uid,
            gid,
            mode,
            entries: Vec::new(),
            null_dacl: false,
            protected: false,
        })
    }

    pub fn set_mode(path: &Path, mode: u32) -> anyhow::Result<()> {
        let perms = std::fs::Permissions::from_mode(mode & 0o7777);
        std::fs::set_permissions(path, perms)?;
        Ok(())
    }

    pub fn ticks(_mask: u32, _is_dir: bool) -> Vec<Right> { Vec::new() }
}

pub mod sendto {
    use std::path::PathBuf;
    #[derive(Debug, Clone)]
    pub struct Target {
        pub name: String,
        pub path: PathBuf,
    }
    pub fn folder() -> Option<PathBuf> { None }
    pub fn targets() -> Vec<Target> { Vec::new() }
    pub fn send(_owner: isize, _target: &std::path::Path, _paths: &[PathBuf]) -> anyhow::Result<()> { Ok(()) }
    pub fn drop_on(_owner: isize, _target: &std::path::Path, _paths: &[PathBuf]) -> anyhow::Result<()> {
        anyhow::bail!("drop_on not implemented on Linux yet")
    }
}

pub mod settingscat {
    use std::path::Path;
    use std::sync::Arc;
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Launch {
        Page(String),
        Control(String),
        Command(String),
        Shell(String),
    }
    impl Launch {
        pub fn encode(&self) -> String { String::new() }
        pub fn decode(_s: &str) -> Option<Launch> { None }
        pub fn is_classic(&self) -> bool { false }
    }
    #[derive(Debug, Clone)]
    pub struct Entry {
        pub name: String,
        pub place: String,
        pub keywords: String,
        pub launch: Launch,
    }
    pub fn get_or_start(_cache_dir: &Path) -> Option<Arc<Vec<Entry>>> { None }
    pub fn open(_l: &Launch) -> anyhow::Result<()> { Ok(()) }
}

pub mod share {
    use std::path::PathBuf;
    pub struct Prepared;
    pub fn prepare(_paths: &[PathBuf]) -> anyhow::Result<Prepared> {
        anyhow::bail!("Windows share sheet is not available on Linux")
    }
    pub fn show(_hwnd: isize, _items: Prepared, _title: &str) -> anyhow::Result<()> { Ok(()) }
}

pub mod shell_switch {
    use std::path::{Path, PathBuf};
    pub fn is_on(_guard: &Path) -> bool { false }
    pub fn set(_guard: &Path, _on: bool) -> anyhow::Result<()> { Ok(()) }
    pub fn guard_next_to(_exe: &Path) -> Option<PathBuf> { None }
    /// Whether `ShellAppRuntime.exe` exists on this Windows installation, as on Windows: there is no such runtime on
    /// Linux, so false (the shell prompt then reads as on a Windows without it).
    pub fn has_shell_app_runtime() -> bool { false }
}

pub mod shell_window {
    use std::path::{Path, PathBuf};
    use std::time::Duration;
    pub fn wait_for_select(_dir: &Path, _timeout: Duration) -> Option<PathBuf> { None }
}

pub mod shellfolder {
    use std::path::PathBuf;
    pub const THIS_PC: &str = "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
    pub const NETWORK: &str = "::{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}";
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Place {
        pub parsing: String,
        pub name: String,
        pub fs_path: Option<PathBuf>,
    }
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ShellChild {
        pub name: String,
        pub parsing: String,
        pub is_folder: bool,
        pub fs_path: Option<PathBuf>,
        pub size: Option<u64>,
        pub modified_ms: Option<i64>,
        pub created_ms: Option<i64>,
    }
    pub fn is_namespace_name(_s: &str) -> bool { false }
    pub fn browsable(_s: &str) -> Option<Place> { None }
    pub fn display_name(_parsing: &str) -> Option<String> { None }
    pub fn parent(_parsing: &str) -> Option<Place> { None }
    pub fn devices() -> Vec<ShellChild> { Vec::new() }
    pub fn list(_parsing: &str, _cancel: &dyn Fn() -> bool, _on_batch: &mut dyn FnMut(Vec<ShellChild>)) -> anyhow::Result<usize> { Ok(0) }
    pub fn to_lines(_children: &[ShellChild]) -> String { String::new() }
    pub fn from_lines(_s: &str) -> Vec<ShellChild> { Vec::new() }
    pub fn copy_out(_sources: &[String], _dest: &std::path::Path) -> anyhow::Result<bool> { Ok(false) }
    pub fn open(_parsing: &str) -> anyhow::Result<()> { Ok(()) }
    pub fn last_segment(parsing: &str) -> &str { parsing.rsplit('/').next().unwrap_or(parsing) }
}

pub mod shellhost {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ShellMode {
        Beside,
        Shell,
    }
    pub mod mode {
        use super::ShellMode;
        pub fn detect() -> ShellMode { ShellMode::Beside }
    }
    pub mod ready {
        pub const VAR: &str = "RUSTYFILES_SHELL_READY_EVENT";
    }
}

pub mod shortcut {
    use std::path::{Path, PathBuf};
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct ShortcutInfo {
        pub target: PathBuf,
        pub args: String,
        pub working_dir: PathBuf,
        pub icon: String,
        pub icon_index: i32,
    }
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct Details {
        pub target: String,
        pub args: String,
        pub working_dir: String,
        pub comment: String,
        pub show: i32,
        pub hotkey: u16,
        pub icon: String,
        pub icon_index: i32,
        pub run_as_admin: bool,
    }
    pub fn resolve(path: &Path) -> anyhow::Result<ShortcutInfo> {
        let target = std::fs::read_link(path)?;
        Ok(ShortcutInfo { target, ..Default::default() })
    }
    pub fn create(link_path: &Path, target: &Path) -> anyhow::Result<()> {
        std::os::unix::fs::symlink(target, link_path)?;
        Ok(())
    }
    pub fn details(_path: &Path) -> anyhow::Result<Details> { Ok(Details::default()) }
    pub fn save(_path: &Path, _d: &Details) -> anyhow::Result<()> { Ok(()) }
    pub fn hotkey_text(_hotkey: u16) -> String { String::new() }
    pub fn is_access_denied(_err: &anyhow::Error) -> bool { false }
}

pub mod signature {
    use std::path::Path;
    #[derive(Debug, Clone, Default)]
    pub struct Signature {
        pub signer: String,
        pub issuer: String,
        pub digest: String,
        pub timestamp_ms: Option<i64>,
    }
    #[derive(Debug, Clone)]
    pub struct Signatures {
        pub list: Vec<Signature>,
        pub verdict: Result<(), String>,
    }
    impl Default for Signatures {
        fn default() -> Self { Self { list: Vec::new(), verdict: Ok(()) } }
    }
    pub fn read(_path: &Path) -> Option<Signatures> { None }
}

pub mod snip {}

pub mod sound {
    pub fn notify() {}
    pub fn error() {}
}

pub mod startup {}

pub mod statepipe {
    use std::time::Duration;
    pub fn pipe_name() -> String { String::new() }
    pub fn serve(_answer: impl Fn() -> String + Send + 'static) -> bool { false }
    pub fn ask(_wait: Duration) -> Option<String> { None }
}

pub mod stayup {}

pub mod switcher {
    pub mod activate {
        pub trait ActivateOps {}
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Outcome { Done, Gone, Flashed }
        pub struct Win32Ops;
        impl ActivateOps for Win32Ops {}
        pub fn activate(_ops: &mut dyn ActivateOps, _hwnd: isize) -> Outcome { Outcome::Gone }
    }
    pub mod source {
        use std::path::PathBuf;
        pub fn exe_of(_pid: u32) -> Option<PathBuf> { None }
    }
}

pub mod syncroots {
    use std::path::PathBuf;
    #[derive(Debug, Clone)]
    pub struct SyncRoot {
        pub id: String,
        pub name: String,
        pub path: PathBuf,
        /// The provider's part of the id ("ProtonDrive", "OneDrive"), as on Windows.
        pub provider: String,
        /// The CLSID of the root's registered navigation-pane item, as on Windows: always `None` here (no such
        /// registration exists on Linux), kept so the fields line up.
        pub namespace: Option<String>,
    }
    impl SyncRoot {
        /// The shell's name of the root's navigation-pane item ("::{CLSID}"), as on Windows: `None` here, as above.
        pub fn shell_item(&self) -> Option<String> {
            self.namespace.as_ref().map(|c| format!("::{c}"))
        }
    }
    pub fn list() -> Vec<SyncRoot> { Vec::new() }
    pub fn pinned_folders() -> Vec<SyncRoot> { Vec::new() }

    /// The pinned folders that are not the navigation-pane item of one of `roots`, as on Windows: the same rule,
    /// though no root carries a namespace here, so in practice everything pinned is kept.
    pub fn without_root_items(pinned: Vec<SyncRoot>, roots: &[SyncRoot]) -> Vec<SyncRoot> {
        let is_root_item = |p: &SyncRoot| {
            p.namespace.as_deref().is_some_and(|c| roots.iter().any(|r| r.namespace.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(c))))
        };
        pinned.into_iter().filter(|p| !is_root_item(p)).collect()
    }
}

pub mod sysparams {
    pub fn client_area_animation() -> bool { true }
    pub fn snap_to_default_button() -> bool { false }
    pub fn put_pointer_in(_hwnd: isize, _x: i32, _y: i32) -> bool { false }
}

pub mod sysstatus {}
pub mod taskbar_autohide {}
pub mod taskbar_hide {
    /// Why the taskbar could not be hidden, as on Windows. Nothing hides a
    /// taskbar on Linux, so no fault is ever raised.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Fault {
        GuardMissing,
        GuardNotConfirmed,
        GuardLost,
        RecordNotSaved,
    }
}

pub mod taskbar_progress {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum State { None, Busy, Normal(f32), Paused(f32), Error(f32) }
    pub fn set(_hwnd: isize, _state: State) {}
}

pub mod tasklist {
    use std::path::PathBuf;

    /// What a window tells the taskbar to start for it, as on Windows: kept so `Task::relaunch` has the same shape
    /// (a program, its arguments, an optional display name and icon resource).
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Relaunch {
        pub program: PathBuf,
        pub args: String,
        pub name: Option<String>,
        pub icon: Option<(PathBuf, i32)>,
    }

    /// One taskbar button's window, as on Windows. No window list is read here (see [`tasks`]), so a `Task` is only
    /// ever built by callers' own tests.
    #[derive(Clone, Debug)]
    pub struct Task {
        pub hwnd: isize,
        pub title: String,
        pub pid: u32,
        pub exe: Option<PathBuf>,
        pub app_id: Option<String>,
        pub minimized: bool,
        pub relaunch: Option<Relaunch>,
    }

    impl Task {
        /// What a taskbar groups by: the app id, else the program path (case-insensitive), else the pid.
        pub fn group(&self) -> String {
            match (&self.app_id, &self.exe) {
                (Some(id), _) => id.to_lowercase(),
                (None, Some(exe)) => exe.to_string_lossy().to_lowercase(),
                (None, None) => format!("pid:{}", self.pid),
            }
        }
    }

    /// Tasks grouped like taskbar buttons: (group key, its windows), in order of first appearance.
    pub fn grouped(tasks: Vec<Task>) -> Vec<(String, Vec<Task>)> {
        let mut groups: Vec<(String, Vec<Task>)> = Vec::new();
        for t in tasks {
            let k = t.group();
            match groups.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1.push(t),
                None => groups.push((k, vec![t])),
            }
        }
        groups
    }

    /// The current task windows, as on Windows: desktop windows are not enumerated here, so the list is empty.
    pub fn tasks() -> Vec<Task> { Vec::new() }

    /// The processes that show a task window and run `exe`, as on Windows: none, for the same reason as [`tasks`].
    pub fn processes_with_task_windows(_exe: &std::path::Path) -> Vec<u32> { Vec::new() }

    /// The full path of the program a process runs, as on Windows: `/proc/<pid>/exe` here, which the kernel answers
    /// for our own processes and says `None` for others it will not name.
    pub fn process_exe_path(pid: u32) -> Option<PathBuf> {
        std::fs::read_link(format!("/proc/{pid}/exe")).ok()
    }

    /// What changed among the task windows (coalesced over a frame), as on Windows.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Changes {
        pub list: bool,
        pub titles: bool,
        pub active: bool,
    }

    /// Watches the task windows; drop to stop, as on Windows. No window events exist to watch here, so a watch
    /// holds nothing and never calls back.
    pub struct TaskWatch;

    pub fn watch(_on_change: impl Fn(Changes) + Send + 'static) -> anyhow::Result<TaskWatch> { Ok(TaskWatch) }
}
pub mod toasts {}

pub mod tray {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TrayEvent { Open, NewWindow, Settings, Quit }
    #[derive(Debug, Clone, Default)]
    pub struct Labels {
        pub tooltip: String,
        pub open: String,
        pub new_window: String,
        pub settings: String,
        pub quit: String,
    }
    pub fn set_handler(_f: impl Fn(TrayEvent) + Send + 'static) {}
    pub fn show(_labels: Labels) {}
    pub fn hide() {}
    pub fn set_icon_file(_file: Option<&str>) {}
    pub fn notify(title: &str, body: &str) {
        let _ = std::process::Command::new("notify-send").args(["--app-name=RustyFiles", title, body]).spawn();
    }
}

pub mod tray_wire {}
pub mod trayhost {}

pub mod ui_watch {
    pub fn start(_what: &'static str) {}
}

pub mod usn {
    #[derive(Debug, Clone, Copy)]
    pub struct Gap;
}

pub mod vfiles {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::AtomicBool;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Clash { KeepBoth, Skip, Replace }
    #[derive(Debug, Clone, Default)]
    pub struct Progress<'a> {
        pub bytes: (u64, u64),
        pub files: (usize, usize),
        pub current: Option<&'a str>,
    }
    #[derive(Debug, Clone, Default)]
    pub struct Pasted {
        pub arrived: Vec<PathBuf>,
        pub failed: usize,
        pub first_error: Option<String>,
        pub cancelled: bool,
    }
    pub fn clipboard_has() -> bool { false }
    pub fn clipboard_clashes(_dest: &Path) -> anyhow::Result<Vec<String>> { Ok(Vec::new()) }
    pub fn paste_clipboard_with(_dest: &Path, _clash: Clash, _progress: &mut dyn FnMut(Progress), _cancel: &AtomicBool) -> anyhow::Result<Pasted> {
        Ok(Pasted::default())
    }
    pub fn drag_paths(_data: *mut std::ffi::c_void, _fetch: bool) -> Option<Vec<PathBuf>> { None }
    pub fn keep_dropped(paths: Vec<PathBuf>) -> Vec<PathBuf> { paths }
}

pub mod weather {
    /// The condition families the WMO codes fall into, as on Windows: the same mapping, so the dock's weather
    /// picture picks the same glyph for a code on either system.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Condition {
        Clear,
        MainlyClear,
        PartlyCloudy,
        Overcast,
        Fog,
        Drizzle,
        Rain,
        FreezingRain,
        RainShowers,
        Snow,
        SnowGrains,
        SnowShowers,
        Thunderstorm,
        ThunderstormHail,
        Unknown,
    }

    /// WMO weather interpretation codes, as Open-Meteo documents them.
    pub fn condition(code: u8) -> Condition {
        match code {
            0 => Condition::Clear,
            1 => Condition::MainlyClear,
            2 => Condition::PartlyCloudy,
            3 => Condition::Overcast,
            45 | 48 => Condition::Fog,
            51 | 53 | 55 => Condition::Drizzle,
            56 | 57 | 66 | 67 => Condition::FreezingRain,
            61 | 63 | 65 => Condition::Rain,
            71 | 73 | 75 => Condition::Snow,
            77 => Condition::SnowGrains,
            80..=82 => Condition::RainShowers,
            85 | 86 => Condition::SnowShowers,
            95 => Condition::Thunderstorm,
            96 | 99 => Condition::ThunderstormHail,
            _ => Condition::Unknown,
        }
    }

    /// GET of an `https://` URL with a body of at most `max_body` bytes, as on Windows (WinHTTP there): not done
    /// here yet, so an error, which the dock's weather and calendar feeds already treat as "no answer this round".
    pub fn http_get_limited(_url: &str, _timeout_ms: u32, _max_body: usize) -> anyhow::Result<String> {
        anyhow::bail!("network fetch is not implemented on Linux yet")
    }
}

pub mod weather_location {
    pub fn windows_permission_cached() -> bool { false }
}

pub mod winkey {}
pub mod workfit {}

pub mod wsearch {
    use std::path::{Path, PathBuf};
    #[derive(Debug, Clone)]
    pub struct Hit {
        pub path: PathBuf,
        pub entry: rf_core::Entry,
    }
    pub fn is_indexed(_root: &Path) -> bool { false }
    pub fn search(
        _root: &Path,
        _query: &str,
        _max: usize,
        _cancel: &dyn Fn() -> bool,
        _on_batch: &mut dyn FnMut(Vec<Hit>),
    ) -> anyhow::Result<u64> {
        Ok(0)
    }
}

pub mod package {
    use std::path::{Path, PathBuf};
    pub fn full_name() -> Option<String> { None }
    pub fn store_update_available() -> anyhow::Result<bool> { Ok(false) }
    pub fn launch_path(exe: &Path) -> PathBuf { exe.to_path_buf() }
    pub fn is_packaged() -> bool { false }
}

pub mod folder_procs {
    use std::path::{Path, PathBuf};
    use std::time::Duration;
    pub fn lies_in(exe: &Path, dir: &Path) -> bool { exe.starts_with(dir) }
    pub fn running_in(_dir: &Path) -> Vec<(u32, PathBuf)> { Vec::new() }
    pub fn end_in(_dir: &Path, _wait: Duration) -> usize { 0 }
}

pub mod holders {
    pub fn own_handles_on(_letter: char) -> Vec<String> { Vec::new() }
    pub fn all_handles_on(_letter: char) -> (Vec<String>, Vec<String>) { (Vec::new(), Vec::new()) }
}

pub mod duplicates {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
    use crate::diskusage::DiskTree;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(u8)]
    pub enum Phase {
        Sizes = 0,
        Starts = 1,
        Whole = 2,
        Done = 3,
    }

    #[derive(Default)]
    pub struct Progress {
        phase: AtomicU8,
        pub files_done: AtomicU64,
        pub files_total: AtomicU64,
        pub bytes_done: AtomicU64,
        pub bytes_total: AtomicU64,
    }
    impl Progress {
        pub fn phase(&self) -> Phase {
            match self.phase.load(Ordering::Relaxed) {
                0 => Phase::Sizes,
                1 => Phase::Starts,
                2 => Phase::Whole,
                _ => Phase::Done,
            }
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Dup {
        pub path: PathBuf,
        pub modified: u64,
        pub links: Vec<PathBuf>,
        pub protected: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Group {
        pub size: u64,
        pub files: Vec<Dup>,
    }
    impl Group {
        pub fn wasted(&self) -> u64 {
            let plain = self.files.iter().filter(|d| d.links.is_empty()).count() as u64;
            let keep = if plain as usize == self.files.len() { 1 } else { 0 };
            self.size * plain.saturating_sub(keep)
        }
    }

    #[derive(Debug, Default, Clone)]
    pub struct Outcome {
        pub groups: Vec<Group>,
        pub skipped: u32,
        pub cancelled: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Candidate {
        pub path: PathBuf,
        pub size: u64,
    }

    pub struct DupScan {
        progress: Arc<Progress>,
        outcome: Option<Outcome>,
    }
    impl DupScan {
        pub fn start(_tree: Arc<DiskTree>, _under: u32, _min: u64) -> DupScan {
            let progress = Arc::new(Progress::default());
            progress.phase.store(Phase::Done as u8, Ordering::Relaxed);
            DupScan { progress, outcome: Some(Outcome::default()) }
        }
        pub fn progress(&self) -> &Progress { &self.progress }
        pub fn take(&self) -> Option<Outcome> { self.outcome.clone() }
        pub fn cancel(&self) {}
    }

    pub fn unchanged(_path: &Path, _size: u64, _modified: u64) -> bool { false }
    pub fn readers_for(_root: &Path) -> usize { 1 }
}

/// Pictures on Linux: the source is decoded here (the `image` crate covers the formats this
/// app opens) and `rf-convert` writes it in the asked format next to the original, as the
/// Windows layer does. Part of the Linux port (issue 1362).
pub mod convert {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};

    use rf_convert::{Frame, Picture, PictureFormat, PictureOptions};

    pub struct Outcome {
        pub source: PathBuf,
        pub result: anyhow::Result<PathBuf>,
    }

    /// The source's EXIF note as the result is to carry it, when the options ask for it and the format holds one (JPEG, PNG,
    /// WebP): the same rule as the Windows layer's converter.
    fn exif_for(source: &Path, format: PictureFormat, options: &PictureOptions) -> Option<Vec<u8>> {
        if options.metadata == rf_convert::Metadata::Remove || !matches!(format, PictureFormat::Jpeg | PictureFormat::Png | PictureFormat::Webp) {
            return None;
        }
        rf_convert::read_exif(source).and_then(|raw| rf_convert::prepare_exif(&raw, options.metadata))
    }

    /// The frames of an animated source (GIF, APNG, WebP), each a full canvas of the animation's size, or `None` when the source
    /// holds one frame or its decoder is not here. A frame is drawn at its own place on the canvas (`left`, `top`) over the one
    /// before it, which is what a GIF that does not clear its frames expects.
    fn animation(source: &Path) -> Option<Vec<Frame>> {
        use image::AnimationDecoder as _;
        let reader = image::ImageReader::open(source).ok()?.with_guessed_format().ok()?;
        let format = reader.format()?;
        let file = reader.into_inner();
        let frames = match format {
            image::ImageFormat::Gif => image::codecs::gif::GifDecoder::new(file).ok()?.into_frames().collect_frames().ok()?,
            image::ImageFormat::Png => image::codecs::png::PngDecoder::new(file).ok()?.apng().ok()?.into_frames().collect_frames().ok()?,
            image::ImageFormat::WebP => image::codecs::webp::WebPDecoder::new(file).ok()?.into_frames().collect_frames().ok()?,
            _ => return None,
        };
        if frames.len() < 2 {
            return None;
        }
        let (w, h) = frames.iter().fold((0u32, 0u32), |(w, h), f| {
            (w.max(f.left().saturating_add(f.buffer().width())), h.max(f.top().saturating_add(f.buffer().height())))
        });
        if w == 0 || h == 0 {
            return None;
        }
        let mut out = Vec::with_capacity(frames.len());
        let mut canvas = image::RgbaImage::new(w, h);
        for f in frames {
            let (num, den) = f.delay().numer_denom_ms();
            image::imageops::replace(&mut canvas, f.buffer(), i64::from(f.left()), i64::from(f.top()));
            out.push(Frame { width: w, height: h, rgba: canvas.clone().into_raw(), delay_ms: num / den.max(1) });
        }
        Some(out)
    }

    /// One picture: `source` decoded, written as `format` into the folder it is in. Gives the new file, which is never the
    /// original (`rf_convert::write_new` numbers a name that is taken). An animated source keeps its frames for a format that
    /// holds them, unless the options ask for the first frame only.
    pub fn picture(source: &Path, format: PictureFormat, options: &PictureOptions) -> anyhow::Result<PathBuf> {
        let dir = source.parent().ok_or_else(|| anyhow::anyhow!("{} has no folder", source.display()))?;
        let name = rf_convert::target_name(source, format.ext());
        let exif = exif_for(source, format, options);
        if !options.first_frame_only && rf_convert::holds_animation(format)
            && let Some(frames) = animation(source)
        {
            let bytes = rf_convert::encode_animation(&frames, format, options)?;
            return Ok(rf_convert::write_new(dir, &name, &bytes)?);
        }
        let decoded = image::ImageReader::open(source)?.with_guessed_format()?.decode()?;
        let rgba = decoded.to_rgba8();
        let bytes = rf_convert::encode_picture_with(
            Picture { width: rgba.width(), height: rgba.height(), rgba: rgba.as_raw() },
            format,
            options,
            exif.as_deref(),
        )?;
        Ok(rf_convert::write_new(dir, &name, &bytes)?)
    }

    /// Converts a batch, one file after another: `progress(done, total, name)` as each file ends, and `cancel` stops the files not
    /// yet begun (one in work is finished, so no half-written file is left). The outcomes are in the order of `sources`, and a
    /// file that was not begun is not among them.
    pub fn pictures(
        sources: &[PathBuf],
        format: PictureFormat,
        options: &PictureOptions,
        cancel: &AtomicBool,
        progress: &(dyn Fn(u32, u32, &str) + Sync),
    ) -> Vec<Outcome> {
        let total = sources.len() as u32;
        let mut out = Vec::with_capacity(sources.len());
        for (i, source) in sources.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let result = picture(source, format, options);
            let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            progress(i as u32 + 1, total, &name);
            out.push(Outcome { source: source.clone(), result });
        }
        out
    }

    /// Converts a batch with the caller's own per-file conversion, as on Windows' `pictures_with`: one file after
    /// another on this thread (the caller's is a background one), `progress(done, total, name)` as each file ends,
    /// and `cancel` stops the files not yet begun. The outcomes are in the order of `sources`; a file that was not
    /// begun is not among them, and a converter that panics ends only its file.
    pub fn pictures_with(
        sources: &[PathBuf],
        cancel: &AtomicBool,
        progress: &(dyn Fn(u32, u32, &str) + Sync),
        convert: &(dyn Fn(&Path) -> anyhow::Result<PathBuf> + Sync + std::panic::RefUnwindSafe),
    ) -> Vec<Outcome> {
        let total = sources.len() as u32;
        let mut out = Vec::with_capacity(sources.len());
        for (i, source) in sources.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| convert(source)))
                .unwrap_or_else(|_| Err(anyhow::anyhow!("the file could not be read as a picture")));
            let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            progress(i as u32 + 1, total, &name);
            out.push(Outcome { source: source.clone(), result });
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use std::path::{Path, PathBuf};
        use std::sync::atomic::AtomicBool;

        use rf_convert::{PictureFormat, PictureOptions};

        use super::{picture, pictures};

        fn scratch(name: &str) -> PathBuf {
            let d = std::env::temp_dir().join(format!("rf-linux-convert-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).unwrap();
            d
        }

        fn png(path: &Path, w: u32, h: u32) {
            image::RgbaImage::from_pixel(w, h, image::Rgba([200, 30, 40, 255])).save(path).unwrap();
        }

        /// A two-frame animated GIF, 8x8.
        fn gif(path: &Path) {
            use image::codecs::gif::GifEncoder;
            let mut bytes = Vec::new();
            {
                let mut enc = GifEncoder::new(&mut bytes);
                for color in [[255, 0, 0, 255], [0, 0, 255, 255]] {
                    let img = image::RgbaImage::from_pixel(8, 8, image::Rgba(color));
                    enc.encode_frame(image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(100, 1))).unwrap();
                }
            }
            std::fs::write(path, bytes).unwrap();
        }

        #[test]
        fn a_picture_is_converted_next_to_its_original() {
            let d = scratch("one");
            let src = d.join("photo.png");
            png(&src, 40, 20);
            let out = picture(&src, PictureFormat::Jpeg, &PictureOptions::default()).unwrap();
            assert_eq!(out.parent(), Some(d.as_path()));
            assert_eq!(out.file_name().unwrap(), "photo.jpg");
            let back = image::open(&out).unwrap();
            assert_eq!((back.width(), back.height()), (40, 20));
            assert!(src.exists(), "the original stays");
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn the_asked_longest_side_is_kept() {
            let d = scratch("side");
            let src = d.join("big.png");
            png(&src, 400, 200);
            let options = PictureOptions { max_side: Some(40), ..Default::default() };
            let out = picture(&src, PictureFormat::Png, &options).unwrap();
            let back = image::open(&out).unwrap();
            assert_eq!((back.width(), back.height()), (40, 20));
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn an_icon_holds_the_usual_sizes() {
            let d = scratch("ico");
            let src = d.join("logo.png");
            png(&src, 300, 150);
            let out = picture(&src, PictureFormat::Ico, &PictureOptions::default()).unwrap();
            let bytes = std::fs::read(&out).unwrap();
            // ICONDIR: reserved 0, type 1, then the number of pictures inside
            assert_eq!(&bytes[..4], [0, 0, 1, 0]);
            let count = u16::from_le_bytes([bytes[4], bytes[5]]);
            assert!(count >= 4, "an icon of a 300 px picture holds several sizes, not {count}");
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn an_animated_gif_keeps_its_frames() {
            use image::AnimationDecoder as _;
            let d = scratch("anim");
            let src = d.join("anim.gif");
            gif(&src);
            let out = picture(&src, PictureFormat::Gif, &PictureOptions::default()).unwrap();
            let bytes = std::fs::read(&out).unwrap();
            let frames = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).unwrap().into_frames().collect_frames().unwrap();
            assert_eq!(frames.len(), 2);
            // and the first frame only, when asked
            let still = picture(&src, PictureFormat::Gif, &PictureOptions { first_frame_only: true, ..Default::default() }).unwrap();
            let bytes = std::fs::read(&still).unwrap();
            let frames = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes)).unwrap().into_frames().collect_frames().unwrap();
            assert_eq!(frames.len(), 1);
            let _ = std::fs::remove_dir_all(&d);
        }

        #[test]
        fn a_batch_reports_each_file_and_stops_when_cancelled() {
            let d = scratch("batch");
            for n in ["a.png", "b.png", "c.png"] {
                png(&d.join(n), 10, 10);
            }
            let sources = [d.join("a.png"), d.join("b.png"), d.join("c.png")];
            let seen = std::sync::Mutex::new(Vec::new());
            let progress = |done: u32, total: u32, name: &str| seen.lock().unwrap().push((done, total, name.to_string()));
            let out = pictures(&sources, PictureFormat::Jpeg, &PictureOptions::default(), &AtomicBool::new(false), &progress);
            assert_eq!(out.len(), 3);
            assert!(out.iter().all(|o| o.result.is_ok()));
            assert_eq!(seen.lock().unwrap().len(), 3);
            assert_eq!(seen.lock().unwrap().last().unwrap(), &(3, 3, "c.png".to_string()));
            // cancelled before it starts: nothing is begun, nothing is reported
            let seen = std::sync::Mutex::new(Vec::new());
            let progress = |done: u32, total: u32, name: &str| seen.lock().unwrap().push((done, total, name.to_string()));
            let out = pictures(&sources, PictureFormat::Jpeg, &PictureOptions::default(), &AtomicBool::new(true), &progress);
            assert!(out.is_empty());
            assert!(seen.lock().unwrap().is_empty());
            let _ = std::fs::remove_dir_all(&d);
        }
    }
}

pub mod convert_audio {
    use std::path::{Path, PathBuf};
    use rf_convert::{AudioFormat, AudioOptions};

    pub fn convert_file(
        _source: &Path,
        _format: AudioFormat,
        _options: &AudioOptions,
        _on_dest: &dyn Fn(&Path),
        _progress: &mut dyn FnMut(f32),
        _cancel: &dyn Fn() -> bool,
    ) -> anyhow::Result<Option<PathBuf>> {
        anyhow::bail!("audio conversion is not implemented on Linux yet")
    }
}

pub mod convert_documents {
    use std::path::PathBuf;
    use std::sync::atomic::AtomicBool;
    use rf_convert::{PictureFormat, PictureOptions};
    use crate::convert::Outcome;

    pub struct PdfMade {
        pub path: PathBuf,
        pub skipped: Vec<(PathBuf, String)>,
        pub pages: usize,
    }

    pub struct PagesOutcome {
        pub source: PathBuf,
        pub result: anyhow::Result<Vec<PathBuf>>,
    }

    pub fn pictures_to_pdf(
        _sources: &[PathBuf],
        _options: &PictureOptions,
        _cancel: &AtomicBool,
        _progress: &(dyn Fn(u32, u32, &str) + Sync),
    ) -> anyhow::Result<Option<PdfMade>> {
        anyhow::bail!("document conversion is not implemented on Linux yet")
    }

    pub fn pictures_to_pdfs(
        sources: &[PathBuf],
        _options: &PictureOptions,
        _cancel: &AtomicBool,
        _progress: &(dyn Fn(u32, u32, &str) + Sync),
    ) -> Vec<Outcome> {
        sources.iter().map(|s| Outcome {
            source: s.clone(),
            result: Err(anyhow::anyhow!("document conversion is not implemented on Linux yet")),
        }).collect()
    }

    pub fn pdf_pages(
        sources: &[PathBuf],
        _format: PictureFormat,
        _options: &PictureOptions,
        _dpi: u32,
        _cancel: &AtomicBool,
        _progress: &(dyn Fn(u32, u32, &str) + Sync),
    ) -> Vec<PagesOutcome> {
        sources.iter().map(|s| PagesOutcome {
            source: s.clone(),
            result: Err(anyhow::anyhow!("PDF conversion is not implemented on Linux yet")),
        }).collect()
    }
}

pub mod convert_video {
    /// What the conversion work tells its caller, as on Windows (Media Foundation there): the same two calls, so a
    /// reporter's protocol lines are the same on either system.
    pub trait Reporter {
        /// How far the work is (0 to 1). `false` asks the work to stop.
        fn progress(&mut self, done: f64) -> bool;
        /// Something that did not stop the work but the user should know (a sound that could not be taken along).
        fn note(&mut self, _what: &str) {}
    }

    /// Does `job` (reads `job.source`, writes `job.dest`), as on Windows: video conversion is not implemented on
    /// Linux yet, so an error the helper reports as a failed conversion, never a half-written file taken as done.
    pub fn run(_job: &rf_convert::VideoJob, _rep: &mut dyn Reporter) -> anyhow::Result<()> {
        anyhow::bail!("video conversion is not implemented on Linux yet")
    }

    pub fn encoders() -> rf_convert::Encoders { rf_convert::Encoders::default() }
    pub fn encoders_cached() -> rf_convert::Encoders { rf_convert::Encoders::default() }
    pub fn default_options() -> rf_convert::VideoOptions { rf_convert::VideoOptions::default() }
}

pub mod thumb_disk {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use crate::thumbs::Bgra;

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub struct Key;
    pub struct Store;

    pub fn configure(_dir: Option<PathBuf>, _enabled: bool, _limit_mb: u64) {}
    pub fn store() -> Option<Arc<Store>> { None }
    pub fn usage() -> Option<(u64, u64)> { None }
    pub fn clear_async(_dir: Option<PathBuf>) {}
    pub fn key_for(_path: &Path, _px: u32, _fit: u32, _kind: u8) -> Option<(Arc<Store>, Key)> { None }
    pub fn get_safe(_store: &Store, _key: &Key) -> Option<Bgra> { None }
    pub fn put_safe(_store: &Store, _key: &Key, _b: &Bgra) {}
}

pub mod embedded_thumb {
    use std::path::Path;
    use crate::thumbs::Bgra;
    pub fn set_enabled(_on: bool) {}
    pub fn handles(_path: &Path) -> bool { false }
    pub fn thumbnail(_path: &Path, _size: u32) -> Option<Bgra> { None }
}

pub mod tr {
    pub fn set_translator(_f: fn(&'static str) -> &'static str) {}
    pub fn tr(text: &'static str) -> &'static str { text }
}

pub mod wt_profiles {
    use crate::thumbs::Bgra;
    #[derive(Clone)]
    pub struct Profile {
        pub name: String,
        pub id: String,
        pub icon: Option<Bgra>,
    }
    pub fn profiles(_px: u32) -> Vec<Profile> { Vec::new() }
}

pub mod sftp {
    use std::path::Path;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct SftpUrl {
        pub host: String,
        pub port: u16,
        pub user: Option<String>,
        pub path: String,
    }

    pub fn is_sftp(p: &Path) -> bool {
        p.to_str().is_some_and(|s| s.len() > 7 && s.as_bytes()[..7].eq_ignore_ascii_case(b"sftp://"))
    }

    impl SftpUrl {
        pub fn parse(_s: &str) -> Option<SftpUrl> { None }
        pub fn user_name(&self) -> String { self.user.clone().unwrap_or_default() }
        pub fn target(&self) -> String { format!("{}@{}:{}", self.user_name(), self.host, self.port) }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum Question {
        UnknownKey { target: String, algorithm: String, fingerprint: String },
        Password { target: String, wrong: bool, keys: bool },
    }

    impl Question {
        pub fn encode(&self) -> String { String::new() }
        pub fn decode(_error: &str) -> Option<Question> { None }
    }

    pub fn set_password(_target: &str, _password: String) {}
    pub fn trust(_target: &str, _fingerprint: &str) -> std::io::Result<()> { Ok(()) }
    pub fn list(_url: &str) -> std::io::Result<Vec<rf_core::Entry>> {
        Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "SFTP is not implemented on Linux yet"))
    }
}

pub mod cursor_blur {
    /// The helper's argument: `rustyfiles --cursor-blur`, as on Windows.
    pub const ARG: &str = "--cursor-blur";

    /// At most this many copies a frame, however long the trail (the cost ceiling of one frame).
    pub const MAX_COPIES: usize = 100;
    /// The trail's box is at most this wide and high.
    pub const MAX_BOX: i32 = 1024;
    /// The trail follows at most this many milliseconds of the pointer's path, and at least [`MIN_LENGTH`].
    pub const MAX_LENGTH: u8 = 150;
    pub const MIN_LENGTH: u8 = 10;

    /// What the user set in Settings, sent on stdin as one line (`opacity=50 length=10 minspeed=29`, see
    /// [`Params::line`]), as on Windows. The fields are the settings page's to read back as defaults.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Params {
        pub opacity: u8,
        pub length: u8,
        pub min_speed: u8,
        pub hide: bool,
        pub hide_speed: u8,
        pub blur: bool,
        pub shake: bool,
    }

    impl Default for Params {
        /// The defaults the mod's look picked: 50 %, 25 ms, about 29 cm/s, the real pointer hidden above 30 cm/s.
        fn default() -> Self {
            Params { opacity: 50, length: 25, min_speed: 29, hide: true, hide_speed: 30, blur: true, shake: false }
        }
    }

    impl Params {
        /// The line the parent writes on the helper's stdin (without the newline).
        pub fn line(&self) -> String {
            format!(
                "opacity={} length={} minspeed={} hide={} hidespeed={} blur={} shake={}",
                self.opacity,
                self.length,
                self.min_speed,
                u8::from(self.hide),
                self.hide_speed,
                u8::from(self.blur),
                u8::from(self.shake)
            )
        }

        /// The settings of one stdin line, on top of `base`: words that are not `key=number` of a known key are
        /// ignored and numbers out of range are clamped, as on Windows.
        pub fn parse(line: &str, base: Params) -> Params {
            let mut p = base;
            for word in line.split_whitespace() {
                let Some((key, value)) = word.split_once('=') else { continue };
                let Ok(n) = value.trim().parse::<u32>() else { continue };
                let n = n.min(255) as u8;
                match key {
                    "opacity" => p.opacity = n.min(100),
                    "length" => p.length = n.clamp(MIN_LENGTH, MAX_LENGTH),
                    "minspeed" => p.min_speed = n.min(200),
                    "hide" => p.hide = n != 0,
                    "hidespeed" => p.hide_speed = n.clamp(10, 120),
                    "blur" => p.blur = n != 0,
                    "shake" => p.shake = n != 0,
                    _ => {}
                }
            }
            p
        }
    }

    /// Runs the helper process (`rustyfiles --cursor-blur`), returning its exit code: the pointer trail is not
    /// drawn on Linux yet, so the helper ends at once with 0 (the parent's supervisor then simply has nothing to
    /// feed, as it does after a helper that ends cleanly).
    pub fn helper_main() -> i32 { 0 }

    /// Puts the user's pointers back if a helper hid them, as on Windows: no helper here ever hides one, so nothing
    /// to put back.
    pub fn restore_if_hidden() {}
}

pub mod openwith {
    use std::path::PathBuf;

    /// One app offered for a file type, as on Windows: the name its menu row shows, where its icon lives, its icon
    /// index, and its icon when one was read. No handler is read here (see [`handlers`]), so an `App` is only ever
    /// built by callers' own code.
    #[derive(Clone)]
    pub struct App {
        pub name: String,
        pub icon_location: String,
        pub icon_index: i32,
        pub icon: Option<crate::ctxmenu::ShellIcon>,
    }

    /// The apps offered for `ext` (".glb"), as on Windows (from the shell's associations there): none here, there is
    /// no such association store on Linux yet, so the menu offers only the user's own programs and the chooser.
    pub fn handlers(_ext: &str) -> Vec<App> { Vec::new() }

    /// The extension (".glb") "Open with" lists apps for: the items' own, when they all have the same one, as on
    /// Windows. `None` for a folder's background or mixed types.
    pub fn ext_for_items(items: &[PathBuf]) -> Option<String> {
        let ext = |p: &std::path::Path| p.extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase()));
        let first = ext(items.first()?)?;
        items.iter().all(|p| ext(p).as_ref() == Some(&first)).then_some(first)
    }

    /// Opens `items` with the handler named `name` for `ext`, as on Windows: not done on Linux yet, so an error the
    /// caller logs, never a silent success.
    pub fn invoke(_ext: &str, _name: &str, _items: &[PathBuf]) -> anyhow::Result<()> {
        anyhow::bail!("open with is not implemented on Linux yet")
    }
}

pub mod picker_uia {
    /// Commands sent from a UIA client back to the picker window, as on Windows.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum PickerUiaCmd {
        SetName(String),
        Accept,
        Cancel,
    }

    /// Static labels and initial state placed over UIA, as on Windows.
    #[derive(Debug, Clone)]
    pub struct PickerUiaConfig {
        pub title: String,
        pub edit_label: String,
        pub ok_label: String,
        pub cancel_label: String,
        pub initial_name: String,
    }

    /// The parts of the picker a UIA client sees, for [`PickerUiaHandle::set_bounds`].
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PickerPart {
        Name,
        Accept,
        Cancel,
    }

    /// The handle of an attached provider: there is no UIA on Linux, so [`attach`] never makes one; the type is
    /// kept (with the two setters the picker calls) so the picker's `Option<Rc<...>>` and its canvas probes line
    /// up, and a settled handle would simply record nothing.
    pub struct PickerUiaHandle;

    impl PickerUiaHandle {
        pub fn set_name(&self, _name: &str) {}
        pub fn set_bounds(&self, _part: PickerPart, _rect: (i32, i32, i32, i32)) {}
    }

    /// Attaches a UIA provider to the picker window, as on Windows: `None` here, which the picker already handles
    /// as "no automation client", exactly like a window the provider could not attach to there.
    pub fn attach(_hwnd: isize, _cfg: PickerUiaConfig, _on_cmd: impl Fn(PickerUiaCmd) + Send + Sync + 'static) -> Option<PickerUiaHandle> {
        None
    }
}
