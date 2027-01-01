//! Requests as the screen sends them: their JSON, what they answer with, and when the desktop is looked at again.

mod common;

use common::*;
use lapstead_core::*;
use serde_json::{from_value, json, to_value};
use std::collections::BTreeMap;

fn request(value: serde_json::Value) -> Request {
    from_value(value).expect("a request the screen may send")
}

#[test]
fn a_request_reads_the_json_of_the_screen() {
    let pin =
        request(json!({ "type": "pinAt", "layout": "a", "window": 3, "rect": { "x": 1, "y": 2, "w": 3, "h": 4 } }));
    let rect = Rect { x: 1., y: 2., w: 3., h: 4. };
    assert_eq!(pin, Request::PinAt { layout: "a".into(), window: WindowId(3), rect });
    assert_eq!(request(json!({ "type": "undo" })), Request::Undo);
    let from_here = request(json!({ "type": "setMonitors", "layout": "a", "from": null }));
    assert_eq!(from_here, Request::SetMonitors { layout: "a".into(), from: None });
}

#[test]
fn an_answer_is_only_its_value_for_the_screen() {
    assert_eq!(to_value(Answer::Nothing).unwrap(), json!(null));
    assert_eq!(to_value(Answer::Touched(None)).unwrap(), json!(null));
    assert_eq!(to_value(Answer::Count(2)).unwrap(), json!(2));
    assert_eq!(to_value(Answer::Layout("a".into())).unwrap(), json!("a"));
    assert_eq!(to_value(Answer::Restored(Restored::default())).unwrap()["moved"], json!(0));
}

#[test]
fn a_request_does_what_its_method_does() {
    let (w, mut app, office) = office();
    scatter(&w);
    let before = frames(&w);
    let Ok(Answer::Restored(restored)) = app.handle(Request::Restore { layout: office.clone() }) else {
        panic!("restoring answers with what it did");
    };
    assert_eq!(restored.moved, 3);
    assert_ne!(frames(&w), before);
    assert_eq!(app.handle(Request::Undo), Ok(Answer::Touched(None)));
    assert_eq!(frames(&w), before);

    let created = app.handle(request(json!({ "type": "createLayout", "look": look_json("Home") })));
    let Ok(Answer::Layout(home)) = created else { panic!("creating answers with the id") };
    let taken = Request::RenameLayout { layout: office, name: "home".into() };
    assert_eq!(app.handle(taken), Err(Error::NameTaken("home".into())));
    assert_eq!(app.handle(Request::DeleteLayout { layout: home.clone() }), Ok(Answer::Nothing));
    let back = Some(Touched { layout: home, name: "Home".into() });
    assert_eq!(app.handle(Request::Undo), Ok(Answer::Touched(back.clone())));
    assert_eq!(app.handle(Request::Redo), Ok(Answer::Touched(back)));
}

fn look_json(name: &str) -> serde_json::Value {
    json!({ "name": name, "icon": null, "openApps": false })
}

#[test]
fn only_a_request_that_may_move_something_looks_at_the_desktop_again() {
    let (w, mut app, office) = office();
    let seen = |app: &mut App<Fake, Fake>| app.state().layouts[0].open.len();
    let open_before = seen(&mut app);
    open(&w, vec![window(9, "Notes", "New", 0., 0.)]);
    app.handle(Request::RenameLayout { layout: office, name: "Work".into() }).unwrap();
    assert_eq!(seen(&mut app), open_before, "a rename shows the windows of the last look");
    app.handle(Request::GetState).unwrap();
    assert_eq!(seen(&mut app), open_before + 1);
}

#[test]
fn settings_are_kept_and_an_older_choice_is_adopted_only_once() {
    let (w, mut app, _) = office();
    assert_eq!(app.state().settings, Settings::default(), "before any choice");
    let old = request(json!({ "type": "adoptSettings", "choices": { "auto": "ask", "place": false } }));
    app.handle(old).unwrap();
    assert_eq!(
        w.borrow().settings,
        Some(Settings {
            auto: AutoRestore::Ask,
            animate: true,
            place: false,
            magnet: true,
            throw: false,
            shake: false,
            hide: true,
            shortcuts: Shortcuts::new(),
            updates: false
        })
    );

    let chosen = Settings { auto: AutoRestore::Off, place: false, ..Settings::default() };
    app.handle(Request::ChangeSettings { change: auto(AutoRestore::Off) }).unwrap();
    let revision = app.state().revision;
    app.handle(Request::AdoptSettings { choices: SettingsChange::default() }).unwrap();
    assert_eq!((app.state().settings, app.state().revision), (chosen.clone(), revision), "the later choice stays");

    // The next start reads them before any screen is there.
    let again = App::new(Fake(w.clone()), Fake(w.clone()));
    assert_eq!(again.settings(), chosen);

    w.borrow_mut().disk_full = true;
    let refused = app.handle(Request::ChangeSettings { change: auto(AutoRestore::On) });
    assert!(matches!(refused, Err(Error::SaveFailed(_))));
    assert_eq!(app.state().settings, chosen, "what could not be saved does not count");
}

