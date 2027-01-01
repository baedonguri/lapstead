//! Changing to another layout for the same displays with a shortcut: while its keys are held, pictures of the layouts
//! show, each press picks the next one, and letting go restores it. Apps it has no window of are hidden then.

use crate::restoring::Way;
use crate::{Action, App, Arrival, Desktop, Error, Layout, LayoutId, LayoutStore, Shortcut, WindowId};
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
    /// Esc ends it without a change, see [`Shortcut::leaves_esc`].
    pub can_cancel: bool,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Call this for each press. The first one shows the layouts and picks the one after that in use, and each further
    /// one picks the next. Answers with how many there are. Without access there is none, and the screen says why.
    pub fn pick_next(&mut self) -> usize {
        if self.session.switching.is_none() {
            self.read_monitors(); // The pictures show saved places, so a look at the windows can wait.
            let choices = self.ready_layouts().filter(|_| self.sight.has_access()).map(|l| l.id.clone()).collect();
            let in_use = self.layout_in_use().map(|l| l.id.clone());
            let can_cancel = self.settings().shortcuts.get(&Action::Switch).is_none_or(Shortcut::leaves_esc);
            self.session.switching = Some(Switching { choices, picked: in_use.clone(), in_use, can_cancel });
        }
        let switching = self.session.switching.as_mut().expect("it is there, from above or from before");
        let choices = &switching.choices;
        let next = choices.iter().position(|id| Some(id) == switching.picked.as_ref()).map_or(0, |i| i + 1);
        switching.picked = choices.get(next).or(choices.first()).cloned();
        choices.len()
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
        let is_ours = |app: &String| self.session.hidden.contains_key(app);
        let comes_back = |app: &String| match way {
            Way::Switched => has_app(l, app) || is_ours(app) && self.was_set_aside(l, app),
            _ => has_app(l, app) && is_ours(app),
        };
        let hidden = self.sight.hidden().iter().filter(|app| comes_back(app));
        let hidden: Vec<String> = hidden.cloned().collect();
        self.set_hidden(&hidden, false)
    }

    /// Puts the windows of a layout in front, the one the person worked in last if it is one of them.
    pub(crate) fn bring_layout_forward(&mut self, l: &Layout) {
        let front = self.sight.take_front();
        let pinned = self.sight.pinned(l).into_iter().flatten();
        let mut windows: Vec<WindowId> = pinned.map(|i| self.sight.windows()[i].id).collect();
        let is_ordinary = |id: &WindowId| self.sight.window(*id).is_some_and(|w| !w.full_screen);
        windows.sort_by_key(|id| (Some(*id) == front, is_ordinary(id)));
        if !windows.is_empty() {
            self.sight.bring_forward(&windows);
        }
    }

    /// Whether an app was hidden when the person left this layout.
    fn was_set_aside(&self, l: &Layout, bundle_id: &str) -> bool {
        self.session.set_aside.get(&l.id).is_some_and(|apps| apps.iter().any(|app| app == bundle_id))
    }

    /// Hides the apps in view that have no window in this layout, unless they were there when the person left it, and
    /// answers with them. `from` is the layout they come from. Without any saved window the layout is not about windows,
    /// so every app stays. Coming from nowhere, an app without a saved window anywhere stays too, because no layout would
    /// bring it back.
    pub(crate) fn hide_other_apps(&mut self, l: &Layout, from: Option<LayoutId>) -> Vec<String> {
        if l.pins.is_empty() || !self.settings().hide {
            return vec![];
        }
        // Hiding an app would end what it shows in full screen, such as a film.
        let is_filling = |app: &str| self.sight.windows().iter().any(|w| w.full_screen && w.bundle_id == app);
        let others = self.sight.windows().iter().filter(|w| !has_app(l, &w.bundle_id) && !self.is_in_hand(w.id));
        let others = others.filter(|w| !self.was_set_aside(l, &w.bundle_id) && !is_filling(&w.bundle_id));
        let comes_back = |app: &str| from.is_some() || self.library.layouts().iter().any(|l| has_app(l, app));
        let others = others.filter(|w| comes_back(&w.bundle_id));
        let others: BTreeSet<String> = others.map(|w| w.bundle_id.clone()).collect();
        let hidden = self.set_hidden(&others.into_iter().collect::<Vec<_>>(), true);
        if let Some(from) = from {
            self.session.set_aside.insert(from, hidden.clone());
        }
        hidden
    }

    /// Forgets the apps that someone else has shown again. Whoever hides one of them later may not want to see it.
    pub(crate) fn forget_shown_apps(&mut self) {
        let now = self.sight.hidden();
        self.session.hidden.retain(|app, was_seen| {
            let is_hidden = now.contains(app);
            let stays = is_hidden || !*was_seen;
            *was_seen |= is_hidden;
            stays
        });
    }

    /// Hides apps or shows them again. Answers with those that did.
    pub(crate) fn set_hidden(&mut self, apps: &[String], hidden: bool) -> Vec<String> {
        let changed: Vec<String> = apps.iter().filter(|app| self.sight.set_hidden(app, hidden)).cloned().collect();
        if hidden {
            self.session.hidden.extend(changed.iter().map(|app| (app.clone(), false)));
        } else {
            self.session.hidden.retain(|app, _| !changed.contains(app));
        }
        changed
    }
}

fn has_app(l: &Layout, bundle_id: &str) -> bool {
    l.pins.iter().any(|pin| pin.bundle_id == bundle_id)
}
