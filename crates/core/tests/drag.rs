//! What happens to a window that the person moves with the mouse.

mod common;

use common::*;
use lapstead_core::*;
use std::time::{Duration, Instant};
use std::{cell::RefCell, rc::Rc};

/// An office with the windows out of place, and what decides about them.
struct Hand {
    w: Rc<RefCell<World>>,
    app: App<Fake, Fake>,
    automation: Automation,
    now: Instant,
}

impl Hand {
    fn new((w, mut app): (Rc<RefCell<World>>, App<Fake, Fake>)) -> Self {
        let now = Instant::now();
        let mut automation = Automation::new(&mut app, false, now);
        automation.on(&mut app, Event::Watching(false), now);
        automation.on(&mut app, Event::Waited, now);
        Self { w, app, automation, now }
    }

    fn at_office() -> Self {
        let (w, app, _) = office();
        scatter(&w);
        Self::new((w, app))
    }

    fn hold(&self, id: u32) -> Hold {
        let w = self.w.borrow();
        let window = w.windows.iter().find(|x| x.id.0 == id).unwrap();
        Hold { window: window.mark.clone().unwrap(), frame: window.frame }
    }

    /// Moves a window by hand, so that its top left corner is there.
    fn drag(&mut self, id: u32, (x, y): (f64, f64)) {
        for window in self.w.borrow_mut().windows.iter_mut().filter(|window| window.id.0 == id) {
            (window.frame.x, window.frame.y) = (x, y);
        }
        let hold = self.hold(id);
        self.automation.on(&mut self.app, Event::Dragged(hold), self.now);
    }

    fn drop(&mut self, id: u32) -> Reaction {
        let hold = self.hold(id);
        self.automation.on(&mut self.app, Event::Dropped(hold), self.now)
    }

    fn glow(&self) -> Option<Glow> {
        self.w.borrow().glow
    }
}

/// Where the first window belongs in the office.
const HOME: Rect = Rect::new(100., 100., 600., 400.);

#[test]
fn the_saved_position_lights_up_and_stronger_when_the_window_comes_close() {
    let mut hand = Hand::at_office();
    hand.drag(1, (900., 500.));
    assert_eq!(hand.glow(), Some(Glow { place: HOME, is_near: false }));
    hand.drag(1, (150., 140.));
    assert_eq!(hand.glow(), Some(Glow { place: HOME, is_near: true }));
    hand.drag(1, (300., 140.));
    assert_eq!(hand.glow(), Some(Glow { place: HOME, is_near: false }));
    hand.drop(1);
    assert_eq!(hand.glow(), None);
}

#[test]
fn a_window_dropped_close_to_its_saved_position_goes_there_and_undo_puts_it_back_where_it_was_dropped() {
    let mut hand = Hand::at_office();
    hand.drag(1, (900., 500.));
    hand.drag(1, (130., 150.));
    let dropped = frame(&hand.w, 1);
    assert!(hand.drop(1).look);
    assert_eq!(frame(&hand.w, 1), HOME);
    hand.app.undo().unwrap();
    assert_eq!(frame(&hand.w, 1), dropped);
}

#[test]
fn a_window_dropped_anywhere_else_stays_there_and_leaves_nothing_to_undo() {
    let mut hand = Hand::at_office();
    let before = hand.app.last_change();
    hand.drag(1, (900., 500.));
    let dropped = frame(&hand.w, 1);
    assert_eq!(hand.drop(1), Reaction::default());
    assert_eq!((frame(&hand.w, 1), hand.app.last_change()), (dropped, before));
}

#[test]
fn the_last_moment_counts_even_when_it_was_not_reported_before_the_drop() {
    let mut hand = Hand::at_office();
    hand.drag(1, (900., 500.));
    hand.w.borrow_mut().windows[0].frame = Rect::new(120., 110., 500., 300.);
    hand.drop(1);
    assert_eq!(frame(&hand.w, 1), HOME);
}

#[test]
fn a_window_in_its_place_can_be_moved_a_little_until_it_was_away_once() {
    let (w, app, _) = office();
    let mut hand = Hand::new((w, app));
    hand.drag(1, (110., 100.));
    hand.drag(1, (140., 120.));
    assert_eq!(hand.glow(), Some(Glow { place: HOME, is_near: false }));
    hand.drop(1);
    assert_eq!(frame(&hand.w, 1), Rect::new(140., 120., 600., 400.));

    hand.drag(1, (500., 120.));
    hand.drag(1, (140., 120.));
    hand.drop(1);
    assert_eq!(frame(&hand.w, 1), HOME);
}

#[test]
fn a_large_window_is_in_reach_with_its_middle_too() {
    let mut hand = Hand::at_office();
    hand.w.borrow_mut().windows[0].frame = Rect::new(0., 0., 1000., 800.);
    hand.drag(1, (900., 500.));
    hand.drag(1, (-100., -100.));
    assert!(hand.glow().unwrap().is_near);
}

