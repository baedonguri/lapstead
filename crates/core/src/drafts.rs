//! Layouts that are there without being saved: the default one, for the laptop on its own, and one for
//! the connected displays while no other is for them. The first change to one of them saves it.

use crate::monitors::{same_setup, BUILTIN};
use crate::{App, Desktop, Layout, LayoutId, LayoutStore, Monitor, Rect};

/// The id of the default layout. Its name stays empty, because the interface has a word for it.
pub(crate) const DEFAULT: &str = "laptop";

impl Layout {
    pub fn is_default(&self) -> bool {
        self.id.as_str() == DEFAULT
    }

    fn draft(id: LayoutId, name: String, monitors: Vec<Monitor>) -> Self {
        Self { id, name, icon: None, open_apps: false, monitors, pins: vec![] }
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Call this when the monitors or the saved layouts changed.
    pub(crate) fn update_drafts(&mut self) {
        let before = std::mem::take(&mut self.drafts);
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
        if let Some(name) = self.desktop_name() {
            // It keeps its id for as long as the displays stay, so it can stay open on the screen.
            let same = before.into_iter().find(|l| !l.is_default() && same_setup(&l.monitors, self.sight.monitors()));
            let id = same.map_or_else(LayoutId::random, |l| l.id);
            self.drafts.push(Layout::draft(id, name, self.sight.monitors().to_vec()));
        }
    }

    /// The layout for the connected displays, as long as it is not saved. `None` for the laptop on its own.
    pub(crate) fn unsaved(&self) -> Option<&Layout> {
        self.drafts.iter().find(|l| !l.is_default())
    }

    /// The name of the largest external display, with a number if that is taken.
    fn desktop_name(&self) -> Option<String> {
        let external = self.sight.monitors().iter().filter(|m| m.key != BUILTIN);
        let largest = external.max_by(|a, b| (a.frame.w * a.frame.h).total_cmp(&(b.frame.w * b.frame.h)))?;
        let base = largest.name.trim();
        let is_taken = |name: &str| self.library.layouts().iter().any(|l| l.name.to_lowercase() == name.to_lowercase());
        std::iter::once(base.to_string())
            .chain((2..).map(|n| format!("{base} {n}")))
            .find(|name| !name.is_empty() && !is_taken(name))
    }
}

/// The monitor as it is without others: macOS puts the only one at 0, 0.
fn alone(m: &Monitor) -> Monitor {
    let moved = |r: Rect| Rect { x: r.x - m.frame.x, y: r.y - m.frame.y, ..r };
    Monitor { frame: moved(m.frame), visible: moved(m.visible), ..m.clone() }
}
