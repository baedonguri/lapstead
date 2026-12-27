//! The state of the app and every change to it: layouts, pins, restoring and undo.

use crate::drafts::DEFAULT;
use crate::matching::{match_windows, Match};
use crate::monitors::{
    identify, is_joined, misplaced, owner, rearrange, renumber, same_setup, Display, Monitor, Origins,
};
use crate::view::*;
use crate::{Desktop, Layout, LayoutStore, Look, Pin, Rect, Scan, Window};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

/// A window within this many points of its saved position counts as "in place".
pub(crate) const TOLERANCE: f64 = 3.;
const NO_ACCESS: &str = "Lapstead needs Accessibility access first.";
const NO_LAYOUT: &str = "That workspace no longer exists.";
const UNDO_LIMIT: usize = 40;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Restored {
    pub moved: u32,
    pub not_visible: u32,
    pub not_running: u32,
    /// Apps that were started because the layout asks for it.
    pub opened: u32,
    pub failed: u32,
    pub displays_moved: bool,
    pub displays_failed: bool,
    /// Left alone because it was not certain which window it is. Only when restoring unasked.
    pub unsure: u32,
    /// The monitors changed halfway, so the rest was left alone.
    pub interrupted: bool,
}

struct UndoStep {
    id: u64,
    layouts: Vec<Layout>,
    /// The real windows that were moved, and where they were.
    windows: Vec<(u32, Rect)>,
    /// The real displays that were moved, and where they were.
    displays: Option<Origins>,
}

/// The single owner of the data. Every change goes through here.
pub struct App<D, S> {
    pub(crate) desktop: D,
    store: S,
    /// The saved ones.
    pub(crate) layouts: Vec<Layout>,
    /// See [`App::update_drafts`].
    pub(crate) drafts: Vec<Layout>,
    store_error: Option<String>,
    displays: Vec<Display>,
    pub(crate) monitors: Vec<Monitor>,
    pub(crate) scan: Scan,
    pub(crate) has_access: bool,
    /// Which real window a pinned one stands for, learned while running.
    pub(crate) known: HashMap<String, u32>,
    /// Where windows belong after their display moved, see [`App::hold_windows`].
    held: HashMap<u32, Rect>,
    undo: Vec<UndoStep>,
    undo_count: u64,
    /// The displays that were last settled, see [`App::displays_settled`]. `None` until the first time.
    pub(crate) settled: Option<Vec<Monitor>>,
    /// The layout restored last on these displays.
    pub(crate) active: Option<String>,
    /// Apps that just started, each with the windows already put in place.
    pub(crate) starting: HashMap<String, Vec<u32>>,
    /// Apps this app started itself.
    pub(crate) requested: HashSet<String>,
    /// Displays without a layout that the person was already asked about.
    pub(crate) asked: Vec<Vec<Monitor>>,
    /// Where the windows were at the last look, see [`App::windows_moved`].
    pub(crate) looked: Vec<(u32, Rect)>,
    last: AppState,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    pub fn new(desktop: D, store: S) -> Self {
        let mut app = Self {
            desktop,
            store,
            layouts: vec![],
            drafts: vec![],
            store_error: None,
            displays: vec![],
            monitors: vec![],
            scan: Scan::default(),
            has_access: false,
            known: HashMap::new(),
            held: HashMap::new(),
            undo: vec![],
            undo_count: 0,
            settled: None,
            active: None,
            starting: HashMap::new(),
            requested: HashSet::new(),
            asked: vec![],
            looked: vec![],
            last: AppState::default(),
        };
        app.load();
        app
    }

    fn load(&mut self) {
        match self.store.load() {
            Ok(layouts) => (self.layouts, self.store_error) = (layouts, None),
            Err(e) => self.store_error = Some(e),
        }
    }

    /// Looks at the desktop again.
    pub fn refresh(&mut self) {
        if self.store_error.is_some() {
            self.load();
        }
        self.has_access = self.desktop.has_access();
        self.read_monitors();
        self.scan = if self.has_access { self.desktop.scan() } else { Scan::default() };
        self.hold_windows();
        self.learn();
    }

