//! When the app acts by itself. Time is a value here, so twenty seconds of waiting take no time at all.

mod common;

use common::*;
use lapstead_core::*;
use std::time::{Duration, Instant};
use std::{cell::RefCell, rc::Rc};

const SECOND: Duration = Duration::from_secs(1);

/// An app that is in the background with "restore by itself" chosen, after its first look at the displays.
fn in_background(app: &mut App<Fake, Fake>, auto: AutoRestore) -> (Automation, Instant) {
    let now = Instant::now();
    let mut automation = Automation::new(app, false, now);
    app.set_settings(Settings { auto, ..Settings::default() }).unwrap();
    automation.on(app, Event::Watching(false), now);
    assert_eq!(automation.on(app, Event::Waited, now).effects, []);
    assert_eq!(automation.next(now), None, "nothing to wait for");
    (automation, now)
}

/// Lets time pass until nothing is left to wait for, the way the thread that owns the app does.
/// Answers with every wait and what was told meanwhile.
fn wait_out(
    automation: &mut Automation,
    app: &mut App<Fake, Fake>,
    now: &mut Instant,
    mut each: impl FnMut(usize),
) -> (Vec<Duration>, Vec<Effect>) {
    let (mut waits, mut effects) = (vec![], vec![]);
    while let Some(wait) = automation.next(*now) {
        *now += wait;
        let reaction = automation.on(app, Event::Waited, *now);
        if reaction.look {
            app.refresh();
        }
        effects.extend(reaction.effects);
        waits.push(wait);
        each(waits.len());
        assert!(waits.len() < 200, "it never comes to rest");
    }
    (waits, effects)
}

#[test]
fn displays_are_given_three_seconds_before_their_layout_is_restored() {
    let (w, mut app, id) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    w.borrow_mut().displays.pop();
    automation.on(&mut app, Event::DisplaysChanged, now);
    now += 3 * SECOND;
    assert_eq!(automation.on(&mut app, Event::Waited, now).effects, [Effect::ClearNotices]);

    scatter(&w);
    let scattered = frames(&w);
    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    // The second display shows up a moment later, which starts the wait again.
    now += 2 * SECOND;
    automation.on(&mut app, Event::DisplaysChanged, now);
    assert_eq!(automation.next(now), Some(3 * SECOND));
    now += 2 * SECOND;
    assert_eq!(automation.on(&mut app, Event::Waited, now), Reaction { effects: vec![], look: true, show: false });
    assert_eq!(frames(&w), scattered);

    now += SECOND;
    let effects = automation.on(&mut app, Event::Waited, now).effects;
    let [Effect::ClearNotices, Effect::Arrived(Arrival::Restored { layout, result, change, .. })] = &effects[..] else {
        panic!("{effects:?}")
    };
    assert_eq!((layout, result.moved), (&id, 3));
    assert_ne!(frames(&w), scattered);

    // The button of the notification takes it back.
    automation.on(&mut app, Event::Pressed(Press::Undo(change.unwrap())), now);
    assert_eq!(frames(&w), scattered);
}

#[test]
fn asking_first_restores_only_once_the_button_is_pressed() {
    let (w, mut app, id) = away_from_office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::Ask);
    let scattered = frames(&w);
    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    let (waits, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(waits, [3 * SECOND]);
    assert_eq!(effects, [Effect::ClearNotices, Effect::Arrived(Arrival::Ask(vec![(id.clone(), "Office".into())]))]);
    assert_eq!(frames(&w), scattered);

    let reaction = automation.on(&mut app, Event::Pressed(Press::Restore(id)), now);
    assert!(matches!(&reaction.effects[..], [Effect::Arrived(Arrival::Restored { .. })]) && reaction.look);
    assert_ne!(frames(&w), scattered);
}

