//! Moving windows and displays to where a layout has them.

use crate::history::Spot;
use crate::late::Missing;
use crate::matching::Match;
use crate::monitors::{is_joined, misplaced, rearrange, renumber, Origins};
use crate::sight::TOLERANCE;
use crate::{App, Desktop, Error, LayoutId, LayoutStore, Monitor, Pin, Rect, WindowId};
use serde::Serialize;

/// What a restore did, in numbers of windows and apps.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    pub moved: u32,
    pub not_visible: u32,
    pub not_running: u32,
    /// Apps that were started because the layout asks for it.
    pub opened: u32,
    pub failed: u32,
    pub displays_moved: bool,
    pub displays_failed: bool,
    /// The name of the output that plays the sound since then. `None` when that did not change.
    pub sound: Option<String>,
    pub sound_failed: bool,
    /// Whether the sound was muted or is on again. `None` when that did not change.
    pub muted: Option<bool>,
    pub mute_failed: bool,
    pub wallpaper_changed: bool,
    /// At least one display kept its wallpaper from before.
    pub wallpaper_failed: bool,
    /// Left alone because it was not certain which window it is. Only when restoring unasked.
    pub unsure: u32,
    /// The monitors changed halfway, so the rest was left alone.
    pub interrupted: bool,
}

/// How a restore treats the person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Way {
    /// They see on screen which windows are guesses, so those move too.
    Seen,
    /// They don't, so guesses stay where they are.
    Unasked,
    /// Like `Unasked`, and a scene shows where the windows go.
    Shown,
    /// Like `Unasked`, and the other apps make room, see [`App::switch`].
    Switched,
}