    /// macOS takes windows along when their display moves, but not all of them, and some apps move or
    /// shrink theirs a moment later. Until [`App::let_go`], every look puts such windows back.
    fn hold_windows(&mut self) {
        for w in &mut self.scan.windows {
            let Some(to) = self.held.get(&w.id) else { continue };
            if !w.frame.near(to, TOLERANCE) {
                let _ = self.desktop.move_window(w.id, *to);
            }
            w.frame = *to;
        }
    }

    /// Displays moved a moment ago, so look again soon and call [`App::let_go`] when apps had their time.
    pub fn is_holding(&self) -> bool {
        !self.held.is_empty()
    }

    pub fn let_go(&mut self) {
        self.held.clear();
    }

    /// Moves a window. Being held or not, this is its place from now on.
    fn put(&mut self, id: u32, to: Rect) -> Result<Rect, String> {
        let got = self.desktop.move_window(id, to)?;
        self.held.entry(id).and_modify(|held| *held = got);
        Ok(got)
    }

    fn read_monitors(&mut self) {
        self.displays = self.desktop.displays();
        let before = std::mem::replace(&mut self.monitors, identify(&self.displays));
        if !same_setup(&before, &self.monitors) {
            self.let_go(); // One may be gone, and its windows with it.
        }
        self.update_drafts();
    }

    /// Remembers windows recognized by their exact title, so a later title change is harmless.
    fn learn(&mut self) {
        for layout in &self.layouts {
            if !same_setup(&layout.monitors, &self.monitors) {
                continue;
            }
            for (pin, m) in layout.pins.iter().zip(self.matches(layout)) {
                if let Match::On(i) = m {
                    let w = &self.scan.windows[i];
                    if !pin.title.is_empty() && w.title == pin.title {
                        self.known.insert(pin.id.clone(), w.id);
                    }
                }
            }
        }
    }

    /// Adds a layout without monitors, see [`App::set_monitors`].
    pub fn create_layout(&mut self, look: Look) -> Result<String, String> {
        let name = self.free_name(&look.name, None)?;
        let id = new_id();
        let mut layouts = self.layouts.clone();
        layouts.push(Layout {
            id: id.clone(),
            name,
            icon: look.icon,
            open_apps: look.open_apps,
            monitors: vec![],
            pins: vec![],
        });
        self.commit(layouts, vec![])?;
        Ok(id)
    }

    pub fn edit_layout(&mut self, layout: &str, look: Look) -> Result<(), String> {
        let name = self.free_name(&look.name, Some(layout))?;
        self.edit(layout, vec![], |l| (l.name, l.icon, l.open_apps) = (name, look.icon, look.open_apps))
    }

