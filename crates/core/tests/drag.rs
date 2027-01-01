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
    /// The time of the mouse.
    at: Duration,
}

impl Hand {
    fn new((w, mut app): (Rc<RefCell<World>>, App<Fake, Fake>)) -> Self {
        app.set_settings(Settings { throw: true, ..Settings::default() }).unwrap();
        let now = Instant::now();
        let mut automation = Automation::new(&mut app, false, now);
        automation.on(&mut app, Event::Watching(false), now);
        automation.on(&mut app, Event::Waited, now);
        Self { w, app, automation, now, at: Duration::ZERO }
    }

    fn at_office() -> Self {
        let (w, app, _) = office();
        scatter(&w);
        Self::new((w, app))
    }

    fn hold(&self, id: u32) -> Hold {
        let w = self.w.borrow();
        let window = w.windows.iter().find(|x| x.id.0 == id).unwrap();
        // By the middle of its title bar.
        let mouse = (window.frame.x + window.frame.w / 2., window.frame.y + 10.);
        Hold { window: window.mark.clone().unwrap(), frame: window.frame, mouse, at: self.at }
    }

    /// Moves a window by hand, so that its top left corner is there, and rests.
    fn drag(&mut self, id: u32, (x, y): (f64, f64)) {
        for window in self.w.borrow_mut().windows.iter_mut().filter(|window| window.id.0 == id) {
            (window.frame.x, window.frame.y) = (x, y);
        }
        self.at += Duration::from_secs(1);
        let hold = self.hold(id);
        self.automation.on(&mut self.app, Event::Dragged(hold), self.now);
    }

    /// Lets go of a window that moves this far every 8 milliseconds.
    fn throw(&mut self, id: u32, (x, y): (f64, f64)) -> Reaction {
        for _ in 0..12 {
            for window in self.w.borrow_mut().windows.iter_mut().filter(|window| window.id.0 == id) {
                (window.frame.x, window.frame.y) = (window.frame.x + x, window.frame.y + y);
            }
            self.at += Duration::from_millis(8);
            let hold = self.hold(id);
            self.automation.on(&mut self.app, Event::Dragged(hold), self.now);
        }
        self.drop(id)
    }

