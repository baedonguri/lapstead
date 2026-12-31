//! Windows the person moves with the mouse. The saved position of such a window lights up, and a window dropped close
//! to it goes there.

use crate::restoring::Moved;
use crate::sight::TOLERANCE;
use crate::{App, Desktop, LayoutStore, Monitor, Pin, Rect, WindowId, WindowMark};

/// How close a window has to be to its saved position to go there, in points. About as far as the hand misses.
const REACH: f64 = 80.;

/// A window that the mouse is moving, at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Hold {
    pub window: WindowMark,
    pub frame: Rect,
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
    window: WindowMark,
    /// `None` when the window has no saved position here.
    home: Option<Home>,
}

/// The saved position of the window that is dragged.
struct Home {
    window: WindowId,
    pin: Pin,
    place: Rect,
    /// The displays that the place was worked out for.
    on: Vec<Monitor>,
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
        if self.session.drag.as_ref().is_none_or(|drag| drag.window != hold.window) {
            self.end_drag(); // The end of the last one was not reported.
            let home = self.find_home(&hold.window);
            self.session.drag = Some(Drag { window: hold.window.clone(), home });
        }
        let Some(home) = self.session.drag.as_mut().and_then(|drag| drag.home.as_mut()) else { return };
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

    /// The mouse let go of a window. Answers whether the window went to its saved position, which is one undo step.
    pub(crate) fn dropped(&mut self, hold: &Hold) -> bool {
        if self.session.drag.as_ref().is_none_or(|drag| drag.window != hold.window) {
            return false; // It was abandoned.
        }
        self.dragged(hold); // The last report may be from before the last move.
        let Some(home) = self.end_drag() else { return false };
        if !home.takes(&hold.frame) || hold.frame.near(&home.place, TOLERANCE) {
            return false;
        }
        if self.move_to(&home.pin, home.window, home.place, &home.on) != Moved::Yes {
            return false;
        }
        self.history.push(self.library.layouts().to_vec(), vec![(home.window, hold.frame)], None);
        true
    }

    fn end_drag(&mut self) -> Option<Home> {
        let home = self.session.drag.take()?.home?;
        self.sight.light_up(None);
        Some(home)
    }

    /// The desktop may not have been looked at for hours, so this looks again.
    fn find_home(&mut self, window: &WindowMark) -> Option<Home> {
        self.sight.let_go(); // Windows held after an arrangement would be pulled out of the hand.
        self.refresh();
        let layout = self.layout_in_use()?;
        let is_it = |i: usize| self.sight.windows()[i].mark.as_ref() == Some(window);
        let mut pins = self.sight.targets(layout).into_iter().zip(self.sight.matches(layout));
        // A place that is only a guess would promise too much.
        let ((pin, place), i) = pins.find_map(|(pin, m)| Some((pin, m.certain().filter(|i| is_it(*i))?)))?;
        Some(Home {
            window: self.sight.windows()[i].id,
            pin: pin.clone(),
            place,
            on: self.sight.monitors().to_vec(),
            has_left: false,
            glow: None,
        })
    }
}
