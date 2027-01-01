//! Windows that were out of reach when their layout was restored: on another desktop, minimized or hidden, behind
//! the lock screen, or of an app that did not answer. Each goes to its saved position once it shows up.

use crate::history::Spot;
use crate::matching::Match;
use crate::monitors::same_setup;
use crate::restoring::{is_taken, Moved};
use crate::sight::TOLERANCE;
use crate::{App, Desktop, LayoutId, LayoutStore, PinId, Rect, Window, WindowId};
use std::collections::HashSet;

/// What a restore could not reach.
#[derive(Clone)]
pub(crate) struct Late {
    layout: LayoutId,
    pins: Vec<Missing>,
    /// Windows that were in view before. Where one of them is now was seen by the person, so it stays there,
    /// even if its title tells only later which pin it stands for.
    seen: HashSet<WindowId>,
    /// Late windows are taken back together with the restore.
    pub undo: Spot,
    /// Bundle IDs of apps that were shown because the person just changed to this layout. The system shows them behind the
    /// others, so their windows come forward at the next look. Later than that the person may work in another window.
    returning: Vec<String>,
    /// Nobody was told yet, see [`App::started_waiting`].
    is_new: bool,
}

/// A pin whose window is not in its place yet.
#[derive(Clone)]
pub(crate) struct Missing {
    pub pin: PinId,
    /// Its window, if that is known to exist. Without one, the window may only be opened later.
    pub window: Option<WindowId>,
    /// Where that window was when it could not be moved. `None` if it was out of view.
    pub left_at: Option<Rect>,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// From now on [`App::place_late`] looks for the windows of these pins. Those in view that they name could not
    /// be moved.
    pub(crate) fn wait_for_late(&mut self, layout: LayoutId, pins: Vec<Missing>, undo: Spot, returning: Vec<String>) {
        let mut late = Late { layout, pins: vec![], seen: HashSet::new(), undo, returning, is_new: true };
        self.keep_waiting(&mut late, pins);
        self.session.here.late = Some(late).filter(|late| !late.pins.is_empty());
    }

    /// Everything in view counts as seen, except windows that still have to move.
    fn keep_waiting(&self, late: &mut Late, pins: Vec<Missing>) {
        let waits = |id: &WindowId| pins.iter().any(|missing| missing.window == Some(*id));
        late.seen.extend(self.sight.windows().iter().map(|w| w.id).filter(|id| !waits(id)));
        late.pins = pins;
    }

    /// Whether windows are missing that may still show up.
    pub(crate) fn waits_for_late(&self) -> bool {
        self.session.here.late.is_some()
    }

    /// Whether a restore since the last call left windows to wait for.
    pub(crate) fn started_waiting(&mut self) -> bool {
        self.session.here.late.as_mut().is_some_and(|late| std::mem::take(&mut late.is_new))
    }

    /// Moves the windows that showed up since the last look to their saved positions. Each one only once, so
    /// nobody has to fight for a window, and only when it is certain which one it is. `any` is false when only
    /// windows known to exist since the restore count, and not one that may have been opened after it or was moved
    /// by the person since.
    pub(crate) fn place_late(&mut self, any: bool) {
        self.refresh();
        let is_changing = |settled: &Vec<_>| !same_setup(settled, self.sight.monitors());
        if self.session.settled.as_ref().is_some_and(is_changing) {
            return; // They may come back. If others settle instead, that ends the wait.
        }
        let Some(mut late) = self.session.here.late.take() else { return };
        if self.session.here.active.as_ref() != Some(&late.layout) {
            return; // Another layout is in use on these displays.
        }
        let Ok(l) = self.connected(&late.layout).cloned() else { return };
        let started_with = self.sight.monitors().to_vec();
        let mut before = vec![];
        let mut shown = vec![];
        let mut waiting = vec![];
        let mut interrupted = false;
        for ((pin, target), m) in self.sight.targets(&l).into_iter().zip(self.sight.matches(&l)) {
            let Some(missing) = late.pins.iter().find(|missing| missing.pin == pin.id) else { continue };
            if !self.sight.is_running(pin) {
                continue; // The windows of an app that starts later are placed by `place_starting`.
            }
            let is_untouched = |w: &Window| missing.left_at.is_none_or(|at| w.frame.near(&at, TOLERANCE));
            let is_same = |w: &Window| missing.window == Some(w.id) && is_untouched(w);
            let counts = |w: &Window| !late.seen.contains(&w.id) && (any || is_same(w));
            let found = m.certain().map(|i| self.sight.windows()[i].clone()).filter(counts);
            let is_taken = m.certain().is_some_and(|i| is_taken(&self.sight.windows()[i], pin));
            let found = found.filter(|_| !is_taken);
            let Some(w) = found else {
                let window =
                    self.sight.known(&pin.id).filter(|id| m == Match::Away || is_taken && missing.window == Some(*id));
                if any || window.is_some() {
                    waiting.push(Missing { pin: pin.id.clone(), window, left_at: None });
                }
                continue;
            };
            if late.returning.contains(&w.bundle_id) {
                shown.push(w.id);
            }
            if self.sight.is_in_place(&w, pin, &target) {
                continue;
            }
            let moved = if interrupted { Moved::Interrupted } else { self.move_to(pin, w.id, target, &started_with) };
            if moved == Moved::Yes {
                before.push((w.id, w.pose()));
            } else {
                let left_at = (moved == Moved::Refused).then_some(w.frame);
                waiting.push(Missing { pin: pin.id.clone(), window: Some(w.id), left_at });
            }
            interrupted |= moved == Moved::Interrupted;
        }
        late.returning.clear();
        if !shown.is_empty() {
            // The one the person works in stays in front of them, unless it is from before the change.
            let front = self.sight.take_front().filter(|id| self.sight.pin_of(&l, *id).is_some());
            shown.retain(|id| Some(*id) != front);
            shown.extend(front);
            self.sight.bring_forward(&shown);
        }
        self.sight.return_to_front();
        if !before.is_empty() {
            late.undo = self.history.add_windows_at(late.undo, self.library.layouts(), before);
        }
        self.keep_waiting(&mut late, waiting);
        self.session.here.late = Some(late).filter(|late| !late.pins.is_empty());
    }
}
