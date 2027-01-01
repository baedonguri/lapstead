//! Saving where windows belong, and moving them there by hand.

use crate::monitors::land;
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
            plan.push((index, land(*rect, &monitors)?));
        }
        let matches = self.sight.matches(&l);
        let (mut placed, mut before, mut known, mut refused) = (vec![], vec![], vec![], vec![]);
        for (index, (monitor, target)) in plan {
            let mut actual = target;
            if let Some(i) = matches[index].window() {
                let w = self.sight.windows()[i].clone();
                match self.sight.move_inside(w.id, target, &monitor.visible) {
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
                let _ = self.sight.put(id, frame);
            }
        } else {
            // Placing a window by hand also settles which one the pin stands for.
            self.know(known);
        }
        saved.map(|()| refused.len() as u32)
    }

    /// Moves an open window, pinned or not, and saves nothing. While `goes_on` is set, the next move belongs to the
    /// same drag: all of it is one undo step, and only the last move makes the window fit its display.
    pub fn move_open(&mut self, window: WindowId, rect: Rect, goes_on: bool) -> Result<(), Error> {
        let before = self.sight.window(window).ok_or(Error::WindowGone)?.frame;
        if goes_on {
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

fn new_pin(w: &Window, on: &Monitor, rect: Rect) -> Pin {
    Pin {
        id: PinId::random(),
        bundle_id: w.bundle_id.clone(),
        app: w.app.clone(),
        title: w.title.clone(),
        monitor: on.key.clone(),
        rect,
    }
}
