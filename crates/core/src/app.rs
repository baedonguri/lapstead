//! The app as the screen and the system use it: its parts, the layouts and undo.
//! Pinning is in `pinning.rs`, restoring in `restoring.rs`, what happens unasked in `arrival.rs` and after.

use crate::drafts::DEFAULT;
use crate::history::{History, Spot, Step};
use crate::library::Library;
use crate::monitors::{land, successor, Origins};
use crate::session::Session;
use crate::sight::Sight;
use crate::view::AppState;
use crate::{
    preferred, Desktop, Error, Layout, LayoutId, LayoutStore, Look, PinId, Rect, SettingsStore, Version, WindowId,
};
use serde::Serialize;
use std::collections::BTreeMap;

/// The single owner of the data. Every change goes through here.
///
/// It has four parts with one job each: the [`Sight`] of the desktop, the [`Library`] of saved layouts and settings,
/// the [`History`] of what can be taken back, and the [`Session`] of what was noticed while running.
pub struct App<D, S> {
    pub(crate) sight: Sight<D>,
    pub(crate) library: Library<S>,
    /// See [`App::update_drafts`].
    pub(crate) drafts: Vec<Layout>,
    /// The name of the saved layout whose positions one of the drafts has, by itself or because the person had it fitted.
    pub(crate) borrowed_from: Option<String>,
    pub(crate) history: History,
    pub(crate) session: Session,
    pub(crate) last: AppState,
}

