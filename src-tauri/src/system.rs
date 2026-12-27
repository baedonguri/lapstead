//! Everything the app asks of the system it runs on. This is the only file that names a system:
//! another one gets its own crate next to `crates/mac` and has to offer the same things here.

#[cfg(target_os = "macos")]
pub use lapstead_mac::{
    app_icon, clear_notice, on_app_started, on_displays_changed, on_press, open_access_settings, open_login_settings,
    opens_at_login, request_access, set_opens_at_login, show_notice, started_at_login, Mac as System, Notice,
};

#[cfg(not(target_os = "macos"))]
compile_error!("Lapstead runs on macOS only. See \"Another system\" in docs/architecture.md.");
