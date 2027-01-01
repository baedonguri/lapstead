//! What is on the desktop right now: the displays, the windows, and which window a pin stands for.

use crate::matching::{match_windows, Match};
use crate::monitors::{carry, identify, land, owner, rearrange, renumber, same_setup, Display, Monitor, Origins};
use crate::{
    Abilities, Action, Desktop, Error, Glow, Layout, Pin, PinId, Pose, Rect, Scan, Scene, Shortcuts, Sound, Streak,
    Wallpaper, Window, WindowId, WindowMark,
};
use std::collections::{BTreeSet, HashMap};

/// A window within this many points of its saved position counts as "in place".
pub(crate) const TOLERANCE: f64 = 3.;

/// The last look at the desktop, and the only way to change something on it.
pub(crate) struct Sight<D> {
    desktop: D,
    displays: Vec<Display>,
    monitors: Vec<Monitor>,
    scan: Scan,
    has_access: bool,
    /// Which real window a pinned one stands for, learned while running.
    known: HashMap<PinId, WindowId>,
    /// Where windows belong after their display moved, see [`Sight::hold_windows`].
    held: HashMap<WindowId, Rect>,
    sound: Sound,
    /// By the key of their monitor.
    wallpapers: HashMap<String, Wallpaper>,
    /// Set from the first window that changes to full screen or back until [`Sight::return_to_front`].
    front: Option<Front>,
}

/// What the person works in.
enum Front {
    Window(WindowId),
    ThisApp,
    Unknown,
}

impl<D: Desktop> Sight<D> {
    pub fn new(desktop: D) -> Self {
        Self {
            desktop,
            displays: vec![],
            monitors: vec![],
            scan: Scan::default(),
            has_access: false,
            known: HashMap::new(),
            held: HashMap::new(),
            sound: Sound::default(),
            wallpapers: HashMap::new(),
            front: None,
        }
    }

    /// Looks at the displays and the windows again.
    pub fn look(&mut self) {
        self.has_access = self.desktop.has_access();
        self.read_monitors();
        self.scan = if self.has_access { self.desktop.scan() } else { Scan::default() };
        self.hold_windows();
    }

    /// Looks at the displays only, which is fast.
    pub fn read_monitors(&mut self) {
        self.displays = self.desktop.displays();
        let before = std::mem::replace(&mut self.monitors, identify(&self.displays));
        if !same_setup(&before, &self.monitors) {
            self.let_go(); // One may be gone, and its windows with it.
            self.read_wallpapers();
        }
    }

    pub fn has_access(&self) -> bool {
        self.has_access
    }

    pub fn abilities(&self) -> Abilities {
        self.desktop.abilities()
    }

    pub fn monitors(&self) -> &[Monitor] {
        &self.monitors
    }

    pub fn windows(&self) -> &[Window] {
        &self.scan.windows
    }

    /// Where every window is that can be moved, which none in full screen can.
    pub fn frames(&self) -> Vec<(WindowId, Rect)> {
        self.movable().map(|w| (w.id, w.frame)).collect()
    }

    fn movable(&self) -> impl Iterator<Item = &Window> {
        self.scan.windows.iter().filter(|w| !w.full_screen)
    }

    pub fn window(&self, id: WindowId) -> Option<&Window> {
        self.scan.windows.iter().find(|w| w.id == id)
    }

    /// Whether any display shows a part of this frame.
    pub fn is_on_screen(&self, frame: &Rect) -> bool {
        self.displays.iter().any(|d| d.frame.overlap(frame) > 0.)
    }

    pub fn is_running(&self, pin: &Pin) -> bool {
        self.scan.running.contains(&pin.bundle_id)
    }

    pub fn is_connected(&self, l: &Layout) -> bool {
        same_setup(&l.monitors, &self.monitors)
    }

    /// While connected, the monitors as they are now; otherwise as they were saved.
    pub fn monitors_of<'a>(&'a self, l: &'a Layout) -> &'a [Monitor] {
        if self.is_connected(l) {
            &self.monitors
        } else {
            &l.monitors
        }
    }

