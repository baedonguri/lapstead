//! Rectangles, in points or as shares of a monitor.

use serde::{Deserialize, Serialize};

/// Global coordinates in points, origin at the top left, y grows downwards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self { x, y, w, h }
    }

    pub fn is_usable(&self) -> bool {
        [self.x, self.y, self.w, self.h].iter().all(|v| v.is_finite()) && self.w > 0. && self.h > 0.
    }

    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }

    pub fn contains(&self, (x, y): (f64, f64)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub fn overlap(&self, o: &Rect) -> f64 {
        let w = (self.x + self.w).min(o.x + o.w) - self.x.max(o.x);
        let h = (self.y + self.h).min(o.y + o.h) - self.y.max(o.y);
        w.max(0.) * h.max(0.)
    }

    pub fn distance(&self, o: &Rect) -> f64 {
        let (a, b) = (self.center(), o.center());
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    pub fn near(&self, o: &Rect, tolerance: f64) -> bool {
        [self.x - o.x, self.y - o.y, self.w - o.w, self.h - o.h].iter().all(|d| d.abs() <= tolerance)
    }

    /// Shrinks to fit `area` if needed, then pushes the origin inside it.
    pub fn fit_into(&self, area: &Rect) -> Rect {
        let (w, h) = (self.w.min(area.w), self.h.min(area.h));
        // Not `clamp`: that ends the app when a fraction is rounded to just outside the area.
        Rect { w, h, ..*self }.push_into(area)
    }

    /// In the middle of an area, and smaller if it has to be.
    pub fn centered_in(&self, area: &Rect) -> Rect {
        let (w, h) = (self.w.min(area.w), self.h.min(area.h));
        Rect { x: area.x + (area.w - w) / 2., y: area.y + (area.h - h) / 2., w, h }
    }

    /// Moves without shrinking. A rect larger than `area` is aligned to its top left.
    pub fn centered_in(&self, area: &Rect) -> Rect {
        let (w, h) = (self.w.min(area.w), self.h.min(area.h));
        Rect { x: area.x + (area.w - w) / 2., y: area.y + (area.h - h) / 2., w, h }
    }

    pub fn push_into(&self, area: &Rect) -> Rect {
        Rect {
            x: self.x.min(area.x + area.w - self.w).max(area.x),
            y: self.y.min(area.y + area.h - self.h).max(area.y),
            ..*self
        }
    }

    pub fn ratio_of(&self, area: &Rect) -> Rect {
        Rect { x: (self.x - area.x) / area.w, y: (self.y - area.y) / area.h, w: self.w / area.w, h: self.h / area.h }
    }

    pub fn from_ratio(&self, area: &Rect) -> Rect {
        Rect {
            x: (area.x + self.x * area.w).round(),
            y: (area.y + self.y * area.h).round(),
            w: (self.w * area.w).round(),
            h: (self.h * area.h).round(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_round_trips_on_a_monitor_with_negative_origin() {
        let area = Rect::new(-1158., -2135., 3840., 2135.);
        let r = Rect::new(-1000., -2000., 1201., 777.);
        assert_eq!(r.ratio_of(&area).from_ratio(&area), r);
    }

    #[test]
    fn fit_shrinks_and_push_does_not() {
        let area = Rect::new(0., 25., 1000., 700.);
        assert_eq!(Rect::new(900., 0., 1200., 300.).fit_into(&area), Rect::new(0., 25., 1000., 300.));
        assert_eq!(Rect::new(900., 0., 1200., 300.).push_into(&area), Rect::new(0., 25., 1200., 300.));
    }
}
