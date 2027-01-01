//! Saving where windows belong, and moving them there by hand.

use crate::monitors::land;
use crate::sight::TOLERANCE;
use crate::{App, Desktop, Error, LayoutId, LayoutStore, Monitor, Pin, PinId, Rect, Window, WindowId};

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Pins windows where they are. Asking twice, as a fast double click does, pins once.
    /// While the layout is not connected they get the same place on its own monitors, see `Sight::place`.
    pub fn pin(&mut self, layout: &LayoutId, windows: &[WindowId]) -> Result<(), Error> {
        let l = self.layout(layout)?;
        if !self.sight.has_access() {
            return Err(Error::NoAccess);
        }
        let monitors = self.sight.monitors_of(l);
        if monitors.is_empty() {
            return Err(Error::NoDisplaysInWorkspace);
        }
        let open = self.sight.windows();
        let loose = self.sight.loose(l);
        let is_pinned = |id: WindowId| open.iter().enumerate().any(|(i, w)| w.id == id && !loose.contains(&i));
        let new: Vec<WindowId> = windows.iter().copied().filter(|id| !is_pinned(*id)).collect();
        if new.is_empty() && !windows.is_empty() {
            return Ok(());
        }
        let mut added: Vec<Pin> = vec![];
        let mut known: Vec<(PinId, WindowId)> = vec![];
        for id in new {
            if known.iter().any(|(_, seen)| *seen == id) {
                continue;
            }
            // Already gone or off screen: nothing to save for it.
            let Some(w) = self.sight.window(id) else { continue };
            let Some((m, rect)) = self.sight.place(w, monitors) else { continue };
            let pin = new_pin(w, m, rect);
            known.push((pin.id.clone(), id));
            added.push(pin);
        }
        if added.is_empty() {
            return Err(Error::WindowGone);
        }
        self.edit(layout, vec![], |l| l.pins.extend(added))?;
        self.know(known);
        Ok(())
    }

    /// Pins one window and moves it to `rect`, all in one undo step. A window that is pinned already just moves.
    /// If it refuses to move it is not pinned either.
    pub fn pin_at(&mut self, layout: &LayoutId, window: WindowId, rect: Rect) -> Result<(), Error> {
        let before = self.last_change();
        self.pin(layout, &[window])?;
        let is_new = self.last_change() != before;
        let pin = self.sight.pin_of(self.layout(layout)?, window).ok_or(Error::WindowGone)?;
        let moved = self.set_pin_rects(layout, &[(pin, rect)]);
        if is_new {
            if moved.is_err() {
                let _ = self.undo();
                self.history.forget_undone();
            } else if let Some(step) = self.history.pop() {
                let pinned = self.history.last_mut().expect("pinning added a step");
                pinned.windows = step.windows;
            }
        }
        moved.map(|_| ())
    }

    pub fn unpin(&mut self, layout: &LayoutId, pin: &PinId) -> Result<(), Error> {
        self.edit(layout, vec![], |l| l.pins.retain(|p| p.id != *pin))
    }

    /// Saves new positions as one undo step. Windows on screen move too, and what gets saved is where
    /// they really ended up, since apps may refuse a size. Answers with how many refused to move at all:
    /// those keep their saved position. Fails if none could be moved.
    pub fn set_pin_rects(&mut self, layout: &LayoutId, rects: &[(PinId, Rect)]) -> Result<u32, Error> {
        self.read_monitors();
        let l = self.layout(layout)?.clone();
        let monitors = self.sight.monitors_of(&l).to_vec();
        let mut plan = vec![];
        for (pin, rect) in rects {
            let index = l.pins.iter().position(|p| p.id == *pin).ok_or(Error::NotSaved)?;
            plan.push((index, *rect, land(*rect, &monitors)?));
        }
        let matches = self.sight.matches(&l);
        let (mut placed, mut before, mut known, mut refused) = (vec![], vec![], vec![], vec![]);
        for (index, asked, (monitor, target)) in plan {
            let w = matches[index].window().map(|i| self.sight.windows()[i].clone());
            let mut pin = l.pins[index].clone();
            let is_full = stays_full(&pin, w.as_ref(), &asked, &monitor);
            (pin.full_screen, pin.monitor) = (is_full, monitor.key);
            let mut actual = target;
            if let Some(w) = w {
                match self.sight.move_to(&pin, w.id, target) {
                    Ok(frame) => actual = frame,
                    Err(e) => {
                        refused.push(e);
                        continue;
                    }
                }
                before.push((w.id, w.pose()));
                known.push((pin.id.clone(), w.id));
            }
            if !is_full {
                pin.rect = actual.ratio_of(&monitor.visible);
            }
            placed.push((index, pin));
        }
        self.sight.return_to_front();
        if placed.is_empty() {
            return refused.pop().map_or(Ok(0), Err);
        }
        let saved = self.edit(layout, before.clone(), |l| {
            for (index, pin) in placed {
                l.pins[index] = pin;
            }
        });
        if saved.is_err() {
            // Nothing was saved, so the windows must not stay moved either.
            for (id, was) in before {
                let _ = self.sight.put_back(id, &was);
            }
        } else {
            // Placing a window by hand also settles which one the pin stands for.
            self.know(known);
        }
        saved.map(|()| refused.len() as u32)
    }

    /// Saves a pin in full screen or as an ordinary window, and has the window on screen follow.
    pub fn set_full_screen(&mut self, layout: &LayoutId, pin: &PinId, on: bool) -> Result<(), Error> {
        self.read_monitors();
        let l = self.layout(layout)?.clone();
        let index = l.pins.iter().position(|p| p.id == *pin).ok_or(Error::NotSaved)?;
        let mut changed = l.clone();
        changed.pins[index].full_screen = on;
        let (pin, target) = self.sight.targets(&changed)[index];
        let window = self.sight.matches(&l)[index].window().map(|i| self.sight.windows()[i].clone());
        let mut before = vec![];
        if let Some(w) = window.filter(|w| !self.sight.is_in_place(w, pin, &target)) {
            let moved = self.sight.move_to(pin, w.id, target);
            self.sight.return_to_front();
            moved?;
            before.push((w.id, w.pose()));
        }
        let saved = self.edit(layout, before.clone(), |l| l.pins[index].full_screen = on);
        for (id, was) in before {
            match saved {
                Ok(()) => self.know(vec![(pin.id.clone(), id)]),
                // Nothing was saved, so the window must not stay changed either.
                Err(_) => drop(self.sight.put_back(id, &was)),
            }
        }
        saved
    }

    /// Moves an open window, pinned or not, and saves nothing. While `goes_on` is set, the next move belongs to the
    /// same drag: all of it is one undo step, and only the last move makes the window fit its display.
    pub fn move_open(&mut self, window: WindowId, rect: Rect, goes_on: bool) -> Result<(), Error> {
        let w = self.sight.window(window).ok_or(Error::WindowGone)?;
        let before = w.pose();

        if before.full_screen {
            // It has no place of its own on its display, so it only changes when it lands on another one.
            if goes_on {
                return Ok(());
            }
            self.read_monitors();
            let (monitor, _) = land(rect, self.sight.monitors())?;
            if monitor.frame.contains(before.frame.center()) {
                return Ok(());
            }
            let moved = self.sight.enter_full_screen(window, &monitor);
            self.sight.return_to_front();
            moved?;
        } else if goes_on {
            if !rect.is_usable() {
                return Err(Error::BadSize);
            }
            self.sight.put(window, rect)?;
        } else {
            self.read_monitors();
            let (monitor, target) = land(rect, self.sight.monitors())?;
            self.sight.move_inside(window, target, &monitor.visible)?;
        }
        let drag = self.session.dragged.filter(|(dragged, _)| *dragged == window).map(|(_, step)| step);
        let step = self.history.add_windows(drag, self.library.layouts(), vec![(window, before)]).id;
        self.session.dragged = goes_on.then_some((window, step));
        Ok(())
    }
}

/// Whether a pin that is put somewhere else is in full screen there. A window that stands there already is saved as it is.
/// One in full screen stays in it on its way to another monitor, and a smaller place on the same one ends it.
fn stays_full(pin: &Pin, window: Option<&Window>, to: &Rect, on: &Monitor) -> bool {
    match window.filter(|w| w.frame.near(to, TOLERANCE)) {
        Some(w) => w.full_screen,
        None => pin.full_screen && (pin.monitor != on.key || on.frame.near(to, TOLERANCE)),
    }
}

fn new_pin(w: &Window, on: &Monitor, rect: Rect) -> Pin {
    Pin {
        id: PinId::random(),
        bundle_id: w.bundle_id.clone(),
        app: w.app.clone(),
        title: w.title.clone(),
        monitor: on.key.clone(),
        rect,
        full_screen: w.full_screen,
    }
}
