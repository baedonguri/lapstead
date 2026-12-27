//! The requests the screen can make. Each one answers with the whole new state.

use crate::arrivals::Arrivals;
use crate::tray::{self, Words};
use crate::worker::{DeskApp, Worker};
use lapstead_core::{AppState, Look, Origins, Rect, Restored};
use serde::Serialize;
use tauri::{AppHandle, State};

#[derive(Serialize)]
pub struct Reply<T> {
    pub state: AppState,
    pub value: T,
}

/// For requests that move windows: looks at the desktop again before answering.
async fn run<T: Send + 'static>(
    worker: State<'_, Worker>,
    job: impl FnOnce(&mut DeskApp) -> Result<T, String> + Send + 'static,
) -> Result<Reply<T>, String> {
    edit(worker, |app| {
        let result = job(app);
        app.refresh();
        result
    })
    .await
}

/// For requests that only change what is saved. Looking again means asking every open app about
/// its windows, by far the slowest part, and nothing there has changed.
async fn edit<T: Send + 'static>(
    worker: State<'_, Worker>,
    job: impl FnOnce(&mut DeskApp) -> Result<T, String> + Send + 'static,
) -> Result<Reply<T>, String> {
    worker.call(|app| job(app).map(|value| Reply { state: app.state(), value })).await?
}

#[tauri::command]
pub async fn get_state(worker: State<'_, Worker>) -> Result<Reply<()>, String> {
    let reply = run(worker, |_| Ok(())).await;
    #[cfg(feature = "measure")]
    crate::measure::first_state();
    reply
}

#[tauri::command]
pub async fn create_layout(worker: State<'_, Worker>, look: Look) -> Result<Reply<String>, String> {
    edit(worker, move |app| app.create_layout(look)).await
}

#[tauri::command]
pub async fn edit_layout(worker: State<'_, Worker>, layout: String, look: Look) -> Result<Reply<()>, String> {
    edit(worker, move |app| app.edit_layout(&layout, look)).await
}

#[tauri::command]
pub async fn set_monitors(
    worker: State<'_, Worker>,
    layout: String,
    from: Option<String>,
) -> Result<Reply<u32>, String> {
    run(worker, move |app| app.set_monitors(&layout, from.as_deref())).await
}

#[tauri::command]
pub async fn move_layout(worker: State<'_, Worker>, layout: String, to: usize) -> Result<Reply<()>, String> {
    edit(worker, move |app| app.move_layout(&layout, to)).await
}

#[tauri::command]
pub async fn rename_layout(worker: State<'_, Worker>, layout: String, name: String) -> Result<Reply<()>, String> {
    edit(worker, move |app| app.rename_layout(&layout, &name)).await
}

#[tauri::command]
pub async fn delete_layout(worker: State<'_, Worker>, layout: String) -> Result<Reply<()>, String> {
    edit(worker, move |app| app.delete_layout(&layout)).await
}

#[tauri::command]
pub async fn pin(worker: State<'_, Worker>, layout: String, windows: Vec<u32>) -> Result<Reply<()>, String> {
    edit(worker, move |app| app.pin(&layout, &windows)).await
}

#[tauri::command]
pub async fn pin_at(worker: State<'_, Worker>, layout: String, window: u32, rect: Rect) -> Result<Reply<()>, String> {
    run(worker, move |app| app.pin_at(&layout, window, rect)).await
}

#[tauri::command]
pub async fn unpin(worker: State<'_, Worker>, layout: String, pin: String) -> Result<Reply<()>, String> {
    edit(worker, move |app| app.unpin(&layout, &pin)).await
}

#[tauri::command]
pub async fn set_pin_rects(
    worker: State<'_, Worker>,
    layout: String,
    rects: Vec<(String, Rect)>,
) -> Result<Reply<u32>, String> {
    run(worker, move |app| app.set_pin_rects(&layout, &rects)).await
}

#[tauri::command]
pub async fn arrange(worker: State<'_, Worker>, layout: String, origins: Origins) -> Result<Reply<()>, String> {
    run(worker, move |app| app.arrange(&layout, &origins)).await
}

#[tauri::command]
pub async fn restore(worker: State<'_, Worker>, layout: String) -> Result<Reply<Restored>, String> {
    run(worker, move |app| app.restore(&layout)).await
}

#[tauri::command]
pub async fn undo(worker: State<'_, Worker>) -> Result<Reply<()>, String> {
    run(worker, |app| app.undo()).await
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
    lapstead_mac::opens_at_login()
}

#[tauri::command]
pub async fn set_opens_at_login(on: bool) -> Result<Option<bool>, String> {
    lapstead_mac::set_opens_at_login(on)?;
    Ok(lapstead_mac::opens_at_login())
}

#[tauri::command]
pub fn open_login_settings() {
    lapstead_mac::open_login_settings();
}

/// PNG bytes, empty when the app is not installed.
#[tauri::command]
pub async fn app_icon(bundle_id: String) -> tauri::ipc::Response {
    tauri::ipc::Response::new(lapstead_mac::app_icon(&bundle_id).unwrap_or_default())
}

#[tauri::command]
pub fn open_access_settings() -> Result<(), String> {
    lapstead_mac::request_access();
    std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .status()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// macOS may not tell a running app that access was granted, so the screen offers a restart.
#[tauri::command]
pub fn restart(app: AppHandle) {
    app.restart();
}
