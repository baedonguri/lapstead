//! The scene after connecting displays: one after the other, the icons of the apps leave their windows, fly to where the
//! windows go and open there. Where everything is at which moment is worked out here; the system only draws it.

use crate::sight::TOLERANCE;
use crate::{App, Desktop, Layout, LayoutStore, Rect};

/// All times are in seconds. One icon follows the other after this time, or sooner when the last one would have to wait
/// longer than `QUEUE`.
const NEXT: f64 = 0.095;
const QUEUE: f64 = 0.8;
/// The parts of a flight, in their order.
const APPEAR: f64 = 0.2;
const FLY: f64 = 0.56;
const OPEN: f64 = 0.26;

/// What the system has to draw, in points of the whole desktop.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub flights: Vec<Flight>,
}

/// The way of one window.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    /// The app whose icon flies.
    pub bundle_id: String,
    /// Where the window is going.
    pub to: Rect,
    from: (f64, f64),
    /// How long its icon waits before it appears.
    delay: f64,
}

impl Scene {
    /// `windows` are the apps of the windows that will move, each with the frame it has and the one it gets.
    /// `None` when there is nothing to show.
    pub(crate) fn new(windows: Vec<(String, Rect, Rect)>) -> Option<Self> {
        if windows.is_empty() {
            return None;
        }
        let next = NEXT.min(QUEUE / windows.len() as f64);
        let flight = |(i, (bundle_id, from, to)): (usize, (String, Rect, Rect))| Flight {
            bundle_id,
            to,
            from: from.center(),
            delay: i as f64 * next,
        };
        Some(Self { flights: windows.into_iter().enumerate().map(flight).collect() })
    }

    /// When every place is covered, so the windows can move there unseen.
    pub fn covers(&self) -> f64 {
        self.flights.last().map_or(0., |f| f.lands() + OPEN)
    }
}

impl Flight {
    /// The width and height of every icon.
    pub const ICON: f64 = 128.;

    /// When the icon has reached the place of the window and starts to open.
    pub fn lands(&self) -> f64 {
        self.delay + APPEAR + FLY
    }

    /// The center of the icon at a moment, and its size as a share of [`Flight::ICON`].
    pub fn icon_at(&self, time: f64) -> ((f64, f64), f64) {
        let own = time - self.delay;
        if own < APPEAR {
            (self.from, pop(own / APPEAR))
        } else {
            let t = ((own - APPEAR) / FLY).min(1.);
            (along(self.from, self.to.center(), t), swell(t))
        }
    }

    /// How far the sheet over the place of the window has opened, as its width and height. It starts behind the icon.
    pub fn sheet_at(&self, time: f64) -> (f64, f64) {
        let t = ((time - self.lands()) / OPEN).clamp(0., 1.);
        let done = 1. - (1. - t).powi(3);
        let size = |full: f64| {
            let start = (Self::ICON * 0.9).min(full);
            start + (full - start) * done
        };
        (size(self.to.w), size(self.to.h))
    }
}

/// From nothing over a little too large to its size.
fn pop(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    if t < 0.7 {
        1.18 * t / 0.7
    } else {
        1.18 - 0.18 * (t - 0.7) / 0.3
    }
}

/// Larger on the way, and its size at both ends.
fn swell(t: f64) -> f64 {
    1. + 0.25 * (std::f64::consts::PI * t).sin()
}

/// A flat arc that starts and ends softly.
fn along(from: (f64, f64), to: (f64, f64), t: f64) -> (f64, f64) {
    let t = if t < 0.5 { 4. * t.powi(3) } else { 1. - (2. - 2. * t).powi(3) / 2. };
    let rise = 0.1 * (to.0 - from.0).hypot(to.1 - from.1);
    let height = 4. * rise * t * (1. - t);
    (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t - height)
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Nobody watches a scene behind the lock screen, and it would only keep the windows waiting.
    pub(crate) fn screen_is_locked(&mut self, locked: bool) {
        self.session.is_locked = locked;
    }

    /// Shows the way of the windows that a restore is about to move, if the person wants that. Answers whether their
    /// places are covered since then, until [`Sight::end_scene`](crate::sight::Sight::end_scene).
    pub(crate) fn play_scene(&mut self, l: &Layout) -> bool {
        if !self.settings().animate || self.session.is_locked {
            return false;
        }
        let windows = self.sight.targets(l).into_iter().zip(self.sight.matches(l)).filter_map(|((pin, to), m)| {
            let w = &self.sight.windows()[m.certain()?];
            if w.full_screen || pin.full_screen {
                return None; // The system has a scene of its own for that.
            }
            let from = w.frame;
            (!from.near(&to, TOLERANCE)).then(|| (pin.bundle_id.clone(), from, to))
        });
        let Some(scene) = Scene::new(windows.collect()) else { return false };
        self.sight.play_scene(&scene);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(windows: usize) -> Scene {
        let way = |i| {
            let i = i as f64;
            (format!("app {i}"), Rect::new(40. * i, 30. * i, 600., 400.), Rect::new(-2500. + 50. * i, 20., 900., 700.))
        };
        Scene::new((0..windows).map(way).collect()).unwrap()
    }

    #[test]
    fn icons_start_at_their_window_and_end_where_it_goes() {
        let scene = scene(6);
        for flight in &scene.flights {
            assert_eq!(flight.icon_at(0.), (flight.from, 0.));
            for time in [flight.lands(), scene.covers()] {
                let ((x, y), size) = flight.icon_at(time);
                let (to_x, to_y) = flight.to.center();
                assert!((x - to_x).hypot(y - to_y) < 1e-6 && (size - 1.).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn nothing_jumps_on_the_way() {
        let scene = scene(6);
        let frame = 1. / 240.;
        for flight in &scene.flights {
            let mut last = flight.icon_at(0.);
            for i in 1..=(scene.covers() / frame) as usize {
                let next = flight.icon_at(i as f64 * frame);
                let way = (next.0 .0 - last.0 .0).hypot(next.0 .1 - last.0 .1);
                assert!(way < 90. && (next.1 - last.1).abs() < 0.1, "{way} at {}", i as f64 * frame);
                last = next;
            }
        }
    }

    #[test]
    fn a_sheet_opens_only_after_the_landing_and_then_covers_the_whole_place() {
        let scene = scene(3);
        for flight in &scene.flights {
            assert_eq!(flight.sheet_at(flight.lands()), (Flight::ICON * 0.9, Flight::ICON * 0.9));
            assert_eq!(flight.sheet_at(scene.covers()), (flight.to.w, flight.to.h));
        }
    }

    #[test]
    fn one_icon_follows_the_other_and_many_do_not_take_longer_than_two_seconds() {
        for windows in [2, 6, 40] {
            let scene = scene(windows);
            assert!(scene.flights.windows(2).all(|f| f[0].lands() < f[1].lands()));
            assert!(scene.covers() < 2.);
        }
    }

    #[test]
    fn without_a_window_to_move_there_is_no_scene() {
        assert_eq!(Scene::new(vec![]), None);
    }
}