    /// macOS takes windows along when their display moves, but not all of them, and some apps move or
    /// shrink theirs a moment later. Until [`Sight::let_go`], every look puts such windows back.
    fn hold_windows(&mut self) {
        for w in self.scan.windows.iter_mut().filter(|w| !w.full_screen) {
            let Some(to) = self.held.get(&w.id) else { continue };
            if !w.frame.near(to, TOLERANCE) {
                let _ = self.desktop.move_window(w.id, *to);
            }
            w.frame = *to;
        }
    }

    pub fn is_holding(&self) -> bool {
        !self.held.is_empty()
    }

    pub fn let_go(&mut self) {
        self.held.clear();
    }

    /// Moves a window. Being held or not, this is its place from now on.
    pub fn put(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        let got = self.desktop.move_window(id, to)?;
        self.held.entry(id).and_modify(|held| *held = got);
        Ok(got)
    }

    /// Moves a window and puts it there again if its app reacts late, until [`Sight::let_go`].
    pub fn put_and_hold(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        let got = self.desktop.move_window(id, to)?;
        self.held.insert(id, got);
        if let Some(w) = self.scan.windows.iter_mut().find(|w| w.id == id) {
            w.frame = got;
        }
        Ok(got)
    }

    /// Apps with a minimum size can end up larger than asked. Keep them on the screen.
    pub fn move_inside(&mut self, id: WindowId, to: Rect, area: &Rect) -> Result<Rect, Error> {
        let got = self.put(id, to)?;
        let inside = got.push_into(area);
        if got.near(&inside, TOLERANCE) {
            Ok(got)
        } else {
            self.put(id, inside)
        }
    }

    /// Takes a window out of full screen if it is in it, so that it can be moved.
    pub fn leave_full_screen(&mut self, id: WindowId) -> Result<(), Error> {
        if self.window(id).is_some_and(|w| w.full_screen) {
            self.note_front();
            self.switch_full_screen(id, false)?;
        }
        Ok(())
    }

    fn switch_full_screen(&mut self, id: WindowId, on: bool) -> Result<(), Error> {
        self.desktop.set_full_screen(id, on)?;
        if let Some(w) = self.scan.windows.iter_mut().find(|w| w.id == id) {
            w.full_screen = on;
        }
        Ok(())
    }

    /// Gives a window the whole monitor. One that refuses stays how it was. Call [`Sight::return_to_front`] after the
    /// last one.
    pub fn enter_full_screen(&mut self, id: WindowId, on: &Monitor) -> Result<Rect, Error> {
        let is_on = |w: &Window| self.monitor_of(&w.frame).is_some_and(|m| m.key == on.key);
        let before = self.window(id).map(Window::pose);
        if self.window(id).is_some_and(|w| w.full_screen && is_on(w)) {
            return Ok(on.frame);
        }
        self.note_front();
        self.held.remove(&id);
        if let Err(e) = self.try_full_screen(id, on) {
            if let Some(before) = before {
                // Also when it seems to be out of it: a slow app may have gone there after all.
                let _ = self.switch_full_screen(id, false);
                let _ = self.put(id, before.frame);
                let _ = before.full_screen.then(|| self.switch_full_screen(id, true));
            }
            return Err(e);
        }
        if let Some(w) = self.scan.windows.iter_mut().find(|w| w.id == id) {
            w.frame = on.frame;
        }
        Ok(on.frame)
    }

    fn try_full_screen(&mut self, id: WindowId, on: &Monitor) -> Result<(), Error> {
        // The system picks the display the window is on, so it has to be on that one first.
        self.leave_full_screen(id)?;
        let now = self.desktop.frame_of(id).ok_or(Error::MoveRefused)?;
        if !on.frame.contains(now.center()) {
            self.put(id, now.centered_in(&on.visible))?;
        }
        self.switch_full_screen(id, true)
    }

    /// Remembers what the person works in, before the first window on its way to full screen or out of it takes its
    /// place.
    fn note_front(&mut self) {
        if self.front.is_none() {
            let window = self.desktop.front_window();
            self.front = Some(match window {
                Some(id) => Front::Window(id),
                None if self.desktop.is_in_front() => Front::ThisApp,
                None => Front::Unknown,
            });
        }
    }

    /// The window the person works in, or did before others changed to full screen. Whoever asks takes care of it from
    /// here on.
    pub fn take_front(&mut self) -> Option<WindowId> {
        match self.front.take() {
            Some(Front::Window(id)) => Some(id),
            Some(Front::ThisApp | Front::Unknown) => None,
            None => self.desktop.front_window(),
        }
    }

