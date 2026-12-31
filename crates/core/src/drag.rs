//! Windows the person moves with the mouse. The saved position of such a window lights up, a window dropped close to it
//! goes there, and one that is thrown goes on to the next display.

use crate::fling::{Path, Streak};
use crate::sight::TOLERANCE;
use crate::{App, Desktop, LayoutStore, Monitor, Rect, WindowId, WindowMark};
use std::time::Duration;

/// How close a window has to be to its saved position to go there, in points. About as far as the hand misses.
const REACH: f64 = 80.;

/// A window that the mouse is moving, at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Hold {
    pub window: WindowMark,
    pub frame: Rect,
    /// Where the mouse is.
    pub mouse: (f64, f64),
    /// When that was, counted from any moment that stays the same. The report can arrive later.
    pub at: Duration,
}

/// A place on the desktop that lights up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub place: Rect,
    /// The window goes there when it is dropped now.
    pub is_near: bool,
}

/// One drag, from the first report to the drop.
pub(crate) struct Drag {
    mark: WindowMark,
    path: Path,
    /// `None` when it is a window this app doesn't move.
    held: Option<Held>,
}

/// The window that is dragged, and what was there when that began.
struct Held {
    window: WindowId,
    frame: Rect,
    on: Monitor,
    monitors: Vec<Monitor>,
    /// `None` when the window has no saved position here.
    home: Option<Home>,
}

/// The saved position of the window that is dragged.
struct Home {
    place: Rect,
    /// The key of its monitor.
    on: String,
    /// The window was out of reach since the drag began. Someone who moves a window a little out of its place
    /// wants it there, and not back.
    has_left: bool,
    /// What lights up now.
    glow: Option<Glow>,
}

impl Home {
    /// Windows are aimed by their corner, and large ones also as a whole. The middle of a small one says nothing:
    /// someone who puts it in the middle of a display does not want it to fill the display.
    fn is_in_reach(&self, frame: &Rect) -> bool {
        let corner = (frame.x - self.place.x).hypot(frame.y - self.place.y);
        let covers = frame.w >= self.place.w && frame.h >= self.place.h;
        corner <= REACH || covers && frame.distance(&self.place) <= REACH
    }

    /// Whether a window dropped here goes to its saved position.
    fn takes(&self, frame: &Rect) -> bool {
        self.has_left && self.is_in_reach(frame)
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// The mouse moved a window. Lights up its saved position, and stronger once it is in reach.
    pub(crate) fn dragged(&mut self, hold: &Hold) {
        if self.session.drag.as_ref().is_none_or(|drag| drag.mark != hold.window) {
            self.end_drag(); // The end of the last one was not reported.
            let held = self.find_held(hold);
            self.session.drag = Some(Drag { mark: hold.window.clone(), path: Path::default(), held });
        }
        let has_magnet = self.settings().magnet;
        let Some(drag) = &mut self.session.drag else { return };
        drag.path.add(hold.at, hold.mouse);
        let Some(home) = drag.held.as_mut().and_then(|held| held.home.as_mut()).filter(|_| has_magnet) else { return };
        home.has_left |= !home.is_in_reach(&hold.frame);
        let glow = Glow { place: home.place, is_near: home.takes(&hold.frame) };
        if home.glow.replace(glow) != Some(glow) {
            self.sight.light_up(Some(&glow));
        }
    }

    /// Nobody knows how the drag ended, or it no longer counts, so the window stays where it is.
    pub(crate) fn abandon_drag(&mut self) {
        self.end_drag();
    }

    /// The mouse let go of a window. Answers whether the window went on from there, which is one undo step: to its
    /// saved position when that is close, or to the display it was thrown to.
    pub(crate) fn dropped(&mut self, hold: &Hold) -> bool {
        if self.session.drag.as_ref().is_none_or(|drag| drag.mark != hold.window) {
            return false; // It was abandoned.
        }
        self.dragged(hold); // The last report may be from before the last move.
        let Some(Drag { path, held: Some(held), .. }) = self.end_drag() else { return false };
        let caught =
            held.home.as_ref().filter(|home| home.takes(&hold.frame)).map(|home| (home.place, home.on.clone()));
        let is_thrown = caught.is_none() && self.settings().throw;
        let thrown = || path.target(&held.on, &held.monitors).map(|to| (held.place_on(to), to.key.clone()));
        let Some((place, on)) = caught.or_else(|| is_thrown.then(thrown)?) else { return false };
        if hold.frame.near(&place, TOLERANCE) || !self.put_dropped(&held, place, &on) {
            return false;
        }
        if is_thrown {
            self.sight.show_streak(&Streak { from: hold.frame, to: place });
        }
        self.history.push(self.library.layouts().to_vec(), vec![(held.window, hold.frame)], None);
        true
    }

    /// Answers whether that worked. It does not on other displays than those the place was worked out for.
    fn put_dropped(&mut self, held: &Held, place: Rect, on: &str) -> bool {
        self.read_monitors();
        if self.sight.monitors() != held.monitors {
            return false;
        }
        let Some(area) = held.monitors.iter().find(|m| m.key == on).map(|m| m.visible) else { return false };
        self.sight.move_inside(held.window, place, &area).is_ok()
    }

    fn end_drag(&mut self) -> Option<Drag> {
        let drag = self.session.drag.take()?;
        if drag.held.as_ref().and_then(|held| held.home.as_ref()).is_some_and(|home| home.glow.is_some()) {
            self.sight.light_up(None);
        }
        Some(drag)
    }

    /// The desktop may not have been looked at for hours, so this looks again.
    fn find_held(&mut self, hold: &Hold) -> Option<Held> {
        self.sight.let_go(); // Windows held after an arrangement would be pulled out of the hand.
        self.refresh();
        let index = self.sight.windows().iter().position(|w| w.mark.as_ref() == Some(&hold.window))?;
        Some(Held {
            window: self.sight.windows()[index].id,
            frame: hold.frame,
            on: self.sight.monitor_of(&hold.frame)?.clone(),
            monitors: self.sight.monitors().to_vec(),
            home: self.home_of(index),
        })
    }

    fn home_of(&self, window: usize) -> Option<Home> {
        let layout = self.layout_in_use()?;
        let mut pins = self.sight.targets(layout).into_iter().zip(self.sight.matches(layout));
        // A place that is only a guess would promise too much.
        let ((pin, place), _) = pins.find(|(_, m)| m.certain() == Some(window))?;
        Some(Home { place, on: pin.monitor.clone(), has_left: false, glow: None })
    }
}

impl Held {
    /// The saved position when it is on that display, or the same share of it that the window had of its own.
    fn place_on(&self, display: &Monitor) -> Rect {
        let home = self.home.as_ref().filter(|home| home.on == display.key).map(|home| home.place);
        let share = self.frame.fit_into(&self.on.visible).ratio_of(&self.on.visible);
        home.unwrap_or_else(|| share.from_ratio(&display.visible))
    }
}
