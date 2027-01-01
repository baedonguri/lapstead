//! The system the app runs on, and what Tauri does differently there. This is the only file that names one: another
//! system gets its own crate next to `crates/mac` and `crates/windows`, implements `Platform` there and is named here.

use lapstead_core::Platform;
#[cfg(not(feature = "measure"))]
use std::path::PathBuf;
use tauri::tray::TrayIconBuilder;
use tauri::{include_image, RunEvent, Url, Wry};
#[cfg(not(feature = "measure"))]
use tauri::{AppHandle, Manager};

#[cfg(target_os = "macos")]
pub use lapstead_mac::MacPlatform as Host;

#[cfg(windows)]
pub use lapstead_windows::WindowsPlatform as Host;

#[cfg(not(any(target_os = "macos", windows)))]
compile_error!("Lapstead runs on macOS and Windows only. See \"Another system\" in docs/architecture.md.");

/// The windows and displays of that system.
pub type HostDesktop = <Host as Platform>::Desktop;

/// Where the page of the app itself comes from: the scheme and the host.
#[cfg(target_os = "macos")]
pub const OWN_PAGE: (&str, &str) = ("tauri", "localhost");
#[cfg(windows)]
pub const OWN_PAGE: (&str, &str) = ("http", "tauri.localhost");

/// Where layouts and settings are kept. The development build has a folder of its own, so trying things out never
/// touches real layouts.
#[cfg(all(target_os = "macos", not(feature = "measure")))]
pub fn folder(app: &AppHandle) -> tauri::Result<PathBuf> {
    let name = if app.config().identifier.ends_with(".dev") { "lapstead-dev" } else { "lapstead" };
    Ok(app.path().home_dir()?.join(".config").join(name))
}

/// Named by the identifier, and the development build has one of its own. Displays belong to a computer, so this
/// is the folder that does not follow the person to another one.
#[cfg(all(windows, not(feature = "measure")))]
pub fn folder(app: &AppHandle) -> tauri::Result<PathBuf> {
    app.path().app_local_data_dir()
}

/// macOS colors the icon to fit the menu bar.
#[cfg(target_os = "macos")]
pub fn with_icon(tray: TrayIconBuilder<Wry>) -> TrayIconBuilder<Wry> {
    tray.icon_templated(include_image!("icons/menu.png"))
}

/// Windows shows the icon as it is, on a light or a dark taskbar.
#[cfg(windows)]
pub fn with_icon(tray: TrayIconBuilder<Wry>) -> TrayIconBuilder<Wry> {
    tray.icon(include_image!("icons/icon.png"))
}

/// Whether the person opened the app while it was running without a window.
#[cfg(target_os = "macos")]
pub fn is_reopened(event: &RunEvent) -> bool {
    matches!(event, RunEvent::Reopen { has_visible_windows: false, .. })
}

/// Windows starts a second copy instead, which reports [`Signal::StartedAgain`](lapstead_core::Signal).
#[cfg(windows)]
pub fn is_reopened(_: &RunEvent) -> bool {
    false
}

/// The `lapstead://` addresses that macOS wants this app to open.
#[cfg(target_os = "macos")]
pub fn opened_links(event: &RunEvent) -> Option<Vec<Url>> {
    match event {
        RunEvent::Opened { urls } => Some(urls.clone()),
        _ => None,
    }
}

/// The installer doesn't tell Windows about these addresses, see "Windows" in docs/architecture.md.
#[cfg(windows)]
pub fn opened_links(_: &RunEvent) -> Option<Vec<Url>> {
    None
}
