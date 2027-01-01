//! Sleep: macOS mixes up windows when displays go dark, so they go back to where they were before.
//! Those are not the saved positions: someone who moved a window before a break finds it there again.

use crate::fitting::Fitted;
use crate::monitors::{carry, same_setup};
use crate::sight::{Sight, TOLERANCE};
use crate::{App, Desktop, LayoutId, LayoutStore, Monitor, Rect, WindowId};

/// What the system reports about sleeping. The lock screen is part of it, because apps may not let their
/// windows be moved behind it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// The displays or the whole computer are about to sleep. Often one after the other.
    Sleeping,
    /// They are awake. Often one after the other.
    Woke,
    Locked,
    Unlocked,
}

/// Where a window was before sleeping.
#[derive(Clone)]
struct Place {
    window: WindowId,
    frame: Rect,
    monitor: Monitor,
}

impl Place {
    /// Where the window is and where it belongs. `None` while it or its monitor can't be seen.
    fn way_back<D: Desktop>(&self, sight: &Sight<D>) -> Option<(Rect, Rect)> {
        let now = sight.window(self.window)?.frame;
        Some((now, carry(&self.frame, &self.monitor, sight.monitors())?))
    }
}

/// The desktop as it was before the computer slept.
pub(crate) struct Slept {
    monitors: Vec<Monitor>,
    /// Of the windows that are not back yet.
    places: Vec<Place>,
    /// The layout that was in use.
    active: Option<LayoutId>,
    /// The layout that was fitted to the displays.
    fitted: Option<Fitted>,
    /// The windows as this app last left them after waking up. `None` until it looked.
    left: Option<Vec<(WindowId, Rect)>>,
    /// The undo step with the windows moved so far. Those that answer later join it.
    change: Option<u64>,
}

/// Windows that are back where they were before sleeping.
#[derive(Clone, Debug, PartialEq)]
pub struct PutBack {
    /// How many moved since waking up.
    pub windows: u32,
    /// Takes all of them back, see [`App::undo_change`].
    pub change: u64,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Remembers where the windows are. When nobody touched them since the last sleep, they may still be mixed up
    /// from it, so windows that are not back yet keep their older place.
    /// Answers `false` when it is too late to look. Then the older places stay as they are.
    pub fn fall_asleep(&mut self) -> bool {
        self.refresh();
        let monitors = self.sight.monitors().to_vec();
        let is_settled = self.session.settled.as_ref().is_some_and(|settled| same_setup(settled, &monitors));
        if !is_settled || self.session.was_interrupted {
            return false; // A display is gone already, and macOS has moved its windows.
        }
        let older = self.session.slept.take().filter(|slept| !self.was_touched(slept));
        if older.as_ref().is_some_and(|slept| !same_setup(&slept.monitors, &monitors)) {
            self.session.slept = older; // Its displays were not back yet.
            return false;
        }
        let mut places = older.map_or(vec![], |slept| slept.places);
        for (window, frame, monitor) in self.sight.windows_by_monitor() {
            if !places.iter().any(|place| place.window == window) {
                places.push(Place { window, frame, monitor });
            }
        }
        let active = self.session.active.clone();
        let fitted = self.session.fitted.clone();
        self.session.slept = Some(Slept { monitors, places, active, fitted, left: None, change: None });
        true
    }

    /// Whether a window is somewhere else than this app left it.
    fn was_touched(&self, slept: &Slept) -> bool {
        let is_elsewhere =
            |(id, frame): &(WindowId, Rect)| self.sight.window(*id).is_some_and(|w| !w.frame.near(frame, TOLERANCE));
        slept.left.iter().flatten().any(is_elsewhere)
    }

    /// From here on the windows are where the person wants them.
    pub fn forget_sleep(&mut self) {
        self.session.slept = None;
    }

    /// Whether windows are still waiting to be put back.
    pub fn remembers_sleep(&self) -> bool {
        self.session.slept.is_some()
    }

    /// Whether windows are waiting and all displays from before are there for them.
    pub fn is_back_from_sleep(&mut self) -> bool {
        self.read_monitors();
        self.session.slept.as_ref().is_some_and(|slept| same_setup(&slept.monitors, self.sight.monitors()))
    }

    /// The displays from before sleeping have settled, which is no arrival: it goes on where it stopped.
    /// Answers whether others had settled meanwhile.
    pub fn settle_after_sleep(&mut self) -> bool {
        let before = self.session.settled.replace(self.sight.monitors().to_vec());
        let was_interrupted = std::mem::take(&mut self.session.was_interrupted);
        let was_away = was_interrupted || !before.is_some_and(|before| same_setup(&before, self.sight.monitors()));
        if was_away {
            let slept = self.session.slept.as_ref();
            self.session.active = slept.and_then(|slept| slept.active.clone());
            self.session.fitted = slept.and_then(|slept| slept.fitted.clone());
            self.update_drafts();
        }
        was_away
    }

    /// Whether [`App::put_back`] would move anything.
    pub fn is_mixed_up(&mut self) -> bool {
        self.refresh();
        let left = self.sight.frames();
        let Some(slept) = &mut self.session.slept else { return false };
        slept.left = Some(left);
        let mut ways = slept.places.iter().filter_map(|place| place.way_back(&self.sight));
        ways.any(|(now, to)| !now.near(&to, TOLERANCE))
    }

    /// Puts windows back to where they were before sleeping. Each one is done once it was seen, so nobody has
    /// to fight for a window; the others are left for the next call. When a display goes away halfway, all of them
    /// are, because macOS mixes them up again. `None` if nothing moved.
    pub fn put_back(&mut self) -> Option<PutBack> {
        if !self.is_back_from_sleep() {
            return None;
        }
        self.refresh();
        let mut slept = self.session.slept.take()?;
        let (mut moved, mut waiting) = (vec![], vec![]);
        for place in &slept.places {
            let Some((now, to)) = place.way_back(&self.sight) else {
                waiting.push(place.clone());
                continue;
            };
            if now.near(&to, TOLERANCE) {
                continue;
            }
            self.read_monitors();
            if !same_setup(&slept.monitors, self.sight.monitors()) {
                waiting = slept.places.clone();
                break;
            }
            match self.sight.put_and_hold(place.window, to) {
                Ok(_) => moved.push((place.window, now)),
                Err(_) => waiting.push(place.clone()),
            }
        }
        let done = (!moved.is_empty()).then(|| {
            let step = self.history.add_windows(slept.change, self.library.layouts(), moved);
            PutBack { windows: step.windows.len() as u32, change: step.id }
        });
        if !waiting.is_empty() {
            slept.places = waiting;
            slept.change = done.as_ref().map(|done| done.change).or(slept.change);
            slept.left = Some(self.sight.frames());
            self.session.slept = Some(slept);
        }
        done
    }
}