    /// The person goes on where they worked before windows changed to full screen. Does nothing when none did.
    pub fn return_to_front(&mut self) {
        match self.front.take() {
            Some(Front::Window(id)) => self.desktop.bring_forward(&[id]),
            Some(Front::ThisApp) => self.desktop.come_forward(),
            Some(Front::Unknown) | None => {}
        }
    }

    /// Brings windows back to how they were, for a change that could not be saved.
    pub fn take_back(&mut self, before: Vec<(WindowId, Pose)>) {
        for (id, was) in before {
            let _ = self.put_back(id, &was);
        }
        self.return_to_front();
    }

    /// Moves a window to the position of its pin, which [`Sight::targets`] has as `target`.
    pub fn move_to(&mut self, pin: &Pin, id: WindowId, target: Rect) -> Result<Rect, Error> {
        let on = self.monitors.iter().find(|m| m.key == pin.monitor).cloned();
        if let Some(on) = on.as_ref().filter(|_| pin.full_screen) {
            return self.enter_full_screen(id, on);
        }
        let was_full = self.window(id).is_some_and(|w| w.full_screen);
        let area = on.map_or(target, |m| m.visible);
        let moved = self.leave_full_screen(id).and_then(|()| self.move_inside(id, target, &area));
        if moved.is_err() && was_full {
            let _ = self.switch_full_screen(id, true);
        }
        moved
    }

    /// Brings a window back to how it was, or close to it when the display it was on is gone.
    pub fn put_back(&mut self, id: WindowId, was: &Pose) -> Result<Rect, Error> {
        if was.full_screen {
            let (on, _) = land(was.frame, &self.monitors)?;
            return self.enter_full_screen(id, &on);
        }
        let to = if self.is_on_screen(&was.frame) { was.frame } else { land(was.frame, &self.monitors)?.1 };
        self.leave_full_screen(id)?;
        self.put(id, to)
    }

    /// Whether a window is where its pin has it, and the same way.
    pub fn is_in_place(&self, w: &Window, pin: &Pin, target: &Rect) -> bool {
        let is_there = || match pin.full_screen {
            // Next to a camera it is smaller than the display.
            true => self.monitor_of(&w.frame).is_some_and(|m| m.key == pin.monitor),
            false => w.frame.near(target, TOLERANCE),
        };
        w.full_screen == pin.full_screen && is_there()
    }

    /// See [`Desktop::frame_of`].
    pub fn frame_now(&mut self, id: WindowId) -> Option<Rect> {
        self.desktop.frame_of(id)
    }

    /// See [`Desktop::front_window`].
    pub fn front_window(&mut self) -> Option<WindowId> {
        self.desktop.front_window()
    }

    /// See [`Desktop::bring_forward`].
    pub fn bring_forward(&mut self, windows: &[WindowId]) {
        self.desktop.bring_forward(windows);
    }

    /// See [`Desktop::play_scene`].
    pub fn play_scene(&mut self, scene: &Scene) {
        self.desktop.play_scene(scene);
    }

    /// See [`Desktop::end_scene`].
    pub fn end_scene(&mut self) {
        self.desktop.end_scene();
    }

    pub fn open_app(&mut self, bundle_id: &str) -> Result<(), Error> {
        self.desktop.open_app(bundle_id)
    }

    /// Bundle IDs of the apps that were hidden at the last look.
    pub fn hidden(&self) -> &[String] {
        &self.scan.hidden
    }

    /// See [`Desktop::set_hidden`].
    pub fn set_hidden(&mut self, bundle_id: &str, hidden: bool) -> bool {
        self.desktop.set_hidden(bundle_id, hidden)
    }

    /// See [`Desktop::listen_for`].
    pub fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action> {
        self.desktop.listen_for(shortcuts)
    }

    /// See [`Desktop::watch_drags`].
    pub fn watch_drags(&mut self, on: bool) {
        self.desktop.watch_drags(on);
    }

    /// See [`Desktop::light_up`].
    pub fn light_up(&mut self, glow: Option<&Glow>) {
        self.desktop.light_up(glow);
    }

    /// See [`Desktop::show_streak`].
    pub fn show_streak(&mut self, streak: &Streak) {
        self.desktop.show_streak(streak);
    }