#[test]
fn a_small_window_in_the_middle_of_its_large_place_stays_small() {
    let mut hand = Hand::at_office();
    hand.w.borrow_mut().windows[0].frame = Rect::new(0., 0., 200., 100.);
    hand.drag(1, (900., 700.));
    hand.drag(1, (300., 250.)); // Its middle is that of the place.
    assert!(!hand.glow().unwrap().is_near);
    hand.drop(1);
    assert_eq!(frame(&hand.w, 1), Rect::new(300., 250., 200., 100.));
}

#[test]
fn a_drag_whose_end_nobody_saw_moves_nothing_and_leaves_no_light() {
    for end in [Event::DragLost, Event::Power(Power::Locked), Event::Power(Power::Sleeping)] {
        let mut hand = Hand::at_office();
        hand.drag(1, (900., 500.));
        hand.drag(1, (130., 150.));
        let left = frame(&hand.w, 1);
        hand.automation.on(&mut hand.app, end, hand.now);
        assert_eq!((frame(&hand.w, 1), hand.glow()), (left, None));
        hand.drop(1); // The report of the drop may still come after unlocking.
        assert_eq!((frame(&hand.w, 1), hand.glow()), (left, None));
    }
}

#[test]
fn turning_the_setting_off_during_a_drag_puts_the_light_out() {
    let mut hand = Hand::at_office();
    hand.drag(1, (900., 500.));
    hand.app.set_settings(Settings { magnet: false, ..Settings::default() }).unwrap();
    assert_eq!(hand.glow(), None);
}

#[test]
fn nothing_lights_up_for_a_window_without_a_saved_position_or_one_that_is_only_a_guess() {
    let mut hand = Hand::at_office();
    hand.w.borrow_mut().windows.push(window(9, "notes", "New", 500., 500.));
    hand.drag(9, (100., 100.));
    assert_eq!((hand.glow(), hand.drop(9)), (None, Reaction::default()));

    // A window with another title in a new run is only a guess.
    hand.w.borrow_mut().windows[2].title = "random".into();
    hand.w.borrow_mut().marks.clear();
    let app = restart(&hand.w);
    let mut hand = Hand::new((hand.w, app));
    hand.drag(103, (0., 0.));
    assert_eq!(hand.glow(), None);
}

#[test]
fn nothing_lights_up_while_only_the_person_knows_which_layout_is_in_use() {
    let mut hand = Hand::at_office();
    make(&mut hand.app, "Second", &[2]).unwrap();
    hand.drag(1, (900., 500.));
    assert_eq!(hand.glow(), None);
}

#[test]
fn another_window_starts_over_when_the_drop_was_not_reported() {
    let mut hand = Hand::at_office();
    hand.drag(1, (900., 500.));
    hand.drag(3, (900., 500.));
    assert_eq!(hand.glow().unwrap().place, Rect::new(50., -1500., 600., 400.));
    hand.drop(3);
    assert_eq!(hand.glow(), None);
}

#[test]
fn the_light_is_only_drawn_when_it_changes() {
    let mut hand = Hand::at_office();
    for step in 0..50 {
        hand.drag(1, (900. - f64::from(step), 500.));
    }
    assert_eq!(hand.w.borrow().glows_drawn, 1);
}

#[test]
fn a_display_that_goes_away_during_the_drag_leaves_the_window_alone() {
    let mut hand = Hand::at_office();
    hand.drag(1, (900., 500.));
    hand.drag(1, (130., 150.));
    let dropped = frame(&hand.w, 1);
    hand.w.borrow_mut().displays.pop();
    hand.drop(1);
    assert_eq!((frame(&hand.w, 1), hand.glow()), (dropped, None));
}

#[test]
fn a_window_that_refuses_to_move_leaves_nothing_to_undo() {
    let mut hand = Hand::at_office();
    let before = hand.app.last_change();
    hand.w.borrow_mut().stuck.push(1);
    hand.drag(1, (900., 500.));
    hand.drag(1, (130., 150.));
    hand.drop(1);
    assert_eq!(hand.app.last_change(), before);
}

#[test]
fn a_window_that_just_went_with_its_display_is_not_pulled_out_of_the_hand() {
    let mut hand = Hand::at_office();
    let layout = hand.app.state().layouts.iter().find(|l| l.saved).unwrap().id.clone();
    hand.app.arrange(&layout, &origins(&[("builtin", 0., 0.), ("1:1:0", 0., -2160.)])).unwrap();
    hand.automation.on(&mut hand.app, Event::Requested, hand.now);
    hand.drag(1, (900., 500.));
    hand.now += Duration::from_secs(1);
    hand.automation.on(&mut hand.app, Event::Waited, hand.now);
    hand.app.refresh();
    assert_eq!(frame(&hand.w, 1), Rect::new(900., 500., 600., 400.));
}

#[test]
fn windows_are_watched_only_while_the_setting_is_on() {
    let (w, mut app, _) = office();
    assert!(w.borrow().drags_watched);
    let off = Settings { magnet: false, ..Settings::default() };
    app.set_settings(off).unwrap();
    assert!(!w.borrow().drags_watched);
    let mut app = restart(&w);
    assert!(!w.borrow().drags_watched);
    w.borrow_mut().disk_full = true;
    app.set_settings(Settings::default()).unwrap_err();
    assert!(!w.borrow().drags_watched);
}
