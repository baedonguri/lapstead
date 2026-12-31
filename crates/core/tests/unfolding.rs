//! The windows of an external display on that of the laptop, while nothing else is connected.

mod common;

use common::*;
use lapstead_core::*;
use std::time::Instant;
use std::{cell::RefCell, rc::Rc};

type Desk = (Rc<RefCell<World>>, App<Fake, Fake>);

const LAPTOP: Rect = Rect::new(0., 25., 1512., 957.);

/// Two displays next to the laptop, then only the laptop with the windows mixed up. Chrome has a window on each of
/// the three displays, and Slack one on the second.
fn on_the_road() -> Desk {
    let (w, mut app) = start(two_monitors());
    w.borrow_mut().displays.push(display(2, 2682., -1440., 2560., 1440.));
    w.borrow_mut().windows.push(window(4, "chrome", "Chat", 3000., -1000.));
    app.refresh();
    make(&mut app, "Office", &[1, 2, 3, 4]).unwrap();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.truncate(1);
    scatter(&w);
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().stack = ids(&[4, 1]);
    (w, app)
}

/// Where a window of the display with this frame goes on the laptop.
fn on_laptop(frame: Rect, display: &Display) -> Rect {
    frame.ratio_of(&display.visible).from_ratio(&LAPTOP)
}

fn first_display() -> (Rect, Rect) {
    let office = two_monitors();
    (on_laptop(office.windows[1].frame, &office.displays[1]), on_laptop(office.windows[2].frame, &office.displays[1]))
}

#[test]
fn each_press_shows_the_next_display_and_the_last_one_brings_everything_back() {
    let (w, mut app) = on_the_road();
    let (before, saved, last) = (frames(&w), w.borrow().saved.clone(), app.last_change());
    for _ in 0..2 {
        app.unfold();
        let (docs, slack) = first_display();
        assert_eq!(frames(&w), [before[0], docs, slack, before[3]]);
        assert_eq!(w.borrow().stack, ids(&[4, 1, 2, 3]));

        app.unfold();
        let second = on_laptop(Rect::new(3000., -1000., 600., 400.), &display(2, 2682., -1440., 2560., 1440.));
        assert_eq!(frames(&w), [before[0], before[1], before[2], second]);

        app.unfold();
        assert_eq!(frames(&w), before);
        assert_eq!(w.borrow().stack.last(), Some(&WindowId(1)), "the window the person worked in is in front again");
        assert_eq!(app.last_change(), last, "there is nothing left to undo");
        w.borrow_mut().stack = ids(&[4, 1]);
    }
    assert_eq!(w.borrow().saved, saved);
}

#[test]
fn one_undo_ends_it_from_any_display() {
    for presses in [1, 2] {
        let (w, mut app) = on_the_road();
        let before = frames(&w);
        (0..presses).for_each(|_| app.unfold());
        app.undo().unwrap();
        assert_eq!(frames(&w), before);
        app.unfold();
        assert_eq!(frames(&w)[1], first_display().0, "it starts over");
    }
}

#[test]
fn an_edit_in_between_is_not_lost() {
    let (w, mut app) = on_the_road();
    let before = frames(&w);
    app.unfold();
    let office = w.borrow().saved[0].id.clone();
    app.rename_layout(&office, "Work").unwrap();
    app.unfold();
    app.unfold();
    assert_eq!((frames(&w), names(&mut app)), (before, vec!["Work".to_string()]));
}

#[test]
fn connecting_a_display_or_restoring_ends_it() {
    let (w, mut app) = on_the_road();
    app.unfold();
    w.borrow_mut().displays = two_monitors().displays;
    let before = frames(&w);
    app.unfold();
    assert_eq!(frames(&w), before, "the windows belong on the display that is there");
    app.displays_settled(AutoRestore::Off);
    w.borrow_mut().displays.truncate(1);
    app.displays_settled(AutoRestore::Off);
    scatter(&w);
    app.unfold();
    assert_eq!(frames(&w)[1], first_display().0, "the first display again");

    app.undo().unwrap();
    app.pin(&"laptop".into(), &ids(&[2])).unwrap();
    app.unfold();
    app.restore(&"laptop".into()).unwrap();
    app.unfold();
    assert_eq!(frames(&w)[1], first_display().0);
}

