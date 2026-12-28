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