    /// Moves a window from side to side. Answers with everything that was told.
    fn shake(&mut self, id: u32) -> Vec<Effect> {
        let mut told = vec![];
        for step in 0..60 {
            let x = if step / 10 % 2 == 0 { 15. } else { -15. };
            for window in self.w.borrow_mut().windows.iter_mut().filter(|window| window.id.0 == id) {
                window.frame.x += x;
            }
            self.at += Duration::from_millis(12);
            let hold = self.hold(id);
            told.extend(self.automation.on(&mut self.app, Event::Dragged(hold), self.now).effects);
        }
        told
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
fn a_window_that_was_moved_on_before_the_drop_was_heard_of_stays_there() {
    for is_shaken in [false, true] {
        let mut hand = Hand::at_office();
        hand.app.set_settings(Settings { shake: true, ..Settings::default() }).unwrap();
        hand.drag(1, (900., 500.));
        if is_shaken {
            hand.shake(1);
        }
        hand.drag(1, (130., 150.));
        let drop = hand.hold(1);
        let moved_on = Rect::new(700., 450., 500., 300.);
        hand.w.borrow_mut().windows[0].frame = moved_on;
        let before = hand.app.last_change();
        hand.automation.on(&mut hand.app, Event::Dropped(drop), hand.now);
        assert_eq!((frame(&hand.w, 1), hand.app.last_change()), (moved_on, before));
    }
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
    let second = make(&mut hand.app, "Second", &[2]).unwrap();
    hand.app.set_preferred(&second, false).unwrap();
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
fn windows_are_watched_only_while_a_setting_needs_it() {
    let (w, mut app, _) = office();
    assert!(w.borrow().drags_watched);
    app.set_settings(Settings { magnet: false, throw: true, ..Settings::default() }).unwrap();
    assert!(w.borrow().drags_watched, "windows can still be thrown");
    app.set_settings(Settings { magnet: false, shake: true, ..Settings::default() }).unwrap();
    assert!(w.borrow().drags_watched);
    app.set_settings(Settings { magnet: false, ..Settings::default() }).unwrap();
    assert!(!w.borrow().drags_watched);
    let mut app = restart(&w);
    assert!(!w.borrow().drags_watched);
    w.borrow_mut().disk_full = true;
    app.set_settings(Settings::default()).unwrap_err();
    assert!(!w.borrow().drags_watched);
}

/// The display above the laptop, without its menu bar.
const ABOVE: Rect = Rect::new(-1158., -2135., 3840., 2135.);

#[test]
fn a_thrown_window_goes_to_its_saved_position_on_that_display() {
    let mut hand = Hand::at_office();
    hand.drag(3, (600., 500.));
    let reaction = hand.throw(3, (1., -20.));
    assert!(reaction.look);
    let home = Rect::new(50., -1500., 600., 400.);
    assert_eq!(frame(&hand.w, 3), home);
    let dropped = Rect::new(612., 260., 500., 300.);
    assert_eq!(hand.w.borrow().streaks, [Streak { from: dropped, to: home }]);
    hand.app.undo().unwrap();
    assert_eq!(frame(&hand.w, 3), dropped, "one undo takes it back");
}

#[test]
fn a_thrown_window_goes_on_though_it_was_a_little_ahead_of_the_report() {
    for (ahead, is_thrown) in [(50., true), (300., false)] {
        let mut hand = Hand::at_office();
        hand.drag(3, (600., 500.));
        for _ in 0..12 {
            hand.w.borrow_mut().windows[2].frame.y -= 20.;
            hand.at += Duration::from_millis(8);
            let hold = hand.hold(3);
            hand.automation.on(&mut hand.app, Event::Dragged(hold), hand.now);
        }
        let drop = hand.hold(3);
        hand.w.borrow_mut().windows[2].frame.y -= ahead;
        assert_eq!(hand.automation.on(&mut hand.app, Event::Dropped(drop), hand.now).look, is_thrown);
    }
}

#[test]
fn a_thrown_window_without_a_saved_position_there_keeps_its_share_of_the_display() {
    let mut hand = Hand::at_office();
    // The left half of the laptop, whose saved position is on the laptop too.
    hand.w.borrow_mut().windows[0].frame = Rect::new(0., 25., 756., 957.);
    hand.drag(1, (4., 25.));
    hand.drag(1, (300., 500.));
    hand.throw(1, (0., -20.));
    let share = Rect::new(4., 25., 756., 957.).ratio_of(&Rect::new(0., 25., 1512., 957.));
    assert_eq!(frame(&hand.w, 1), share.from_ratio(&ABOVE));
}

#[test]
fn a_window_that_no_layout_knows_can_be_thrown_too() {
    let (w, app) = start(two_monitors());
    let mut hand = Hand::new((w, app));
    hand.drag(1, (100., 400.));
    hand.throw(1, (0., -20.));
    assert!(ABOVE.contains(frame(&hand.w, 1).center()));
}

#[test]
fn a_throw_to_where_no_display_is_does_nothing() {
    let mut hand = Hand::at_office();
    hand.drag(3, (600., 200.));
    assert_eq!(hand.throw(3, (0., 20.)), Reaction::default());
    assert_eq!(frame(&hand.w, 3), Rect::new(600., 440., 500., 300.));
    assert!(hand.w.borrow().streaks.is_empty());
}

#[test]
fn a_window_let_go_of_slowly_stays() {
    let mut hand = Hand::at_office();
    hand.drag(3, (600., 500.));
    assert_eq!(hand.throw(3, (0., -8.)), Reaction::default());
}

#[test]
fn a_saved_position_that_shines_strong_catches_a_window_before_it_flies_by() {
    let mut hand = Hand::at_office();
    hand.drag(1, (110., 360.));
    hand.throw(1, (0., -20.));
    assert_eq!(frame(&hand.w, 1), HOME);
    assert!(hand.w.borrow().streaks.is_empty());
}

#[test]
fn each_of_the_two_works_without_the_other() {
    let mut hand = Hand::at_office();
    hand.app.set_settings(Settings::default()).unwrap();
    hand.drag(3, (600., 500.));
    assert_eq!(hand.throw(3, (0., -20.)), Reaction::default());

    hand.app.set_settings(Settings { magnet: false, throw: true, ..Settings::default() }).unwrap();
    hand.drag(1, (900., 500.));
    hand.drag(1, (130., 150.));
    assert_eq!((hand.glow(), hand.drop(1)), (None, Reaction::default()));
    hand.drag(3, (600., 500.));
    assert!(hand.throw(3, (0., -20.)).look);
}

#[test]
fn a_thrown_window_that_refuses_to_move_leaves_no_light() {
    let mut hand = Hand::at_office();
    hand.w.borrow_mut().stuck.push(3);
    hand.drag(3, (600., 500.));
    assert_eq!(hand.throw(3, (0., -20.)), Reaction::default());
    assert!(hand.w.borrow().streaks.is_empty());
}

fn with_shaking(mut hand: Hand) -> Hand {
    hand.app.set_settings(Settings { shake: true, ..Settings::default() }).unwrap();
    hand
}

#[test]
fn shaking_a_window_restores_the_others_at_once_and_this_one_when_it_is_dropped() {
    let mut hand = with_shaking(Hand::at_office());
    hand.drag(1, (600., 500.));
    let told = hand.shake(1);
    assert!(
        matches!(&told[..], [Effect::Arrived(Arrival::Restored { result: Restored { moved: 2, .. }, .. })]),
        "{told:?}"
    );
    assert_eq!(frame(&hand.w, 2), Rect::new(-1000., -2000., 600., 400.));
    assert_eq!(frame(&hand.w, 1).y, 500., "the mouse still has it");
    assert_eq!(hand.glow(), Some(Glow { place: HOME, is_near: true }));
    assert!(hand.drop(1).look);
    assert_eq!(frame(&hand.w, 1), HOME);
}

#[test]
fn one_undo_takes_back_everything_after_a_shake() {
    let mut hand = with_shaking(Hand::at_office());
    hand.drag(1, (600., 500.));
    hand.shake(1);
    let dropped = frame(&hand.w, 1);
    hand.drop(1);
    hand.app.undo().unwrap();
    let others = [Rect::new(210., 200., 500., 300.), Rect::new(220., 200., 500., 300.)];
    assert_eq!(frames(&hand.w), [dropped, others[0], others[1]]);
}

#[test]
fn a_window_without_a_saved_position_can_be_shaken_and_stays_where_it_is_dropped() {
    let mut hand = with_shaking(Hand::at_office());
    hand.w.borrow_mut().windows.push(window(9, "notes", "New", 500., 500.));
    hand.drag(9, (500., 500.));
    assert_eq!(hand.shake(9).len(), 1);
    let dropped = frame(&hand.w, 9);
    // The mouse is still fast, but that is from the shake.
    assert_eq!(hand.drop(9), Reaction::default());
    assert_eq!((frame(&hand.w, 1), frame(&hand.w, 9)), (HOME, dropped));
}

#[test]
fn a_shaken_window_goes_home_even_when_all_others_were_in_place() {
    let (w, app, _) = office();
    let mut hand = with_shaking(Hand::new((w, app)));
    hand.drag(1, (600., 500.));
    assert_eq!(hand.shake(1), []);
    let dropped = frame(&hand.w, 1);
    hand.drop(1);
    assert_eq!(frame(&hand.w, 1), HOME);
    hand.app.undo().unwrap();
    assert_eq!(frame(&hand.w, 1), dropped);
}

#[test]
fn shaking_does_nothing_until_it_is_turned_on() {
    let mut hand = Hand::at_office();
    hand.drag(1, (600., 500.));
    assert_eq!(hand.shake(1), []);
    assert_ne!(frame(&hand.w, 2), Rect::new(-1000., -2000., 600., 400.));
}

#[test]
fn shaking_on_displays_without_a_workspace_offers_to_save_one() {
    let (w, app) = start(two_monitors());
    let mut hand = with_shaking(Hand::new((w, app)));
    hand.drag(1, (600., 500.));
    assert_eq!(hand.shake(1), [Effect::OfferToSave]);
}
