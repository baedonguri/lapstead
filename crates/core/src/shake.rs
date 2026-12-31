//! Tells whether a window that is dragged is shaken from side to side.

use std::time::Duration;

/// How far the mouse has to go before the way back counts as a turn, in points.
const SWING: f64 = 80.;
/// How often it has to turn within which time. Someone who only looks for a place does it slower or less often.
const TURNS: usize = 4;
const WITHIN: Duration = Duration::from_millis(900);

/// The way of the mouse since the drag began, as far as shaking needs it.
#[derive(Default)]
pub(crate) struct Shake {
    /// Where the mouse turned last, or began.
    turned_at: Option<(f64, f64)>,
    /// The farthest it has gone from there.
    farthest: (f64, f64),
    turns: Vec<Duration>,
    is_over: bool,
}

impl Shake {
    /// Answers whether this makes it a shake, which it does once in a drag.
    pub fn add(&mut self, at: Duration, mouse: (f64, f64)) -> bool {
        let Some(start) = self.turned_at else {
            (self.turned_at, self.farthest) = (Some(mouse), mouse);
            return false;
        };
        let way = self.farthest.0 - start.0;
        if (mouse.0 - start.0).abs() > way.abs() && (mouse.0 - start.0) * way >= 0. {
            self.farthest = mouse;
            return false;
        }
        let back = (mouse.0 - self.farthest.0).abs();
        if way.abs() < SWING || back < SWING {
            if way.abs() < SWING && back >= SWING {
                (self.turned_at, self.farthest) = (Some(self.farthest), mouse); // It began the other way.
            }
            return false;
        }
        let is_flat = way.abs() > 2. * (self.farthest.1 - start.1).abs();
        (self.turned_at, self.farthest) = (Some(self.farthest), mouse);
        self.turns.retain(|turn| is_flat && at.saturating_sub(*turn) <= WITHIN);
        self.turns.push(at);
        let is_shaken = self.turns.len() >= TURNS && !self.is_over;
        self.is_over |= is_shaken;
        is_shaken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How often a way counts as a shake. It goes through the points, each as long after the last one as given.
    fn shakes(points: &[(f64, f64)], each: u64) -> usize {
        let mut shake = Shake::default();
        let mut count = 0;
        let mut at = Duration::ZERO;
        for ends in points.windows(2) {
            for step in 1..=10 {
                let part = f64::from(step) / 10.;
                let between = |a: f64, b: f64| a + (b - a) * part;
                at += Duration::from_millis(each / 10);
                let mouse = (between(ends[0].0, ends[1].0), between(ends[0].1, ends[1].1));
                count += usize::from(shake.add(at, mouse));
            }
        }
        count
    }

    /// From side to side this often.
    fn sides(times: usize, width: f64, height: f64) -> Vec<(f64, f64)> {
        (0..=times).map(|i| if i % 2 == 0 { (500., 500.) } else { (500. + width, 500. + height) }).collect()
    }

    #[test]
    fn from_side_to_side_and_back_is_a_shake_and_only_once_in_a_drag() {
        assert_eq!(shakes(&sides(6, 150., 10.), 140), 1);
        assert_eq!(shakes(&sides(6, -150., 10.), 140), 1);
        assert_eq!(shakes(&sides(30, 150., 10.), 140), 1);
    }

    #[test]
    fn changing_ones_mind_is_no_shake() {
        assert_eq!(shakes(&sides(3, 400., 0.), 140), 0, "there, back and there again");
        assert_eq!(shakes(&sides(12, 400., 0.), 350), 0, "slowly");
    }

    #[test]
    fn a_trembling_hand_is_no_shake() {
        assert_eq!(shakes(&sides(40, 40., 0.), 60), 0);
    }

    #[test]
    fn up_and_down_or_across_is_no_shake() {
        assert_eq!(shakes(&sides(12, 5., 200.), 140), 0);
        assert_eq!(shakes(&sides(12, 150., 150.), 140), 0);
    }

    #[test]
    fn a_shake_counts_after_a_long_drag_too() {
        let mut way = vec![(-900., 200.), (500., 500.)];
        way.extend(sides(7, 150., 10.));
        assert_eq!(shakes(&way, 140), 1);
    }
}
