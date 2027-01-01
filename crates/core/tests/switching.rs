//! Changing to another layout for the same displays while a shortcut is held.

mod common;

use common::*;
use lapstead_core::*;
use std::time::{Duration, Instant};
use std::{cell::RefCell, rc::Rc};

struct Office {
    w: Rc<RefCell<World>>,
    app: App<Fake, Fake>,
    work: LayoutId,
    video: LayoutId,
}

/// Two layouts for the same displays: "Work" with the windows of both apps, and "Video" with only one of Chrome at
/// another place. The windows stand as in "Work", and that is in use.
fn two_layouts() -> Office {
    let (w, mut app, work) = office();
    let video = make(&mut app, "Video", &[1]).unwrap();
    let pin = app.state().layouts.iter().find(|l| l.id == video).unwrap().pins[0].id.clone();
    app.set_pin_rects(&video, &[(pin, VIDEO)]).unwrap();
    app.restore(&work).unwrap();
    w.borrow_mut().stack = ids(&[1, 2, 3]);
    Office { w, app, work, video }
}

const VIDEO: Rect = Rect::new(300., 200., 900., 600.);

/// Presses the keys this many times and lets go. Afterwards the app looks at the desktop, as it always does.
fn switch(app: &mut App<Fake, Fake>, presses: usize) -> Arrival {
    (0..presses).for_each(|_| _ = app.pick_next());
    let arrival = app.switch();
    app.refresh();
    arrival
}

#[test]
fn each_press_picks_the_next_layout_and_letting_go_restores_it() {
    let Office { w, mut app, work, video } = two_layouts();
    let before = frames(&w);
    assert_eq!(app.pick_next(), 2);
    let picking = |picked: &LayoutId| Switching {
        choices: vec![work.clone(), video.clone()],
        in_use: Some(work.clone()),
        picked: Some(picked.clone()),
        can_cancel: true,
    };
    assert_eq!(app.state().switching, Some(picking(&video)));
    app.pick_next();
    assert_eq!(app.state().switching, Some(picking(&work)), "after the last comes the first");
    app.pick_next();
    assert_eq!(frames(&w), before, "nothing moves while the keys are held");

    assert!(matches!(app.switch(), Arrival::Restored { layout, .. } if layout == video));
    assert_eq!(frame(&w, 1), VIDEO);
    assert_eq!(app.state().switching, None);
}

#[test]
fn staying_with_the_layout_in_use_moves_nothing() {
    let Office { w, mut app, .. } = two_layouts();
    scatter(&w);
    let (before, last) = (frames(&w), app.last_change());
    assert_eq!(switch(&mut app, 2), Arrival::Nothing);
    assert_eq!((frames(&w), app.last_change()), (before, last));
    assert_eq!(w.borrow().hidden, Vec::<String>::new());
    assert_eq!(app.switch(), Arrival::Nothing, "the keys were not even held");
}

#[test]
fn a_click_picks_too_but_not_what_is_not_there() {
    let Office { mut app, work, video, .. } = two_layouts();
    app.handle(Request::PickLayout { layout: video.clone() }).unwrap();
    assert_eq!(app.state().switching, None, "the keys are up");
    app.pick_next();
    for (clicked, picked) in [(&work, &work), (&LayoutId::from("gone"), &work), (&video, &video)] {
        app.handle(Request::PickLayout { layout: clicked.clone() }).unwrap();
        assert_eq!(app.state().switching.unwrap().picked.as_ref(), Some(picked));
    }
}

#[test]
fn only_layouts_for_the_connected_displays_can_be_picked() {
    let Office { w, mut app, .. } = two_layouts();
    w.borrow_mut().displays.pop();
    assert_eq!(app.pick_next(), 0);
    assert_eq!(
        app.state().switching,
        Some(Switching { choices: vec![], in_use: None, picked: None, can_cancel: true })
    );
    assert_eq!(app.switch(), Arrival::Nothing);
}

#[test]
fn apps_without_a_window_there_are_hidden_and_come_back() {
    let Office { w, mut app, .. } = two_layouts();
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden, ["slack"]);
    assert!(matches!(switch(&mut app, 1), Arrival::Restored { .. }));
    assert_eq!(w.borrow().hidden, Vec::<String>::new());
}

