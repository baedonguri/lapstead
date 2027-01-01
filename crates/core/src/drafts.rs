//! Layouts that are there without being saved: the default one, for the laptop on its own, and one for
//! the connected displays while no other is for them. The first change to one of them saves it.
//!
//! When a saved layout has displays of the same models, the one for the connected displays borrows its positions:
//! another desk at the office, or the same desk with the lid closed, needs no setting up. For other displays the
//! person can have a saved layout fitted, see `fitting.rs`.

use crate::fitting::pins_on;
use crate::monitors::{has_builtin, same_setup, stand_ins, BUILTIN};
use crate::preferred::automatic;
use crate::{App, Desktop, Layout, LayoutId, LayoutStore, Monitor, Pin, Rect};
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// The id of the default layout. Its name stays empty, because the interface has a word for it.
pub(crate) const DEFAULT: &str = "laptop";

impl Layout {
    pub fn is_default(&self) -> bool {
        self.id.as_str() == DEFAULT
    }

    pub(crate) fn draft(id: LayoutId, name: String, monitors: Vec<Monitor>) -> Self {
        Self {
            id,
            name,
            icon: None,
            open_apps: false,
            sound: None,
            muted: false,
            wallpapers: BTreeMap::new(),
            preferred: false,
            monitors,
            pins: vec![],
        }
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Call this when the monitors or the saved layouts changed.
    pub(crate) fn update_drafts(&mut self) {
        let before = std::mem::take(&mut self.drafts);
        self.borrowed_from = None;
        if !self.library.layouts().iter().any(Layout::is_default) {
            // With the lid closed, others still know what the display of the laptop is like.
            let known = self.library.layouts().iter().chain(&before).flat_map(|l| &l.monitors);
            if let Some(m) = self.sight.monitors().iter().chain(known).find(|m| m.key == BUILTIN) {
                self.drafts.push(Layout::draft(DEFAULT.into(), String::new(), vec![alone(m)]));
            }
        }
        if self.library.layouts().iter().any(|l| self.sight.is_connected(l)) {
            return;
        }
        let Some(display) = self.largest_external() else { return };
        // It keeps its id for as long as the displays stay, so it can stay open on the screen.
        let same = before.into_iter().find(|l| !l.is_default() && same_setup(&l.monitors, self.sight.monitors()));
        let id = same.map_or_else(LayoutId::random, |l| l.id);
        let monitors = self.sight.monitors().to_vec();
        let Some((lender, pins, wallpapers)) = self.lender() else {
            let mut draft = Layout::draft(id, self.numbered(display.name.trim()), monitors);
            if let Some((from, pins)) = self.fitted() {
                (draft.pins, self.borrowed_from) = (pins, Some(from));
            }
            self.drafts.push(draft);
            return;
        };
        let from = lender.name.clone();
        let draft =
            Layout { id, name: self.numbered(&from), monitors, pins, wallpapers, preferred: false, ..lender.clone() };
        self.drafts.push(draft);
        self.borrowed_from = Some(from);
    }

    /// The saved layout whose positions fit the connected displays, and its pins and wallpapers on these: the one
    /// with the most of the very same external displays, then one with the lid in the same position, then the first in the list.
    /// A pin whose display has no stand-in is left out.
    /// `None` as well when several layouts are for the displays of that one and none is preferred: only the person
    /// knows which.
    fn lender(&self) -> Option<(&Layout, Vec<Pin>, BTreeMap<String, String>)> {
        let monitors = self.sight.monitors();
        let (closest, pairs) = self
            .pinned_layouts()
            .filter_map(|l| Some((l, stand_ins(&l.monitors, monitors)?)))
            .min_by_key(|(l, pairs)| {
                let very_same = pairs.iter().filter(|(old, new)| old == new && *old != BUILTIN).count();
                Reverse((very_same, has_builtin(&l.monitors) == has_builtin(monitors)))
            })?;
        let same = self.pinned_layouts().filter(|l| same_setup(&l.monitors, &closest.monitors));
        let lender = automatic(&same.collect::<Vec<_>>())?;
        let pins = pins_on(lender, &pairs);
        let hung = |(key, file): (&String, &String)| Some((pairs.get(key)?.clone(), file.clone()));
        let wallpapers = lender.wallpapers.iter().filter_map(hung).collect();
        (!pins.is_empty()).then_some((lender, pins, wallpapers))
    }

    /// The saved layouts that have a position for any window.
    fn pinned_layouts(&self) -> impl Iterator<Item = &Layout> {
        self.library.layouts().iter().filter(|l| !l.pins.is_empty())
    }

    /// Every layout that could be restored now, saved or with borrowed positions.
    pub(crate) fn ready_layouts(&self) -> impl Iterator<Item = &Layout> {
        let saved = self.library.layouts().iter().filter(|l| l.has_content());
        saved.chain(self.drafts.iter().filter(|l| !l.pins.is_empty())).filter(|l| self.sight.is_connected(l))
    }

    /// The layout for the connected displays, as long as it is not saved. `None` for the laptop on its own.
    pub(crate) fn unsaved(&self) -> Option<&Layout> {
        self.drafts.iter().find(|l| !l.is_default())
    }

    fn largest_external(&self) -> Option<&Monitor> {
        let area = |m: &Monitor| m.frame.w * m.frame.h;
        let external = self.sight.monitors().iter().filter(|m| m.key != BUILTIN);
        external.max_by(|a, b| area(a).total_cmp(&area(b)))
    }

    /// The name, with a number if a saved layout has it. After "Office 2" comes "Office 3".
    pub(crate) fn numbered(&self, name: &str) -> String {
        let is_taken = |name: &str| self.library.layouts().iter().any(|l| l.name.to_lowercase() == name.to_lowercase());
        let base = name.rsplit_once(' ').filter(|(base, n)| n.parse::<u32>().is_ok() && is_taken(base));
        let base = base.map_or(name, |(base, _)| base);
        std::iter::once(name.to_string())
            .chain((2..).map(|n| format!("{base} {n}")))
            .find(|name| !name.trim().is_empty() && !is_taken(name))
            .expect("one of the numbers is free")
    }
}

/// The monitor as it is without others: macOS puts the only one at 0, 0.
fn alone(m: &Monitor) -> Monitor {
    let moved = |r: Rect| Rect { x: r.x - m.frame.x, y: r.y - m.frame.y, ..r };
    Monitor { frame: moved(m.frame), visible: moved(m.visible), ..m.clone() }
}
