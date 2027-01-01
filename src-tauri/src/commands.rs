//! What the screen can ask for: one command for every request to the core, which answers with the
//! whole new state, and a few about the app itself and the system.

use crate::arrivals::Arrivals;
use crate::opened::OpenedLink;
use crate::peek;
use crate::system::Host;
use crate::tray::{self, Words};
use crate::worker::{DeskApp, Worker};
use lapstead_core::{Answer, AppState, Error, Event, Notices, Platform, Request};
use serde::Serialize;
use std::path::PathBuf;
use tauri::ipc::{self, InvokeBody};
use tauri::{AppHandle, State};

/// The file with the workspaces.
pub struct LayoutsPath(pub PathBuf);

#[derive(Serialize)]
pub struct Reply {
    pub state: AppState,
    pub value: Answer,
}

/// Every request about layouts and windows comes through here; `Request` in the core lists them.
#[tauri::command]
pub async fn ask(app: AppHandle, worker: State<'_, Worker>, request: Request) -> Result<Reply, Error> {
    let event = request.event();
    #[cfg(feature = "measure")]
    let first = request == Request::GetState;
    #[cfg(feature = "measure")]
    let is_link = matches!(request, Request::ReadDesk { .. });
    let job = |app: &mut DeskApp| app.handle(request).map(|value| Reply { state: app.state(), value });
    let reply = worker.call(event, job).await?;
    #[cfg(feature = "measure")]
    if first {
        crate::measure::first_state();
    }
    if let Ok(reply) = &reply {
        // Without this window the app only lacks the small displays.
        let _ = peek::prepare(&app, &reply.state.settings);
    }
    #[cfg(feature = "measure")]
    if is_link && reply.is_ok() {
        crate::measure::mark("link_to_desk");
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
pub async fn open_login_settings() -> Result<(), Error> {
    open_page(|| Host.open_login_settings()).await
}

/// Whether the system shows the notifications of this app, where the app asks before it restores.
#[tauri::command]
pub async fn notices() -> Result<Notices, Error> {
    in_background(|| Ok(Host.notices())).await
}

/// Answers once the person has.
#[tauri::command]
pub async fn ask_for_notices() -> Result<Notices, Error> {
    in_background(|| Ok(Host.ask_for_notices())).await
}

#[tauri::command]
pub async fn open_notice_settings() -> Result<(), Error> {
    open_page(|| Host.open_notice_settings()).await
}

/// PNG bytes, empty when the app is not installed.
#[tauri::command]
pub async fn app_icon(bundle_id: String, size: u32) -> ipc::Response {
    // Many are asked for at once, and the system may take long to answer.
    let icon = in_background(move || Ok(Host.app_icon(&bundle_id, size))).await;
    ipc::Response::new(icon.ok().flatten().unwrap_or_default())
}

/// The body of the request is the PNG itself: as JSON it would be several times as large.
#[tauri::command]
pub async fn copy_picture(request: ipc::Request<'_>) -> Result<(), Error> {
    Host.copy_picture(png_of(&request)?)
}

#[tauri::command]
pub async fn copy_text(text: String) -> Result<(), Error> {
    Host.copy_text(&text)
}

#[tauri::command]
pub async fn save_picture(request: ipc::Request<'_>) -> Result<(), Error> {
    let png = png_of(&request)?.to_vec();
    in_background(move || Host.save_picture(&png)).await
}

fn png_of<'a>(request: &'a ipc::Request<'_>) -> Result<&'a [u8], Error> {
    match request.body() {
        InvokeBody::Raw(png) => Ok(png),
        InvokeBody::Json(_) => Err(Error::PictureFailed),
    }
}

/// The link the app was opened with. Only the first to ask gets it.
#[tauri::command]
pub fn take_link(opened: State<'_, OpenedLink>) -> Option<String> {
    opened.take()
}

#[tauri::command]
pub async fn open_access_settings() -> Result<(), Error> {
    open_page(|| Host.open_access_settings()).await
}

/// The path of the picture file the person chose.
#[tauri::command]
pub async fn choose_picture() -> Result<Option<String>, Error> {
    in_background(|| Ok(Host.choose_picture())).await
}

/// The bytes of a small picture, empty when the file is gone. Only for wallpapers of a workspace, so
/// the screen can't ask for other files by accident. It is no protection: the screen also chooses the wallpapers.
#[tauri::command]
pub async fn small_picture(worker: State<'_, Worker>, file: String) -> Result<ipc::Response, Error> {
    let wanted = file.clone();
    let is_ours = worker.call(Event::Fetched, move |app| app.has_wallpaper(&wanted)).await?;
    let picture = in_background(move || Ok(is_ours.then(|| Host.small_picture(&file)).flatten())).await?;
    Ok(ipc::Response::new(picture.unwrap_or_default()))
}

/// Where a file that can't be read can be repaired, or put aside to start over.
#[tauri::command]
pub async fn show_layouts_file(file: State<'_, LayoutsPath>) -> Result<(), Error> {
    let file = file.0.clone();
    open_page(move || Host.show_file(&file)).await
}

/// Looks for a newer version. The state names it if there is one.
#[tauri::command]
pub async fn look_for_update(worker: State<'_, Worker>) -> Result<Reply, Error> {
    look(&worker).await
}

/// Installs the newest version and starts it, so it only answers when there is none any more.
#[tauri::command]
pub async fn install_update(app: AppHandle, worker: State<'_, Worker>) -> Result<Reply, Error> {
    // The one the person saw may be weeks old by now.
    let reply = look(&worker).await?;
    if let Some(version) = reply.state.update {
        in_background(move || Host.install(version)).await?;
        app.restart();
    }
    Ok(reply)
}

async fn look(worker: &Worker) -> Result<Reply, Error> {
    let newest = in_background(|| Host.newest_version()).await?;
    let remember = move |app: &mut DeskApp| {
        app.found_version(newest);
        Reply { state: app.state(), value: Answer::Nothing }
    };
    worker.call(Event::Requested, remember).await
}

#[tauri::command]
pub async fn open_download_page() -> Result<(), Error> {
    open_page(|| Host.open_download_page()).await
}

/// Opens something in another app, which can take a moment to start.
async fn open_page(open: impl FnOnce() + Send + 'static) -> Result<(), Error> {
    in_background(move || {
        open();
        Ok(())
    })
    .await
}

/// For work that waits for the network, the disk or the person, which would hold up other commands.
async fn in_background<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Error> + Send + 'static,
) -> Result<T, Error> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| Error::Stopped)?
}

/// The system may not tell a running app that access was granted, so the screen offers a restart.
#[tauri::command]
pub fn restart(app: AppHandle) {
    app.restart();
}