#[test]
fn started_at_login_the_saved_choice_counts_once_the_screen_is_ready() {
    let (w, _, _) = office();
    scatter(&w);
    w.borrow_mut().settings = Some(Settings {
        auto: AutoRestore::On,
        animate: true,
        place: false,
        magnet: true,
        throw: false,
        shake: false,
        hide: true,
        shortcuts: Shortcuts::new(),
        updates: false,
    });
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    let mut now = Instant::now();
    let mut automation = Automation::new(&mut app, true, now);
    automation.on(&mut app, Event::DisplaysChanged, now);
    assert_eq!(automation.next(now), None);

    automation.on(&mut app, Event::ScreenReady, now);
    let (waits, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(waits, [3 * SECOND]);
    assert!(matches!(&effects[..], [Effect::ClearNotices, Effect::Arrived(Arrival::Restored { .. })]));
}

#[test]
fn the_windows_of_a_starting_app_are_looked_for_six_times_in_twenty_seconds() {
    let (w, mut app, _) = office();
    let home = frame(&w, 3);
    close(&w, "slack");
    app.refresh();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let started = now;
    w.borrow_mut().running.push("slack".into());
    automation.on(&mut app, Event::AppStarted("slack".into()), now);
    let world = w.clone();
    let (waits, _) = wait_out(&mut automation, &mut app, &mut now, |look| {
        // Its window shows up late, after the third look.
        if look == 3 {
            world.borrow_mut().windows.push(window(9, "slack", "general", 0., 100.));
        }
    });
    assert_eq!(waits, [1, 1, 2, 3, 5, 8].map(Duration::from_secs));
    assert_eq!(now - started, 20 * SECOND);
    assert!(frame(&w, 9).near(&home, 1.));

    // An app that has no place here starts no waiting.
    automation.on(&mut app, Event::AppStarted("notes".into()), now);
    assert_eq!(automation.next(now), None);
}

#[test]
fn unknown_displays_are_offered_once_the_windows_were_moved_and_then_left_alone() {
    let mut world = two_monitors();
    let external = world.displays.pop().unwrap();
    let (w, mut app) = start(world);
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    w.borrow_mut().displays.push(external);
    automation.on(&mut app, Event::DisplaysChanged, now);
    let world = w.clone();
    let (waits, effects) = wait_out(&mut automation, &mut app, &mut now, |look| {
        // The person arranges windows during the second and the third look after the displays settled.
        if look == 2 || look == 3 {
            world.borrow_mut().windows[0].frame.x += 50.;
        }
    });
    assert_eq!(waits[0], 3 * SECOND);
    assert!(waits[1..].iter().all(|wait| *wait == 10 * SECOND));
    // Two looks see movement, the third one after that is quiet enough.
    assert_eq!(waits.len(), 1 + 1 + 2 + 3);
    assert_eq!(effects, [Effect::ClearNotices, Effect::OfferToSave]);

    let effects = automation.on(&mut app, Event::Pressed(Press::Save), now).effects;
    let [Effect::Saved { name, windows: 3, change: Some(change) }] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!((name.as_str(), names(&mut app)), ("M1", vec!["M1".to_string()]));
    automation.on(&mut app, Event::Pressed(Press::Undo(*change)), now);
    assert!(names(&mut app).is_empty());
}

#[test]
fn nobody_is_asked_about_unknown_displays_while_the_window_is_open() {
    let mut world = two_monitors();
    let external = world.displays.pop().unwrap();
    let (w, mut app) = start(world);
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    assert!(automation.on(&mut app, Event::Watching(true), now).look);
    assert_eq!(automation.next(now), Some(2 * SECOND), "while watching it looks every two seconds");
    w.borrow_mut().displays.push(external);
    automation.on(&mut app, Event::DisplaysChanged, now);
    for _ in 0..60 {
        now += automation.next(now).unwrap();
        w.borrow_mut().windows[0].frame.x += 1.;
        let effects = automation.on(&mut app, Event::Waited, now).effects;
        assert!(!effects.contains(&Effect::OfferToSave));
    }
}

#[test]
fn windows_are_held_for_two_and_a_half_seconds_after_displays_moved() {
    let (w, mut app, id) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let started = now;
    app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    assert_eq!(automation.on(&mut app, Event::Requested, now), Reaction::default());
    assert!(app.is_holding());
    let home = frame(&w, 2);
    let world = w.clone();
    let (waits, _) = wait_out(&mut automation, &mut app, &mut now, |look| {
        // An app reacts late and moves its window. As long as it is held, the next look puts it back.
        if look < 4 {
            world.borrow_mut().windows[1].frame.x += 40.;
        }
    });
    assert_eq!(waits, [300, 700, 1000, 500].map(Duration::from_millis));
    assert_eq!(now - started, Duration::from_millis(2500));
    assert!(!app.is_holding());
    app.refresh();
    assert_eq!(frame(&w, 2).x, home.x + 40., "let go: the last move stays");
}

/// Like [`wait_out`], but only for some time, because more is about to happen.
fn wait_for(automation: &mut Automation, app: &mut App<Fake, Fake>, now: &mut Instant, time: Duration) -> Vec<Effect> {
    let end = *now + time;
    let mut effects = vec![];
    while let Some(wait) = automation.next(*now).filter(|wait| *now + *wait <= end) {
        *now += wait;
        effects.extend(automation.on(app, Event::Waited, *now).effects);
    }
    *now = end;
    effects
}

/// The displays go dark, macOS mixes up the windows, and everything wakes up again.
fn sleep(automation: &mut Automation, app: &mut App<Fake, Fake>, w: &Rc<RefCell<World>>, now: Instant) {
    automation.on(app, Event::Power(Power::Sleeping), now);
    scatter(w);
    // The whole computer sleeps a little later than its displays.
    automation.on(app, Event::Power(Power::Sleeping), now);
    automation.on(app, Event::Power(Power::Woke), now);
}

#[test]
fn waking_up_puts_windows_back_to_where_they_were_not_to_their_saved_positions() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    w.borrow_mut().windows[0].frame.x += 77.;
    let before = frames(&w);
    sleep(&mut automation, &mut app, &w, now);
    let scattered = frames(&w);
    now += 3 * SECOND;
    let effects = automation.on(&mut app, Event::Waited, now).effects;
    let [Effect::PutBack(PutBack { windows: 3, change })] = effects[..] else { panic!("{effects:?}") };
    assert_eq!(frames(&w), before);

    automation.on(&mut app, Event::Pressed(Press::Undo(change)), now);
    assert_eq!(frames(&w), scattered);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    // Unlocking the screen later is no reason to move them again.
    automation.on(&mut app, Event::Power(Power::Woke), now + 600 * SECOND);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), scattered);
}