#[test]
fn one_undo_brings_back_the_windows_and_the_apps() {
    let Office { w, mut app, work, .. } = two_layouts();
    let (before, last) = (frames(&w), app.last_change());
    switch(&mut app, 1);
    app.handle(Request::Undo).unwrap();
    assert_eq!((frames(&w), app.last_change()), (before.clone(), last));
    assert_eq!(w.borrow().hidden, Vec::<String>::new());
    app.handle(Request::Redo).unwrap();
    assert_eq!((frame(&w, 1), w.borrow().hidden.clone()), (VIDEO, vec!["slack".to_string()]));
    app.handle(Request::Undo).unwrap();
    assert_eq!((frames(&w), w.borrow().hidden.len()), (before, 0));
    app.pick_next();
    assert_ne!(app.state().switching.unwrap().picked, Some(work), "that one is in use again");
}

#[test]
fn an_undo_hides_an_app_again_that_was_hidden_before() {
    let Office { w, mut app, work, video } = two_layouts();
    app.restore(&video).unwrap();
    w.borrow_mut().hidden = vec!["slack".into()];
    app.refresh();
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden, Vec::<String>::new(), "{work:?} has a window of it");
    app.handle(Request::Undo).unwrap();
    assert_eq!(w.borrow().hidden, ["slack"]);
}

#[test]
fn every_app_stays_when_the_person_wants_that_or_no_window_is_saved() {
    let Office { w, mut app, .. } = two_layouts();
    app.set_settings(Settings { hide: false, ..app.settings() }).unwrap();
    switch(&mut app, 1);
    assert_eq!((w.borrow().hidden.len(), frame(&w, 1)), (0, VIDEO));
    assert_eq!(w.borrow().stack.last(), Some(&WindowId(1)), "its window is not covered by the others");

    let Office { w, mut app, video, .. } = two_layouts();
    let pin = app.state().layouts.iter().find(|l| l.id == video).unwrap().pins[0].id.clone();
    app.unpin(&video, &pin).unwrap();
    app.set_muted(&video, true).unwrap();
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden.len(), 0);
}

#[test]
fn the_window_the_person_worked_in_stays_in_front() {
    let Office { w, mut app, video, .. } = two_layouts();
    app.restore(&video).unwrap();
    w.borrow_mut().stack = ids(&[1, 3, 2]);
    switch(&mut app, 1);
    assert_eq!(w.borrow().stack, ids(&[1, 3, 2]));
}

#[test]
fn another_restore_shows_only_what_this_app_has_hidden() {
    let Office { w, mut app, work, .. } = two_layouts();
    switch(&mut app, 1);
    app.restore(&work).unwrap();
    assert_eq!(w.borrow().hidden, Vec::<String>::new());

    w.borrow_mut().hidden = vec!["slack".into()];
    app.restore(&work).unwrap();
    assert_eq!(w.borrow().hidden, ["slack"], "the person hid it");
}

#[test]
fn an_app_that_can_not_be_hidden_is_no_part_of_the_undo() {
    let Office { w, mut app, .. } = two_layouts();
    w.borrow_mut().unhidable = Some("slack".into());
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden.len(), 0);
    app.handle(Request::Undo).unwrap();
    assert_eq!(w.borrow().hidden.len(), 0);
}

fn in_background(app: &mut App<Fake, Fake>) -> (Automation, Instant) {
    let now = Instant::now();
    let mut automation = Automation::new(app, false, now);
    automation.on(app, Event::Watching(false), now);
    automation.on(app, Event::Waited, now);
    (automation, now)
}

#[test]
fn the_choices_show_while_the_keys_are_held() {
    let Office { w, mut app, .. } = two_layouts();
    let (mut automation, now) = in_background(&mut app);
    for _ in 0..3 {
        let r = automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
        assert_eq!((r.effects, r.look, r.show), (vec![Effect::ShowChoices(2)], false, true));
    }
    let r = automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
    assert_eq!((r.effects, r.look), (vec![Effect::HideChoices], true), "the person sees what happened");
    assert_eq!(frame(&w, 1), VIDEO);
}

