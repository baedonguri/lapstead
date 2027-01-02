//! What the screen gets to see, and how it is put together from the parts of the app.
//! `cargo test` turns these types into `ui/bridge/types`.

use crate::matching::Match;
use crate::monitors::misplaced;
use crate::{
    Abilities, Action, App, Desktop, Error, Layout, LayoutId, LayoutStore, Monitor, PinId, Rect, Settings, Shared,
    SoundOutput, Switching, Version, Window, WindowId,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Everything the screen needs, sent as a whole. A higher `revision` is newer.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub revision: u32,
    pub has_access: bool,
    /// What works on this system.
    pub can: Abilities,
    pub store_error: Option<Error>,
    /// Why the saved settings can't be read. Until then or until the next choice nothing happens by itself.
    pub settings_error: Option<Error>,
    pub monitors: Vec<MonitorView>,
    /// While displays are connected, at least one of these is for them.
    pub layouts: Vec<LayoutView>,
    pub can_undo: bool,
    pub can_redo: bool,
    pub settings: Settings,
    /// Every connected device that can play the sound of the system.
    pub sound_outputs: Vec<SoundOutput>,
    /// What there is to pick from while the shortcut for switching is held.
    pub switching: Option<Switching>,
    /// The actions whose saved shortcut can't be used, mostly because another app had it when this one started.
    /// Pressing it does nothing here.
    pub refused_shortcuts: BTreeSet<Action>,
    /// The version that runs.
    pub version: Version,
    /// A newer version that can be installed.
    pub update: Option<Version>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MonitorView {
    pub key: String,
    pub name: String,
    pub frame: Rect,
    /// `frame` without the menu bar and the Dock.
    pub visible: Rect,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LayoutView {
    pub id: LayoutId,
    pub name: String,
    pub icon: Option<String>,
    pub open_apps: bool,
    /// The one for the laptop on its own. It is always there, and its name is empty.
    pub is_default: bool,
    /// The person changed something in it. Until then nothing about it is stored.
    pub saved: bool,
    /// The name of the saved layout whose positions this one shows, as long as it is not saved itself.
    pub borrowed_from: Option<String>,
    /// The saved layout to offer for the connected displays, while this one is for them and still empty.
    pub fitting: Option<Fitting>,
    /// The monitors of this layout are the ones connected now.
    pub connected: bool,
    pub monitors: Vec<MonitorView>,
    /// The displays are arranged differently in macOS than in this layout. Restoring changes that too.
    pub displays_moved: bool,
    /// Where sound comes out here, one of the `sound_outputs` while it is connected. `None` leaves it as it is.
    pub sound: Option<SoundOutput>,
    /// Whether restoring this mutes the sound.
    pub muted: bool,
    /// Whether no sound comes out here: what the Mac does now if this is in use, and otherwise the same as `muted`.
    pub silent: bool,
    /// The picture file on a display, by its key. Missing ones keep what they have.
    pub wallpapers: BTreeMap<String, String>,
    /// The keys of connected displays whose wallpaper has no file to go back to, such as a moving one. Once it is
    /// replaced, only the settings of the system bring it back.
    pub one_way_wallpapers: Vec<String>,
    /// The sound output or a wallpaper is another one now. Restoring changes that too.
    pub surroundings_differ: bool,
    pub pins: Vec<PinView>,
    /// Set when several layouts are for these displays.
    pub shared: Option<Shared>,
    /// Windows on screen that are not pinned here. While not connected, `rect` is where
    /// pinning would put them, not where they are.
    pub open: Vec<OpenView>,
}

/// A layout that can be fitted to displays it was not saved for.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Fitting {
    pub layout: LayoutId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PinView {
    pub id: PinId,
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    /// The saved position, on the monitors of the layout. In full screen that is the whole monitor.
    pub rect: Rect,
    /// Whether it is saved in full screen. `now` tells it for the real window.
    pub full_screen: bool,
    /// The real window and where it is now. `None` while it can't be seen.
    pub now: Option<OpenView>,
    /// `now` is only the closest window of the same app: neither its title nor anything seen
    /// while running says it is the pinned one. Never move it without the person asking.
    pub guessed: bool,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct OpenView {
    pub id: WindowId,
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    pub rect: Rect,
    pub full_screen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Status {
    InPlace,
    Moved,
    /// The app is running, but this window is not on screen.
    NotVisible,
    NotRunning,
    /// The layout is not connected, or there is no permission to look.
    Unknown,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// The number of the last state.
    pub fn revision(&self) -> u32 {
        self.last.revision
    }

    /// Takes the place of an app that an error in the program ended, and whose last state had this number. Without
    /// counting on from there the screen would think the new states are older.
    pub fn take_over(&mut self, revision: u32) {
        self.last.revision = revision;
        // It may have ended in the middle of a scene or a drag, and what it drew would stay on top of everything.
        self.sight.end_scene();
        self.sight.light_up(None);
    }

    /// The current state. The revision goes up only when something changed.
    pub fn state(&mut self) -> AppState {
        let mut next = AppState {
            revision: self.last.revision,
            has_access: self.sight.has_access(),
            can: self.sight.abilities(),
            store_error: self.library.error().cloned(),
            settings_error: self.library.settings_error().cloned(),
            monitors: self.sight.monitors().iter().map(monitor_view).collect(),
            layouts: self.library.layouts().iter().chain(&self.drafts).map(|l| self.layout_view(l)).collect(),
            can_undo: !self.history.is_empty(),
            can_redo: self.history.can_redo(),
            settings: self.settings(),
            sound_outputs: self.sight.sound().outputs.clone(),
            switching: self.session.switching.clone(),
            refused_shortcuts: self.session.refused_shortcuts.clone(),
            version: Version::running(),
            update: self.update(),
        };
        if next != self.last || next.revision == 0 {
            next.revision += 1;
            self.last = next;
        }
        self.last.clone()
    }

    fn layout_view(&self, l: &Layout) -> LayoutView {
        let connected = self.sight.is_connected(l);
        let matches = self.sight.matches(l);
        let pins = self
            .sight
            .targets(l)
            .into_iter()
            .zip(&matches)
            .map(|((pin, target), m)| {
                let (status, title) = match m {
                    _ if !connected || !self.sight.has_access() => (Status::Unknown, &pin.title),
                    Match::On(i) | Match::Guess(i) => {
                        let w = &self.sight.windows()[*i];
                        let there = self.sight.is_in_place(w, pin, &target);
                        (if there { Status::InPlace } else { Status::Moved }, &w.title)
                    }
                    _ if self.sight.is_running(pin) => (Status::NotVisible, &pin.title),
                    _ => (Status::NotRunning, &pin.title),
                };
                let now = match m {
                    Match::On(i) | Match::Guess(i) if status != Status::Unknown => {
                        Some(open_view(&self.sight.windows()[*i]))
                    }
                    _ => None,
                };
                PinView {
                    id: pin.id.clone(),
                    bundle_id: pin.bundle_id.clone(),
                    app: pin.app.clone(),
                    title: title.clone(),
                    rect: target,
                    full_screen: pin.full_screen,
                    now,
                    guessed: matches!(m, Match::Guess(_)),
                    status,
                }
            })
            .collect();
        let monitors = self.sight.monitors_of(l);
        let open = self.open_windows(l);
        let saved = self.library.layouts().iter().any(|saved| saved.id == l.id);
        let is_draft = !saved && !l.is_default();
        LayoutView {
            id: l.id.clone(),
            name: l.name.clone(),
            icon: l.icon.clone(),
            open_apps: l.open_apps,
            is_default: l.is_default(),
            saved,
            fitting: is_draft.then(|| self.fitting()).flatten().map(|(layout, name)| Fitting { layout, name }),
            borrowed_from: self.borrowed_from.clone().filter(|_| is_draft),
            connected,
            monitors: monitors.iter().map(monitor_view).collect(),
            displays_moved: misplaced(&l.monitors, self.sight.monitors()).is_some(),
            sound: l.sound.as_ref().map(|sound| self.sight.sound().find(sound).unwrap_or(sound).clone()),
            muted: l.muted,
            silent: self.is_silent(l),
            one_way_wallpapers: self.one_way_wallpapers(l),
            wallpapers: l.wallpapers.clone(),
            surroundings_differ: self.surroundings_differ(l),
            shared: self.shared(l),
            pins,
            open,
        }
    }

    /// The windows that could still be pinned, each where it would go.
    fn open_windows(&self, l: &Layout) -> Vec<OpenView> {
        let monitors = self.sight.monitors_of(l);
        let connected = self.sight.is_connected(l);
        let mut open: Vec<OpenView> = self
            .sight
            .loose(l)
            .into_iter()
            .filter_map(|i| {
                let w = &self.sight.windows()[i];
                let (m, share) = self.sight.place(w, monitors)?;
                let rect = if connected { w.frame } else { share.from_ratio(&m.visible) };
                Some(OpenView { rect, ..open_view(w) })
            })
            .collect();
        // Ids grow in the order windows were first seen, so a new one never pushes the others down.
        open.sort_by_key(|w| w.id);
        open
    }
}

pub(crate) fn monitor_view(m: &Monitor) -> MonitorView {
    MonitorView { key: m.key.clone(), name: m.name.clone(), frame: m.frame, visible: m.visible }
}

fn open_view(w: &Window) -> OpenView {
    OpenView {
        id: w.id,
        bundle_id: w.bundle_id.clone(),
        app: w.app.clone(),
        title: w.title.clone(),
        rect: w.frame,
        full_screen: w.full_screen,
    }
}
