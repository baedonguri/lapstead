//! Windows as the app sees it: the windows of other apps, the displays, and everything else it asks of its system.
//!
//! All coordinates are physical pixels. That is what Windows itself uses to say where displays stand, and the
//! only unit that means the same on displays with different scaling.
#![cfg(windows)]

mod address;
mod apps;
mod com;
mod dialog;
mod icons;
mod instance;
mod listener;
mod login;
mod notify;
mod pictures;
mod platform;
mod process;
mod registry;
mod screens;
mod share;
mod shortcut;
mod sound;
mod this_app;
mod update;
mod wallpaper;
mod window;

pub use platform::WindowsPlatform;

use apps::RunningApp;
use com::Apartment;
use lapstead_core::{
    Abilities, Action, Desktop, Display, Error, Glow, Rect, Scan, Scene, Shortcuts, Sound, Streak, Wallpaper, Window,
    WindowId, WindowMark,
};
use shortcut::Registered;
use sound::Outputs;
use std::collections::{BTreeSet, HashSet};
use window::{Desktops, Handle};
use windows::Win32::UI::HiDpi::{SetThreadDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};

struct Known {
    id: WindowId,
    handle: Handle,
    pid: u32,
    app: RunningApp,
    mark: Option<WindowMark>,
}

/// Lives on one worker thread, never the main one: calls into a hung app block for up to a second.
pub struct WindowsDesktop {
    known: Vec<Known>,
    next_id: u32,
    desktops: Desktops,
    shortcuts: Vec<Registered>,
    outputs: Outputs,
    /// The last field, because everything before may need it until it is dropped.
    _apartment: Apartment,
}

impl WindowsDesktop {
    pub fn new() -> Self {
        // Without it Windows would answer in scaled coordinates on some displays.
        // SAFETY: takes a constant, and changes only this thread.
        unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
        let apartment = Apartment::enter();
        Self {
            known: vec![],
            next_id: 1,
            desktops: Desktops::new(),
            shortcuts: vec![],
            outputs: Outputs::default(),
            _apartment: apartment,
        }
    }

    /// The same window keeps its id. `None` for one whose app can't be told.
    fn known(&mut self, handle: Handle) -> Option<&Known> {
        if let Some(i) = self.known.iter().position(|k| k.handle == handle) {
            return Some(&self.known[i]);
        }
        let app = apps::of(handle)?;
        let id = WindowId(self.next_id);
        self.next_id += 1;
        self.known.push(Known { id, handle, pid: handle.pid(), app, mark: mark_of(handle) });
        self.known.last()
    }
}

impl Default for WindowsDesktop {
    fn default() -> Self {
        Self::new()
    }
}

impl Desktop for WindowsDesktop {
    /// Why each of these is missing stands under "Windows" in docs/architecture.md.
    fn abilities(&self) -> Abilities {
        Abilities { scene: false, drags: false, peek: false, desks: false, full_screen: false }
    }

    /// Windows lets every app move the windows of others, except those that run as administrator.
    fn has_access(&self) -> bool {
        true
    }

    fn displays(&mut self) -> Vec<Display> {
        screens::read()
    }

    fn move_displays(&mut self, moves: &[(Rect, (f64, f64))]) -> Result<(), Error> {
        screens::arrange(moves).map_err(|_| Error::ArrangeRefused)
    }

    /// An app counts as running while it has a window. Many go on without one, next to the clock, and starting
    /// those again brings their window back.
    fn scan(&mut self) -> Scan {
        // The number of a closed window can be used again, by any process.
        self.known.retain(|k| k.handle.exists() && k.handle.pid() == k.pid);
        let mut windows = vec![];
        let mut running = vec![];
        for handle in self.desktops.windows() {
            let Some(known) = self.known(handle) else { continue };
            if !running.contains(&known.app.id) {
                running.push(known.app.id.clone());
            }
            let Some(frame) = handle.frame().filter(|_| handle.is_on_screen()) else { continue };
            windows.push(Window {
                id: known.id,
                mark: known.mark.clone(),
                bundle_id: known.app.id.clone(),
                app: known.app.name.clone(),
                title: handle.title(),
                frame,
                full_screen: false,
            });
        }
        let on: HashSet<WindowId> = windows.iter().map(|w| w.id).collect();
        let away = self.known.iter().map(|k| k.id).filter(|id| !on.contains(id)).collect();
        Scan { windows, away, running, hidden: vec![] }
    }

