//! Finds the open window that a pin stands for.

use crate::{Pin, PinId, Rect, Window, WindowId};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Match {
    /// Index into the scanned windows.
    On(usize),
    /// Index of another window of the same app. Titles change, so it may be the right one.
    Guess(usize),
    /// We know which window it is, but it is not on screen.
    Away,
    None,
}

impl Match {
    /// The scanned window to work with, sure or not.
    pub fn window(self) -> Option<usize> {
        match self {
            Match::On(i) | Match::Guess(i) => Some(i),
            Match::Away | Match::None => None,
        }
    }
}

/// Pairs pinned windows with open ones of the same app: the window we already know first,
/// then an exact title, then, as a guess, whichever is closest to its saved position.
pub fn match_windows(
    pins: &[(&Pin, Rect)],
    windows: &[Window],
    away: &[WindowId],
    known: &HashMap<PinId, WindowId>,
) -> Vec<Match> {
    let mut out = vec![Match::None; pins.len()];
    let mut taken = HashSet::new();
    for (i, (pin, _)) in pins.iter().enumerate() {
        let Some(id) = known.get(&pin.id) else { continue };
        if let Some(w) = windows.iter().position(|w| w.id == *id) {
            if taken.insert(w) {
                out[i] = Match::On(w);
            }
        } else if away.contains(id) {
            out[i] = Match::Away;
        }
    }
    for by_title in [true, false] {
        let mut pairs: Vec<(f64, usize, usize)> = vec![];
        for (i, (pin, target)) in pins.iter().enumerate() {
            for (j, w) in windows.iter().enumerate() {
                let title = !by_title || (!pin.title.is_empty() && pin.title == w.title);
                if out[i] == Match::None && !taken.contains(&j) && pin.bundle_id == w.bundle_id && title {
                    pairs.push((target.distance(&w.frame), i, j));
                }
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        for (_, i, j) in pairs {
            if out[i] == Match::None && taken.insert(j) {
                out[i] = if by_title { Match::On(j) } else { Match::Guess(j) };
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pin(id: &str, title: &str) -> Pin {
        Pin {
            id: id.into(),
            bundle_id: "app".into(),
            app: "App".into(),
            title: title.into(),
            monitor: "m".into(),
            rect: Rect::default(),
        }
    }
    fn win(id: u32, title: &str, x: f64) -> Window {
        Window { id: WindowId(id), bundle_id: "app".into(), app: "App".into(), title: title.into(), frame: at(x) }
    }
    fn at(x: f64) -> Rect {
        Rect::new(x, 0., 100., 100.)
    }

    #[test]
    fn title_wins_over_distance() {
        let (a, b) = (pin("a", "A"), pin("b", "B"));
        let w = [win(1, "B", 0.), win(2, "A", 500.)];
        let m = match_windows(&[(&a, at(0.)), (&b, at(500.))], &w, &[], &HashMap::new());
        assert_eq!(m, [Match::On(1), Match::On(0)]);
    }

    #[test]
    fn changed_titles_and_order_do_not_swap_windows() {
        let (a, b) = (pin("a", "A"), pin("b", "B"));
        let w = [win(1, "x", 510.), win(2, "y", 5.)];
        let m = match_windows(&[(&a, at(0.)), (&b, at(500.))], &w, &[], &HashMap::new());
        assert_eq!(m, [Match::Guess(1), Match::Guess(0)]);
    }

    #[test]
    fn a_known_window_elsewhere_is_not_replaced_by_another() {
        let a = pin("a", "A");
        let known = HashMap::from([(PinId::from("a"), WindowId(9))]);
        assert_eq!(match_windows(&[(&a, at(0.))], &[win(1, "A", 0.)], &[WindowId(9)], &known), [Match::Away]);
        assert_eq!(match_windows(&[(&a, at(0.))], &[win(1, "A", 0.)], &[], &known), [Match::On(0)]);
    }
}