#[test]
fn displays_that_come_back_one_by_one_get_the_windows_from_before_sleeping() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    w.borrow_mut().windows[1].frame.x += 77.;
    let before = frames(&w);
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    w.borrow_mut().displays.pop();
    scatter(&w);
    // This report comes too late to remember anything.
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    automation.on(&mut app, Event::Power(Power::Woke), now);
    wait_for(&mut automation, &mut app, &mut now, 20 * SECOND);
    assert_ne!(frames(&w), before);

    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert!(matches!(effects[..], [Effect::ClearNotices, Effect::PutBack(PutBack { windows: 3, .. })]), "{effects:?}");
    assert_eq!(frames(&w), before);
}

#[test]
fn an_app_that_answers_late_after_waking_up_joins_the_same_undo() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let before = frames(&w);
    sleep(&mut automation, &mut app, &w, now);
    let late = w.borrow_mut().windows.pop().unwrap();
    let scattered = [frames(&w), vec![late.frame]].concat();
    let world = w.clone();
    let (waits, effects) = wait_out(&mut automation, &mut app, &mut now, |look| {
        if look == 6 {
            world.borrow_mut().windows.push(late.clone());
        }
    });
    let holding = [300, 700, 1000, 500].map(Duration::from_millis);
    assert_eq!(waits[0], 3 * SECOND);
    assert_eq!(waits[1..5], holding);
    let [Effect::PutBack(first), Effect::PutBack(second)] = &effects[..] else { panic!("{effects:?}") };
    assert_eq!((first.windows, second.windows, first.change), (2, 3, second.change));
    assert_eq!(frames(&w), before);
    app.undo_change(second.change).unwrap();
    assert_eq!(frames(&w), scattered);
}

#[test]
fn asleep_again_before_anything_was_put_back_the_first_places_count() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let before = frames(&w);
    sleep(&mut automation, &mut app, &w, now);
    now += SECOND;
    sleep(&mut automation, &mut app, &w, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), before);
}

#[test]
fn after_sleeping_the_choice_about_restoring_counts_too() {
    for auto in [AutoRestore::Ask, AutoRestore::Off] {
        let (w, mut app, _) = office();
        let (mut automation, mut now) = in_background(&mut app, auto);
        let before = frames(&w);
        sleep(&mut automation, &mut app, &w, now);
        let scattered = frames(&w);
        let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(frames(&w), scattered);
        assert_eq!(effects, if auto == AutoRestore::Ask { vec![Effect::OfferToPutBack] } else { vec![] });
        let reaction = automation.on(&mut app, Event::Pressed(Press::PutBack), now + 600 * SECOND);
        assert_eq!(reaction.effects.is_empty(), auto == AutoRestore::Off);
        assert_eq!(frames(&w) == before, auto == AutoRestore::Ask);
    }
}

#[test]
fn waking_up_somewhere_else_is_an_arrival_like_any_other() {
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    plug_in(&w);
    automation.on(&mut app, Event::Power(Power::Woke), now);
    let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert!(matches!(effects[..], [Effect::ClearNotices, Effect::Arrived(Arrival::Restored { .. })]), "{effects:?}");
}

#[test]
fn nothing_is_put_back_while_the_displays_are_dark_again() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let before = frames(&w);
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    automation.on(&mut app, Event::Power(Power::Woke), now);
    now += SECOND;
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    assert_eq!(wait_for(&mut automation, &mut app, &mut now, 20 * SECOND), []);
    scatter(&w);
    automation.on(&mut app, Event::Power(Power::Woke), now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), before);
}

#[test]
fn windows_behind_the_lock_screen_are_put_back_once_it_is_unlocked() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let before = frames(&w);
    automation.on(&mut app, Event::Power(Power::Locked), now);
    sleep(&mut automation, &mut app, &w, now);
    let hidden = std::mem::take(&mut w.borrow_mut().windows);
    assert_eq!(wait_for(&mut automation, &mut app, &mut now, 600 * SECOND), []);
    assert_eq!(automation.next(now), None, "nothing to look for until then");

    w.borrow_mut().windows = hidden;
    automation.on(&mut app, Event::Power(Power::Unlocked), now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), before);
}

#[test]
fn windows_moved_by_hand_after_an_ignored_offer_are_not_offered_again() {
    for is_reported_late in [false, true] {
        let (w, mut app, _) = office();
        let (mut automation, mut now) = in_background(&mut app, AutoRestore::Ask);
        sleep(&mut automation, &mut app, &w, now);
        let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(effects, [Effect::OfferToPutBack]);

        w.borrow_mut().windows[0].frame.x += 300.;
        if is_reported_late {
            w.borrow_mut().displays.pop(); // With the lid closed, the display can be gone before the report.
        }
        automation.on(&mut app, Event::Power(Power::Sleeping), now);
        plug_in(&w);
        automation.on(&mut app, Event::Power(Power::Woke), now);
        let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(effects, [], "nothing moved while asleep");
    }
}

#[test]
fn an_offer_nobody_saw_still_counts_after_sleeping_again() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::Ask);
    let before = frames(&w);
    for _ in 0..2 {
        sleep(&mut automation, &mut app, &w, now);
        let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(effects, [Effect::OfferToPutBack]);
    }
    automation.on(&mut app, Event::Pressed(Press::PutBack), now);
    assert_eq!(frames(&w), before);
}