    /// Gives a layout the monitors connected now, or those saved in the layout `from`. Pinned windows
    /// stay on monitors it keeps; the others move along, see [`successor`]. Answers with how many did.
    /// Only saved positions change, no window moves.
    pub fn set_monitors(&mut self, layout: &str, from: Option<&str>) -> Result<u32, String> {
        self.read_monitors();
        let monitors = match from {
            Some(other) => self.layout(other)?.monitors.clone(),
            None => self.monitors.clone(),
        };
        if monitors.is_empty() {
            return Err("No display found.".into());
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
            l.monitors = monitors;
        })?;
        Ok(moved)
    }

    /// Moves a layout to the position `to` in the list, which leaves out the default one.
    pub fn move_layout(&mut self, layout: &str, to: usize) -> Result<(), String> {
        let mut layouts = self.layouts.clone();
        let from = layouts.iter().position(|l| l.id == layout).ok_or(NO_LAYOUT)?;
        let moving = layouts.remove(from);
        let listed = layouts.iter().enumerate().filter(|(_, l)| !l.is_default());
        let to = listed.map(|(i, _)| i).nth(to).unwrap_or(layouts.len());
        layouts.insert(to, moving);
        self.commit(layouts, vec![])
    }

    pub fn rename_layout(&mut self, layout: &str, name: &str) -> Result<(), String> {
        let name = self.free_name(name, Some(layout))?;
        self.edit(layout, vec![], |l| l.name = name)
    }

    /// The trimmed name, if no layout other than `except` has it. The default layout has none.
    fn free_name(&self, name: &str, except: Option<&str>) -> Result<String, String> {
        if except == Some(DEFAULT) {
            return Ok(String::new());
        }
        let name = name.trim();
        if name.is_empty() {
            return Err("Enter a workspace name.".into());
        }
        if self.layouts.iter().any(|l| Some(l.id.as_str()) != except && l.name.to_lowercase() == name.to_lowercase()) {
            return Err(format!("A workspace named {name} already exists."));
        }
        Ok(name.into())
    }

    pub fn delete_layout(&mut self, layout: &str) -> Result<(), String> {
        let layouts: Vec<Layout> = self.layouts.iter().filter(|l| l.id != layout).cloned().collect();
        if layouts.len() == self.layouts.len() {
            return Err(NO_LAYOUT.into());
        }
        self.commit(layouts, vec![])
    }

    /// Pins windows where they are. Asking twice, as a fast double click does, pins once.
    /// While the layout is not connected they get the same place on its own monitors, see [`App::place`].
    pub fn pin(&mut self, layout: &str, windows: &[u32]) -> Result<(), String> {
        let l = self.layout(layout)?;
        if !self.has_access {
            return Err(NO_ACCESS.into());
        }
        let monitors = self.monitors_of(l);
        if monitors.is_empty() {
            return Err("Add displays to that workspace first.".into());
        }
        let loose = self.loose(l);
        let is_pinned = |id: u32| self.scan.windows.iter().enumerate().any(|(i, w)| w.id == id && !loose.contains(&i));
        let new: Vec<u32> = windows.iter().copied().filter(|id| !is_pinned(*id)).collect();
        if new.is_empty() && !windows.is_empty() {
            return Ok(());
        }
        let mut added: Vec<Pin> = vec![];
        let mut known: Vec<(String, u32)> = vec![];
        for id in new {
            if known.iter().any(|(_, seen)| *seen == id) {
                continue;
            }
            // Already gone or off screen: nothing to save for it.
            let Some(w) = self.scan.windows.iter().find(|w| w.id == id) else { continue };
            let Some((m, rect)) = self.place(w, monitors) else { continue };
            let pin = new_pin(w, m, rect);
            known.push((pin.id.clone(), id));
            added.push(pin);
        }
        if added.is_empty() {
            return Err("That window is no longer on screen.".into());
        }
        self.edit(layout, vec![], |l| l.pins.extend(added))?;
        self.known.extend(known);
        Ok(())
    }

    /// Where a window on screen goes on `monitors`, as a share of the usable area. A monitor that is
    /// not connected now stands in for another one: the first gets the windows of all others.
    fn place<'a>(&self, w: &Window, monitors: &'a [Monitor]) -> Option<(&'a Monitor, Rect)> {
        let on = owner(&w.frame, &self.monitors, &self.displays)?;
        let to = monitors.iter().find(|m| m.key == on.key).or(monitors.first())?;
        Some((to, w.frame.fit_into(&on.visible).ratio_of(&on.visible)))
    }

    /// Windows on screen that are not pinned in a layout, by their index in the scan.
    fn loose(&self, l: &Layout) -> Vec<usize> {
        let matches = self.matches(l);
        let connected = self.is_connected(l);
        // Without the monitors nothing is matched by position, so only a sure window counts as pinned.
        (0..self.scan.windows.len())
            .filter(|&i| {
                if connected {
                    !matches.iter().any(|m| m.window() == Some(i))
                } else {
                    !l.pins.iter().any(|p| self.is_sure(p, &self.scan.windows[i]))
                }
            })
            .collect()
    }

    /// Pins one window and moves it to `rect`, all in one undo step. A window that is pinned already just moves.
    /// If it refuses to move it is not pinned either.
    pub fn pin_at(&mut self, layout: &str, window: u32, rect: Rect) -> Result<(), String> {
        let before = self.last_change();
        self.pin(layout, &[window])?;
        let is_new = self.last_change() != before;
        let pin = self.pin_of(self.layout(layout)?, window).ok_or("That window is no longer on screen.")?;
        let moved = self.set_pin_rects(layout, &[(pin, rect)]);
        if is_new {
            if moved.is_err() {
                let _ = self.undo();
            } else if let Some(step) = self.undo.pop() {
                let pinned = self.undo.last_mut().expect("pinning added a step");
                pinned.windows = step.windows;
            }
        }
        moved.map(|_| ())
    }

    /// The id of the pin that stands for a window on screen.
    fn pin_of(&self, l: &Layout, window: u32) -> Option<String> {
        let i = self.scan.windows.iter().position(|w| w.id == window)?;
        let connected = self.is_connected(l);
        let stands_for = |(pin, m): &(&Pin, Match)| {
            if connected {
                m.window() == Some(i)
            } else {
                self.is_sure(pin, &self.scan.windows[i])
            }
        };
        l.pins.iter().zip(self.matches(l)).find(stands_for).map(|(pin, _)| pin.id.clone())
    }

    /// Whether a pin stands for a window, without looking at positions.
    fn is_sure(&self, pin: &Pin, w: &Window) -> bool {
        match self.known.get(&pin.id) {
            Some(id) => *id == w.id,
            None => pin.bundle_id == w.bundle_id && pin.title == w.title,
        }
    }

    pub fn unpin(&mut self, layout: &str, pin: &str) -> Result<(), String> {
        self.edit(layout, vec![], |l| l.pins.retain(|p| p.id != pin))
    }

    /// Saves new positions as one undo step. Windows on screen move too, and what gets saved is where
    /// they really ended up, since apps may refuse a size. Answers with how many refused to move at all:
    /// those keep their saved position. Fails if none could be moved.
    pub fn set_pin_rects(&mut self, layout: &str, rects: &[(String, Rect)]) -> Result<u32, String> {
        self.read_monitors();
        let l = self.layout(layout)?.clone();
        let monitors = self.monitors_of(&l).to_vec();
        let mut plan = vec![];
        for (pin, rect) in rects {
            let index = l.pins.iter().position(|p| p.id == *pin).ok_or("That window's position is no longer saved.")?;
            plan.push((index, land(*rect, &monitors)?));
        }
        let matches = self.matches(&l);
        let (mut placed, mut before, mut known, mut refused) = (vec![], vec![], vec![], vec![]);
        for (index, (monitor, target)) in plan {
            let mut actual = target;
            if let Some(i) = matches[index].window() {
                let w = self.scan.windows[i].clone();
                match self.move_inside(w.id, target, &monitor.visible) {
                    Ok(frame) => actual = frame,
                    Err(e) => {
                        refused.push(e);
                        continue;
                    }
                }
                before.push((w.id, w.frame));
                known.push((l.pins[index].id.clone(), w.id));
            }
            placed.push((index, monitor.key, actual.ratio_of(&monitor.visible)));
        }
        if placed.is_empty() {
            return refused.pop().map_or(Ok(0), Err);
        }
        let saved = self.edit(layout, before.clone(), |l| {
            for (index, monitor, rect) in placed {
                l.pins[index].monitor = monitor;
                l.pins[index].rect = rect;
            }
        });
        if saved.is_err() {
            // Nothing was saved, so the windows must not stay moved either.
            for (id, frame) in before {
                let _ = self.put(id, frame);
            }
        } else {
            // Placing a window by hand also settles which one the pin stands for.
            self.known.extend(known);
        }
        saved.map(|()| refused.len() as u32)
    }

    /// Changes how the displays of a layout are arranged. While they are connected macOS changes along,
    /// and pinned windows are in their saved positions afterwards.
    pub fn arrange(&mut self, layout: &str, origins: &Origins) -> Result<(), String> {
        self.refresh();
        let l = self.layout(layout)?;
        let (monitors, keys) = renumber(rearrange(self.monitors_of(l), origins));
        if monitors.is_empty() || !is_joined(&monitors) {
            return Err("Displays must touch each other without overlapping.".into());
        }
        let before: Vec<(u32, Rect)> = self.scan.windows.iter().map(|w| (w.id, w.frame)).collect();
        let back = if self.is_connected(l) { self.arrange_desktop(origins)? } else { None };
        // macOS may have adjusted the positions a little.
        let monitors = if self.is_connected(self.layout(layout)?) { self.monitors.clone() } else { monitors };
        let saved = self.edit(layout, vec![], |l| {
            l.monitors = monitors;
            for pin in &mut l.pins {
                if let Some(key) = keys.get(&pin.monitor) {
                    pin.monitor = key.clone();
                }
            }
        });
        match (&saved, back) {
            (Err(_), Some(back)) => drop(self.arrange_desktop(&back)),
            (Ok(()), Some(back)) => {
                let pulled = self.hold_pins(layout);
                let step = self.undo.last_mut().expect("edit adds a step");
                step.windows = before.into_iter().filter(|(id, _)| pulled.contains(id)).collect();
                step.displays = Some(back);
            }
            _ => {}
        }
        saved
    }

    /// Brings windows that are not in their saved position there. Answers with which ones.
    /// A window that is only a guess stays where it is.
    fn hold_pins(&mut self, layout: &str) -> Vec<u32> {
        let Some(l) = self.layouts.iter().find(|l| l.id == layout).cloned() else { return vec![] };
        let mut pulled = vec![];
        for ((_, target), m) in self.targets(&l).into_iter().zip(self.matches(&l)) {
            let Match::On(i) = m else { continue };
            let w = &self.scan.windows[i];
            if !w.frame.near(&target, TOLERANCE) {
                pulled.push(w.id);
                self.held.insert(w.id, target);
            }
        }
        self.hold_windows();
        pulled
    }

    /// Moves the real displays, and every window along with its own. Answers with the way back, or `None`
    /// if there was nothing to do.
    fn arrange_desktop(&mut self, origins: &Origins) -> Result<Option<Origins>, String> {
        let before = self.monitors.clone();
        let after = rearrange(&before, origins);
        let moves: Vec<_> = before.iter().zip(&after).map(|(a, b)| (a.frame, (b.frame.x, b.frame.y))).collect();
        if before == after {
            return Ok(None);
        }
        let on = |w: &Window| Some((w.id, w.frame, owner(&w.frame, &before, &self.displays)?.clone()));
        let windows: Vec<(u32, Rect, Monitor)> = self.scan.windows.iter().filter_map(on).collect();
        self.desktop.move_displays(&moves)?;
        self.read_monitors();
        if self.monitors == before {
            return Err("macOS didn't accept that display arrangement.".into());
        }
        let (_, keys) = renumber(after);
        self.held.clear();
        for (id, frame, was) in windows {
            if let Some(m) = self.monitors.iter().find(|m| m.key == keys[&was.key]) {
                let (dx, dy) = (m.frame.x - was.frame.x, m.frame.y - was.frame.y);
                self.held.insert(id, Rect { x: frame.x + dx, y: frame.y + dy, ..frame });
            }
        }
        self.refresh();
        Ok(Some(before.iter().map(|m| (keys[&m.key].clone(), (m.frame.x, m.frame.y))).collect()))
    }

    /// Moves an open window that is not pinned. Nothing is saved. Only `scripts/measure.sh` needs this.
    pub fn move_open(&mut self, window: u32, rect: Rect) -> Result<(), String> {
        self.read_monitors();
        let before =
            self.scan.windows.iter().find(|w| w.id == window).ok_or("That window is no longer on screen.")?.frame;
        let (monitor, target) = land(rect, &self.monitors)?;
        self.move_inside(window, target, &monitor.visible)?;
        let layouts = self.layouts.clone();
        self.push_undo(layouts, vec![(window, before)], None);
        Ok(())
    }

    /// Arranges the displays as saved, then moves every pinned window it can find to its saved position.
    /// All of it is one undo step.
    pub fn restore(&mut self, layout: &str) -> Result<Restored, String> {
        self.restore_windows(layout, true)
    }

    /// Like [`App::restore`], for when nobody sees which windows are guesses: those stay where they are.
    pub fn restore_certain(&mut self, layout: &str) -> Result<Restored, String> {
        self.restore_windows(layout, false)
    }

    fn restore_windows(&mut self, layout: &str, guesses: bool) -> Result<Restored, String> {
        self.refresh();
        let l = self.connected(layout)?.clone();
        let mut out = Restored::default();
        let mut displays = None;
        if let Some(origins) = misplaced(&l.monitors, &self.monitors) {
            match self.arrange_desktop(&origins) {
                Ok(back) => (displays, out.displays_moved) = (back, true),
                Err(_) => out.displays_failed = true,
            }
        }
        self.active = Some(l.id.clone());
        let started_with = self.monitors.clone();
        let mut before = vec![];
        for ((pin, target), m) in self.targets(&l).into_iter().zip(self.matches(&l)) {
            let Some(i) = m.window() else {
                if self.is_running(pin) {
                    out.not_visible += 1;
                } else {
                    out.not_running += 1;
                }
                continue;
            };
            let w = self.scan.windows[i].clone();
            if w.frame.near(&target, TOLERANCE) {
                continue;
            }
            if !guesses && matches!(m, Match::Guess(_)) {
                out.unsure += 1;
                continue;
            }
            self.read_monitors();
            if self.monitors != started_with {
                out.interrupted = true;
                break;
            }
            let area = self.monitors.iter().find(|m| m.key == pin.monitor).map_or(target, |m| m.visible);
            match self.move_inside(w.id, target, &area) {
                Ok(_) => {
                    out.moved += 1;
                    before.push((w.id, w.frame));
                }
                Err(_) => out.failed += 1,
            }
        }
        if l.open_apps && !out.interrupted {
            for bundle_id in self.closed_apps(&l) {
                if self.request(&bundle_id) {
                    out.opened += 1;
                    out.not_running -= l.pins.iter().filter(|p| p.bundle_id == bundle_id).count() as u32;
                }
            }
        }
        if !before.is_empty() || displays.is_some() {
            let layouts = self.layouts.clone();
            self.push_undo(layouts, before, displays);
        }
        Ok(out)
    }

    /// Names the change [`App::undo`] would take back now.
    pub fn last_change(&self) -> Option<u64> {
        self.undo.last().map(|step| step.id)
    }

    /// Takes back one certain change, as long as nothing else changed since.
    pub fn undo_change(&mut self, id: u64) -> Result<(), String> {
        if self.last_change() == Some(id) {
            self.undo()
        } else {
            Ok(())
        }
    }

    /// Takes back the last change. Saved layouts always come back; windows only as far as possible,
    /// since one may be closed by now.
    pub fn undo(&mut self) -> Result<(), String> {
        let Some(step) = self.undo.pop() else { return Ok(()) };
        let edited = step.layouts != self.layouts;
        if edited {
            if let Err(e) = self.save(step.layouts.clone()) {
                self.undo.push(step);
                return Err(e);
            }
        }
        if step.displays.is_some() {
            self.refresh(); // Windows go with their display, so it matters where they are.
        } else {
            self.read_monitors();
        }
        let mut result = Ok(());
        let mut moved = false;
        if let Some(origins) = step.displays.filter(|o| self.monitors.iter().all(|m| o.contains_key(&m.key))) {
            match self.arrange_desktop(&origins) {
                Ok(_) => moved = true,
                Err(e) => result = Err(e),
            }
        }
        for (id, frame) in step.windows {
            // The display it was on may be gone.
            let on_screen = self.displays.iter().any(|d| d.frame.overlap(&frame) > 0.);
            let to = if on_screen { Ok(frame) } else { land(frame, &self.monitors).map(|(_, to)| to) };
            match to.and_then(|to| self.put(id, to)) {
                Ok(_) => moved = true,
                Err(e) => result = Err(e),
            }
        }
        if edited || moved {
            Ok(())
        } else {
            result
        }
    }

    /// Id, name, and whether its displays are connected, for each saved layout.
    pub fn layout_names(&self) -> Vec<(String, String, bool)> {
        self.layouts.iter().map(|l| (l.id.clone(), l.name.clone(), self.is_connected(l))).collect()
    }

    /// The current state. The revision goes up only when something changed.
    pub fn state(&mut self) -> AppState {
        let mut next = AppState {
            revision: self.last.revision,
            has_access: self.has_access,
            store_error: self.store_error.clone(),
            monitors: self.monitors.iter().map(monitor_view).collect(),
            layouts: self.layouts.iter().chain(&self.drafts).map(|l| self.layout_view(l)).collect(),
            can_undo: !self.undo.is_empty(),
        };
        if next != self.last || next.revision == 0 {
            next.revision += 1;
            self.last = next;
        }
        self.last.clone()
    }

    fn layout_view(&self, l: &Layout) -> LayoutView {
        let connected = self.is_connected(l);
        let matches = self.matches(l);
        let pins = self
            .targets(l)
            .into_iter()
            .zip(&matches)
            .map(|((pin, target), m)| {
                let (status, title) = match m {
                    _ if !connected || !self.has_access => (Status::Unknown, &pin.title),
                    Match::On(i) | Match::Guess(i) => {
                        let w = &self.scan.windows[*i];
                        let there = w.frame.near(&target, TOLERANCE);
                        (if there { Status::InPlace } else { Status::Moved }, &w.title)
                    }
                    _ if self.is_running(pin) => (Status::NotVisible, &pin.title),
                    _ => (Status::NotRunning, &pin.title),
                };
                let now = match m {
                    Match::On(i) | Match::Guess(i) if status != Status::Unknown => {
                        Some(open_view(&self.scan.windows[*i]))
                    }
                    _ => None,
                };
                PinView {
                    id: pin.id.clone(),
                    bundle_id: pin.bundle_id.clone(),
                    app: pin.app.clone(),
                    title: title.clone(),
                    rect: target,
                    now,
                    guessed: matches!(m, Match::Guess(_)),
                    status,
                }
            })
            .collect();
        let monitors = self.monitors_of(l);
        let open = self.open_windows(l);
        LayoutView {
            id: l.id.clone(),
            name: l.name.clone(),
            icon: l.icon.clone(),
            open_apps: l.open_apps,
            is_default: l.is_default(),
            saved: self.layouts.iter().any(|saved| saved.id == l.id),
            connected,
            monitors: monitors.iter().map(monitor_view).collect(),
            displays_moved: misplaced(&l.monitors, &self.monitors).is_some(),
            pins,
            open,
        }
    }

    /// The windows that could still be pinned, each where it would go.
    fn open_windows(&self, l: &Layout) -> Vec<OpenView> {
        let monitors = self.monitors_of(l);
        let connected = self.is_connected(l);
        let mut open: Vec<OpenView> = self
            .loose(l)
            .into_iter()
            .filter_map(|i| {
                let w = &self.scan.windows[i];
                let (m, share) = self.place(w, monitors)?;
                let rect = if connected { w.frame } else { share.from_ratio(&m.visible) };
                Some(OpenView { rect, ..open_view(w) })
            })
            .collect();
        // Ids grow in the order windows were first seen, so a new one never pushes the others down.
        open.sort_by_key(|w| w.id);
        open
    }

    pub(crate) fn matches(&self, l: &Layout) -> Vec<Match> {
        if !self.is_connected(l) {
            return vec![Match::None; l.pins.len()];
        }
        match_windows(&self.targets(l), &self.scan.windows, &self.scan.away, &self.known)
    }

    /// Pinned windows with their saved position in points.
    pub(crate) fn targets<'a>(&self, l: &'a Layout) -> Vec<(&'a Pin, Rect)> {
        let monitors = self.monitors_of(l);
        l.pins
            .iter()
            .map(|pin| {
                let area = monitors
                    .iter()
                    .find(|m| m.key == pin.monitor)
                    .or(monitors.first())
                    .map_or(Rect::default(), |m| m.visible);
                (pin, pin.rect.from_ratio(&area))
            })
            .collect()
    }

    /// While connected, the monitors as they are now; otherwise as they were saved.
    fn monitors_of<'a>(&'a self, l: &'a Layout) -> &'a [Monitor] {
        if self.is_connected(l) {
            &self.monitors
        } else {
            &l.monitors
        }
    }

    pub(crate) fn is_connected(&self, l: &Layout) -> bool {
        same_setup(&l.monitors, &self.monitors)
    }

    pub(crate) fn is_running(&self, pin: &Pin) -> bool {
        self.scan.running.contains(&pin.bundle_id)
    }

    pub(crate) fn layout(&self, id: &str) -> Result<&Layout, String> {
        self.layouts.iter().chain(&self.drafts).find(|l| l.id == id).ok_or_else(|| NO_LAYOUT.into())
    }

    fn connected(&self, id: &str) -> Result<&Layout, String> {
        let l = self.layout(id)?;
        if !self.has_access {
            return Err(NO_ACCESS.into());
        }
        if !self.is_connected(l) {
            return Err(format!("The displays in {} aren't connected.", l.name));
        }
        Ok(l)
    }

    /// Apps with a minimum size can end up larger than asked. Keep them on the screen.
    pub(crate) fn move_inside(&mut self, id: u32, to: Rect, area: &Rect) -> Result<Rect, String> {
        let got = self.put(id, to)?;
        let inside = got.push_into(area);
        if got.near(&inside, TOLERANCE) {
            Ok(got)
        } else {
            self.put(id, inside)
        }
    }

    fn edit(&mut self, layout: &str, moved: Vec<(u32, Rect)>, change: impl FnOnce(&mut Layout)) -> Result<(), String> {
        let mut layouts = self.layouts.clone();
        let at = layouts.iter().position(|l| l.id == layout);
        if at.is_none() {
            // On top, where the list already showed it.
            layouts.insert(0, self.layout(layout)?.clone());
        }
        change(&mut layouts[at.unwrap_or(0)]);
        self.commit(layouts, moved)
    }

    /// Saves the layouts as one undo step, together with the windows that moved along the way.
    pub(crate) fn commit(&mut self, layouts: Vec<Layout>, windows: Vec<(u32, Rect)>) -> Result<(), String> {
        let before = self.layouts.clone();
        self.save(layouts)?;
        self.push_undo(before, windows, None);
        Ok(())
    }

    /// Writes first; memory changes only if that worked. An unreadable file is never overwritten.
    fn save(&mut self, layouts: Vec<Layout>) -> Result<(), String> {
        if let Some(e) = &self.store_error {
            return Err(e.clone());
        }
        self.store.save(&layouts)?;
        self.layouts = layouts;
        self.update_drafts();
        Ok(())
    }

    fn push_undo(&mut self, layouts: Vec<Layout>, windows: Vec<(u32, Rect)>, displays: Option<Origins>) {
        self.undo_count += 1;
        self.undo.push(UndoStep { id: self.undo_count, layouts, windows, displays });
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
    }
}