#[test]
fn the_desk_used_last_is_shown_and_displays_without_open_windows_are_left_out() {
    let (w, mut app) = on_the_road();
    w.borrow_mut().displays = vec![display(0, 0., 0., 1512., 982.), display(7, 1512., 0., 1920., 1080.)];
    w.borrow_mut().windows[0].frame = Rect::new(1600., 100., 600., 400.);
    app.refresh();
    make(&mut app, "Home", &[1]).unwrap();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.truncate(1);
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    let before = frames(&w);
    app.unfold();
    assert_ne!(frames(&w)[0], before[0]);
    assert_eq!(frames(&w)[1..], before[1..]);
    app.unfold();
    assert_eq!(frames(&w), before);

    // Nothing of that desk is open, so the other one is shown, without its first display.
    w.borrow_mut().windows.retain(|x| x.id == WindowId(4));
    app.unfold();
    assert_ne!(frame(&w, 4), before[3]);
    app.unfold();
    assert_eq!(frame(&w, 4), before[3]);
    w.borrow_mut().windows.clear();
    let last = app.last_change();
    app.unfold();
    assert_eq!(app.last_change(), last);
}

#[test]
fn windows_stay_on_the_display_and_only_certain_ones_move() {
    let (w, mut app) = on_the_road();
    w.borrow_mut().min_width = 1400.;
    close(&w, "slack");
    open(&w, vec![window(9, "slack", "random", 0., 100.)]);
    app.unfold();
    let docs = frame(&w, 2);
    assert_eq!((docs.w, docs.x + docs.w <= LAPTOP.x + LAPTOP.w), (1400., true));
    assert_eq!(frame(&w, 9), window(9, "slack", "random", 0., 100.).frame);
}

#[test]
fn the_shortcut_unfolds_and_tells_nothing() {
    let (w, mut app) = on_the_road();
    let now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    automation.on(&mut app, Event::Watching(false), now);
    automation.on(&mut app, Event::Waited, now);
    let r = automation.on(&mut app, Event::ShortcutPressed(Action::Unfold), now);
    assert_eq!((r.effects, r.look), (vec![], true));
    assert_eq!(frames(&w)[1], first_display().0);
}

#[test]
fn a_desk_that_was_never_saved_does_not_take_the_place_of_the_last_one() {
    let (w, mut app) = on_the_road();
    let home = display(7, 1512., 0., 1920., 1080.);
    w.borrow_mut().displays.push(home.clone());
    w.borrow_mut().windows[0].frame = Rect::new(1600., 100., 600., 400.);
    app.refresh();
    make(&mut app, "Home", &[1]).unwrap();
    app.refresh();
    // Another display of the same model borrows the positions.
    w.borrow_mut().displays[1] = Display { serial: 1, ..home };
    app.displays_settled(AutoRestore::On);
    assert!(app.state().layouts.iter().any(|l| l.connected && l.borrowed_from.as_deref() == Some("Home")));

    w.borrow_mut().displays.truncate(1);
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    let before = frames(&w);
    app.unfold();
    assert_ne!(frames(&w)[0], before[0], "the window of Home");
    assert_eq!(frames(&w)[1..], before[1..], "those of Office stay");
}

#[test]
fn windows_that_refuse_to_move_leave_nothing_to_undo() {
    let (w, mut app) = on_the_road();
    w.borrow_mut().stuck = vec![2, 3];
    let (before, last) = (frames(&w), app.last_change());
    app.unfold();
    assert_eq!((frames(&w), app.last_change()), (before.clone(), last));
    app.unfold();
    assert_ne!(frame(&w, 4), before[3], "the next display is not held up");
    app.unfold();
    assert_eq!((frames(&w), app.last_change()), (before, last));
}