#[test]
fn a_restore_the_person_asked_for_right_after_waking_up_stays() {
    for by_notification in [true, false] {
        let (w, mut app, id) = office();
        let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
        let saved = frames(&w);
        w.borrow_mut().windows[0].frame.x += 77.;
        sleep(&mut automation, &mut app, &w, now);
        now += SECOND;
        if by_notification {
            automation.on(&mut app, Event::Pressed(Press::Restore(id)), now);
        } else {
            app.handle(Request::Restore { layout: id }).unwrap();
            automation.on(&mut app, Event::Requested, now);
        }
        assert_eq!(frames(&w), saved);
        wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(frames(&w), saved);
    }
}

#[test]
fn a_display_lost_while_windows_are_put_back_gets_them_when_it_returns() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    w.borrow_mut().windows[2].frame.x += 77.;
    let before = frames(&w);
    sleep(&mut automation, &mut app, &w, now);
    let moves = w.borrow().moves;
    w.borrow_mut().unplug_after = Some(moves + 1);
    wait_for(&mut automation, &mut app, &mut now, 3 * SECOND);
    assert_eq!(w.borrow().moves, moves + 1, "no window moves to where a display was");
    scatter(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    wait_for(&mut automation, &mut app, &mut now, 10 * SECOND);

    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), before);
}

fn use_app(automation: &mut Automation, app: &mut App<Fake, Fake>, request: Request, now: Instant) {
    let event = request.event();
    let _ = app.handle(request);
    automation.on(app, event, now);
}

#[test]
fn a_screen_that_loads_something_by_itself_does_not_end_the_sleep() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let before = frames(&w);
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    use_app(&mut automation, &mut app, Request::GetState, now);
    scatter(&w);
    automation.on(&mut app, Event::Power(Power::Woke), now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), before);
}

#[test]
fn a_missed_report_of_waking_up_does_not_keep_outdated_places() {
    let (w, mut app, id) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    automation.on(&mut app, Event::Power(Power::Sleeping), now);
    // Nobody can use the app while it sleeps.
    use_app(&mut automation, &mut app, Request::RenameLayout { layout: id, name: "Work".into() }, now);
    w.borrow_mut().windows[0].frame.x += 300.;
    let before = frames(&w);
    sleep(&mut automation, &mut app, &w, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), before);
}

#[test]
fn the_shortcut_restores_the_layout_of_the_connected_displays_even_when_nothing_happens_unasked() {
    let (w, mut app, id) = office();
    let (mut automation, now) = in_background(&mut app, AutoRestore::Off);
    let saved = frames(&w);
    scatter(&w);
    let reaction = automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now);
    let [Effect::Arrived(Arrival::Restored { layout, result, .. })] = &reaction.effects[..] else {
        panic!("{reaction:?}")
    };
    assert_eq!((layout, result.moved, reaction.look), (&id, 3, true));
    assert_eq!(frames(&w), saved);
    assert_eq!(
        automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects,
        [],
        "everything is in place"
    );
}

#[test]
fn the_shortcut_asks_once_which_of_several_layouts_it_is_for() {
    let (w, mut app, office) = office();
    let focus = make(&mut app, "Focus", &[1]).unwrap();
    app.set_preferred(&office, false).unwrap();
    let (mut automation, now) = in_background(&mut app, AutoRestore::On);
    scatter(&w);
    let scattered = frames(&w);
    let both = vec![(office.clone(), "Office".into()), (focus, "Focus".into())];
    let asked = automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects;
    assert_eq!(asked, [Effect::Arrived(Arrival::Ask(both))]);
    assert_eq!(frames(&w), scattered);

    automation.on(&mut app, Event::Pressed(Press::Restore(office.clone())), now);
    scatter(&w);
    let effects = automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects;
    assert!(matches!(&effects[..], [Effect::Arrived(Arrival::Restored { layout, .. })] if *layout == office));
}

#[test]
fn the_shortcut_offers_to_save_displays_without_a_layout() {
    let (w, mut app) = start(two_monitors());
    let (mut automation, now) = in_background(&mut app, AutoRestore::Off);
    let before = frames(&w);
    for _ in 0..2 {
        assert_eq!(
            automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects,
            [Effect::OfferToSave]
        );
    }
    assert_eq!(frames(&w), before);

    // Arranging the windows afterwards doesn't bring the same question again.
    let (w, mut app) = start(two_monitors());
    let external = w.borrow_mut().displays.pop().unwrap();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    w.borrow_mut().displays.push(external);
    automation.on(&mut app, Event::DisplaysChanged, now);
    assert_eq!(automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects, [Effect::OfferToSave]);
    let world = w.clone();
    let (_, effects) = wait_out(&mut automation, &mut app, &mut now, |look| {
        if look == 2 {
            world.borrow_mut().windows[0].frame.x += 50.;
        }
    });
    assert_eq!(effects, [Effect::ClearNotices]);

    // The laptop on its own is no place to save from a notification.
    w.borrow_mut().displays.pop();
    assert_eq!(automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects, []);
}