/// The screen sends the second change before it has heard of the first.
#[test]
fn a_change_of_one_setting_leaves_the_others_alone() {
    let (_, mut app, _) = office();
    let mut change =
        |change: serde_json::Value| app.handle(request(json!({ "type": "changeSettings", "change": change }))).unwrap();
    change(json!({ "animate": false }));
    change(json!({ "auto": "ask" }));
    change(json!({ "shortcuts": { "restore": keys("R") } }));
    change(json!({ "shortcuts": { "peek": keys("P") } }));
    change(json!({ "shortcuts": { "restore": null } }));
    let shortcuts = Shortcuts::from([(Action::Peek, keys("P"))]);
    assert_eq!(app.settings(), Settings { auto: AutoRestore::Ask, animate: false, shortcuts, ..Settings::default() });
}

#[test]
fn settings_that_cannot_be_read_move_nothing_and_are_kept() {
    let (w, mut app, _) = office();
    let off = Settings { auto: AutoRestore::Off, shortcuts: restore_with(keys("R")), ..Settings::default() };
    app.set_settings(off.clone()).unwrap();
    w.borrow_mut().bad_settings = true;
    let mut app = restart(&w);
    let state = app.state();
    assert_eq!(state.settings_error, Some(Error::BadVersion(3)));
    assert_eq!((state.settings.auto, state.settings.place, state.settings.magnet), (AutoRestore::Off, false, false));

    // An older choice of the screen is no reason to forget what is in the file.
    app.handle(Request::AdoptSettings { choices: SettingsChange::default() }).unwrap();
    assert_eq!(w.borrow().settings, Some(off.clone()));

    // Repaired meanwhile, they count again.
    w.borrow_mut().bad_settings = false;
    app.handle(Request::GetState).unwrap();
    assert_eq!((app.state().settings_error, app.settings()), (None, off.clone()));
    assert_eq!(w.borrow().shortcuts, off.shortcuts);

    // Without a copy of the old ones a choice is refused, and with one it counts.
    w.borrow_mut().bad_settings = true;
    w.borrow_mut().disk_full = true;
    let mut app = restart(&w);
    let on = || Request::ChangeSettings { change: auto(AutoRestore::On) };
    assert!(matches!(app.handle(on()), Err(Error::SaveFailed(_))));
    assert_eq!(w.borrow().settings, Some(off));
    w.borrow_mut().disk_full = false;
    app.handle(on()).unwrap();
    assert!(w.borrow().kept_settings);
    assert_eq!((app.state().settings_error, app.settings().auto), (None, AutoRestore::On));
}

/// Only the answer to what happens by itself ends the warning. Anything else would leave it off without a word.
#[test]
fn another_choice_does_not_answer_what_unreadable_settings_leave_open() {
    for (auto, others) in [(AutoRestore::Ask, true), (AutoRestore::Off, false)] {
        let (w, _, _) = office();
        w.borrow_mut().bad_settings = true;
        let mut app = restart(&w);
        let before = w.borrow().settings.clone();
        let mut change = |change| app.handle(Request::ChangeSettings { change }).map(drop).unwrap();
        change(SettingsChange { shake: Some(true), ..Default::default() });
        change(SettingsChange { animate: Some(false), ..Default::default() });
        let state = app.state();
        assert!(state.settings_error.is_some() && state.settings.shake && !state.settings.animate);
        assert_eq!((state.settings.auto, &w.borrow().settings), (AutoRestore::Off, &before));

        app.handle(Request::ChangeSettings { change: self::auto(auto) }).unwrap();
        assert_eq!(app.state().settings_error, None);
        let chosen =
            Settings { auto, shake: true, animate: false, place: others, magnet: others, ..Settings::default() };
        assert_eq!(w.borrow().settings, Some(chosen));
    }
}

#[test]
fn an_app_that_takes_the_place_of_another_counts_on() {
    let (w, mut app, _) = office();
    let last = app.state().revision;
    let mut next = restart(&w);
    next.take_over(last);
    assert!(next.state().revision > last);
}

fn auto(auto: AutoRestore) -> SettingsChange {
    SettingsChange { auto: Some(auto), ..SettingsChange::default() }
}

fn keys(label: &str) -> Shortcut {
    Shortcut { key: format!("Key{label}"), label: label.into(), ctrl: true, alt: true, ..Shortcut::default() }
}

fn restore_with(shortcut: Shortcut) -> Shortcuts {
    Shortcuts::from([(Action::Restore, shortcut)])
}

fn choose(app: &mut App<Fake, Fake>, shortcuts: Shortcuts) -> Result<Answer, Error> {
    let mut change: BTreeMap<Action, Option<Shortcut>> =
        app.settings().shortcuts.into_keys().map(|a| (a, None)).collect();
    change.extend(shortcuts.into_iter().map(|(action, shortcut)| (action, Some(shortcut))));
    app.handle(Request::ChangeSettings {
        change: SettingsChange { shortcuts: Some(change), ..SettingsChange::default() },
    })
}

