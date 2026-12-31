//! With only the laptop, its display can show the windows as they stand on one of the others, one after the other,
//! and then as they were before.

use crate::monitors::{externals, BUILTIN};
use crate::sight::TOLERANCE;
use crate::{App, Desktop, Layout, LayoutId, LayoutStore, Rect, WindowId};

/// The display the laptop stands in for right now.
pub(crate) struct Unfolded {
    layout: LayoutId,
    /// Its key in that layout.
    monitor: String,
    /// The windows of this display, and where they were before the first one was unfolded.
    before: Vec<(WindowId, Rect)>,
    /// The window the person worked in then.
    front: Option<WindowId>,
    /// The step in the history that takes all of it back.
    pub change: u64,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Moves the windows of the next external display to the same places on that of the laptop. After the last one they
    /// go back to where they were before the first. Only windows that are certain move, and nothing is saved.
    /// Does nothing with another display connected: the windows belong there.
    pub fn unfold(&mut self) {
        self.refresh();
        let [laptop] = self.sight.monitors() else { return };
        if laptop.key != BUILTIN || !self.sight.has_access() {
            return;
        }
        let area = laptop.visible;
        let shown = self.session.unfolded.take();
        let next = match &shown {
            Some(shown) => self.layout(&shown.layout).ok().and_then(|l| self.next_display(l, Some(&shown.monitor))),
            None => self.desk_to_unfold().and_then(|l| self.next_display(l, None)),
        };
        match (shown, next) {
            (shown, Some(next)) => self.show_display(shown, next, area),
            (Some(shown), None) => self.fold(shown),
            (None, None) => {}
        }
    }

    /// The layout with external displays that was in use last, or else the first in the list that has a window to show.
    fn desk_to_unfold(&self) -> Option<&Layout> {
        let layouts = self.library.layouts();
        let last = layouts.iter().find(|l| Some(&l.id) == self.session.last_desk.as_ref());
        last.into_iter().chain(layouts).find(|l| self.next_display(l, None).is_some())
    }

    /// Remembers the layout in use for [`App::unfold`], if it has external displays.
    pub(crate) fn remember_desk(&mut self) {
        let desk = self.layout_in_use().filter(|l| !externals(&l.monitors).is_empty()).map(|l| l.id.clone());
        if desk.is_some() {
            self.session.last_desk = desk;
        }
    }

    /// The external display to the right of `after`, or the first one, and its windows with their places as shares.
    /// Displays without a window that can be moved now are left out.
    fn next_display(&self, l: &Layout, after: Option<&str>) -> Option<Display> {
        let windows = self.sight.pinned(l);
        let on = |key: &str| {
            let pins = l.pins.iter().zip(&windows).filter(|(pin, _)| pin.monitor == key);
            pins.filter_map(|(pin, i)| Some((self.sight.windows()[(*i)?].id, pin.rect))).collect::<Vec<_>>()
        };
        let mut keys: Vec<String> = externals(&l.monitors).into_iter().map(|m| m.key).collect();
        if let Some(i) = keys.iter().position(|key| Some(key.as_str()) == after) {
            keys.drain(..=i);
        }
        let next = keys.into_iter().map(|key| Display { layout: l.id.clone(), windows: on(&key), monitor: key });
        next.into_iter().find(|display| !display.windows.is_empty())
    }

    fn show_display(&mut self, shown: Option<Unfolded>, next: Display, area: Rect) {
        self.session.late = None; // The person wants to see windows here, so none goes elsewhere meanwhile.
        let (mut before, front, change) = match shown {
            Some(shown) => (shown.before, shown.front, Some(shown.change)),
            None => (vec![], self.sight.front_window(), None),
        };
        let stays = |id: &WindowId| next.windows.iter().any(|(other, _)| other == id);
        let (staying, leaving): (Vec<_>, Vec<_>) = before.into_iter().partition(|(id, _)| stays(id));
        before = staying;
        self.put_all(&leaving);
        for (id, share) in &next.windows {
            let Some(was) = self.sight.window(*id).map(|w| w.frame) else { continue };
            let to = share.from_ratio(&area);
            let is_there = was.near(&to, TOLERANCE);
            if (is_there || self.sight.move_inside(*id, to, &area).is_ok()) && !before.iter().any(|(b, _)| b == id) {
                before.push((*id, was));
            }
        }
        self.sight.bring_forward(&next.windows.iter().map(|(id, _)| *id).collect::<Vec<_>>());
        let change = self.history.add_windows(change, self.library.layouts(), before.clone()).id;
        self.session.unfolded = Some(Unfolded { layout: next.layout, monitor: next.monitor, before, front, change });
    }

    /// Everything as it was before, also in the history.
    fn fold(&mut self, shown: Unfolded) {
        let here = |(id, _): &(WindowId, Rect)| Some((*id, self.sight.window(*id)?.frame));
        let unfolded: Vec<(WindowId, Rect)> = shown.before.iter().filter_map(here).collect();
        self.put_all(&shown.before);
        self.sight.bring_forward(&shown.front.into_iter().collect::<Vec<_>>());
        if self.last_change() == Some(shown.change) {
            self.history.pop();
        } else {
            self.history.push(self.library.layouts().to_vec(), unfolded, None);
        }
    }

    /// Some may be closed by now or refuse, which must not keep the others from moving.
    fn put_all(&mut self, windows: &[(WindowId, Rect)]) {
        for (id, frame) in windows {
            let _ = self.sight.put(*id, *frame);
        }
    }
}

/// One external display of a layout to show on the laptop.
struct Display {
    layout: LayoutId,
    monitor: String,
    windows: Vec<(WindowId, Rect)>,
}