#[test]
fn the_shortcut_for_the_small_displays_looks_where_the_windows_are_and_moves_none() {
    let (w, mut app, _) = office();
    let now = Instant::now();
    let mut automation = Automation::new(&mut app, false, now);
    scatter(&w);
    let before = frames(&w);
    let reaction = automation.on(&mut app, Event::ShortcutPressed(Action::Peek), now);
    assert_eq!((reaction.effects, reaction.look), (vec![], true));
    assert_eq!(frames(&w), before);
}

#[test]
fn the_shortcut_restores_borrowed_positions_at_another_desk() {
    for has_settled in [true, false] {
        let (w, mut app, _) = office();
        let (mut automation, mut now) = in_background(&mut app, AutoRestore::Off);
        let saved = frames(&w);
        w.borrow_mut().displays[1].serial = 9;
        automation.on(&mut app, Event::DisplaysChanged, now);
        if has_settled {
            wait_out(&mut automation, &mut app, &mut now, |_| {});
        }
        scatter(&w);
        let r = automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now);
        assert!(matches!(&r.effects[..], [Effect::Arrived(Arrival::Restored { .. })]), "settled {has_settled}: {r:?}");
        assert_eq!(frames(&w), saved);
    }
}

#[test]
fn a_layout_is_fitted_to_unknown_displays_from_the_notification_and_nothing_else_is_asked() {
    let (w, mut app, layout) = away_from_office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let offer = Effect::Arrived(Arrival::Fit { layout: layout.clone(), name: "Office".into() });
    w.borrow_mut().displays.push(display(5, 1512., 0., 1920., 1080.));
    automation.on(&mut app, Event::DisplaysChanged, now);
    let (waits, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!((waits, effects), (vec![3 * SECOND], vec![Effect::ClearNotices, offer.clone()]));

    // The shortcut asks the same, as often as it is pressed, until the answer is yes.
    let scattered = frames(&w);
    for _ in 0..2 {
        let effects = automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now).effects;
        assert_eq!(effects, std::slice::from_ref(&offer));
    }
    assert_eq!(frames(&w), scattered);
    let r = automation.on(&mut app, Event::Pressed(Press::Fit(layout)), now);
    assert!(matches!(&r.effects[..], [Effect::Arrived(Arrival::Restored { .. })]), "{r:?}");
    let fitted = frames(&w);
    assert_ne!(fitted, scattered);
    scatter(&w);
    let r = automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now);
    assert!(matches!(&r.effects[..], [Effect::Arrived(Arrival::Restored { .. })]), "{r:?}");
    assert_eq!(frames(&w), fitted);
}

#[test]
fn a_restore_by_shortcut_right_after_waking_up_stays() {
    let (w, mut app, _) = office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let saved = frames(&w);
    w.borrow_mut().windows[0].frame.x += 77.;
    sleep(&mut automation, &mut app, &w, now);
    now += SECOND;
    automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now);
    assert_eq!(frames(&w), saved);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), saved);
}

const HOUR: Duration = Duration::from_secs(60 * 60);
/// Newer than the version that runs.
fn newer(by: u32) -> Version {
    Version(Version::running().0 + by, 0, 0)
}

/// Nothing else happens, so every wait is about the version. Answers with when it was asked for.
fn version_looks(automation: &mut Automation, app: &mut App<Fake, Fake>, now: &mut Instant, n: usize) -> Vec<Duration> {
    (0..n)
        .map(|_| {
            let wait = automation.next(*now).unwrap();
            *now += wait;
            assert_eq!(automation.on(app, Event::Waited, *now).effects, [Effect::LookForVersion]);
            wait
        })
        .collect()
}

#[test]
fn a_newer_version_is_looked_for_once_a_day_and_only_when_wanted() {
    let (_, mut app) = start(two_monitors());
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::Off); // Checks that there is nothing to wait for.
    let choose = |app: &mut App<Fake, Fake>, updates| {
        app.set_settings(Settings { updates, auto: AutoRestore::Off, ..Settings::default() }).unwrap();
    };
    choose(&mut app, true);
    automation.on(&mut app, Event::Requested, now);
    // Without an answer it tries again sooner.
    assert_eq!(version_looks(&mut automation, &mut app, &mut now, 3), [10 * SECOND, HOUR, HOUR]);
    automation.on(&mut app, Event::VersionFound(Version::running()), now);
    assert_eq!(version_looks(&mut automation, &mut app, &mut now, 1), [24 * HOUR]);

    choose(&mut app, false);
    automation.on(&mut app, Event::Requested, now);
    assert_eq!(automation.next(now), None);
}

#[test]
fn started_at_login_it_looks_for_a_version_once_the_notification_has_words() {
    let (_, mut app) = start(two_monitors());
    app.set_settings(Settings { updates: true, auto: AutoRestore::Off, ..Settings::default() }).unwrap();
    let mut now = Instant::now();
    let mut automation = Automation::new(&mut app, true, now);
    automation.on(&mut app, Event::DisplaysChanged, now);
    assert_eq!(automation.next(now), None);
    automation.on(&mut app, Event::ScreenReady, now);
    let (mut waits, mut effects) = (Duration::ZERO, vec![]);
    while effects != [Effect::LookForVersion] {
        let wait = automation.next(now).unwrap();
        (now, waits) = (now + wait, waits + wait);
        effects = automation.on(&mut app, Event::Waited, now).effects;
    }
    assert_eq!(waits, 10 * SECOND);
}

