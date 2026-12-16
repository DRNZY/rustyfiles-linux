//! Linux shim for the Velopack installer/updater (issue 2): there is no
//! Velopack on Linux, so no update ever waits, checks or downloads. The
//! version helpers answer from the crate version, which is all the About
//! page and the status center ask for.

use gpui_kit::*;

use crate::settings::Settings;

pub const REPO: &str = "https://github.com/DRNZY/rustyfiles-linux";
pub const APP_ID: &str = "velopack.rustyfiles";
pub const IMPORTANT_MARK: &str = "<!-- rustyfiles: important -->";

pub fn window_app_id() -> &'static str {
    APP_ID
}

pub fn applies_update_at_start(_first_arg: Option<&str>, _packaged: bool, _pending: Option<&str>, _dismissed: Option<&str>) -> bool {
    false
}

pub fn startup() {}

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    NotInstalled,
    Store,
    StoreUpdate,
    Idle,
    Checking,
    UpToDate,
    Available(String),
    Downloading(String, u8),
    Ready(String),
    Failed(String),
}

pub fn state() -> State {
    State::NotInstalled
}

pub fn is_important(_version: &str) -> bool {
    false
}

pub fn ready_since() -> Option<std::time::Instant> {
    None
}

pub fn busy() -> bool {
    false
}

pub fn set_beta_updates(_on: bool) {}

pub fn is_beta(_version: &str) -> bool {
    false
}

pub fn takes_betas(_switch_on: bool, _this_version: &str) -> bool {
    false
}

pub fn version_full() -> String {
    version()
}

pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

pub fn deltas_are_the_smaller_download(_deltas: &[u64], _full: u64) -> bool {
    true
}

pub fn check(_download: bool) {}

pub fn check_quietly(_download: bool) {}

pub fn newer_than_waiting(_target: &str, _waiting: &str) -> bool {
    false
}

pub fn download_available() {}

pub fn spawn_checks(_cx: &mut App, _changed: impl Fn(&mut App) + 'static) {}

pub async fn redraw_while_busy(_cx: &mut AsyncApp) {}

pub fn restart_to_update() {}

pub fn star_due(_s: &Settings) -> bool {
    false
}

pub const DONATE: &str = "https://github.com/DRNZY/rustyfiles-linux";

pub fn donate_due(_s: &Settings) -> bool {
    false
}

pub fn donate_answered(_s: &mut Settings, _donated: bool) {}

pub fn count_start(_cx: &mut App) {}