#[test]
fn a_window_that_refuses_is_worth_a_word() {
    let Office { w, mut app, .. } = two_layouts();
    let (mut automation, now) = in_background(&mut app);
    w.borrow_mut().stuck = vec![1];
    automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
    let effects = automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now).effects;
    assert!(matches!(&effects[..], [Effect::HideChoices, Effect::Arrived(Arrival::Restored { .. })]));
}

#[test]
fn sleep_the_lock_screen_and_other_displays_end_it_without_a_change() {
    for event in [Event::Power(Power::Sleeping), Event::Power(Power::Locked), Event::DisplaysChanged] {
        let Office { w, mut app, .. } = two_layouts();
        let (mut automation, now) = in_background(&mut app);
        let before = frames(&w);
        automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
        let r = automation.on(&mut app, event.clone(), now);
        assert_eq!((r.effects, r.show), (vec![Effect::HideChoices], true), "{event:?}");
        automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
        assert_eq!(frames(&w), before);
        assert_eq!(automation.on(&mut app, event, now).effects, []);
    }
}

#[test]
fn a_window_of_a_hidden_app_goes_to_its_place_once_it_shows() {
    let Office { w, mut app, work, video } = two_layouts();
    let places = frames(&w);
    app.restore(&video).unwrap();
    let (mut automation, mut now) = in_background(&mut app);
    // Its window comes back a moment after the app.
    let slack = w.borrow_mut().windows.pop().unwrap();
    w.borrow_mut().away = vec![3];
    w.borrow_mut().hidden = vec!["slack".into()];
    app.refresh();
    let before = app.last_change();
    automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
    automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
    w.borrow_mut().away.clear();
    w.borrow_mut().windows.push(Window { frame: VIDEO, ..slack });
    automation.on(&mut app, Event::WindowsShown, now);
    now += Duration::from_millis(300);
    automation.on(&mut app, Event::Waited, now);
    assert_eq!(frames(&w), places, "as in {work:?}");
    assert_eq!(w.borrow().stack, ids(&[1, 3, 2]), "the system shows it behind the others, and the last one is in use");
    app.undo().unwrap();
    assert_eq!((frame(&w, 3), app.last_change()), (VIDEO, before), "it belongs to the same step");
}

#[test]
fn an_app_without_a_saved_place_comes_back_with_the_layout_it_was_in_view_with() {
    let Office { w, mut app, work, .. } = two_layouts();
    open(&w, vec![window(9, "music", "Songs", 400., 400.)]);
    app.refresh();
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden, ["music", "slack"]);
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden, Vec::<String>::new());
    // Someone who shows it in the other layout takes it along.
    switch(&mut app, 1);
    w.borrow_mut().hidden.retain(|app| app != "music");
    app.refresh();
    switch(&mut app, 1);
    assert_eq!((app.layout_names()[0].0.clone(), w.borrow().hidden.len()), (work, 0));
}

#[test]
fn an_app_the_person_hid_without_a_saved_place_stays_hidden() {
    let Office { w, mut app, .. } = two_layouts();
    open(&w, vec![window(9, "music", "Songs", 400., 400.)]);
    w.borrow_mut().hidden = vec!["music".into()];
    app.refresh();
    switch(&mut app, 1);
    switch(&mut app, 1);
    assert_eq!(w.borrow().hidden, ["music"]);
}

#[test]
fn esc_ends_it_without_a_change() {
    let Office { w, mut app, .. } = two_layouts();
    let now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    let before = frames(&w);
    automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
    let r = automation.on(&mut app, Event::ShortcutCancelled(Action::Switch), now);
    assert_eq!((r.effects, app.state().switching), (vec![Effect::HideChoices], None));
    automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
    assert_eq!((frames(&w), w.borrow().hidden.len()), (before, 0));
}

/// Goes on for this long after the windows showed, and then looks at the desktop, as the app always does.
fn wait(automation: &mut Automation, app: &mut App<Fake, Fake>, from: Instant, seconds: u64) {
    let (mut now, end) = (from, from + Duration::from_secs(seconds));
    while let Some(next) = automation.next(now).filter(|next| now + *next <= end) {
        now += next;
        automation.on(app, Event::Waited, now);
    }
    app.refresh();
}

