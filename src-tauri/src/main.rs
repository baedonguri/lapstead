//! Starts the app and connects its parts: window, menu bar, notifications and the worker thread.

#[cfg(not(target_os = "macos"))]
compile_error!("Lapstead runs on macOS only.");

mod arrivals;
mod commands;
#[cfg(feature = "measure")]
mod measure;
mod tray;
mod worker;

use arrivals::Press;
use lapstead_mac::Mac;
use lapstead_store::JsonStore;
use objc2_foundation::MainThreadMarker;
use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};
use worker::Worker;

fn main() {
    #[cfg(feature = "measure")]
    measure::mark("launch_to_main");
    tauri::Builder::default()
        .setup(|app| {
            // The development build has its own file, so trying things out never touches real layouts.
            #[cfg(not(feature = "measure"))]
            let folder = if app.config().identifier.ends_with(".dev") { "lapstead-dev" } else { "lapstead" };
            #[cfg(not(feature = "measure"))]
            let file = app.path().home_dir()?.join(".config").join(folder).join("layouts.json");
            #[cfg(feature = "measure")]
            let file = measure::layouts_file();
            let main = MainThreadMarker::new().expect("setup runs on the main thread");
            let at_login = lapstead_mac::started_at_login(main);
            tray::create(app.handle())?;
            let handle = app.handle().clone();
            let menu = app.handle().clone();
            // The accessibility elements in `Mac` must stay on the thread that made them.
            #[cfg(not(feature = "measure"))]
            let desktop = Mac::new;
            #[cfg(feature = "measure")]
            let desktop = || measure::Timed(Mac::new());
            let worker = Worker::start(
                at_login,
                move || lapstead_core::App::new(desktop(), JsonStore::new(file)),
                move |state| {
                    let _ = handle.emit("state", state);
                },
                move |layouts| tray::set_layouts(&menu, layouts),
            )?;
            app.manage(worker);
            let handle = app.handle().clone();
            lapstead_mac::on_displays_changed(main, move || handle.state::<Worker>().displays_changed());
            let handle = app.handle().clone();
            lapstead_mac::on_app_started(main, move |id| handle.state::<Worker>().app_started(id));
            let handle = app.handle().clone();
            lapstead_mac::on_press(move |id| match id {
                Some(id) => {
                    if let Some(press) = Press::from_id(&id) {
                        handle.state::<Worker>().press(press);
                    }
                }
                None => show(&handle),
            });
            // At login it only waits for displays, so its window would be in the way.
            if !at_login {
                lapstead_mac::request_access();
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
            commands::get_state,
            commands::create_layout,
            commands::edit_layout,
            commands::set_monitors,
            commands::move_layout,
            commands::rename_layout,
            commands::delete_layout,
            commands::pin,
            commands::pin_at,
            commands::unpin,
            commands::set_pin_rects,
            commands::arrange,
            commands::restore,
            commands::undo,
            commands::set_arrivals,
            commands::set_menu_words,
            commands::opens_at_login,
            commands::set_opens_at_login,
            commands::open_login_settings,
            commands::app_icon,
            commands::open_access_settings,
            commands::restart,
        ])
        .build(tauri::generate_context!())
        .expect("Lapstead failed to start")
        .run(|app, event| {
            if let RunEvent::Reopen { has_visible_windows: false, .. } = event {
                show(app);
            }
        });
}

fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}
