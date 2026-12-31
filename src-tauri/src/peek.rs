//! The small displays that show while their shortcut is held: a second window with the same interface, which draws only
//! the displays there.

use crate::system::Host;
use lapstead_core::{Action, Platform, Settings};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// Names the window, also for `capabilities/peek.json`.
const LABEL: &str = "peek";
/// Nobody sees it. The system finds the window by it.
const TITLE: &str = "Lapstead displays";

/// Loads the window ahead of the first press, which is too late to start with that. Without a shortcut there is none,
/// since it takes about half the memory of the main one. Call it whenever the settings may have changed, but not on the main
/// thread.
pub fn prepare(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    if !settings.shortcuts.contains_key(&Action::Peek) || app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    // `ui/main.tsx` looks for the word after the question mark.
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html?peek".into()))
        .title(TITLE)
        .visible(false)
        .focused(false)
        .decorations(false)
        // The app is in the background, where the first click would only wake up the window.
        .accept_first_mouse(true)
        .build()
        .map(|_| ())
}

pub fn show() {
    Host.show_above(TITLE);
}

/// A window that is still being dragged stays where it is, which the interface has to hear about.
pub fn hide(app: &AppHandle) {
    Host.hide_above(TITLE);
    let _ = app.emit_to(LABEL, "let-go", ());
}