impl<D: Desktop, S: LayoutStore + SettingsStore> App<D, S> {
    pub fn new(desktop: D, store: S) -> Self {
        let mut app = Self {
            sight: Sight::new(desktop),
            library: Library::open(store),
            drafts: vec![],
            borrowed_from: None,
            history: History::default(),
            session: Session::default(),
            last: AppState::default(),
        };
        app.listen_for_saved();
        app.sight.watch_drags(app.library.settings().watches_drags());
        app.sight.read_sound();
        app.forget_unmuted();
        app
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Looks at the desktop again.
    pub fn refresh(&mut self) {
        self.sight.look();
        self.follow();
    }

    /// Looks at the displays only.
    pub(crate) fn read_monitors(&mut self) {
        self.sight.read_monitors();
        self.update_drafts();
    }

    /// Reads the layouts once more if they could not be read.
    fn read_again(&mut self) {
        if self.library.retry() {
            // The steps know only that there was nothing to read, and taking one back would empty the file.
            self.history.forget();
        }
    }

    /// Brings everything that depends on a look at the desktop up to date.
    pub(crate) fn follow(&mut self) {
        self.read_again();
        self.update_drafts();
        self.sight.learn(self.library.layouts().iter().chain(&self.drafts), self.library.marks());
        self.library.remember(&self.sight.marks());
        self.remember_desk();
    }

    /// From now on these pins stand for these windows, whatever their titles become.
    pub(crate) fn know(&mut self, pins: Vec<(PinId, WindowId)>) {
        for (pin, window) in pins {
            self.sight.know(pin, window);
        }
        self.library.remember(&self.sight.marks());
    }

    /// Displays moved a moment ago, so look again soon and call [`App::let_go`] when apps had their time.
    pub fn is_holding(&self) -> bool {
        self.sight.is_holding()
    }

    pub fn let_go(&mut self) {
        self.sight.let_go();
    }

    /// Adds a layout without monitors, see [`App::set_monitors`].
    pub fn create_layout(&mut self, look: Look) -> Result<LayoutId, Error> {
        let name = self.free_name(&look.name, None)?;
        let id = LayoutId::random();
        let mut layouts = self.library.layouts().to_vec();
        layouts.push(Layout {
            id: id.clone(),
            name,
            icon: look.icon,
            open_apps: look.open_apps,
            sound: None,
            muted: false,
            wallpapers: BTreeMap::new(),
            preferred: false,
            monitors: vec![],
            pins: vec![],
        });
        self.commit(layouts, vec![])?;
        Ok(id)
    }

    pub fn edit_layout(&mut self, layout: &LayoutId, look: Look) -> Result<(), Error> {
        let name = self.free_name(&look.name, Some(layout))?;
        self.edit(layout, vec![], |l| (l.name, l.icon, l.open_apps) = (name, look.icon, look.open_apps))
    }

    /// Gives a layout the monitors connected now, or those saved in the layout `from`. Pinned windows
    /// stay on monitors it keeps; the others move along, see [`successor`]. Answers with how many did.
    /// Only saved positions change, no window moves.
    pub fn set_monitors(&mut self, layout: &LayoutId, from: Option<&LayoutId>) -> Result<u32, Error> {
        self.read_monitors();
        let monitors = match from {
            Some(other) => self.layout(other)?.monitors.clone(),
            None => self.sight.monitors().to_vec(),
        };
        if monitors.is_empty() {
            return Err(Error::NoDisplay);
        }
        let mut moved = 0;
        self.edit(layout, vec![], |l| {
            for pin in &mut l.pins {
                let to = successor(&pin.monitor, &l.monitors, &monitors);
                if pin.monitor != to {
                    pin.monitor = to;
                    moved += 1;
                }
            }
            for (key, file) in std::mem::take(&mut l.wallpapers) {
                let to = successor(&key, &l.monitors, &monitors);
                // A monitor that was there before keeps its own, also when it has none.
                if to == key || !l.monitors.iter().any(|m| m.key == to) {
                    l.wallpapers.entry(to).or_insert(file);
                }
            }
            l.monitors = monitors;
        })?;
        Ok(moved)
    }

    /// Moves a layout to the position `to` in the list, which leaves out the default one.
    pub fn move_layout(&mut self, layout: &LayoutId, to: usize) -> Result<(), Error> {
        let mut layouts = self.library.layouts().to_vec();
        let from = layouts.iter().position(|l| l.id == *layout).ok_or(Error::WorkspaceGone)?;
        let moving = layouts.remove(from);
        let listed = layouts.iter().enumerate().filter(|(_, l)| !l.is_default());
        let to = listed.map(|(i, _)| i).nth(to).unwrap_or(layouts.len());
        layouts.insert(to, moving);
        self.commit(layouts, vec![])
    }

    pub fn rename_layout(&mut self, layout: &LayoutId, name: &str) -> Result<(), Error> {
        let name = self.free_name(name, Some(layout))?;
        self.edit(layout, vec![], |l| l.name = name)
    }

    /// The trimmed name, if no layout other than `except` has it. The default layout has none.
    fn free_name(&self, name: &str, except: Option<&LayoutId>) -> Result<String, Error> {
        if except.is_some_and(|id| id.as_str() == DEFAULT) {
            return Ok(String::new());
        }
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::NameEmpty);
        }
        let same = |l: &&Layout| Some(&l.id) != except && l.name.to_lowercase() == name.to_lowercase();
        if self.library.layouts().iter().any(|l| same(&l)) {
            return Err(Error::NameTaken(name.into()));
        }
        Ok(name.into())
    }

    pub fn delete_layout(&mut self, layout: &LayoutId) -> Result<(), Error> {
        let saved = self.library.layouts();
        let layouts: Vec<Layout> = saved.iter().filter(|l| l.id != *layout).cloned().collect();
        if layouts.len() == saved.len() {
            return Err(Error::WorkspaceGone);
        }
        self.commit(layouts, vec![])
    }

    /// Id, name, and whether its displays are connected, for each layout to choose from: one with borrowed
    /// positions first, then the saved ones.
    pub fn layout_names(&self) -> Vec<(LayoutId, String, bool)> {
        let entry = |l: &Layout| (l.id.clone(), l.name.clone(), self.sight.is_connected(l));
        let borrowed = self.drafts.iter().filter(|l| !l.pins.is_empty());
        borrowed.chain(self.library.layouts()).map(entry).collect()
    }

    /// A layout, saved or not.
    pub(crate) fn layout(&self, id: &LayoutId) -> Result<&Layout, Error> {
        self.library.layouts().iter().chain(&self.drafts).find(|l| l.id == *id).ok_or(Error::WorkspaceGone)
    }

    /// A layout whose windows can be looked at and moved right now.
    pub(crate) fn connected(&self, id: &LayoutId) -> Result<&Layout, Error> {
        let l = self.layout(id)?;
        if !self.sight.has_access() {
            return Err(Error::NoAccess);
        }
        if !self.sight.is_connected(l) {
            return Err(Error::NotConnected(l.name.clone()));
        }
        Ok(l)
    }

    /// Changes one layout and saves, as one undo step together with the windows that moved along the way.
    /// The first change to a layout that was not saved yet saves it.
    pub(crate) fn edit(
        &mut self,
        layout: &LayoutId,
        moved: Vec<(WindowId, Rect)>,
        change: impl FnOnce(&mut Layout),
    ) -> Result<(), Error> {
        let mut layouts = self.library.layouts().to_vec();
        let at = layouts.iter().position(|l| l.id == *layout);
        if at.is_none() {
            // On top, where the list already showed it.
            layouts.insert(0, self.layout(layout)?.clone());
        }
        change(&mut layouts[at.unwrap_or(0)]);
        self.commit(layouts, moved)
    }

    /// Saves the layouts as one undo step, together with the windows that moved along the way.
    pub(crate) fn commit(&mut self, mut layouts: Vec<Layout>, windows: Vec<(WindowId, Rect)>) -> Result<(), Error> {
        let before = self.library.layouts().to_vec();
        let known: Vec<Layout> = before.iter().chain(&self.drafts).cloned().collect();
        preferred::welcome(&known, &mut layouts);
        self.save(layouts)?;
        self.history.push(before, windows, None);
        Ok(())
    }

    fn save(&mut self, layouts: Vec<Layout>) -> Result<(), Error> {
        self.library.save(layouts)?;
        self.update_drafts();
        Ok(())
    }

    /// Remembers the newest version there is. Answers whether it is an update nobody was told about yet.
    pub fn found_version(&mut self, newest: Version) -> bool {
        self.session.newest = Some(newest);
        let is_news = newest.is_newer() && !self.session.told.contains(&newest);
        if is_news {
            self.session.told.push(newest);
        }
        is_news
    }

    /// The version to install. The last answer counts, so a release that was taken back is not offered any more.
    pub fn update(&self) -> Option<Version> {
        self.session.newest.filter(|version| version.is_newer())
    }

    /// Names the change [`App::undo`] would take back now.
    pub fn last_change(&self) -> Option<u64> {
        self.history.last_id()
    }

    /// Takes back one certain change, as long as nothing else changed since.
    pub fn undo_change(&mut self, id: u64) -> Result<(), Error> {
        if self.last_change() == Some(id) {
            self.undo()?;
        }
        Ok(())
    }

    /// Takes back the last change. Saved layouts always come back; windows only as far as possible,
    /// since one may be closed by now.
    pub fn undo(&mut self) -> Result<Option<Touched>, Error> {
        self.read_again();
        let Some(step) = self.history.pop() else { return Ok(None) };
        let before = self.library.layouts().to_vec();
        match self.go_back(&step) {
            Ok(way_back) => {
                self.history.keep_undone(way_back);
                Ok(touched(&before, self.library.layouts()))
            }
            Err(Failed::Saving(e)) => {
                self.history.put_back(step);
                Err(e)
            }
            Err(Failed::Moving(e)) => Err(e),
        }
    }

    /// Does the change again that was taken back last, as far as possible, like [`App::undo`].
    pub fn redo(&mut self) -> Result<Option<Touched>, Error> {
        self.read_again();
        let Some(step) = self.history.pop_undone() else { return Ok(None) };
        let before = self.library.layouts().to_vec();
        match self.go_back(&step) {
            Ok(way_back) => {
                self.history.push_redone(way_back);
                Ok(touched(&before, self.library.layouts()))
            }
            Err(Failed::Saving(e)) => {
                self.history.keep_undone(step);
                Err(e)
            }
            Err(Failed::Moving(e)) => Err(e),
        }
    }

    /// Brings everything a step touched to what the step says. Answers with a step that leads here again.
    fn go_back(&mut self, step: &Step) -> Result<Step, Failed> {
        let layouts = self.library.layouts().to_vec();
        let edited = step.layouts != layouts;
        if edited {
            self.save(step.layouts.clone()).map_err(Failed::Saving)?;
        }
        self.leave(step);
        if step.displays.is_some() {
            self.refresh(); // Windows go with their display, so it matters where they are.
        } else {
            self.read_monitors();
        }
        let now = |(id, _): &(WindowId, Rect)| Some((*id, self.sight.window(*id)?.frame));
        let windows = step.windows.iter().filter_map(now).collect();
        let mut displays = None;
        let mut result = Ok(());
        let mut moved = false;
        let all_there = |origins: &&Origins| self.sight.monitors().iter().all(|m| origins.contains_key(&m.key));
        if let Some(origins) = step.displays.as_ref().filter(all_there) {
            match self.arrange_desktop(origins) {
                Ok(back) => (moved, displays) = (true, back),
                Err(e) => result = Err(e),
            }
        }
        for (id, frame) in &step.windows {
            // The display it was on may be gone.
            let to = if self.sight.is_on_screen(frame) {
                Ok(*frame)
            } else {
                land(*frame, self.sight.monitors()).map(|(_, to)| to)
            };
            match to.and_then(|to| self.sight.put(*id, to)) {
                Ok(_) => moved = true,
                Err(e) => result = Err(e),
            }
        }
        let replaced = self.put_surroundings_back(&step.replaced);
        if !edited && !moved && replaced.is_empty() {
            result.map_err(Failed::Moving)?;
        }
        let active = step.active.clone().map(|(before, after)| (after, before));
        Ok(Step { id: step.id, layouts, windows, displays, replaced, active })
    }

    /// What goes on since a step ends with it, or follows what is now in front of it.
    fn leave(&mut self, step: &Step) {
        if self.session.fitted.as_ref().is_some_and(|fitted| fitted.change == Some(step.id)) {
            self.session.fitted = None;
        }
        if self.session.unfolded.as_ref().is_some_and(|unfolded| unfolded.change == Some(step.id)) {
            self.session.unfolded = None;
        }
        // Later features follow the layout in use, so it goes back along with its windows.
        if let Some((before, after)) = &step.active {
            if self.session.active == *after {
                self.session.active = before.clone();
            }
        }
        let before = self.last_change();
        match &mut self.session.late {
            // Its windows would undo a part of this.
            Some(late) if late.undo == Spot::In(step.id) => self.session.late = None,
            Some(late) if late.undo == Spot::After(Some(step.id)) => late.undo = Spot::After(before),
            _ => {}
        }
    }
}

/// Why a step could not be taken back.
enum Failed {
    /// Nothing happened, so it can be tried again.
    Saving(Error),
    /// Nothing of it can be reached any more.
    Moving(Error),
}

/// The layout that an undo or a redo changed, which may not be the one on screen.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Touched {
    pub layout: LayoutId,
    /// It may be gone since then, so its name comes along.
    pub name: String,
}

/// The one layout that differs. `None` if there are several, or none because only windows moved.
fn touched(before: &[Layout], after: &[Layout]) -> Option<Touched> {
    // Which one is preferred may change with any other layout for the same displays.
    let same = |a: &Layout, b: &Layout| *a == Layout { preferred: a.preferred, ..b.clone() };
    let is_in = |l: &Layout, all: &[Layout]| all.iter().any(|other| same(l, other));
    let changed = after.iter().filter(|l| !is_in(l, before));
    let gone = before.iter().filter(|l| !after.iter().any(|other| other.id == l.id));
    let mut all = changed.chain(gone);
    let only = all.next().filter(|_| all.next().is_none())?;
    Some(Touched { layout: only.id.clone(), name: only.name.clone() })
}
