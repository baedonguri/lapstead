//! Starts the app and connects its parts: window, menu bar, notifications and the worker thread.

// Without it Windows opens a console next to the app. Other systems ignore it.
#![windows_subsystem = "windows"]

mod arrivals;
mod commands;
#[cfg(feature = "measure")]
mod measure;
mod opened;
mod peek;
mod system;
mod tray;
mod worker;

use commands::LayoutsPath;
use lapstead_core::{Action, Effect, Platform, Power, Signal};
use lapstead_store::JsonStore;
use opened::OpenedLink;
use system::{Host, OWN_PAGE};
use tauri::plugin::{self, TauriPlugin};
use tauri::{AppHandle, Emitter, Manager, Url, WindowEvent, Wry};
use worker::Worker;

fn main() {
    if !Host.is_only_one() {
        return;
    }
    #[cfg(feature = "measure")]
    measure::mark("launch_to_main");
    tauri::Builder::default()
        .plugin(stay())
        // Before the setup, which a link that starts the app may not wait for.
        .manage(OpenedLink::default())
        .setup(|app| {
            #[cfg(not(feature = "measure"))]
            let file = system::folder(app.handle())?.join("layouts.json");
            #[cfg(feature = "measure")]
            let file = measure::layouts_file();
            app.manage(LayoutsPath(file.clone()));
            let at_login = Host.started_at_login();
            tray::create(app.handle())?;
            let handle = app.handle().clone();
            let menu = app.handle().clone();
            let outside = app.handle().clone();
            // The desktop must stay on the thread that made it, so the worker makes it.
            #[cfg(not(feature = "measure"))]
            let desktop = || Host.desktop();
            #[cfg(feature = "measure")]
            let desktop = || measure::Timed(Host.desktop());
            let worker = Worker::start(
                at_login,
                move || lapstead_core::App::new(desktop(), JsonStore::new(file.clone())),
                move |state| {
                    let _ = handle.emit("state", state);
                },
                move |layouts| tray::set_layouts(&menu, layouts),
                move |effect| match effect {
                    Effect::LookForVersion => outside.state::<Worker>().look_for_version(),
                    Effect::ShowChoices(count) => peek::show_choices(count),
                    Effect::HideChoices => peek::hide(&outside),
                    // The worker shows a notification for these.
                    Effect::Arrived(_)
                    | Effect::ClearNotices
                    | Effect::OfferToSave
                    | Effect::OfferToPutBack
                    | Effect::PutBack(_)
                    | Effect::Saved { .. }
                    | Effect::NewVersion(_) => {}
                },
            )?;
            app.manage(worker);
            let handle = app.handle().clone();
            Host.listen(move |signal| {
                let worker = handle.state::<Worker>();
                match signal {
                    Signal::DisplaysChanged => worker.displays_changed(),
                    Signal::Power(power) => {
                        // The keys may be let go behind the lock screen, where the system reports none.
                        if matches!(power, Power::Sleeping | Power::Locked) {
                            peek::hide(&handle);
                        }
                        worker.power(power);
                    }
                    Signal::SoundChanged => worker.sound_changed(),
                    Signal::AppStarted(id) => worker.app_started(id),
                    Signal::WindowsShown => worker.windows_shown(),
                    Signal::NoticePressed(Some(id)) => {
                        if let Some(press) = arrivals::press_from(&id) {
                            worker.press(press);
                        }
                    }
                    Signal::NoticePressed(None) => show(&handle),
                    Signal::ShortcutPressed(action) => {
                        if action == Action::Peek {
                            peek::show();
                        }
                        worker.shortcut_pressed(action);
                    }
                    Signal::ShortcutReleased(action) => {
                        if action.is_held() {
                            peek::hide(&handle);
                        }
                        worker.shortcut_released(action);
                    }
                    Signal::ShortcutCancelled(action) => worker.shortcut_cancelled(action),
                    Signal::Dragged(hold) => worker.dragged(hold),
                    Signal::Dropped(hold) => worker.dropped(hold),
                    Signal::DragLost => worker.drag_lost(),
                    Signal::StartedAgain => show(&handle),
                }
            });
            // At login it only waits for displays, so its window would be in the way.
            // Access is asked for where the screen explains why.
            if !at_login {
                show(app.handle());
            }
            #[cfg(feature = "measure")]
            measure::start(app.handle().clone());
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Focused(focused) => {
                if let Some(worker) = window.try_state::<Worker>() {
                    worker.set_watching(*focused);
                }
            }
            // Displays can only be noticed while the app runs, so closing the window does not quit it.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::ask,
            commands::set_arrivals,
            commands::set_menu_words,
            commands::opens_at_login,
            commands::set_opens_at_login,
            commands::open_login_settings,
            commands::notices,
            commands::ask_for_notices,
            commands::open_notice_settings,
            commands::app_icon,
            commands::copy_picture,
            commands::copy_text,
            commands::save_picture,
            commands::take_link,
            commands::open_access_settings,
            commands::choose_picture,
            commands::small_picture,
            commands::show_layouts_file,
            commands::look_for_update,
            commands::install_update,
            commands::open_download_page,
            commands::restart,
        ])
        .build(tauri::generate_context!())
        .expect("Lapstead failed to start")
        .run(|app, event| {
            if system::is_reopened(&event) {
                show(app);
            }
            if let Some(links) = system::opened_links(&event) {
                opened::open(app, links);
            }
        });
}

/// Keeps the window on the app's own page. The content security policy stops requests, but not a whole new page,
/// which could carry window titles away in its address.
fn stay() -> TauriPlugin<Wry> {
    plugin::Builder::new("stay").on_navigation(|_, url| is_own_page(url)).build()
}

fn is_own_page(url: &Url) -> bool {
    let place = (url.scheme(), url.host_str(), url.port());
    // With `npx tauri dev` the page comes from Vite.
    place == (OWN_PAGE.0, Some(OWN_PAGE.1), None)
        || (tauri::is_dev() && place == ("http", Some("localhost"), Some(5173)))
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_own_page_opens() {
        let own = |url: &str| is_own_page(&url.parse().unwrap());
        let (scheme, host) = OWN_PAGE;
        assert!(own(&format!("{scheme}://{host}")) && own(&format!("{scheme}://{host}/index.html")));
        let elsewhere = format!("{scheme}://example.com");
        for other in ["https://example.com/?title=a", "http://localhost:1234", &elsewhere, "file:///a", "data:,a"] {
            assert!(!own(other), "{other}");
        }
    }
}
