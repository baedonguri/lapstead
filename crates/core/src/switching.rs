//! Changing to another layout for the same displays with a shortcut: while its keys are held, pictures of the layouts
//! show, each press picks the next one, and letting go restores it. Apps it has no window of are hidden then.

use crate::restoring::Way;
use crate::{App, Arrival, Desktop, Error, Layout, LayoutId, LayoutStore, WindowId};
use serde::Serialize;
use std::collections::BTreeSet;

/// The layouts to pick from while the keys are held.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Switching {
    /// Every layout that could be restored now, in the order of the list.
    pub choices: Vec<LayoutId>,
    /// The one that was in use when the keys went down.
    pub in_use: Option<LayoutId>,
    /// The one that is restored when the keys are let go. `None` without any choice.
    pub picked: Option<LayoutId>,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Call this for each press. The first one shows the layouts and picks the one after that in use, and each further
    /// one picks the next. Answers with how many there are, or `None` when no window could be moved anyway.
    pub fn pick_next(&mut self) -> Option<usize> {
        if self.session.switching.is_none() {
            self.read_monitors(); // The pictures show saved places, so a look at the windows can wait.
            if !self.sight.has_access() {
                return None;
            }
            let choices = self.ready_layouts().map(|l| l.id.clone()).collect();
            let in_use = self.layout_in_use().map(|l| l.id.clone());
            self.session.switching = Some(Switching { choices, picked: in_use.clone(), in_use });
        }
        let switching = self.session.switching.as_mut()?;
        let choices = &switching.choices;
        let next = choices.iter().position(|id| Some(id) == switching.picked.as_ref()).map_or(0, |i| i + 1);
        switching.picked = choices.get(next).or(choices.first()).cloned();
        Some(choices.len())
    }

    /// Picks a layout that was clicked. Too late a click does nothing.
    pub fn pick_layout(&mut self, layout: &LayoutId) -> Result<(), Error> {
        if let Some(switching) = self.session.switching.as_mut().filter(|s| s.choices.contains(layout)) {
            switching.picked = Some(layout.clone());
        }
        Ok(())
    }

    /// Ends picking and changes to the picked layout. Staying with the one in use moves nothing.
    pub fn switch(&mut self) -> Arrival {
        match self.session.switching.take() {
            Some(Switching { picked: Some(id), in_use, .. }) if in_use.as_ref() != Some(&id) => {
                self.restore_and_tell(&id, Way::Switched)
            }
            _ => Arrival::Nothing,
        }
    }

    /// Ends picking without a change. Answers whether there was anything to end.
    pub fn stop_switching(&mut self) -> bool {
        self.session.switching.take().is_some()
    }

    /// Shows hidden apps that have a window in this layout, and answers with them. Unless the person changes to the
    /// layout, only those this app has hidden: whoever hid another one may not want to see it.
    pub(crate) fn show_apps_of(&mut self, l: &Layout, way: Way) -> Vec<String> {
        let counts = |app: &&String| way == Way::Switched || self.session.hidden.contains(*app);
        let hidden = self.sight.hidden().iter().filter(|app| has_app(l, app)).filter(counts);
        let hidden: Vec<String> = hidden.cloned().collect();
        self.set_hidden(&hidden, false)
    }

    /// Puts the windows of a layout in front, the one the person worked in last if it is one of them.
    pub(crate) fn bring_layout_forward(&mut self, l: &Layout) {
        let front = self.sight.front_window();
        let pinned = self.sight.pinned(l).into_iter().flatten();
        let mut windows: Vec<WindowId> = pinned.map(|i| self.sight.windows()[i].id).collect();
        let is_ordinary = |id: &WindowId| self.sight.window(*id).is_some_and(|w| !w.full_screen);
        windows.sort_by_key(|id| (Some(*id) == front, is_ordinary(id)));
        if !windows.is_empty() {
            self.sight.bring_forward(&windows);
        }
    }

    /// Hides the apps in view that have no window in this layout, and answers with them. Without any saved window the
    /// layout is not about windows, so every app stays.
    pub(crate) fn hide_other_apps(&mut self, l: &Layout) -> Vec<String> {
        if l.pins.is_empty() || !self.settings().hide {
            return vec![];
        }
        let others = self.sight.windows().iter().filter(|w| !w.full_screen);
        let others = others.filter(|w| !has_app(l, &w.bundle_id) && !self.is_in_hand(w.id));
        let others: BTreeSet<String> = others.map(|w| w.bundle_id.clone()).collect();
        self.set_hidden(&others.into_iter().collect::<Vec<_>>(), true)
    }

    /// Hides apps or shows them again. Answers with those that did.
    pub(crate) fn set_hidden(&mut self, apps: &[String], hidden: bool) -> Vec<String> {
        let changed: Vec<String> = apps.iter().filter(|app| self.sight.set_hidden(app, hidden)).cloned().collect();
        if hidden {
            self.session.hidden.extend(changed.iter().cloned());
        } else {
            self.session.hidden.retain(|app| !changed.contains(app));
        }
        changed
    }
}

fn has_app(l: &Layout, bundle_id: &str) -> bool {
    l.pins.iter().any(|pin| pin.bundle_id == bundle_id)
}
