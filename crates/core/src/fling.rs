//! Windows that are thrown: let go of while the mouse is still fast, towards another display. Whether it was a throw
//! and which display it goes to is worked out here from the way of the mouse.

use crate::monitors::Monitor;
use crate::Rect;
use std::collections::VecDeque;
use std::time::Duration;

type Point = (f64, f64);

/// The part of the way that tells how fast the mouse was when it let go.
const LAST: Duration = Duration::from_millis(60);
/// How fast that has to be, in points per second. A hand that puts a window somewhere slows down before it lets go,
/// so it is far below that even after a quick drag.
const FAST: f64 = 1500.;
/// How far beside a display a throw may go and still mean it, in degrees.
const MISS: f64 = 15.;

/// The last moments of the way of the mouse.
#[derive(Default)]
pub(crate) struct Path(VecDeque<(Duration, Point)>);

impl Path {
    pub fn add(&mut self, at: Duration, mouse: Point) {
        self.0.push_back((at, mouse));
        // One from before stays, so there is always a way to measure.
        while self.0.get(1).is_some_and(|(second, _)| at.saturating_sub(*second) >= LAST) {
            self.0.pop_front();
        }
    }

    /// Points per second to the right and down at the end.
    fn velocity(&self) -> Point {
        let (Some((from, a)), Some((to, b))) = (self.0.front(), self.0.back()) else { return (0., 0.) };
        let seconds = to.saturating_sub(*from).max(LAST).as_secs_f64();
        ((b.0 - a.0) / seconds, (b.1 - a.1) / seconds)
    }

    /// How fast the mouse was at the end, in points per second.
    pub fn speed(&self) -> f64 {
        let (right, down) = self.velocity();
        right.hypot(down)
    }

    /// The display a window was thrown to that was dragged from `start`. It is the next one in that direction. When
    /// the mouse has already reached another one, it is that one, unless the throw goes right back to where the drag began.
    pub fn target<'a>(&self, start: &Monitor, monitors: &'a [Monitor]) -> Option<&'a Monitor> {
        let (_, mouse) = *self.0.back()?;
        if self.speed() < FAST {
            return None;
        }
        let speed = self.velocity();
        let others = || monitors.iter().filter(|m| m.key != start.key);
        if let Some(reached) = others().find(|m| m.frame.contains(mouse)) {
            let back = monitors.iter().find(|m| m.key == start.key && angle(mouse, speed, &m.frame) <= 0.);
            return back.or(Some(reached));
        }
        let ways = others().map(|m| (angle(mouse, speed, &m.frame), m)).filter(|(angle, _)| *angle <= MISS);
        let closer = |a: &(f64, &Monitor), b: &(f64, &Monitor)| {
            a.0.total_cmp(&b.0).then(gap(mouse, &a.1.frame).total_cmp(&gap(mouse, &b.1.frame)))
        };
        ways.min_by(closer).map(|(_, m)| m)
    }
}

/// How far a throw goes beside a display, in degrees. 0 when it hits.
fn angle(from: Point, speed: Point, display: &Rect) -> f64 {
    let (left, top) = (display.x, display.y);
    let (right, bottom) = (left + display.w, top + display.h);
    let turns = [(left, top), (right, top), (right, bottom), (left, bottom)].map(|corner| {
        let way = (corner.0 - from.0, corner.1 - from.1);
        let across = speed.0 * way.1 - speed.1 * way.0;
        let along = speed.0 * way.0 + speed.1 * way.1;
        across.atan2(along).to_degrees()
    });
    let (least, most) = turns.iter().fold((180f64, -180f64), |(least, most), t| (least.min(*t), most.max(*t)));
    // Seen from outside, a display takes up less than half of what is around. More means that it lies behind.
    if least <= 0. && most >= 0. && most - least < 180. {
        0.
    } else {
        turns.iter().fold(180f64, |closest, t| closest.min(t.abs()))
    }
}

/// How far a point is from a display.
fn gap(from: Point, display: &Rect) -> f64 {
    let beyond = |at: f64, start: f64, size: f64| (start - at).max(at - start - size).max(0.);
    beyond(from.0, display.x, display.w).hypot(beyond(from.1, display.y, display.h))
}

/// The light that a thrown window leaves behind, in points of the whole desktop. The system only draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Streak {
    pub from: Rect,
    pub to: Rect,
}

impl Streak {
    /// In seconds.
    pub const TIME: f64 = 0.28;

