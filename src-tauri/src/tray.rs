//! The icon in the menu bar, or next to the clock on Windows. It shows that the app is running and restores layouts
//! without its window.

use crate::arrivals::{press_from, press_id};
use crate::system::with_icon;
use crate::worker::Worker;
use lapstead_core::{LayoutId, Press};
use serde::Deserialize;
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Result, Wry};

const ID: &str = "menu";
const OPEN: &str = "open";
const QUIT: &str = "quit";

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Words {
    /// The name of the default layout.
    laptop: String,
    restore: String,
    /// Around the `{name}` of a layout whose displays are not there, which is why it can't be chosen.
    not_connected: String,
    no_layouts: String,
    open: String,
    quit: String,
}

/// Until the screen sends the words of its language.
impl Default for Words {
    fn default() -> Self {
        let [laptop, restore, not_connected, no_layouts, open, quit] = [
            "Laptop only",
            "Restore workspace",
            "{name} (not connected)",
            "No saved workspaces",
            "Open Lapstead",
            "Quit Lapstead",
        ]
        .map(String::from);
        Self { laptop, restore, not_connected, no_layouts, open, quit }
    }
}

/// Id, name, and whether its displays are connected.
pub type Entry = (LayoutId, String, bool);

#[derive(Default)]
pub struct Tray(Mutex<(Words, Vec<Entry>)>);

pub fn create(app: &AppHandle) -> Result<()> {
    app.manage(Tray::default());
    with_icon(TrayIconBuilder::with_id(ID))
        .tooltip("Lapstead")
        .menu(&menu(app)?)
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN => crate::show(app),
            QUIT => app.exit(0),
            id => {
                if let Some(press) = press_from(id) {
                    app.state::<Worker>().press(press);
                }
            }
        })
        .build(app)?;
    Ok(())
}

pub fn set_words(app: &AppHandle, words: Words) {
    app.state::<Tray>().0.lock().unwrap().0 = words;
    redraw(app);
}

pub fn set_layouts(app: &AppHandle, layouts: Vec<Entry>) {
    app.state::<Tray>().0.lock().unwrap().1 = layouts;
    redraw(app);
}

/// Menus belong to the main thread. Nobody waits for it here.
fn redraw(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let (Some(tray), Ok(menu)) = (handle.tray_by_id(ID), menu(&handle)) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

fn menu(app: &AppHandle) -> Result<Menu<Wry>> {
    let (words, layouts) = app.state::<Tray>().0.lock().unwrap().clone();
    let line = |id: &str, text: &str, enabled| MenuItem::with_id(app, id, text, enabled, None::<&str>);
    let menu = Menu::new(app)?;
    menu.append(&line("title", if layouts.is_empty() { &words.no_layouts } else { &words.restore }, false)?)?;
    for (id, name, connected) in layouts {
        let name = match (name.as_str(), connected) {
            // It can't be chosen because of a display that is there. Its name says so.
            ("", _) => words.laptop.clone(),
            (_, true) => name,
            (_, false) => words.not_connected.replace("{name}", &name),
        };
        // An & would mark a keyboard shortcut.
        menu.append(&line(&press_id(&Press::Restore(id)), &name.replace('&', "&&"), connected)?)?;
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&line(OPEN, &words.open, true)?)?;
    menu.append(&line(QUIT, &words.quit, true)?)?;
    Ok(menu)
}