#[test]
fn an_app_that_shows_again_later_leaves_the_keyboard_where_it_is() {
    let Office { w, mut app, video, .. } = two_layouts();
    app.restore(&video).unwrap();
    let now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    let slack = w.borrow_mut().windows.pop().unwrap();
    (w.borrow_mut().away, w.borrow_mut().hidden) = (vec![3], vec!["slack".into()]);
    w.borrow_mut().stack = ids(&[3, 2, 1]);
    app.refresh();
    automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
    automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
    w.borrow_mut().away.clear();
    w.borrow_mut().windows.push(slack);
    automation.on(&mut app, Event::WindowsShown, now);
    wait(&mut automation, &mut app, now, 1);
    assert_eq!(w.borrow().stack, ids(&[2, 3, 1]), "in front of the others, and behind the one the person works in");
}

#[test]
fn a_window_that_refused_at_first_does_not_come_forward_later() {
    let Office { w, mut app, .. } = two_layouts();
    let now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    w.borrow_mut().stuck = vec![1];
    automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
    automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
    w.borrow_mut().stuck.clear();
    w.borrow_mut().hidden.clear();
    w.borrow_mut().stack = ids(&[1, 2, 3]);
    wait(&mut automation, &mut app, now, 6);
    assert_eq!((frame(&w, 1), w.borrow().stack.last().copied()), (VIDEO, Some(WindowId(3))));
}

#[test]
fn an_app_the_person_showed_and_hid_again_stays_hidden() {
    let Office { w, mut app, work, .. } = two_layouts();
    switch(&mut app, 1);
    w.borrow_mut().hidden.clear();
    app.refresh();
    w.borrow_mut().hidden = vec!["slack".into()];
    app.refresh();
    app.restore(&work).unwrap();
    assert_eq!(w.borrow().hidden, ["slack"]);
}

#[test]
fn undo_moves_the_window_of_a_shown_app_back_each_time() {
    let Office { w, mut app, .. } = two_layouts();
    switch(&mut app, 1);
    let home = frame(&w, 3);
    w.borrow_mut().windows[2].frame = VIDEO;
    let now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    automation.on(&mut app, Event::ShortcutPressed(Action::Switch), now);
    automation.on(&mut app, Event::ShortcutReleased(Action::Switch), now);
    automation.on(&mut app, Event::WindowsShown, now);
    wait(&mut automation, &mut app, now, 1);
    assert_eq!(frame(&w, 3), home);
    for (request, place) in [(Request::Undo, VIDEO), (Request::Redo, home), (Request::Undo, VIDEO)] {
        app.handle(request).unwrap();
        assert_eq!(frame(&w, 3), place);
    }
}

#[test]
fn when_no_layout_is_in_use_yet_an_app_that_would_not_come_back_stays() {
    let Office { w, .. } = two_layouts();
    open(&w, vec![window(9, "music", "Songs", 400., 400.)]);
    w.borrow_mut().saved.iter_mut().for_each(|l| l.preferred = false);
    let mut app = restart(&w);
    let video = app.state().layouts.iter().find(|l| l.name == "Video").unwrap().id.clone();
    app.pick_next();
    app.pick_layout(&video).unwrap();
    app.switch();
    assert_eq!(w.borrow().hidden, ["slack"]);
}

#[test]
fn esc_is_only_offered_when_the_system_leaves_it_to_this_app() {
    let Office { mut app, .. } = two_layouts();
    for (ctrl, meta, can_cancel) in [(true, false, true), (false, true, false)] {
        let keys = Shortcut { key: "KeyW".into(), label: "W".into(), ctrl, alt: true, meta, ..Shortcut::default() };
        app.set_settings(Settings { shortcuts: [(Action::Switch, keys)].into(), ..Settings::default() }).unwrap();
        app.pick_next();
        assert_eq!(app.state().switching.unwrap().can_cancel, can_cancel);
        app.stop_switching();
    }
}
