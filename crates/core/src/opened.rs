//! Apps that start while a layout is in use: their windows go to their saved positions.

use crate::matching::Match;
use crate::preferred::automatic;
use crate::sight::TOLERANCE;
use crate::{App, Desktop, Error, Layout, LayoutId, LayoutStore};
use std::collections::HashSet;

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Starts the apps of a layout that are not running. Answers with how many did.
    pub fn open_apps(&mut self, layout: &LayoutId) -> Result<u32, Error> {
        self.refresh();
        let l = self.layout(layout)?.clone();
        self.session.here.active = Some(l.id.clone());
        Ok(self.closed_apps(&l).iter().filter(|app| self.request(app)).count() as u32)
    }

    pub(crate) fn request(&mut self, bundle_id: &str) -> bool {
        let opened = self.sight.open_app(bundle_id).is_ok();
        if opened {
            self.session.requested.insert(bundle_id.into());
        }
        opened
    }

    /// Bundle IDs, each once.
    pub(crate) fn closed_apps(&self, l: &Layout) -> Vec<String> {
        let mut seen = HashSet::new();
        let closed = l.pins.iter().filter(|p| !self.sight.is_running(p) && seen.insert(&p.bundle_id));
        closed.map(|p| p.bundle_id.clone()).collect()
    }

    /// Without the apps this app is starting right now.
    pub(crate) fn closed_count(&self, layout: &LayoutId) -> u32 {
        let Ok(l) = self.layout(layout) else { return 0 };
        self.closed_apps(l).iter().filter(|app| !self.session.requested.contains(*app)).count() as u32
    }

    /// Call this when an app started. Answers whether its windows have a place to go, so whether to call
    /// [`App::place_starting`] while they appear. `any` is false when only apps started from here count.
    pub fn app_started(&mut self, bundle_id: &str, any: bool) -> bool {
        let requested = self.session.requested.remove(bundle_id);
        let pinned = |l: &Layout| l.pins.iter().any(|p| p.bundle_id == bundle_id);
        if !(any || requested) || !self.layout_in_use().is_some_and(pinned) {
            return false;
        }
        self.session.starting.insert(bundle_id.into(), vec![]);
        true
    }

    /// Puts new windows of starting apps in place, each one only once, so nobody has to fight for a window.
    /// Nobody asked for this right now, so a window that may be another one stays where it is.
    pub fn place_starting(&mut self) {
        self.refresh();
        let Some(l) = self.layout_in_use().cloned() else { return };
        let targets = self.sight.targets(&l);
        let mut placed_now = vec![];
        for ((pin, target), m) in targets.into_iter().zip(self.sight.matches(&l)) {
            let Some(placed) = self.session.starting.get(&pin.bundle_id) else { continue };
            let Some(w) = m.window().map(|i| self.sight.windows()[i].clone()) else { continue };
            // The only window of an app that has a single place is no guess.
            let only = l.pins.iter().filter(|p| p.bundle_id == pin.bundle_id).count() == 1
                && self.sight.windows().iter().filter(|o| o.bundle_id == pin.bundle_id).count() == 1;
            if placed.contains(&w.id) || !(only || matches!(m, Match::On(_))) {
                continue;
            }
            let area = self.sight.monitors().iter().find(|m| m.key == pin.monitor).map_or(target, |m| m.visible);
            if w.frame.near(&target, TOLERANCE) || self.sight.move_inside(w.id, target, &area).is_ok() {
                self.session.starting.entry(pin.bundle_id.clone()).or_default().push(w.id);
                placed_now.push((pin.id.clone(), w.id));
            }
        }
        self.know(placed_now);
    }

    /// The starting apps had their time.
    pub fn all_started(&mut self) {
        self.session.starting.clear();
    }

    /// The layout for the connected displays. Of several, the one restored last, or else the preferred one.
    pub(crate) fn layout_in_use(&self) -> Option<&Layout> {
        let connected: Vec<&Layout> = self.ready_layouts().collect();
        let last = connected.iter().find(|l| self.session.here.active.as_ref() == Some(&l.id)).copied();
        last.or_else(|| automatic(&connected))
    }
}
