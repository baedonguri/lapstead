//! Windows in full screen: they are saved that way, and go back to it on their display.

mod common;
use common::*;
use lapstead_core::*;
use std::{
    cell::RefCell,
    rc::Rc,
    time::{Duration, Instant},
};

type Desk = (Rc<RefCell<World>>, App<Fake, Fake>, LayoutId);

const LAPTOP: Rect = Rect::new(0., 0., 1512., 982.);
const EXTERNAL: Rect = Rect::new(-1158., -2160., 3840., 2160.);

/// What the person does with the green button.
fn fill(w: &Rc<RefCell<World>>, id: u32, display: Rect) {
    let mut w = w.borrow_mut();
    let window = w.windows.iter_mut().find(|x| x.id.0 == id).unwrap();
    (window.frame, window.full_screen) = (display, true);
}

/// What the person does with the green button once more.
fn shrink(w: &Rc<RefCell<World>>, id: u32, to: Rect) {
    let mut w = w.borrow_mut();
    let window = w.windows.iter_mut().find(|x| x.id.0 == id).unwrap();
    (window.frame, window.full_screen) = (to, false);
}

/// Where a window is, and whether in full screen.
fn place(w: &Rc<RefCell<World>>, id: u32) -> (Rect, bool) {
    let w = w.borrow();
    let window = w.windows.iter().find(|x| x.id.0 == id).unwrap();
    (window.frame, window.full_screen)
}

/// Slack is saved in full screen on the external display, and the others as ordinary windows.
fn desk() -> Desk {
    let (w, mut app) = start(two_monitors());
    fill(&w, 3, EXTERNAL);
    app.refresh();
    let id = make(&mut app, "Office", &[1, 2, 3]).unwrap();
    (w, app, id)
}

fn pin_of(app: &mut App<Fake, Fake>, id: &LayoutId, bundle: &str) -> PinView {
    let layout = app.state().layouts.into_iter().find(|l| l.id == *id).unwrap();
    layout.pins.into_iter().find(|p| p.bundle_id == bundle).unwrap()
}

#[test]
fn a_window_in_full_screen_is_saved_that_way() {
    let (w, mut app, id) = desk();
    let pin = pin_of(&mut app, &id, "slack");
    assert_eq!((pin.full_screen, pin.rect, pin.status), (true, EXTERNAL, Status::InPlace));
    let saved = w.borrow().saved[0].pins.iter().map(|p| p.full_screen).collect::<Vec<_>>();
    assert_eq!(saved, [false, false, true]);
}

#[test]
fn next_to_a_camera_it_is_smaller_than_its_display_and_still_in_place() {
    let (w, mut app, id) = desk();
    fill(&w, 3, Rect::new(-1158., -2122., 3840., 2122.));
    app.refresh();
    assert_eq!(pin_of(&mut app, &id, "slack").status, Status::InPlace);
}

#[test]
fn a_restore_brings_it_back_to_full_screen_on_its_display() {
    let (w, mut app, id) = desk();
    shrink(&w, 3, Rect::new(100., 100., 600., 400.));
    app.refresh();
    assert_eq!(pin_of(&mut app, &id, "slack").status, Status::Moved);
    assert_eq!(app.restore(&id).unwrap().moved, 1);
    assert_eq!(place(&w, 3), (EXTERNAL, true));
    // Once more there is nothing left to do.
    assert_eq!(app.restore(&id).unwrap(), Restored::default());
    app.undo().unwrap();
    assert_eq!(place(&w, 3), (Rect::new(100., 100., 600., 400.), false));
    app.refresh();
    app.redo().unwrap();
    assert_eq!(place(&w, 3), (EXTERNAL, true));
}

#[test]
fn from_full_screen_on_another_display_it_changes_over_and_back() {
    let (w, mut app, id) = desk();
    fill(&w, 3, LAPTOP);
    app.restore(&id).unwrap();
    assert_eq!(place(&w, 3), (EXTERNAL, true));
    app.refresh();
    app.undo().unwrap();
    assert_eq!(place(&w, 3), (LAPTOP, true));
}

#[test]
fn the_person_goes_on_in_the_window_they_work_in() {
    let (w, mut app, id) = desk();
    shrink(&w, 3, Rect::new(100., 100., 600., 400.));
    w.borrow_mut().stack = ids(&[1]);
    app.restore(&id).unwrap();
    assert_eq!(w.borrow().stack, ids(&[3, 1]));
}

#[test]
fn a_restore_someone_asked_for_takes_an_ordinary_window_out_of_full_screen() {
    let (w, mut app, id) = desk();
    let home = frame(&w, 1);
    fill(&w, 1, LAPTOP);
    app.restore(&id).unwrap();
    assert_eq!(place(&w, 1), (home, false));
    app.refresh();
    app.undo().unwrap();
    assert_eq!(place(&w, 1), (LAPTOP, true));
}