#[test]
fn each_newer_version_is_told_once_and_not_while_the_window_shows_it() {
    let (_, mut app) = start(two_monitors());
    let (mut automation, now) = in_background(&mut app, AutoRestore::Off);
    let mut find = |watching, version| {
        automation.on(&mut app, Event::Watching(watching), now);
        let effects = automation.on(&mut app, Event::VersionFound(version), now).effects;
        (effects, app.state().update)
    };
    assert_eq!(find(false, Version::running()), (vec![], None));
    assert_eq!(find(false, newer(1)), (vec![Effect::NewVersion(newer(1))], Some(newer(1))));
    assert_eq!(find(false, newer(1)), (vec![], Some(newer(1))));
    assert_eq!(find(true, newer(2)), (vec![], Some(newer(2))));
    assert_eq!(find(false, newer(2)), (vec![], Some(newer(2))));
}

#[test]
fn a_release_that_was_taken_back_is_not_offered_any_more() {
    let (_, mut app) = start(two_monitors());
    let (mut automation, now) = in_background(&mut app, AutoRestore::Off);
    let mut find = |version| {
        let effects = automation.on(&mut app, Event::VersionFound(version), now).effects;
        (effects, app.state().update)
    };
    find(newer(1));
    find(newer(2));
    assert_eq!(find(newer(1)), (vec![], Some(newer(1))));
    assert_eq!(find(Version::running()), (vec![], None));
}

/// Restores Office while the windows with these ids are on another desktop. Answers with those windows.
fn arrive_without(
    w: &Rc<RefCell<World>>,
    app: &mut App<Fake, Fake>,
    ids: &[u32],
) -> (Automation, Instant, Vec<Window>) {
    let (mut automation, mut now) = in_background(app, AutoRestore::On);
    let hidden = w.borrow_mut().windows.extract_if(.., |x| ids.contains(&x.id.0)).collect();
    w.borrow_mut().away = ids.to_vec();
    plug_in(w);
    automation.on(app, Event::DisplaysChanged, now);
    wait_out(&mut automation, app, &mut now, |_| {});
    (automation, now, hidden)
}

fn bring_back(w: &Rc<RefCell<World>>, windows: Vec<Window>) {
    w.borrow_mut().away.clear();
    w.borrow_mut().windows.extend(windows);
}

#[test]
fn a_window_on_another_desktop_goes_to_its_place_once_that_desktop_is_shown() {
    let saved = frame(&office().0, 3);
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    assert_eq!(automation.next(now), None, "it costs nothing until something is shown");

    bring_back(&w, hidden);
    assert_ne!(frame(&w, 3), saved);
    automation.on(&mut app, Event::WindowsShown, now);
    let (waits, effects) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!((waits, effects), (vec![Duration::from_millis(300)], vec![]));
    assert_eq!(frame(&w, 3), saved);

    // Once: from now on it belongs to the person.
    w.borrow_mut().windows.iter_mut().find(|x| x.id.0 == 3).unwrap().frame.x += 80.;
    automation.on(&mut app, Event::WindowsShown, now);
    assert_eq!(automation.next(now), None);
}

#[test]
fn a_late_window_joins_the_undo_of_its_restore() {
    let (w, mut app, _) = away_from_office();
    let scattered = frames(&w);
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    let change = app.last_change();
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(app.last_change(), change);
    assert_ne!(frames(&w), scattered);
    automation.on(&mut app, Event::Pressed(Press::Undo(change.unwrap())), now);
    assert_eq!(frames(&w), scattered);
}

#[test]
fn a_late_window_joins_a_restore_that_only_changed_the_sound() {
    let output = |id: &str| SoundOutput { id: id.into(), name: id.into() };
    let (w, mut app, id) = away_from_office();
    w.borrow_mut().sound =
        Sound { outputs: vec![output("mac"), output("m1")], current: Some("mac".into()), ..Sound::default() };
    app.set_sound(&id, Some(output("m1"))).unwrap();
    let scattered = frames(&w);
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[1, 2, 3]);
    let change = app.last_change();
    assert_eq!(w.borrow().sound.current.as_deref(), Some("m1"));
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!((app.last_change(), frames(&w)), (change, frames(&office().0)));
    automation.on(&mut app, Event::Pressed(Press::Undo(change.unwrap())), now);
    assert_eq!((w.borrow().sound.current.as_deref(), frames(&w)), (Some("mac"), scattered));
}

#[test]
fn after_an_undo_no_late_window_is_moved() {
    let (w, mut app, _) = away_from_office();
    let scattered = frames(&w);
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    app.undo().unwrap();
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), scattered);
}

#[test]
fn a_window_that_was_in_view_all_along_is_never_moved_later() {
    for title in ["Mail", "Docs"] {
        let (w, mut app, _) = away_from_office();
        // Both pinned windows of Chrome are out of sight, and another one is there.
        w.borrow_mut().windows.push(window(4, "chrome", "News", 300., 300.));
        let (mut automation, mut now, _) = arrive_without(&w, &mut app, &[1, 2]);
        let seen = frame(&w, 4);
        // It opens a page that has the title of a pinned one.
        w.borrow_mut().away.clear();
        w.borrow_mut().windows.iter_mut().find(|x| x.id.0 == 4).unwrap().title = title.into();
        automation.on(&mut app, Event::WindowsShown, now);
        wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(frame(&w, 4), seen, "{title}");
    }
}

