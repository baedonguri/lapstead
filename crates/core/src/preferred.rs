//! Several layouts for the same displays: which one is restored without asking.

use crate::monitors::same_setup;
use crate::{App, Desktop, Error, Layout, LayoutId, LayoutStore};
use serde::Serialize;

/// Other layouts with something to restore are for the same displays.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Shared {
    /// The one that is restored without asking. `None` when the person is asked each time.
    pub preferred: Option<LayoutId>,
}

/// Of layouts for the same displays, the one to restore without asking: the only one, or the one that is preferred.
pub(crate) fn automatic<'a>(layouts: &[&'a Layout]) -> Option<&'a Layout> {
    match layouts {
        [only] => Some(only),
        several => {
            let mut preferred = several.iter().filter(|l| l.preferred);
            preferred.next().filter(|_| preferred.next().is_none()).copied()
        }
    }
}

/// A layout that is new to its displays never takes them from the one that was restored there so far, and never makes
/// the app ask about it either. Somebody may only want to look at it.
pub(crate) fn welcome(before: &[Layout], layouts: &mut [Layout]) {
    let is_new = |l: &Layout| !before.iter().any(|b| b.id == l.id && same_setup(&b.monitors, &l.monitors));
    let new: Vec<usize> = (0..layouts.len()).filter(|i| is_new(&layouts[*i])).collect();
    for i in &new {
        layouts[*i].preferred = false;
        let monitors = layouts[*i].monitors.clone();
        let there = before.iter().filter(|b| b.has_content() && same_setup(&b.monitors, &monitors));
        let Some(first) = automatic(&there.collect::<Vec<_>>()).map(|l| l.id.clone()) else { continue };
        if let Some(l) = layouts.iter_mut().find(|l| l.id == first && same_setup(&l.monitors, &monitors)) {
            l.preferred = true;
        }
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Has a layout restored without asking, in place of the others for its displays. Without any the person is asked.
    pub fn set_preferred(&mut self, layout: &LayoutId, preferred: bool) -> Result<(), Error> {
        let mut layouts = self.library.layouts().to_vec();
        let l = layouts.iter().find(|l| l.id == *layout).ok_or(Error::WorkspaceGone)?;
        let monitors = l.monitors.clone();
        for l in layouts.iter_mut().filter(|l| same_setup(&l.monitors, &monitors)) {
            l.preferred = preferred && l.id == *layout;
        }
        self.commit(layouts, vec![])
    }

    /// `None` while no other layout is for the same displays.
    pub(crate) fn shared(&self, l: &Layout) -> Option<Shared> {
        let saved = self.library.layouts().iter().filter(|other| other.has_content());
        let same: Vec<&Layout> = saved.filter(|other| same_setup(&other.monitors, &l.monitors)).collect();
        let is_shared = same.len() > 1 && same.iter().any(|other| other.id == l.id);
        is_shared.then(|| Shared { preferred: automatic(&same).map(|l| l.id.clone()) })
    }
}