#[test]
fn an_unasked_restore_leaves_it_in_full_screen_and_moves_it_afterwards() {
    let (w, mut app, id) = desk();
    let home = frame(&w, 1);
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    fill(&w, 1, LAPTOP);
    shrink(&w, 3, Rect::new(100., 100., 600., 400.));
    plug_in(&w);
    let Arrival::Restored { result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((result.moved, result.not_visible), (1, 1));
    assert_eq!((place(&w, 1), place(&w, 3)), ((LAPTOP, true), (EXTERNAL, true)));
    // The system reports that windows show when it leaves full screen.
    shrink(&w, 1, Rect::new(300., 300., 600., 400.));
    app.restore_certain(&id).unwrap();
    assert_eq!(place(&w, 1), (home, false));
}

#[test]
fn a_film_in_full_screen_is_no_reason_to_ask() {
    let (w, mut app, _) = desk();
    app.displays_settled(AutoRestore::Ask);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::Ask);
    fill(&w, 1, LAPTOP);
    plug_in(&w);
    assert!(matches!(app.displays_settled(AutoRestore::Ask), Arrival::Nothing));
}

#[test]
fn one_that_refuses_counts_as_failed() {
    let (w, mut app, id) = desk();
    shrink(&w, 3, Rect::new(100., 100., 600., 400.));
    w.borrow_mut().stuck = vec![3];
    let restored = app.restore(&id).unwrap();
    assert_eq!((restored.moved, restored.failed), (0, 1));
}

#[test]
fn the_choice_changes_the_window_too_and_keeps_its_place_for_later() {
    let (w, mut app, id) = office();
    let was = frame(&w, 2);
    let pin = app.state().layouts[0].pins[1].id.clone();
    app.set_full_screen(&id, &pin, true).unwrap();
    assert_eq!(place(&w, 2), (EXTERNAL, true));
    app.refresh();
    app.set_full_screen(&id, &pin, false).unwrap();
    assert_eq!(place(&w, 2), (was, false));
    app.refresh();
    app.undo().unwrap();
    assert_eq!(place(&w, 2), (EXTERNAL, true));
    app.refresh();
    app.undo().unwrap();
    assert_eq!(place(&w, 2), (was, false));
    assert!(!w.borrow().saved[0].pins[1].full_screen);
}

#[test]
fn what_cannot_be_saved_does_not_stay_in_full_screen() {
    let (w, mut app, id) = office();
    let was = frame(&w, 2);
    let pin = app.state().layouts[0].pins[1].id.clone();
    w.borrow_mut().disk_full = true;
    assert!(app.set_full_screen(&id, &pin, true).is_err());
    assert_eq!(place(&w, 2), (was, false));
}

#[test]
fn on_another_display_it_stays_in_full_screen_and_a_smaller_place_ends_it() {
    let (w, mut app, id) = desk();
    let pin = pin_of(&mut app, &id, "slack").id;
    app.set_pin_rects(&id, &[(pin.clone(), Rect::new(0., 25., 1512., 957.))]).unwrap();
    assert_eq!(place(&w, 3), (LAPTOP, true));
    app.refresh();
    let half = Rect::new(0., 25., 756., 957.);
    app.set_pin_rects(&id, &[(pin, half)]).unwrap();
    assert_eq!(place(&w, 3), (half, false));
    app.refresh();
    let pin = pin_of(&mut app, &id, "slack");
    assert_eq!((pin.full_screen, pin.rect, pin.status), (false, half, Status::InPlace));
}

#[test]
fn saving_it_where_it_stands_saves_how_it_stands() {
    let (w, mut app, id) = desk();
    let (ordinary, full) = (pin_of(&mut app, &id, "chrome").id, pin_of(&mut app, &id, "slack").id);
    let small = Rect::new(100., 100., 600., 400.);
    fill(&w, 1, LAPTOP);
    shrink(&w, 3, small);
    app.refresh();
    app.set_pin_rects(&id, &[(ordinary, LAPTOP), (full, small)]).unwrap();
    let saved = w.borrow().saved[0].pins.iter().map(|p| p.full_screen).collect::<Vec<_>>();
    assert_eq!(saved, [true, false, false]);
    assert_eq!((place(&w, 1), place(&w, 3)), ((LAPTOP, true), (small, false)));
}

#[test]
fn without_a_saved_position_it_can_only_change_its_display() {
    let (w, mut app, _) = desk();
    fill(&w, 2, EXTERNAL);
    app.refresh();
    app.move_open(WindowId(2), Rect::new(-1000., -2000., 600., 400.), false).unwrap();
    assert_eq!(place(&w, 2), (EXTERNAL, true));
    app.move_open(WindowId(2), Rect::new(10., 30., 600., 400.), true).unwrap();
    assert_eq!(place(&w, 2), (EXTERNAL, true));
    app.move_open(WindowId(2), Rect::new(10., 30., 600., 400.), false).unwrap();
    assert_eq!(place(&w, 2), (LAPTOP, true));
}

