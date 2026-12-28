//! When the app acts by itself. Time is a value here, so twenty seconds of waiting take no time at all.

mod common;

use common::*;
use lapstead_core::*;
use std::time::{Duration, Instant};

const SECOND: Duration = Duration::from_secs(1);

/// An app that is in the background with "restore by itself" chosen, after its first look at the displays.
fn in_background(app: &mut App<Fake, Fake>, auto: AutoRestore) -> (Automation, Instant) {
    let now = Instant::now();
    let mut automation = Automation::new(app, false, now);
    app.set_settings(Settings { auto, place: true }).unwrap();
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
    assert_eq!(automation.on(&mut app, Event::Waited, now), Reaction { effects: vec![], look: true });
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
    w.borrow_mut().settings = Some(Settings { auto: AutoRestore::On, place: false });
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
