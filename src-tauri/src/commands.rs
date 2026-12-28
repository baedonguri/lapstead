//! What the screen can ask for: one command for every request to the core, which answers with the
//! whole new state, and a few about the app itself and the system.

use crate::arrivals::Arrivals;
use crate::system::Host;
use crate::tray::{self, Words};
use crate::worker::Worker;
use lapstead_core::{Answer, AppState, Error, Platform, Request};
use serde::Serialize;
use tauri::{AppHandle, State};

#[derive(Serialize)]
pub struct Reply {
    pub state: AppState,
    pub value: Answer,
}

/// Every request about layouts and windows comes through here; `Request` in the core lists them.
#[tauri::command]
pub async fn ask(worker: State<'_, Worker>, request: Request) -> Result<Reply, Error> {
    #[cfg(feature = "measure")]
    let first = request == Request::GetState;
    let reply = worker.call(|app| app.handle(request).map(|value| Reply { state: app.state(), value })).await?;
    #[cfg(feature = "measure")]
    if first {
        crate::measure::first_state();
    }
    reply
}

#[tauri::command]
pub fn set_arrivals(worker: State<'_, Worker>, arrivals: Arrivals) {
    worker.set_arrivals(arrivals);
}

#[tauri::command]
pub fn set_menu_words(app: AppHandle, words: Words) {
    tray::set_words(&app, words);
}

/// `None` means that only System Settings can turn it on.
#[tauri::command]
pub async fn opens_at_login() -> Option<bool> {
    Host.opens_at_login()
}

#[tauri::command]
pub async fn set_opens_at_login(on: bool) -> Result<Option<bool>, Error> {
    Host.set_opens_at_login(on)?;
    Ok(Host.opens_at_login())
}

#[tauri::command]
pub fn open_login_settings() {
    Host.open_login_settings();
}

/// PNG bytes, empty when the app is not installed.
#[tauri::command]
pub async fn app_icon(bundle_id: String) -> tauri::ipc::Response {
    tauri::ipc::Response::new(Host.app_icon(&bundle_id).unwrap_or_default())
}

#[tauri::command]
pub fn open_access_settings() {
    Host.open_access_settings();
}

/// The system may not tell a running app that access was granted, so the screen offers a restart.
#[tauri::command]
pub fn restart(app: AppHandle) {
    app.restart();
}
