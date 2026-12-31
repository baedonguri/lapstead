//! When a restore shows where the windows go, and what is part of that.

mod common;

use common::*;
use lapstead_core::*;
use std::time::{Duration, Instant};
use std::{cell::RefCell, rc::Rc};

/// The apps of every scene that was shown.
fn scenes(w: &Rc<RefCell<World>>) -> Vec<Vec<String>> {
    let apps = |scene: &Scene| scene.flights.iter().map(|f| f.bundle_id.clone()).collect();
    w.borrow().scenes.iter().map(apps).collect()
}

#[test]
fn connecting_the_displays_shows_the_way_of_every_window_and_moves_them_unseen() {
    let (w, mut app, _) = away_from_office();
    plug_in(&w);
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { result: Restored { moved: 3, .. }, .. }), "{arrival:?}");
    assert_eq!(scenes(&w), [["chrome", "chrome", "slack"]]);
    let w = w.borrow();
    assert!(!w.is_covered && w.moves_covered >= 3);
    let to: Vec<Rect> = w.scenes[0].flights.iter().map(|f| f.to).collect();
    assert_eq!(to, w.windows.iter().map(|x| x.frame).collect::<Vec<_>>());
}

#[test]
fn only_windows_that_will_move_are_in_the_scene() {
    let (w, mut app, _) = office();
    app.displays_settled(AutoRestore::On);
    let home = frame(&w, 1);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    w.borrow_mut().windows[0].frame = home;
    // A window with another title in a new run is only a guess, and nothing moves it unasked.
    w.borrow_mut().windows[2].title = "random".into();
    w.borrow_mut().marks.clear();
    let mut app = restart(&w);
    app.start_as_arrival();
    plug_in(&w);
    app.displays_settled(AutoRestore::On);
    assert_eq!(scenes(&w), [["chrome"]]);
}

#[test]
fn there_is_no_scene_when_every_window_is_in_place() {
    let (w, mut app, _) = office();
    app.start_as_arrival();
    app.displays_settled(AutoRestore::On);
    assert_eq!(scenes(&w), Vec::<Vec<String>>::new());
}

#[test]
fn unplugging_a_display_shows_no_scene() {
    let (w, mut app) = start(two_monitors());
    let displays = w.borrow().displays.clone();
    w.borrow_mut().displays.truncate(1);
    app.refresh();
    make(&mut app, "Laptop", &[1]).unwrap();
    w.borrow_mut().displays = displays;
    app.displays_settled(AutoRestore::On);
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    w.borrow_mut().displays.pop();
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { result: Restored { moved: 1, .. }, .. }), "{arrival:?}");
    assert!(w.borrow().scenes.is_empty());
}

#[test]
fn one_of_two_identical_displays_that_leaves_is_not_a_new_one() {
    let twins = || vec![display(0, 0., 0., 1512., 982.), display(1, 1512., 0., 1920., 1080.)];
    let (w, mut app) = start(World { displays: twins(), ..two_monitors() });
    make(&mut app, "One", &[1]).unwrap();
    w.borrow_mut().displays.push(display(1, 3432., 0., 1920., 1080.));
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    w.borrow_mut().displays = twins();
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { .. }), "{arrival:?}");
    assert!(w.borrow().scenes.is_empty());
}

#[test]
fn a_restore_someone_asks_for_shows_no_scene() {
    let (w, mut app, id) = away_from_office();
    plug_in(&w);
    app.refresh();
    app.restore(&id).unwrap();
    scatter(&w);
    app.restore_in_use();
    assert!(w.borrow().scenes.is_empty());
}

#[test]
fn without_the_setting_the_windows_move_at_once() {
    let (w, mut app, _) = away_from_office();
    app.set_settings(Settings { animate: false, ..Settings::default() }).unwrap();
    plug_in(&w);
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { result: Restored { moved: 3, .. }, .. }), "{arrival:?}");
    assert!(w.borrow().scenes.is_empty());
}

#[test]
fn nobody_is_shown_a_scene_behind_the_lock_screen() {
    for locked in [false, true] {
        let (w, mut app, _) = away_from_office();
        let mut now = Instant::now();
        let mut automation = Automation::new(&mut app, false, now);
        automation.on(&mut app, Event::Waited, now);
        if locked {
            automation.on(&mut app, Event::Power(Power::Locked), now);
        }
        plug_in(&w);
        automation.on(&mut app, Event::DisplaysChanged, now);
        now += Duration::from_secs(3);
        let effects = automation.on(&mut app, Event::Waited, now).effects;
        assert!(matches!(&effects[..], [_, Effect::Arrived(Arrival::Restored { .. })]), "{effects:?}");
        assert_eq!(w.borrow().scenes.len(), usize::from(!locked));
    }
}

#[test]
fn a_display_lost_during_the_restore_leaves_nothing_covered() {
    let (w, mut app, _) = away_from_office();
    plug_in(&w);
    let moves = w.borrow().moves;
    w.borrow_mut().unplug_after = Some(moves + 1);
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { result: Restored { interrupted: true, .. }, .. }), "{arrival:?}");
    assert!(w.borrow().scenes.len() == 1 && !w.borrow().is_covered);
}

#[test]
fn unplugging_during_a_restore_does_not_end_in_another_scene() {
    // Desk is the laptop with one display, Office the same with another one.
    let (w, mut app) = start(two_monitors());
    make(&mut app, "Desk", &[1]).unwrap();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.push(display(2, 3432., 0., 1920., 1080.));
    app.refresh();
    make(&mut app, "Office", &[1, 2, 3]).unwrap();
    scatter(&w);
    let moves = w.borrow().moves;
    w.borrow_mut().unplug_after = Some(moves + 1);
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { result: Restored { interrupted: true, .. }, .. }), "{arrival:?}");
    assert_eq!(w.borrow().scenes.len(), 1);

    // The other one went away, so nothing was connected.
    scatter(&w);
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { .. }), "{arrival:?}");
    assert_eq!(w.borrow().scenes.len(), 1, "a scene for a display that went away");
}

#[test]
fn turning_the_mac_on_at_the_desk_shows_the_scene_and_with_the_laptop_alone_it_does_not() {
    for (displays, scenes) in [(2, 1), (1, 0)] {
        let (w, mut app) = start(two_monitors());
        w.borrow_mut().displays.truncate(displays);
        app.refresh();
        make(&mut app, "Here", &[1]).unwrap();
        scatter(&w);
        app.start_as_arrival();
        let arrival = app.displays_settled(AutoRestore::On);
        assert!(matches!(arrival, Arrival::Restored { result: Restored { moved: 1, .. }, .. }), "{arrival:?}");
        assert_eq!(w.borrow().scenes.len(), scenes);
    }
}