    /// Apps there fill the display in their own way each, which nothing outside them can ask for.
    fn set_full_screen(&mut self, _: WindowId, _: bool) -> Result<(), Error> {
        Err(Error::MoveRefused)
    }

    fn move_window(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        let known = self.known.iter().find(|k| k.id == id).ok_or(Error::WindowClosed)?;
        if !known.handle.exists() {
            return Err(Error::WindowClosed);
        }
        known.handle.set_frame(&to).ok_or(Error::MoveRefused)
    }

    fn frame_of(&mut self, id: WindowId) -> Option<Rect> {
        self.known.iter().find(|k| k.id == id)?.handle.frame()
    }

    fn front_window(&mut self) -> Option<WindowId> {
        let front = Handle::in_front()?;
        self.known.iter().find(|k| k.handle == front).map(|k| k.id)
    }

    /// Only full screen needs this, which there is none of here.
    fn is_in_front(&mut self) -> bool {
        false
    }

    fn come_forward(&mut self) {}

    fn bring_forward(&mut self, windows: &[WindowId]) {
        let handles = windows.iter().filter_map(|id| self.known.iter().find(|k| k.id == *id)).map(|k| k.handle);
        let handles: Vec<Handle> = handles.filter(|handle| handle.answers()).collect();
        for handle in &handles {
            handle.raise();
        }
        if let Some(last) = handles.last() {
            last.activate();
        }
    }

    /// Not drawn on Windows yet. Returning at once lets the windows move right away.
    fn play_scene(&mut self, _: &Scene) {}

    fn end_scene(&mut self) {}

    fn open_app(&mut self, bundle_id: &str) -> Result<(), Error> {
        apps::open(bundle_id)
    }

    /// Only changing to a workspace with a shortcut asks for it, and [`Self::listen_for`] refuses that one.
    fn set_hidden(&mut self, _: &str, _: bool) -> bool {
        false
    }

    /// Those before are given up first, or the same keys would be refused. Windows doesn't tell when keys are up again,
    /// so there is nothing that could take away what shows while they are held.
    fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action> {
        self.shortcuts.clear();
        let mut refused = BTreeSet::new();
        for (&action, shortcut) in shortcuts {
            if action.is_held() {
                refused.insert(action);
                continue;
            }
            match Registered::new(action, shortcut) {
                Ok(registered) => self.shortcuts.push(registered),
                Err(_) => _ = refused.insert(action),
            }
        }
        refused
    }

    /// Not heard on Windows yet, so nothing has to light up either.
    fn watch_drags(&mut self, _: bool) {}

    fn light_up(&mut self, _: Option<&Glow>) {}

    fn show_streak(&mut self, _: &Streak) {}

    fn sound(&mut self) -> Sound {
        self.outputs.read()
    }

    fn set_sound_output(&mut self, id: &str) -> Result<(), Error> {
        sound::play_on(id)
    }

    fn set_muted(&mut self, id: &str, muted: bool) -> Result<(), Error> {
        sound::set_muted(id, muted)
    }

    fn wallpaper(&mut self, display: &Rect) -> Option<Wallpaper> {
        wallpaper::read(display)
    }

    fn set_wallpaper(&mut self, display: &Rect, wallpaper: &Wallpaper) -> Result<(), Error> {
        wallpaper::set(display, wallpaper)
    }
}

/// Windows uses the number of a window again, and the one of a process too. Together with the time the app started
/// they are unique.
fn mark_of(window: Handle) -> Option<WindowMark> {
    let pid = window.pid();
    let started = process::Process::open(pid)?.started()?;
    Some(format!("{started}-{pid}-{}", window.number()).into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lapstead_core::Shortcut;

    #[test]
    fn a_shortcut_that_has_to_be_held_is_refused_and_the_others_work() {
        let keys =
            |label: &str| Shortcut { label: label.into(), ctrl: true, alt: true, shift: true, ..Shortcut::default() };
        let all =
            Shortcuts::from([(Action::Unfold, keys("7")), (Action::Peek, keys("8")), (Action::Switch, keys("9"))]);
        let mut desktop = WindowsDesktop::new();
        for _ in 0..2 {
            assert_eq!(desktop.listen_for(&all), BTreeSet::from([Action::Peek, Action::Switch]));
        }
        assert_eq!(desktop.shortcuts.len(), 1);
    }
}
