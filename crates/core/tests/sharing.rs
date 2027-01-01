//! Desks from one person to another: what a link says, and what becomes of one that somebody else made.

mod common;

use common::*;
use lapstead_core::*;

const ALL: [&str; 2] = ["chrome", "slack"];

fn apps(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

/// A link to the desk of `office`: Chrome on the laptop, Chrome and Slack on the monitor above it.
fn link() -> String {
    let (_, app, office) = office();
    app.share_desk(&office, &apps(&ALL)).unwrap()
}

/// Somebody else, with these displays and nothing saved.
fn other(displays: Vec<Display>) -> Desk {
    start(World { displays, ..World::default() })
}

fn received(app: &mut App<Fake, Fake>, link: &str) -> Vec<(String, Rect)> {
    app.read_desk(link).unwrap().windows.into_iter().map(|w| (w.bundle_id, w.rect)).collect()
}

#[test]
fn a_desk_looks_the_same_on_the_same_displays() {
    let (w, mut app, office) = office();
    let link = app.share_desk(&office, &apps(&ALL)).unwrap();
    let before = app.state();
    let desk = app.read_desk(&link).unwrap();
    assert_eq!(app.state(), before, "reading saves nothing");
    assert_eq!((desk.monitors.len(), desk.left_out), (2, 0));
    // A 240th of the monitor is 16 points.
    for (there, here) in frames(&w).iter().zip(&desk.windows) {
        assert!(there.near(&here.rect, 16.), "{there:?} {here:?}");
    }
}

#[test]
fn a_link_has_no_titles_and_no_names_and_only_the_apps_it_was_asked_for() {
    let (w, mut app, office) = office();
    let short = app.share_desk(&office, &apps(&["slack"])).unwrap();
    assert_eq!(received(&mut app, &short).iter().map(|(id, _)| &id[..]).collect::<Vec<_>>(), ["slack"]);

    let link = app.share_desk(&office, &apps(&ALL)).unwrap();
    for x in w.borrow_mut().windows.iter_mut() {
        x.title = "Secret".into();
    }
    for d in w.borrow_mut().displays.iter_mut() {
        d.name = "Secret".into();
    }
    app.refresh();
    app.rename_layout(&office, "Secret").unwrap();
    assert_eq!(app.share_desk(&office, &apps(&ALL)), Ok(link), "none of them changes a letter");
}

#[test]
fn an_app_that_goes_by_the_path_of_its_file_stays_out() {
    let mut world = two_monitors();
    world.windows[0].bundle_id = "C:\\Users\\aiden\\app.exe".into();
    let id = world.windows[0].bundle_id.clone();
    let (_, mut app) = start(world);
    let layout = make(&mut app, "Office", &[1, 3]).unwrap();
    let link = app.share_desk(&layout, &apps(&[&id, "slack"])).unwrap();
    assert_eq!(received(&mut app, &link).len(), 1);
}

#[test]
fn other_displays_get_the_same_shares() {
    let (_, mut app) = other(vec![display(0, 0., 0., 1000., 825.), display(9, 1000., 0., 2000., 1025.)]);
    let desk = app.read_desk(&link()).unwrap();
    assert_eq!(desk.left_out, 0);
    let on_monitor = |r: &Rect| r.x >= 1000.;
    assert_eq!(desk.windows.iter().map(|w| on_monitor(&w.rect)).collect::<Vec<_>>(), [false, true, true]);
}

#[test]
fn on_a_laptop_alone_the_display_with_the_most_windows_counts() {
    let (_, mut app) = other(vec![display(0, 0., 0., 1000., 825.)]);
    let desk = app.read_desk(&link()).unwrap();
    assert_eq!((desk.windows.len(), desk.left_out), (2, 1));
    let screen = Rect::new(0., 25., 1000., 800.);
    assert!(desk.windows.iter().all(|w| w.rect.fit_into(&screen) == w.rect));
}

#[test]
fn a_desk_of_a_laptop_goes_to_the_largest_display() {
    let laptop = World { displays: vec![display(0, 0., 0., 1512., 982.)], ..two_monitors() };
    let (_, mut app) = start(laptop);
    let layout = make(&mut app, "Cafe", &[1]).unwrap();
    let link = app.share_desk(&layout, &apps(&ALL)).unwrap();
    let (_, mut app) = other(vec![display(0, 0., 0., 1000., 825.), display(9, 1000., 0., 2000., 1025.)]);
    assert!(received(&mut app, &link)[0].1.x >= 1000.);
}

#[test]
fn an_added_desk_is_a_layout_like_any_other_and_moves_nothing() {
    let link = link();
    let (w, mut app) = start(two_monitors());
    let before = frames(&w);
    let id = app.add_desk(&link, "Received", &apps(&ALL)).unwrap();
    assert_eq!((frames(&w), names(&mut app)), (before, apps(&["Received"])));
    let l = app.state().layouts.into_iter().find(|l| l.id == id).unwrap();
    assert!(l.connected && l.saved && l.pins.len() == 3);
    assert!(l.pins.iter().all(|pin| !pin.guessed), "the open windows belong to it");

    scatter(&w);
    assert_eq!(app.restore_certain(&id).unwrap().moved, 3);
    app.undo().unwrap();
    app.undo().unwrap();
    assert!(names(&mut app).is_empty());
}

#[test]
fn an_added_desk_has_a_free_name_and_only_the_apps_that_were_kept() {
    let link = link();
    let (_, mut app) = start(two_monitors());
    app.add_desk(&link, "Received", &apps(&ALL)).unwrap();
    let id = app.add_desk(&link, " received ", &apps(&["slack"])).unwrap();
    let l = app.state().layouts.into_iter().find(|l| l.id == id).unwrap();
    assert_eq!((l.name.as_str(), l.pins.len()), ("received 2", 1));
    assert_eq!(app.add_desk(&link, " ", &[]), Err(Error::NameEmpty));
}

#[test]
fn an_app_that_opens_later_goes_to_its_place() {
    let link = link();
    let (w, mut app) = start(World { windows: vec![], running: vec![], ..two_monitors() });
    let id = app.add_desk(&link, "Received", &apps(&["slack"])).unwrap();
    open(&w, vec![window(7, "slack", "random", 0., 0.)]);
    app.refresh();
    assert_eq!(app.restore(&id).unwrap().moved, 1);
}

#[test]
fn without_a_display_or_with_a_broken_link_nothing_is_added() {
    let (_, mut app) = other(vec![]);
    assert_eq!(app.read_desk(&link()), Err(Error::NoDisplay));
    assert_eq!(app.add_desk("https://example.com", "Received", &apps(&ALL)), Err(Error::NotADesk));
    assert!(names(&mut app).is_empty());
}
