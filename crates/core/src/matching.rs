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

    /// The scanned window, unless it is a guess.
    pub fn certain(self) -> Option<usize> {
        match self {
            Match::On(i) => Some(i),
            Match::Guess(_) | Match::Away | Match::None => None,
        }
    }
}

/// Pairs pinned windows with open ones of the same app. In this order: the window we already know, the same
/// title, the same title with another count of unread things, and, as a guess, whichever is closest to its
/// saved position.
pub fn match_windows(
    pins: &[(&Pin, Rect)],
    windows: &[Window],
    away: &[WindowId],
    known: &HashMap<PinId, WindowId>,
) -> Vec<Match> {
    let mut pairing = Pairing { pins, windows, out: vec![Match::None; pins.len()], taken: HashSet::new() };
    for (i, (pin, _)) in pins.iter().enumerate() {
        let Some(id) = known.get(&pin.id) else { continue };
        if let Some(j) = windows.iter().position(|w| w.id == *id) {
            pairing.pair(i, j, Match::On);
        } else if away.contains(id) {
            pairing.out[i] = Match::Away;
        }
    }
    for (i, j) in pairing.closest_first(|pin, w| !pin.title.is_empty() && pin.title == w.title) {
        pairing.pair(i, j, Match::On);
    }
    for (i, j) in pairing.without_rivals(|pin, w| same_but_for_count(&pin.title, &w.title)) {
        pairing.pair(i, j, Match::On);
    }
    for (i, j) in pairing.closest_first(|_, _| true) {
        pairing.pair(i, j, Match::Guess);
    }
    pairing.out
}

/// The pairs found so far. A pin and a window are named by their index.
struct Pairing<'a> {
    pins: &'a [(&'a Pin, Rect)],
    windows: &'a [Window],
    out: Vec<Match>,
    taken: HashSet<usize>,
}

impl Pairing<'_> {
    /// Does nothing when one of the two has its partner already.
    fn pair(&mut self, pin: usize, window: usize, how: fn(usize) -> Match) {
        if self.out[pin] == Match::None && self.taken.insert(window) {
            self.out[pin] = how(window);
        }
    }

    /// Every pin and window of the same app that are both still free and fit.
    fn free(&self, fits: impl Fn(&Pin, &Window) -> bool) -> Vec<(usize, usize)> {
        let mut pairs = vec![];
        for (i, (pin, _)) in self.pins.iter().enumerate().filter(|(i, _)| self.out[*i] == Match::None) {
            for (j, w) in self.windows.iter().enumerate().filter(|(j, _)| !self.taken.contains(j)) {
                if pin.bundle_id == w.bundle_id && fits(pin, w) {
                    pairs.push((i, j));
                }
            }
        }
        pairs
    }

    fn closest_first(&self, fits: impl Fn(&Pin, &Window) -> bool) -> Vec<(usize, usize)> {
        let mut pairs = self.free(fits);
        let distance = |(i, j): &(usize, usize)| self.pins[*i].1.distance(&self.windows[*j].frame);
        pairs.sort_by(|a, b| distance(a).total_cmp(&distance(b)).then(a.cmp(b)));
        pairs
    }

    /// Only pairs where neither side fits anyone else.
    fn without_rivals(&self, fits: impl Fn(&Pin, &Window) -> bool) -> Vec<(usize, usize)> {
        let pairs = self.free(fits);
        let alone = |(i, j): &&(usize, usize)| pairs.iter().filter(|(a, b)| a == i || b == j).count() == 1;
        pairs.iter().filter(alone).copied().collect()
    }
}

/// Whether two titles differ at most in what an app puts in front while it runs, as in "(3) Inbox" or
/// "● main.rs". Anywhere else a number in brackets may name another document, such as "Budget (2025)".
fn same_but_for_count(a: &str, b: &str) -> bool {
    let (a, b) = (without_count(a), without_count(b));
    !a.is_empty() && a == b
}

fn without_count(title: &str) -> &str {
    match title.split_once(' ') {
        Some((first, rest)) if is_count(first) || matches!(first, "•" | "●") => rest,
        _ => title,
    }
}

/// Such as "(3)" or "(99+)". Four digits are more likely a year.
fn is_count(word: &str) -> bool {
    let Some(inside) = word.strip_prefix('(').and_then(|rest| rest.strip_suffix(')')) else { return false };
    let digits = inside.strip_suffix('+').unwrap_or(inside);
    (1..=3).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_digit())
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
            full_screen: false,
        }
    }
    fn win(id: u32, title: &str, x: f64) -> Window {
        Window {
            id: WindowId(id),
            mark: None,
            bundle_id: "app".into(),
            app: "App".into(),
            title: title.into(),
            frame: at(x),
            full_screen: false,
        }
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

    #[test]
    fn another_count_of_unread_messages_is_the_same_window() {
        let (a, b) = (pin("a", "(3) Inbox"), pin("b", "(1) Chat"));
        let w = [win(1, "(99+) Chat", 0.), win(2, "(12) Inbox", 500.)];
        let m = match_windows(&[(&a, at(0.)), (&b, at(500.))], &w, &[], &HashMap::new());
        assert_eq!(m, [Match::On(1), Match::On(0)]);
    }

    #[test]
    fn titles_that_fit_two_windows_or_two_pins_are_only_a_guess() {
        let (a, b) = (pin("a", "(1) Chat"), pin("b", "(2) Chat"));
        let two = [win(1, "Chat", 0.), win(2, "(3) Chat", 500.)];
        let m = match_windows(&[(&a, at(0.))], &two, &[], &HashMap::new());
        assert_eq!(m, [Match::Guess(0)]);
        let m = match_windows(&[(&a, at(0.)), (&b, at(500.))], &two[..1], &[], &HashMap::new());
        assert_eq!(m, [Match::Guess(0), Match::None]);
    }

    #[test]
    fn only_a_count_or_a_dot_in_front_is_ignored() {
        for (a, b) in [("● main.rs", "main.rs"), ("(3) 받은편지함", "받은편지함"), ("(1) Chat", "(99+) Chat")]
        {
            assert!(same_but_for_count(a, b), "{a}, {b}");
        }
        let documents = [
            ("Budget (2024) - Excel", "Budget (2025) - Excel"),
            ("(2024) Budget", "(2025) Budget"),
            ("Report (1)", "Report"),
            ("Chapter 1", "Chapter 2"),
            ("(b) Plan", "Plan"),
            ("(3)", "(4)"),
            ("", ""),
        ];
        for (a, b) in documents {
            assert!(!same_but_for_count(a, b), "{a}, {b}");
        }
    }
}