#[test]
fn the_system_reports_the_shortcuts_that_are_saved() {
    let (w, mut app, _) = office();
    let r = json!({ "key": "KeyR", "label": "R", "ctrl": true, "alt": true, "shift": false, "meta": false });
    let change = json!({ "shortcuts": { "restore": r } });
    app.handle(request(json!({ "type": "changeSettings", "change": change }))).unwrap();
    assert_eq!(w.borrow().shortcuts, restore_with(keys("R")));

    // The next start listens before any screen is there.
    w.borrow_mut().shortcuts.clear();
    let mut again = App::new(Fake(w.clone()), Fake(w.clone()));
    assert_eq!(w.borrow().shortcuts, restore_with(keys("R")));
    assert!(again.state().refused_shortcuts.is_empty());

    choose(&mut again, Shortcuts::new()).unwrap();
    assert!(w.borrow().shortcuts.is_empty());
}

#[test]
fn a_shortcut_that_does_not_work_is_not_saved() {
    let (w, mut app, _) = office();
    choose(&mut app, restore_with(keys("R"))).unwrap();
    let one_modifier = Shortcut { alt: false, ..keys("C") };
    assert_eq!(choose(&mut app, restore_with(one_modifier)), Err(Error::ShortcutRefused));
    w.borrow_mut().taken_keys.push("KeyT".into());
    assert_eq!(choose(&mut app, restore_with(keys("T"))), Err(Error::ShortcutRefused));
    w.borrow_mut().disk_full = true;
    assert!(matches!(choose(&mut app, restore_with(keys("S"))), Err(Error::SaveFailed(_))));

    let state = app.state();
    assert_eq!((state.settings.shortcuts, state.refused_shortcuts.len()), (restore_with(keys("R")), 0));
    assert_eq!(w.borrow().shortcuts, restore_with(keys("R")), "the one before still works");
}

#[test]
fn two_actions_never_have_the_same_keys() {
    let (w, mut app, _) = office();
    choose(&mut app, restore_with(keys("R"))).unwrap();
    let both = |unfold: Shortcut| Shortcuts::from([(Action::Restore, keys("R")), (Action::Unfold, unfold)]);
    // Another label for the same key is what a change of the keyboard layout looks like.
    for same in [keys("R"), Shortcut { label: "K".into(), ..keys("R") }] {
        assert_eq!(choose(&mut app, both(same)), Err(Error::ShortcutRefused));
        assert_eq!(w.borrow().shortcuts, restore_with(keys("R")), "the one before still works");
        assert_eq!(app.state().settings.shortcuts, restore_with(keys("R")));
    }
    choose(&mut app, both(keys("U"))).unwrap();
    assert_eq!(w.borrow().shortcuts, both(keys("U")));

    // Only a settings file edited by hand can have both.
    w.borrow_mut().settings = Some(Settings { shortcuts: both(keys("R")), ..Settings::default() });
    let mut again = App::new(Fake(w.clone()), Fake(w.clone()));
    assert!(w.borrow().shortcuts.is_empty());
    assert_eq!(again.state().refused_shortcuts, [Action::Restore, Action::Unfold].into());
}

#[test]
fn the_state_says_when_another_app_took_a_shortcut_before_the_start() {
    let (w, mut app, _) = office();
    choose(&mut app, restore_with(keys("R"))).unwrap();
    w.borrow_mut().taken_keys.push("KeyR".into());
    let mut again = App::new(Fake(w.clone()), Fake(w.clone()));
    assert!(again.state().refused_shortcuts.contains(&Action::Restore));
    choose(&mut again, Shortcuts::new()).unwrap();
    assert!(again.state().refused_shortcuts.is_empty());
}

#[test]
fn a_shortcut_that_could_not_be_saved_is_given_back() {
    let (w, mut app, _) = office();
    w.borrow_mut().disk_full = true;
    assert!(choose(&mut app, restore_with(keys("R"))).is_err());
    assert!(w.borrow().shortcuts.is_empty());
}

#[test]
fn every_action_has_keys_of_its_own() {
    let (w, mut app, _) = office();
    let both = |peek: &str| Shortcuts::from([(Action::Restore, keys("R")), (Action::Peek, keys(peek))]);
    choose(&mut app, both("D")).unwrap();
    assert_eq!(w.borrow().shortcuts, both("D"));
    assert_eq!(choose(&mut app, both("R")), Err(Error::ShortcutRefused));
    assert_eq!(w.borrow().shortcuts, both("D"), "those before still work");

    // Another app took one of them. That doesn't stand in the way of the other.
    w.borrow_mut().taken_keys.push("KeyR".into());
    choose(&mut app, both("E")).unwrap();
    assert_eq!(app.state().refused_shortcuts, [Action::Restore].into());
    assert_eq!(w.borrow().shortcuts, Shortcuts::from([(Action::Peek, keys("E"))]));
}

#[test]
fn a_single_key_in_a_settings_file_is_not_taken_from_other_apps() {
    let (w, _, _) = office();
    let bare = Shortcut { ctrl: false, alt: false, ..keys("R") };
    w.borrow_mut().settings = Some(Settings { shortcuts: restore_with(bare), ..Settings::default() });
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    assert!(w.borrow().shortcuts.is_empty());
    assert!(app.state().refused_shortcuts.contains(&Action::Restore));
}