    /// Where the light is at a moment. It starts as fast as the throw and lands softly.
    pub fn frame_at(&self, time: f64) -> Rect {
        let left = 1. - (time / Self::TIME).clamp(0., 1.);
        let done = 1. - left.powi(3);
        let between = |a: f64, b: f64| a + (b - a) * done;
        let (a, b) = (&self.from, &self.to);
        Rect::new(between(a.x, b.x), between(a.y, b.y), between(a.w, b.w), between(a.h, b.h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor(key: &str, x: f64, y: f64, w: f64, h: f64) -> Monitor {
        let frame = Rect::new(x, y, w, h);
        Monitor { key: key.into(), name: key.into(), frame, visible: frame }
    }

    /// A laptop, a monitor above it, one to the right, and another one behind that.
    fn desk() -> Vec<Monitor> {
        vec![
            monitor("laptop", 0., 0., 1500., 1000.),
            monitor("above", -500., -1500., 2500., 1500.),
            monitor("right", 1500., 0., 2000., 1000.),
            monitor("far", 3500., 0., 2000., 1000.),
        ]
    }

    /// The way of a mouse that moves by this much every 8 milliseconds, and ends there.
    fn path(end: Point, step: Point) -> Path {
        let mut path = Path::default();
        for i in 0..=20u32 {
            let left = f64::from(20 - i);
            path.add(Duration::from_millis(8 * u64::from(i)), (end.0 - step.0 * left, end.1 - step.1 * left));
        }
        path
    }

    fn target(path: &Path) -> Option<String> {
        let desk = desk();
        path.target(&desk[0], &desk).map(|m| m.key.clone())
    }

    #[test]
    fn a_throw_goes_to_the_next_display_in_its_direction() {
        assert_eq!(target(&path((900., 500.), (20., 0.))).as_deref(), Some("right"));
        assert_eq!(target(&path((900., 500.), (3., -20.))).as_deref(), Some("above"));
        assert_eq!(target(&path((900., 500.), (-20., 0.))), None, "there is none");
        assert_eq!(target(&path((900., 500.), (0., 20.))), None);
    }

    #[test]
    fn a_throw_may_miss_a_display_a_little() {
        let beside = [monitor("laptop", 0., 0., 1500., 1000.), monitor("low", 1500., 500., 2000., 500.)];
        let to = |step| path((700., 300.), step).target(&beside[0], &beside).is_some();
        assert!(to((20., 0.)) && to((20., 4.)));
        assert!(!to((20., -10.)));
    }

    #[test]
    fn the_display_that_the_mouse_reached_wins_over_the_one_behind_it() {
        assert_eq!(target(&path((1600., 500.), (20., 0.))).as_deref(), Some("right"));
    }

    #[test]
    fn a_window_can_be_thrown_back_from_a_display_it_was_dragged_to() {
        assert_eq!(target(&path((1600., 500.), (-20., 0.))).as_deref(), Some("laptop"));
        assert_eq!(target(&path((1600., 500.), (0., -20.))).as_deref(), Some("right"), "not towards the laptop");
    }

    #[test]
    fn a_quick_drag_that_slows_down_is_no_throw() {
        let mut path = path((900., 500.), (20., 0.));
        for i in 1..=8u32 {
            path.add(Duration::from_millis(160 + 8 * u64::from(i)), (900. + f64::from(i) * 5., 500.));
        }
        assert_eq!(target(&path), None);
    }

    #[test]
    fn a_window_held_still_before_it_is_let_go_of_is_no_throw() {
        let mut path = path((900., 500.), (20., 0.));
        path.add(Duration::from_millis(400), (900., 500.));
        assert_eq!(target(&path), None);
    }

    #[test]
    fn a_single_jump_of_the_mouse_is_measured_over_the_whole_time() {
        let mut path = Path::default();
        path.add(Duration::from_millis(0), (900., 500.));
        path.add(Duration::from_millis(1), (940., 500.));
        assert_eq!(target(&path), None);
    }

    #[test]
    fn the_light_goes_all_the_way_without_a_jump() {
        let streak = Streak { from: Rect::new(0., 0., 600., 400.), to: Rect::new(2000., -900., 900., 700.) };
        assert_eq!((streak.frame_at(0.), streak.frame_at(Streak::TIME)), (streak.from, streak.to));
        let mut last = streak.from;
        for i in 1..=100 {
            let next = streak.frame_at(Streak::TIME * f64::from(i) / 100.);
            assert!(next.x > last.x && next.x - last.x < 100.);
            last = next;
        }
    }
}
