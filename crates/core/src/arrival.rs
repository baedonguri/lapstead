//! What happens when displays are connected or removed.

use crate::monitors::{gained, same_setup};
use crate::restoring::Way;
use crate::surroundings::Replaced;
use crate::{App, Desktop, Layout, LayoutId, LayoutStore, Restored, Status};
use serde::{Deserialize, Serialize};

/// What to do with a layout when its displays get connected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum AutoRestore {
    #[default]
    Off,
    Ask,
    On,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Arrival {
    /// The same displays as before, maybe arranged differently.
    Same,
    /// Other displays, but nothing to do.
    Nothing,
    /// Displays that no layout is for. See [`App::save_desktop`].
    Unknown,
    /// The id and name of every layout that could be restored.
    Ask(Vec<(LayoutId, String)>),
    Restored {
        name: String,
        result: Restored,
        /// The id of the layout, for [`App::open_apps`].
        layout: LayoutId,
        /// Apps with pinned windows that are not running and were not started either.
        closed: u32,
        /// Takes the move back, see [`App::undo_change`]. `None` when nothing moved.
        change: Option<u64>,
    },
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Makes the displays connected at the start an arrival too, for when the Mac was just turned on.
    pub fn start_as_arrival(&mut self) {
        self.session.settled = Some(vec![]);
    }

    /// Call this once the displays have stopped changing. The first call only remembers what is
    /// connected, and so does one with the same displays as before: a display that slept, or a new
    /// resolution, is not an arrival.
    pub fn displays_settled(&mut self, auto: AutoRestore) -> Arrival {
        self.refresh();
        if self.sight.monitors().is_empty() {
            return Arrival::Same; // Every display is asleep.
        }
        let before = self.session.settled.replace(self.sight.monitors().to_vec());
        let is_again = std::mem::take(&mut self.session.was_interrupted);
        let Some(before) = before.filter(|before| is_again || !same_setup(before, self.sight.monitors())) else {
            return Arrival::Same;
        };
        self.session.active = None;
        self.session.late = None;
        self.session.awaited_sound = None;
        self.session.unfolded = None;
        self.sight.read_wallpapers(); // The system may have changed them while the displays came up.
        if !self.sight.has_access() || auto == AutoRestore::Off {
            return Arrival::Nothing;
        }
        if auto == AutoRestore::On && self.ready_layouts().next().is_none() {
            // Nothing to restore here, but the sound that a layout muted elsewhere comes back.
            self.sight.read_sound();
            let _ = self.mute_for(false, &mut Replaced::default());
        }
        if self.is_unknown() {
            self.windows_moved(); // Where they are now is what later looks compare with.
            return Arrival::Unknown;
        }
        let ready: Vec<&Layout> = self.ready_layouts().collect();
        match ready.as_slice() {
            [only] if auto == AutoRestore::On => {
                let id = only.id.clone();
                // Someone who unplugs a display is about to leave and should not have to wait.
                let way = if gained(&before, self.sight.monitors()) { Way::Shown } else { Way::Unasked };
                self.restore_and_tell(&id, way)
            }
            // Several layouts for the same displays: only the person knows which one.
            _ => self.ask(),
        }
    }

    /// Restores the layout in use, for someone who does not see the app. Asks when several fit and none
    /// of them was restored on these displays yet.
    pub fn restore_in_use(&mut self) -> Arrival {
        self.read_monitors(); // Restoring looks at the windows itself, which is slow.
        if let Some(id) = self.layout_in_use().map(|l| l.id.clone()) {
            return self.restore_arrived(&id);
        }
        self.refresh();
        if !self.sight.has_access() {
            Arrival::Nothing
        } else if self.unsaved().is_some() {
            Arrival::Unknown
        } else {
            self.ask()
        }
    }

    /// Restores one layout, also as the answer to [`Arrival::Ask`]. Too late an answer does nothing.
    pub fn restore_arrived(&mut self, id: &LayoutId) -> Arrival {
        self.restore_and_tell(id, Way::Unasked)
    }

    fn restore_and_tell(&mut self, id: &LayoutId, way: Way) -> Arrival {
        let before = self.last_change();
        let Ok(result) = self.restore_windows(id, way) else { return Arrival::Nothing };
        let name = self.layout(id).map(|l| l.name.clone()).unwrap_or_default();
        self.session.was_interrupted |= result.interrupted;
        let closed = self.closed_count(id);
        let seen = result.moved + result.unsure + result.failed + result.opened + closed;
        let sound = result.sound.is_some() || result.sound_failed || result.muted.is_some() || result.mute_failed;
        let wallpaper = result.wallpaper_changed || result.wallpaper_failed;
        if seen == 0 && !result.displays_moved && !sound && !wallpaper {
            return Arrival::Nothing;
        }
        let change = self.last_change().filter(|change| Some(*change) != before);
        Arrival::Restored { name, result, layout: id.clone(), closed, change }
    }

    /// Asks which of the ready layouts to restore. Leaves out those that would not move anything.
    fn ask(&mut self) -> Arrival {
        let mut layouts: Vec<_> = self.ready_layouts().map(|l| (l.id.clone(), l.name.clone())).collect();
        let state = self.state();
        layouts.retain(|(id, _)| {
            state.layouts.iter().filter(|l| l.id == *id).any(|l| {
                l.open_apps && l.pins.iter().any(|p| p.status == Status::NotRunning)
                    || l.displays_moved
                    || l.surroundings_differ
                    || l.pins.iter().any(|p| p.status == Status::Moved && !p.guessed)
            })
        });
        if layouts.is_empty() {
            Arrival::Nothing
        } else {
            Arrival::Ask(layouts)
        }
    }
}