/// Where a rect dropped on the map belongs: the monitor under its center, or the one it overlaps most.
fn land(rect: Rect, monitors: &[Monitor]) -> Result<(Monitor, Rect), String> {
    if !rect.is_usable() {
        return Err("That size or position isn't valid.".into());
    }
    let monitor = monitors
        .iter()
        .find(|m| m.frame.contains(rect.center()))
        .or_else(|| owner(&rect, monitors, &[]))
        .or_else(|| monitors.iter().min_by(|a, b| a.frame.distance(&rect).total_cmp(&b.frame.distance(&rect))))
        .ok_or("No display found.")?;
    let r = Rect::new(rect.x.round(), rect.y.round(), rect.w.round(), rect.h.round());
    Ok((monitor.clone(), r.fit_into(&monitor.visible)))
}

/// The monitor in `new` that takes over the windows of `key`: the same one if it is still there.
/// Otherwise removed and added monitors pair up from the left, and the largest one takes the rest.
fn successor(key: &str, old: &[Monitor], new: &[Monitor]) -> String {
    let only_in = |these: &[Monitor], others: &[Monitor]| {
        let mut only: Vec<Monitor> =
            these.iter().filter(|m| !others.iter().any(|other| other.key == m.key)).cloned().collect();
        only.sort_by(|a, b| a.frame.x.total_cmp(&b.frame.x).then(a.frame.y.total_cmp(&b.frame.y)));
        only
    };
    if new.iter().any(|m| m.key == key) {
        return key.into();
    }
    let place = only_in(old, new).iter().position(|m| m.key == key);
    let area = |m: &Monitor| m.visible.w * m.visible.h;
    place
        .and_then(|i| only_in(new, old).get(i).cloned())
        .or_else(|| new.iter().max_by(|a, b| area(a).total_cmp(&area(b))).cloned())
        .map_or(key.into(), |m| m.key)
}

fn monitor_view(m: &Monitor) -> MonitorView {
    MonitorView { key: m.key.clone(), name: m.name.clone(), frame: m.frame, visible: m.visible }
}

fn open_view(w: &Window) -> OpenView {
    OpenView { id: w.id, bundle_id: w.bundle_id.clone(), app: w.app.clone(), title: w.title.clone(), rect: w.frame }
}

fn new_pin(w: &Window, on: &Monitor, rect: Rect) -> Pin {
    Pin {
        id: new_id(),
        bundle_id: w.bundle_id.clone(),
        app: w.app.clone(),
        title: w.title.clone(),
        monitor: on.key.clone(),
        rect,
    }
}

pub(crate) fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
