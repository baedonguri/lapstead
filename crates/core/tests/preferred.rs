//! Several layouts for the same displays: which one is restored without asking.

mod common;

use common::*;
use lapstead_core::*;

fn shared(app: &mut App<Fake, Fake>, id: &LayoutId) -> Option<Shared> {
    app.state().layouts.into_iter().find(|l| l.id == *id).unwrap().shared
}

fn preferring(id: Option<&LayoutId>) -> Option<Shared> {
    Some(Shared { preferred: id.cloned() })
}

/// The name of the layout that comes back with the displays.
fn restored(w: &std::rc::Rc<std::cell::RefCell<World>>, app: &mut App<Fake, Fake>) -> Option<String> {
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    scatter(w);
    plug_in(w);
    match app.displays_settled(AutoRestore::On) {
        Arrival::Restored { name, .. } => Some(name),
        _ => None,
    }
}

#[test]
fn a_desk_of_somebody_else_does_not_take_over() {
    let (w, mut app, office) = office();
    app.displays_settled(AutoRestore::On);
    let link = app.share_desk(&office, &["chrome".into()]).unwrap();
    let received = app.add_desk(&link, "Received", &["chrome".into()]).unwrap();
    assert_eq!(shared(&mut app, &office), preferring(Some(&office)));
    assert_eq!(shared(&mut app, &received), preferring(Some(&office)));
    assert_eq!(restored(&w, &mut app).as_deref(), Some("Office"));

    // Without it everything is as before.
    app.delete_layout(&received).unwrap();
    assert_eq!(shared(&mut app, &office), None);
    assert_eq!(restored(&w, &mut app).as_deref(), Some("Office"));
}

#[test]
fn the_shortcut_goes_on_with_the_layout_from_before() {
    let (w, mut app, _) = office();
    make(&mut app, "Second", &[1]).unwrap();
    scatter(&w);
    assert!(matches!(app.restore_in_use(), Arrival::Restored { name, .. } if name == "Office"));
}

#[test]
fn the_person_picks_another_one_or_none() {
    let (w, mut app, office) = office();
    app.displays_settled(AutoRestore::On);
    let second = make(&mut app, "Second", &[1, 2]).unwrap();
    app.set_preferred(&second, true).unwrap();
    assert_eq!(shared(&mut app, &office), preferring(Some(&second)));
    assert_eq!(restored(&w, &mut app).as_deref(), Some("Second"));

    app.set_preferred(&second, false).unwrap();
    assert_eq!(shared(&mut app, &office), preferring(None));
    assert_eq!(restored(&w, &mut app), None, "it asks");

    // Where the app asks already, one more layout changes nothing.
    make(&mut app, "Third", &[3]).unwrap();
    assert_eq!(shared(&mut app, &office), preferring(None));
}

#[test]
fn an_empty_layout_stands_in_nobodys_way() {
    let (w, mut app) = start(two_monitors());
    app.displays_settled(AutoRestore::On);
    let empty = make(&mut app, "Empty", &[]).unwrap();
    let full = make(&mut app, "Full", &[1, 2]).unwrap();
    assert_eq!((shared(&mut app, &empty), shared(&mut app, &full)), (None, None));
    assert_eq!(restored(&w, &mut app).as_deref(), Some("Full"));
}

#[test]
fn a_layout_that_moves_to_other_displays_leaves_its_place_there() {
    let (w, mut app, office) = office();
    let second = make(&mut app, "Second", &[1]).unwrap();
    app.set_preferred(&second, true).unwrap();
    w.borrow_mut().displays[1] = display(7, 1512., 0., 1920., 1080.);
    app.refresh();
    let third = make(&mut app, "Third", &[1]).unwrap();
    app.set_monitors(&second, None).unwrap();
    assert_eq!(shared(&mut app, &third), preferring(Some(&third)));
    assert_eq!(shared(&mut app, &office), None);
}

/// Another display of the same model borrows the positions of the office without being saved.
#[test]
fn borrowed_positions_are_not_lost_to_a_desk_of_somebody_else() {
    let (w, mut app, office) = office();
    let link = app.share_desk(&office, &["slack".into()]).unwrap();
    w.borrow_mut().displays[1].serial = 9;
    app.refresh();
    let borrowed = app.state().layouts.into_iter().find(|l| l.connected).unwrap();
    assert_eq!((borrowed.saved, borrowed.pins.len()), (false, 3));
    let received = app.add_desk(&link, "Received", &["slack".into()]).unwrap();
    assert_eq!(shared(&mut app, &received), preferring(Some(&borrowed.id)));
    app.undo().unwrap();
    assert_eq!(names(&mut app), ["Office"]);
}

#[test]
fn a_shared_setup_still_lends_the_positions_of_the_preferred_layout() {
    let (w, mut app, _) = office();
    make(&mut app, "Second", &[1]).unwrap();
    w.borrow_mut().displays[1].serial = 9;
    app.refresh();
    let here = app.state().layouts.into_iter().find(|l| l.connected).unwrap();
    assert_eq!(here.borrowed_from.as_deref(), Some("Office"));
}
