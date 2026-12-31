//! Requests as the screen sends them: their JSON, what they answer with, and when the desktop is looked at again.

mod common;

use common::*;
use lapstead_core::*;
use serde_json::{from_value, json, to_value};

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
    assert_eq!(app.handle(Request::Undo), Ok(Answer::Nothing));
    assert_eq!(frames(&w), before);

    let created = app.handle(request(json!({ "type": "createLayout", "look": look_json("Home") })));
    let Ok(Answer::Layout(home)) = created else { panic!("creating answers with the id") };
    let taken = Request::RenameLayout { layout: office, name: "home".into() };
    assert_eq!(app.handle(taken), Err(Error::NameTaken("home".into())));
    assert_eq!(app.handle(Request::DeleteLayout { layout: home }), Ok(Answer::Nothing));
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
    let old =
        request(json!({ "type": "adoptSettings", "settings": { "auto": "ask", "place": false, "shortcuts": {} } }));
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
            shortcuts: Shortcuts::new(),
            updates: false
        })
    );

    let chosen = Settings { auto: AutoRestore::Off, ..Settings::default() };
    app.handle(Request::SetSettings { settings: chosen.clone() }).unwrap();
    let revision = app.state().revision;
    app.handle(Request::AdoptSettings { settings: Settings::default() }).unwrap();
    assert_eq!((app.state().settings, app.state().revision), (chosen.clone(), revision), "the later choice stays");

    // The next start reads them before any screen is there.
    let again = App::new(Fake(w.clone()), Fake(w.clone()));
    assert_eq!(again.settings(), chosen);

    w.borrow_mut().disk_full = true;
    let refused = app.handle(Request::SetSettings { settings: Settings::default() });
    assert!(matches!(refused, Err(Error::SaveFailed(_))));
    assert_eq!(app.state().settings, chosen, "what could not be saved does not count");
}

fn keys(label: &str) -> Shortcut {
    Shortcut { key: format!("Key{label}"), label: label.into(), ctrl: true, alt: true, ..Shortcut::default() }
}

fn restore_with(shortcut: Shortcut) -> Shortcuts {
    Shortcuts::from([(Action::Restore, shortcut)])
}

fn choose(app: &mut App<Fake, Fake>, shortcuts: Shortcuts) -> Result<Answer, Error> {
    app.handle(Request::SetSettings { settings: Settings { shortcuts, ..Settings::default() } })
}

#[test]
fn the_system_reports_the_shortcuts_that_are_saved() {
    let (w, mut app, _) = office();
    let r = json!({ "key": "KeyR", "label": "R", "ctrl": true, "alt": true, "shift": false, "meta": false });
    let settings = json!({ "auto": "on", "place": true, "shortcuts": { "restore": r } });
    app.handle(request(json!({ "type": "setSettings", "settings": settings }))).unwrap();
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