    pub fn read_sound(&mut self) {
        self.sound = self.desktop.sound();
    }

    pub fn sound(&self) -> &Sound {
        &self.sound
    }

    /// Has all sound come out of the output with this id.
    pub fn play_on(&mut self, id: &str) -> Result<(), Error> {
        self.desktop.set_sound_output(id)?;
        self.sound.current = Some(id.into());
        Ok(())
    }

    /// Mutes the output with this id, or no longer.
    pub fn mute(&mut self, id: &str, muted: bool) -> Result<(), Error> {
        self.desktop.set_muted(id, muted)?;
        self.sound.muted.insert(id.into(), muted);
        Ok(())
    }

    pub fn read_wallpapers(&mut self) {
        let desktop = &mut self.desktop;
        let read = |m: &Monitor| Some((m.key.clone(), desktop.wallpaper(&m.frame)?));
        self.wallpapers = self.monitors.iter().filter_map(read).collect();
    }

    /// What was on a monitor at the last look. `None` when the system did not say.
    pub fn wallpaper(&self, monitor: &str) -> Option<&Wallpaper> {
        self.wallpapers.get(monitor)
    }

    /// Puts a picture on a monitor.
    pub fn hang(&mut self, monitor: &str, wallpaper: &Wallpaper) -> Result<(), Error> {
        let on = self.monitors.iter().find(|m| m.key == monitor).ok_or(Error::NoDisplay)?;
        self.desktop.set_wallpaper(&on.frame, wallpaper)?;
        self.wallpapers.insert(monitor.into(), wallpaper.clone());
        Ok(())
    }

    /// From now on this pin stands for this window, whatever its title becomes.
    pub fn know(&mut self, pin: PinId, window: WindowId) {
        self.known.insert(pin, window);
    }

    /// The window this pin stood for last. It may be closed by now.
    pub fn known(&self, pin: &PinId) -> Option<WindowId> {
        self.known.get(pin).copied()
    }

