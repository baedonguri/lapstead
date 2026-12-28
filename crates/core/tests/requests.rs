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
    assert_eq!(app.state().settings, Settings { auto: AutoRestore::On, place: true }, "before any choice");
    let old = request(json!({ "type": "adoptSettings", "settings": { "auto": "ask", "place": false } }));
    app.handle(old).unwrap();
    assert_eq!(w.borrow().settings, Some(Settings { auto: AutoRestore::Ask, place: false }));

    let chosen = Settings { auto: AutoRestore::Off, place: true };
    app.handle(Request::SetSettings { settings: chosen }).unwrap();
    let revision = app.state().revision;
    app.handle(Request::AdoptSettings { settings: Settings::default() }).unwrap();
    assert_eq!((app.state().settings, app.state().revision), (chosen, revision), "the later choice stays");

    // The next start reads them before any screen is there.
    let again = App::new(Fake(w.clone()), Fake(w.clone()));
    assert_eq!(again.settings(), chosen);

    w.borrow_mut().disk_full = true;
    let refused = app.handle(Request::SetSettings { settings: Settings::default() });
    assert!(matches!(refused, Err(Error::SaveFailed(_))));
    assert_eq!(app.state().settings, chosen, "what could not be saved does not count");
}