#[test]
fn a_new_restore_starts_the_waits_again() {
    let (w, mut app, id) = away_from_office();
    let (mut automation, mut now, _) = arrive_without(&w, &mut app, &[3]);
    automation.on(&mut app, Event::Pressed(Press::Restore(id)), now);
    let (waits, _) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(waits, [5, 10, 20].map(|n| n * SECOND));
}

#[test]
fn an_app_that_is_busy_or_locked_away_during_a_restore_is_tried_again() {
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let scattered = frame(&w, 3);
    w.borrow_mut().stuck = vec![3];
    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    let (waits, _) = wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(waits, [3, 5, 10, 20].map(|n| n * SECOND));
    assert_eq!(frame(&w, 3), scattered);

    w.borrow_mut().stuck.clear();
    automation.on(&mut app, Event::Power(Power::Unlocked), now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_ne!(frame(&w, 3), scattered);
}

#[test]
fn other_displays_end_the_wait_for_late_windows() {
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    let places = hidden[0].frame;
    w.borrow_mut().displays.pop();
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frame(&w, 3), places);
}

#[test]
fn a_window_that_existed_during_the_restore_may_show_up_hours_later() {
    let saved = frame(&office().0, 3);
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    now += 3 * HOUR;
    automation.on(&mut app, Event::WindowsShown, now); // Another desktop, without it.
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frame(&w, 3), saved);
}

#[test]
fn a_window_opened_long_after_the_restore_stays_where_it_was_put() {
    let (w, mut app, _) = away_from_office();
    // Slack runs without a window, as apps do on macOS.
    w.borrow_mut().windows.retain(|x| x.id.0 != 3);
    let (mut automation, mut now, _) = arrive_without(&w, &mut app, &[]);
    now += HOUR;
    w.borrow_mut().windows.push(window(9, "slack", "general", 400., 300.));
    let put = frame(&w, 9);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frame(&w, 9), put);
    automation.on(&mut app, Event::WindowsShown, now);
    assert_eq!(automation.next(now), None, "nothing is waited for any more");
}

#[test]
fn a_pin_whose_only_candidate_is_a_guess_still_waits_for_the_right_window() {
    let home = frame(&office().0, 1);
    // Also when the guess happens to be in the saved position.
    for (x, y) in [(300., 300.), (home.x, home.y)] {
        let (w, mut app, _) = away_from_office();
        // Chrome was started again, so its windows are new ones.
        for x in w.borrow_mut().windows.iter_mut().filter(|x| x.bundle_id == "chrome") {
            x.id.0 += 50;
            x.mark = None;
        }
        w.borrow_mut().windows.push(window(60, "chrome", "News", x, y));
        let news = frame(&w, 60);
        let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[51, 52]);
        bring_back(&w, hidden);
        automation.on(&mut app, Event::WindowsShown, now);
        wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!((frame(&w, 51), frame(&w, 60)), (home, news));
    }
}

#[test]
fn a_display_that_is_gone_for_a_moment_does_not_end_the_wait() {
    let saved = frame(&office().0, 3);
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    let display = w.borrow_mut().displays.pop().unwrap();
    bring_back(&w, hidden);
    automation.on(&mut app, Event::DisplaysChanged, now);
    automation.on(&mut app, Event::WindowsShown, now);
    now += Duration::from_millis(300);
    automation.on(&mut app, Event::Waited, now);
    assert_ne!(frame(&w, 3), saved);

    w.borrow_mut().displays.push(display);
    automation.on(&mut app, Event::DisplaysChanged, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frame(&w, 3), saved);
}

#[test]
fn displays_that_change_between_two_late_windows_do_not_lose_the_second() {
    let saved = frames(&office().0);
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[2, 3]);
    bring_back(&w, hidden);
    let moves = w.borrow().moves;
    w.borrow_mut().unplug_after = Some(moves + 1);
    automation.on(&mut app, Event::WindowsShown, now);
    now += Duration::from_millis(300);
    automation.on(&mut app, Event::Waited, now);
    assert_ne!(frames(&w), saved);

    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frames(&w), saved);
}

#[test]
fn switching_apps_does_not_use_up_the_looks_for_a_busy_app() {
    let (w, mut app, _) = away_from_office();
    let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
    let scattered = frame(&w, 3);
    w.borrow_mut().stuck = vec![3];
    plug_in(&w);
    automation.on(&mut app, Event::DisplaysChanged, now);
    now += 3 * SECOND;
    automation.on(&mut app, Event::Waited, now);
    for _ in 0..3 {
        automation.on(&mut app, Event::WindowsShown, now);
        now += Duration::from_millis(300);
        automation.on(&mut app, Event::Waited, now);
    }
    w.borrow_mut().stuck.clear();
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_ne!(frame(&w, 3), scattered);
}