#[test]
fn moving_the_displays_leaves_it_to_the_system() {
    let (w, mut app, id) = desk();
    app.arrange(&id, &origins(&[("builtin", 0., 0.), ("1-1-0", 1512., 0.)])).unwrap();
    assert!(place(&w, 3).1);
}

#[test]
fn changing_to_another_workspace_ends_it_when_that_has_an_ordinary_window() {
    let (w, mut app, _) = desk();
    shrink(&w, 3, Rect::new(50., -1500., 600., 400.));
    app.refresh();
    let plain = make(&mut app, "Plain", &[3]).unwrap();
    fill(&w, 3, EXTERNAL);
    app.pick_next();
    app.pick_layout(&plain).unwrap();
    app.switch();
    assert_eq!(place(&w, 3), (Rect::new(50., -1500., 600., 400.), false));
}

#[test]
fn nothing_flies_to_full_screen() {
    let (w, mut app, _) = desk();
    w.borrow_mut().settings = Some(Settings { animate: true, ..Settings::default() });
    let mut app2 = restart(&w);
    std::mem::swap(&mut app, &mut app2);
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    shrink(&w, 103, Rect::new(100., 100., 600., 400.));
    plug_in(&w);
    app.displays_settled(AutoRestore::On);
    assert!(w.borrow().scenes.iter().flat_map(|s| &s.flights).all(|f| f.bundle_id != "slack"));
    assert_eq!(place(&w, 103), (EXTERNAL, true));
}

#[test]
fn one_that_refuses_full_screen_goes_back_to_where_it_was() {
    let (w, mut app, id) = desk();
    let before = Rect::new(100., 100., 600., 400.);
    shrink(&w, 3, before);
    w.borrow_mut().no_full_screen.push(3);
    app.refresh();
    assert_eq!(app.restore(&id).unwrap().failed, 1);
    assert_eq!(place(&w, 3), (before, false));
}

#[test]
fn whoever_restores_in_lapstead_stays_there() {
    let (w, mut app, id) = desk();
    shrink(&w, 3, Rect::new(100., 100., 600., 400.));
    (w.borrow_mut().stack, w.borrow_mut().is_in_front) = (vec![], true);
    app.refresh();
    app.restore(&id).unwrap();
    assert_eq!(place(&w, 3), (EXTERNAL, true));
    assert!(w.borrow().is_in_front);
}

#[test]
fn a_film_keeps_its_app_from_being_hidden() {
    let (w, mut app, _) = desk();
    let other = make(&mut app, "Mail", &[1]).unwrap();
    w.borrow_mut().windows.push(window(9, "slack", "Another", 50., 50.));
    app.refresh();
    app.pick_next();
    app.pick_layout(&other).unwrap();
    app.switch();
    assert!(!w.borrow().hidden.iter().any(|a| a == "slack"));
}

#[test]
fn a_window_that_refused_and_was_moved_by_hand_stays_there() {
    let (w, mut app, _) = away_from_office();
    let mut now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    let mut run = |app: &mut App<Fake, Fake>, event, secs| {
        automation.on(app, event, now);
        let end = now + Duration::from_secs(secs);
        while let Some(wait) = automation.next(now).filter(|wait| now + *wait <= end) {
            now += wait;
            automation.on(app, Event::Waited, now);
        }
        now = end;
    };
    run(&mut app, Event::Watching(false), 1);
    w.borrow_mut().stuck = vec![3];
    plug_in(&w);
    run(&mut app, Event::DisplaysChanged, 3 * 3600);
    w.borrow_mut().stuck.clear();
    shrink(&w, 3, Rect::new(500., 200., 600., 400.));
    for _ in 0..3 {
        run(&mut app, Event::WindowsShown, 2);
        assert_eq!(place(&w, 3).0, Rect::new(500., 200., 600., 400.));
    }
}

#[test]
fn what_cannot_be_saved_leaves_the_person_in_their_window() {
    let (w, mut app, id) = desk();
    let pin = pin_of(&mut app, &id, "slack").id;
    (w.borrow_mut().stack, w.borrow_mut().disk_full) = (ids(&[3, 2, 1]), true);
    assert!(app.set_full_screen(&id, &pin, false).is_err());
    assert_eq!((place(&w, 3), w.borrow().stack.last().copied()), ((EXTERNAL, true), Some(WindowId(1))));
    // They go on in another one, and nothing of this is left for the next restore.
    (w.borrow_mut().stack, w.borrow_mut().disk_full) = (ids(&[3, 1, 2]), false);
    app.restore(&id).unwrap();
    assert_eq!(w.borrow().stack.last(), Some(&WindowId(2)));
}