/// What came of moving one window of a layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Moved {
    Yes,
    Refused,
    /// The displays are not the ones it started with, so nothing was tried.
    Interrupted,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Changes how the displays of a layout are arranged. While they are connected macOS changes along,
    /// and pinned windows are in their saved positions afterwards.
    pub fn arrange(&mut self, layout: &LayoutId, origins: &Origins) -> Result<(), Error> {
        self.refresh();
        let l = self.layout(layout)?;
        let (monitors, keys) = renumber(rearrange(self.sight.monitors_of(l), origins));
        if monitors.is_empty() || !is_joined(&monitors) {
            return Err(Error::MustTouch);
        }
        let before: Vec<(WindowId, Rect)> = self.sight.windows().iter().map(|w| (w.id, w.frame)).collect();
        let back = if self.sight.is_connected(l) { self.arrange_desktop(origins)? } else { None };
        // macOS may have adjusted the positions a little.
        let now = self.sight.is_connected(self.layout(layout)?);
        let monitors = if now { self.sight.monitors().to_vec() } else { monitors };
        let saved = self.edit(layout, vec![], |l| {
            l.monitors = monitors;
            for pin in &mut l.pins {
                if let Some(key) = keys.get(&pin.monitor) {
                    pin.monitor = key.clone();
                }
            }
            let hung = std::mem::take(&mut l.wallpapers);
            l.wallpapers = hung.into_iter().map(|(key, file)| (keys.get(&key).cloned().unwrap_or(key), file)).collect();
        });
        match (&saved, back) {
            (Err(_), Some(back)) => drop(self.arrange_desktop(&back)),
            (Ok(()), Some(back)) => {
                let l = self.library.layouts().iter().find(|l| l.id == *layout);
                let pulled = l.map_or(vec![], |l| self.sight.hold_pins(l));
                let step = self.history.last_mut().expect("edit adds a step");
                step.windows = before.into_iter().filter(|(id, _)| pulled.contains(id)).collect();
                step.displays = Some(back);
            }
            _ => {}
        }
        saved
    }

    /// Moves the real displays, and every window along with its own. Answers with the way back, or `None`
    /// if there was nothing to do.
    pub(crate) fn arrange_desktop(&mut self, origins: &Origins) -> Result<Option<Origins>, Error> {
        let back = self.sight.arrange(origins);
        self.follow();
        back
    }

    /// Arranges the displays as saved, changes their wallpaper and the sound output, then moves every pinned window it
    /// can find to its saved position. All of it is one undo step.
    pub fn restore(&mut self, layout: &LayoutId) -> Result<Restored, Error> {
        self.restore_windows(layout, Way::Seen)
    }

    /// Like [`App::restore`], for when nobody sees which windows are guesses: those stay where they are.
    pub fn restore_certain(&mut self, layout: &LayoutId) -> Result<Restored, Error> {
        self.restore_windows(layout, Way::Unasked)
    }

    pub(crate) fn restore_windows(&mut self, layout: &LayoutId, way: Way) -> Result<Restored, Error> {
        self.refresh();
        let l = self.connected(layout)?.clone();
        let mut out = Restored::default();
        // Their windows come back a moment later, and are late then.
        let shown = self.show_apps_of(&l, way);
        let mut displays = None;
        if let Some(origins) = misplaced(&l.monitors, self.sight.monitors()) {
            match self.arrange_desktop(&origins) {
                Ok(back) => (displays, out.displays_moved) = (back, true),
                Err(_) => out.displays_failed = true,
            }
        }
        let left = self.layout_in_use().map(|l| l.id.clone());
        let in_use = self.session.here.active.replace(l.id.clone());
        self.session.here.late = None;
        self.session.here.unfolded = None;
        let mut late = vec![];
        let replaced = self.change_surroundings(&l, &mut out);
        let started_with = self.sight.monitors().to_vec();
        let is_covered = way == Way::Shown && self.play_scene(&l);
        let mut before = vec![];
        for ((pin, target), m) in self.sight.targets(&l).into_iter().zip(self.sight.matches(&l)) {
            let Some(i) = m.window() else {
                if self.sight.is_running(pin) {
                    out.not_visible += 1;
                    let window = self.sight.known(&pin.id).filter(|_| m == Match::Away);
                    late.push(Missing { pin: pin.id.clone(), window, left_at: None });
                } else {
                    out.not_running += 1;
                }
                continue;
            };
            let w = self.sight.windows()[i].clone();
            if self.is_in_hand(w.id) {
                continue; // The mouse would take it back at once.
            }
            let is_unsure = way != Way::Seen && matches!(m, Match::Guess(_));
            if is_unsure {
                late.push(Missing { pin: pin.id.clone(), window: None, left_at: None });
                // The right one may be out of reach.
            }
            if w.frame.near(&target, TOLERANCE) {
                continue;
            }
            if is_unsure {
                out.unsure += 1;
                continue;
            }
            match self.move_to(pin, w.id, target, &started_with) {
                Moved::Yes => {
                    out.moved += 1;
                    before.push((w.id, w.frame));
                }
                Moved::Refused => {
                    out.failed += 1;
                    late.push(Missing { pin: pin.id.clone(), window: Some(w.id), left_at: Some(w.frame) });
                }
                Moved::Interrupted => {
                    out.interrupted = true;
                    break;
                }
            }
        }
        if is_covered {
            self.sight.end_scene();
        }
        let mut hidden = vec![];
        if way == Way::Switched && !out.interrupted {
            // In this order, or hiding the app in front would bring up whichever comes next.
            self.bring_layout_forward(&l);
            hidden = self.hide_other_apps(&l, left);
        }
        if l.open_apps && !out.interrupted {
            for bundle_id in self.closed_apps(&l) {
                if self.request(&bundle_id) {
                    out.opened += 1;
                    out.not_running -= l.pins.iter().filter(|p| p.bundle_id == bundle_id).count() as u32;
                }
            }
        }
        let returning = if way == Way::Switched { shown.clone() } else { vec![] };
        let mut undo = Spot::After(self.last_change());
        let has_apps = !hidden.is_empty() || !shown.is_empty();
        if !before.is_empty() || displays.is_some() || !replaced.is_empty() || has_apps {
            let layouts = self.library.layouts().to_vec();
            undo = Spot::In(self.history.push(layouts, before, displays));
            let step = self.history.last_mut().expect("it was just added");
            step.replaced = replaced;
            (step.hidden, step.shown) = (hidden, shown);
            step.active = Some((in_use, Some(l.id.clone())));
        }
        if !out.interrupted {
            self.wait_for_late(l.id, late, undo, returning);
        }
        Ok(out)
    }

    /// Moves a window to the position of its pin, as long as the displays are still those it was worked out for.
    pub(crate) fn move_to(&mut self, pin: &Pin, window: WindowId, target: Rect, on: &[Monitor]) -> Moved {
        self.read_monitors();
        if self.sight.monitors() != on {
            return Moved::Interrupted;
        }
        let area = self.sight.area_of(pin).unwrap_or(target);
        match self.sight.move_inside(window, target, &area) {
            Ok(_) => Moved::Yes,
            Err(_) => Moved::Refused,
        }
    }
}
