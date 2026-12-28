//! Moving windows and displays to where a layout has them.

use crate::matching::Match;
use crate::monitors::{is_joined, misplaced, rearrange, renumber, Origins};
use crate::sight::TOLERANCE;
use crate::{App, Desktop, Error, LayoutId, LayoutStore, Rect, WindowId};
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
    /// Left alone because it was not certain which window it is. Only when restoring unasked.
    pub unsure: u32,
    /// The monitors changed halfway, so the rest was left alone.
    pub interrupted: bool,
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

    /// Arranges the displays as saved, then moves every pinned window it can find to its saved position.
    /// All of it is one undo step.
    pub fn restore(&mut self, layout: &LayoutId) -> Result<Restored, Error> {
        self.restore_windows(layout, true)
    }

    /// Like [`App::restore`], for when nobody sees which windows are guesses: those stay where they are.
    pub fn restore_certain(&mut self, layout: &LayoutId) -> Result<Restored, Error> {
        self.restore_windows(layout, false)
    }

    fn restore_windows(&mut self, layout: &LayoutId, guesses: bool) -> Result<Restored, Error> {
        self.refresh();
        let l = self.connected(layout)?.clone();
        let mut out = Restored::default();
        let mut displays = None;
        if let Some(origins) = misplaced(&l.monitors, self.sight.monitors()) {
            match self.arrange_desktop(&origins) {
                Ok(back) => (displays, out.displays_moved) = (back, true),
                Err(_) => out.displays_failed = true,
            }
        }
        self.session.active = Some(l.id.clone());
        let started_with = self.sight.monitors().to_vec();
        let mut before = vec![];
        for ((pin, target), m) in self.sight.targets(&l).into_iter().zip(self.sight.matches(&l)) {
            let Some(i) = m.window() else {
                if self.sight.is_running(pin) {
                    out.not_visible += 1;
                } else {
                    out.not_running += 1;
                }
                continue;
            };
            let w = self.sight.windows()[i].clone();
            if w.frame.near(&target, TOLERANCE) {
                continue;
            }
            if !guesses && matches!(m, Match::Guess(_)) {
                out.unsure += 1;
                continue;
            }
            self.read_monitors();
            if self.sight.monitors() != started_with {
                out.interrupted = true;
                break;
            }
            let area = self.sight.area_of(pin).unwrap_or(target);
            match self.sight.move_inside(w.id, target, &area) {
                Ok(_) => {
                    out.moved += 1;
                    before.push((w.id, w.frame));
                }
                Err(_) => out.failed += 1,
            }
        }
        if l.open_apps && !out.interrupted {
            for bundle_id in self.closed_apps(&l) {
                if self.request(&bundle_id) {
                    out.opened += 1;
                    out.not_running -= l.pins.iter().filter(|p| p.bundle_id == bundle_id).count() as u32;
                }
            }
        }
        if !before.is_empty() || displays.is_some() {
            let layouts = self.library.layouts().to_vec();
            self.history.push(layouts, before, displays);
        }
        Ok(out)
    }
}