    /// Remembers windows recognized by their mark from an earlier run or by their title, so a later title
    /// change is harmless.
    pub fn learn<'a>(&mut self, layouts: impl Iterator<Item = &'a Layout>, marks: &HashMap<PinId, WindowMark>) {
        for (pin, mark) in marks {
            if self.known.get(pin).is_some_and(|id| self.exists(*id)) {
                continue;
            }
            if let Some(w) = self.scan.windows.iter().find(|w| w.mark.as_ref() == Some(mark)) {
                self.known.insert(pin.clone(), w.id);
            }
        }
        for layout in layouts {
            if !self.is_connected(layout) {
                continue;
            }
            for (pin, m) in layout.pins.iter().zip(self.matches(layout)) {
                if let Match::On(i) = m {
                    self.known.insert(pin.id.clone(), self.scan.windows[i].id);
                }
            }
        }
    }

    fn exists(&self, id: WindowId) -> bool {
        self.window(id).is_some() || self.scan.away.contains(&id)
    }

    /// The mark of every known window on screen. `None` for one the system could not name.
    pub fn marks(&self) -> HashMap<PinId, Option<WindowMark>> {
        self.known.iter().filter_map(|(pin, id)| Some((pin.clone(), self.window(*id)?.mark.clone()))).collect()
    }

    /// The window each pin of a layout stands for, as an index into [`Sight::windows`].
    pub fn matches(&self, l: &Layout) -> Vec<Match> {
        if !self.is_connected(l) {
            return vec![Match::None; l.pins.len()];
        }
        self.match_anywhere(l)
    }

    /// Like [`Sight::matches`], also for a layout that is not connected. A guess means nothing there: it goes
    /// by positions on monitors that are away.
    fn match_anywhere(&self, l: &Layout) -> Vec<Match> {
        match_windows(&self.targets(l), &self.scan.windows, &self.scan.away, &self.known)
    }

    /// The window that counts as pinned for each pin of a layout, connected or not, by its index in
    /// [`Sight::windows`].
    pub fn pinned(&self, l: &Layout) -> Vec<Option<usize>> {
        let connected = self.is_connected(l);
        let counts = |m: &Match| connected || matches!(m, Match::On(_));
        self.match_anywhere(l).into_iter().map(|m| Some(m).filter(counts)?.window()).collect()
    }

    /// Pinned windows with their saved position in points.
    pub fn targets<'a>(&self, l: &'a Layout) -> Vec<(&'a Pin, Rect)> {
        let monitors = self.monitors_of(l);
        l.pins
            .iter()
            .map(|pin| {
                let on = monitors.iter().find(|m| m.key == pin.monitor).or(monitors.first());
                let place = |m: &Monitor| if pin.full_screen { m.frame } else { pin.rect.from_ratio(&m.visible) };
                (pin, on.map_or(Rect::default(), place))
            })
            .collect()
    }

    /// The monitor a frame is on. `None` on a virtual display.
    pub fn monitor_of(&self, frame: &Rect) -> Option<&Monitor> {
        owner(frame, &self.monitors, &self.displays)
    }

    /// Every window that can be moved with its frame and its monitor. Those on virtual displays are left out.
    pub fn windows_by_monitor(&self) -> Vec<(WindowId, Rect, Monitor)> {
        let on = |w: &Window| Some((w.id, w.frame, self.monitor_of(&w.frame)?.clone()));
        self.movable().filter_map(on).collect()
    }

    /// Where a window on screen goes on `monitors`, as a share of the usable area. A monitor that is
    /// not connected now stands in for another one: the first gets the windows of all others.
    pub fn place<'a>(&self, w: &Window, monitors: &'a [Monitor]) -> Option<(&'a Monitor, Rect)> {
        let on = self.monitor_of(&w.frame)?;
        let to = monitors.iter().find(|m| m.key == on.key).or(monitors.first())?;
        // Once it leaves full screen it still fills the display.
        let frame = if w.full_screen { on.visible } else { w.frame.fit_into(&on.visible) };
        Some((to, frame.ratio_of(&on.visible)))
    }

    /// Windows on screen that are not pinned in a layout, by their index in [`Sight::windows`].
    pub fn loose(&self, l: &Layout) -> Vec<usize> {
        let pinned = self.pinned(l);
        (0..self.scan.windows.len()).filter(|i| !pinned.contains(&Some(*i))).collect()
    }

    /// The id of the pin that stands for a window on screen.
    pub fn pin_of(&self, l: &Layout, window: WindowId) -> Option<PinId> {
        let i = self.scan.windows.iter().position(|w| w.id == window)?;
        let at = self.pinned(l).iter().position(|w| *w == Some(i))?;
        Some(l.pins[at].id.clone())
    }

    /// Brings windows that are not in their saved position there. Answers with which ones.
    /// A window that is only a guess stays where it is.
    pub fn hold_pins(&mut self, l: &Layout) -> Vec<WindowId> {
        let mut pulled = vec![];
        for ((pin, target), m) in self.targets(l).into_iter().zip(self.matches(l)) {
            let Match::On(i) = m else { continue };
            let w = &self.scan.windows[i];
            if pin.full_screen || w.full_screen {
                continue; // The system takes those along.
            }
            if !w.frame.near(&target, TOLERANCE) {
                pulled.push(w.id);
                self.held.insert(w.id, target);
            }
        }
        self.hold_windows();
        pulled
    }

    /// Moves the real displays, and every window along with its own, then looks again. Answers with the
    /// way back, or `None` if there was nothing to do.
    pub fn arrange(&mut self, origins: &Origins) -> Result<Option<Origins>, Error> {
        let before = self.monitors.clone();
        let after = rearrange(&before, origins);
        let moves: Vec<_> = before.iter().zip(&after).map(|(a, b)| (a.frame, (b.frame.x, b.frame.y))).collect();
        if before == after {
            return Ok(None);
        }
        let windows = self.windows_by_monitor();
        self.desktop.move_displays(&moves)?;
        self.read_monitors();
        if self.monitors == before {
            return Err(Error::ArrangeRefused);
        }
        let (_, keys) = renumber(after);
        self.held.clear();
        for (id, frame, was) in windows {
            let was = Monitor { key: keys[&was.key].clone(), ..was };
            if let Some(to) = carry(&frame, &was, &self.monitors) {
                self.held.insert(id, to);
            }
        }
        self.look();
        Ok(Some(before.iter().map(|m| (keys[&m.key].clone(), (m.frame.x, m.frame.y))).collect()))
    }
}