#[test]
fn an_edit_since_the_restore_is_taken_back_before_its_late_windows() {
    // Whether the restore moved windows itself, or had only late ones.
    for ids in [&[3][..], &[1, 2, 3]] {
        let saved = frames(&office().0);
        let (w, mut app, id) = away_from_office();
        let scattered = frames(&w);
        let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, ids);
        app.rename_layout(&id, "Work").unwrap();
        bring_back(&w, hidden);
        automation.on(&mut app, Event::WindowsShown, now);
        wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!((names(&mut app), frames(&w)), (vec!["Work".to_string()], saved.clone()));
        app.undo().unwrap();
        assert_eq!((names(&mut app), frames(&w)), (vec!["Office".to_string()], saved));
        app.undo().unwrap();
        assert_eq!((names(&mut app), frames(&w)), (vec!["Office".to_string()], scattered));
    }
}

#[test]
fn undoing_an_edit_keeps_the_wait_for_late_windows() {
    let saved = frame(&office().0, 3);
    let (w, mut app, id) = away_from_office();
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    app.rename_layout(&id, "Work").unwrap();
    app.undo().unwrap();
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frame(&w, 3), saved);
}

#[test]
fn an_edit_stays_the_last_change_after_the_one_before_the_restore_was_undone() {
    let saved = frames(&office().0);
    let (w, mut app, id) = away_from_office();
    app.rename_layout(&id, "Older").unwrap();
    // Only the late window is out of place, so the restore itself is no change.
    for (x, home) in w.borrow_mut().windows.iter_mut().zip(saved).take(2) {
        x.frame = home;
    }
    let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
    app.undo().unwrap();
    app.rename_layout(&id, "Newer").unwrap();
    bring_back(&w, hidden);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    app.undo().unwrap();
    assert_eq!(names(&mut app), ["Office"]);
}

#[test]
fn a_window_that_refused_and_was_moved_by_hand_hours_later_stays_there() {
    let (w, mut app, _) = away_from_office();
    w.borrow_mut().stuck = vec![3];
    let (mut automation, mut now, _) = arrive_without(&w, &mut app, &[]);
    now += 3 * HOUR;
    w.borrow_mut().stuck.clear();
    w.borrow_mut().windows.iter_mut().find(|x| x.id.0 == 3).unwrap().frame.x += 80.;
    let put = frame(&w, 3);
    automation.on(&mut app, Event::WindowsShown, now);
    wait_out(&mut automation, &mut app, &mut now, |_| {});
    assert_eq!(frame(&w, 3), put);
}

/// The laptop wakes up first. When the display takes longer than the displays are given to settle, others settle
/// meanwhile, and the fitted positions have to survive that.
#[test]
fn a_fitted_layout_is_still_there_after_sleeping_however_late_its_display_is() {
    for late in [1, 5, 60] {
        let (w, mut app, office) = away_from_office();
        w.borrow_mut().displays.push(display(5, 1512., 0., 1920., 1080.));
        app.displays_settled(AutoRestore::On);
        let (mut automation, mut now) = in_background(&mut app, AutoRestore::On);
        app.fit(&office).unwrap();
        let fitted = frames(&w);
        automation.on(&mut app, Event::Power(Power::Sleeping), now);
        let display = w.borrow_mut().displays.pop().unwrap();
        automation.on(&mut app, Event::DisplaysChanged, now);
        scatter(&w);
        now += Duration::from_secs(600);
        automation.on(&mut app, Event::Power(Power::Woke), now);
        let back = now + Duration::from_secs(late);
        while let Some(wait) = automation.next(now).filter(|wait| now + *wait < back) {
            now += wait;
            automation.on(&mut app, Event::Waited, now);
        }
        now = back;
        w.borrow_mut().displays.push(display);
        automation.on(&mut app, Event::DisplaysChanged, now);
        wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(frames(&w), fitted, "{late} seconds");
        let here = app.state().layouts.into_iter().find(|l| l.connected).unwrap();
        assert_eq!((here.pins.len(), here.borrowed_from.as_deref()), (3, Some("Office")), "{late} seconds");
        scatter(&w);
        automation.on(&mut app, Event::ShortcutPressed(Action::Restore), now);
        assert_eq!(frames(&w), fitted, "the shortcut knows them too");
    }
}

/// Like the fitted positions above: what was waiting at the desk goes on waiting there.
#[test]
fn a_late_window_still_goes_to_its_place_after_sleeping_however_late_its_display_is() {
    let saved = frame(&office().0, 3);
    for late in [1, 60] {
        let (w, mut app, _) = away_from_office();
        let (mut automation, mut now, hidden) = arrive_without(&w, &mut app, &[3]);
        automation.on(&mut app, Event::Power(Power::Sleeping), now);
        w.borrow_mut().displays.pop();
        automation.on(&mut app, Event::DisplaysChanged, now);
        automation.on(&mut app, Event::Power(Power::Woke), now);
        wait_for(&mut automation, &mut app, &mut now, late * SECOND);
        plug_in(&w);
        automation.on(&mut app, Event::DisplaysChanged, now);
        wait_out(&mut automation, &mut app, &mut now, |_| {});

        bring_back(&w, hidden);
        automation.on(&mut app, Event::WindowsShown, now);
        wait_out(&mut automation, &mut app, &mut now, |_| {});
        assert_eq!(frame(&w, 3), saved, "{late} seconds");
    }
}
