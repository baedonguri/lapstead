//! A saved layout on displays it was not made for, such as those of a hotel or a meeting room.

mod common;

use common::*;
use lapstead_core::*;
use std::{cell::RefCell, rc::Rc};

type Hotel = (Rc<RefCell<World>>, App<Fake, Fake>, LayoutId);

/// Half as large as the display at the office, and of another model.
fn projector() -> Display {
    display(5, 1512., 0., 1920., 1080.)
}

/// Away from the office, with the windows mixed up and a display nobody has seen before.
fn at_the_hotel() -> Hotel {
    let (w, app, office) = away_from_office();
    w.borrow_mut().displays.push(projector());
    (w, app, office)
}

fn offer(office: &LayoutId) -> Arrival {
    Arrival::Fit { layout: office.clone(), name: "Office".into() }
}

fn here(app: &mut App<Fake, Fake>) -> LayoutView {
    app.state().layouts.into_iter().find(|l| l.connected).unwrap()
}

/// The windows on the projector, at the same shares of it as at the office. The one on the laptop stays the same.
fn fitted() -> Vec<Rect> {
    let (from, to) = (two_monitors().displays[1].visible, projector().visible);
    let at_office = two_monitors().windows.into_iter().map(|w| w.frame);
    let fits = |f: Rect| if from.overlap(&f) > 0. { f.ratio_of(&from).from_ratio(&to) } else { f };
    at_office.map(fits).collect()
}

#[test]
fn unknown_displays_get_a_saved_layout_only_once_the_person_says_so() {
    for auto in [AutoRestore::On, AutoRestore::Ask] {
        let (w, mut app, office) = at_the_hotel();
        let scattered = frames(&w);
        assert_eq!(app.displays_settled(auto), offer(&office));
        assert_eq!(frames(&w), scattered);
        let before = here(&mut app);
        assert_eq!((before.name.as_str(), before.pins.len(), &before.borrowed_from), ("M5", 0, &None));
        assert_eq!(before.fitting, Some(Fitting { layout: office.clone(), name: "Office".into() }));

        let Arrival::Restored { name, result, layout, change, .. } = app.fit_arrived(&office) else { panic!() };
        assert_eq!((name.as_str(), result.moved, &layout), ("Office", 3, &before.id));
        assert!(frames(&w).iter().zip(fitted()).all(|(a, b)| a.near(&b, 1.)), "{:?}", frames(&w));
        let after = here(&mut app);
        assert_eq!((after.name.as_str(), after.pins.len(), after.fitting), ("M5", 3, None));
        assert_eq!((after.borrowed_from.as_deref(), after.saved), (Some("Office"), false));
        assert_eq!(w.borrow().saved.len(), 1, "fitting stores nothing");

        app.undo_change(change.unwrap()).unwrap();
        assert_eq!(frames(&w), scattered);
        assert_eq!(here(&mut app), before);
    }
    let (_, mut app, _) = at_the_hotel();
    assert_eq!(app.displays_settled(AutoRestore::Off), Arrival::Nothing);
}

#[test]
fn a_fitted_layout_works_like_any_other_until_the_displays_change() {
    let (w, mut app, office) = at_the_hotel();
    close(&w, "slack");
    app.displays_settled(AutoRestore::On);
    open(&w, vec![window(9, "slack", "general", 0., 100.)]);
    assert!(!app.app_started("slack", true), "nobody said yes so far");
    app.fit(&office).unwrap();

    close(&w, "slack");
    open(&w, vec![window(10, "slack", "general", 0., 100.)]);
    assert!(app.app_started("slack", true));
    app.place_starting();
    assert!(frame(&w, 10).near(&fitted()[2], 1.));
    scatter(&w);
    assert!(matches!(app.restore_in_use(), Arrival::Restored { .. }));

    // A display that is gone for a moment changes nothing. Another place does, and the answer there may be another one.
    w.borrow_mut().displays.pop();
    app.refresh();
    w.borrow_mut().displays.push(projector());
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Same);
    assert_eq!(here(&mut app).pins.len(), 3);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.push(projector());
    assert_eq!(app.displays_settled(AutoRestore::On), offer(&office), "it asks again where the answer was yes");
    assert!(here(&mut app).pins.is_empty());
}

#[test]
fn an_offer_nobody_wanted_comes_only_once() {
    for taken_back in [false, true] {
        let (w, mut app, office) = at_the_hotel();
        assert_eq!(app.displays_settled(AutoRestore::On), offer(&office));
        assert!(!app.is_unknown(), "saving is not offered on top of it");
        if taken_back {
            app.fit_arrived(&office);
            app.undo().unwrap();
        }
        w.borrow_mut().displays.pop();
        app.displays_settled(AutoRestore::On);
        w.borrow_mut().displays.push(projector());
        assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Nothing);
    }
}

#[test]
fn the_first_change_makes_a_fitted_layout_one_of_its_own() {
    let (w, mut app, office) = at_the_hotel();
    app.displays_settled(AutoRestore::On);
    app.fit(&office).unwrap();
    let l = here(&mut app);
    app.unpin(&l.id, &l.pins[2].id).unwrap();
    let saved = w.borrow().saved.iter().map(|l| (l.name.clone(), l.pins.len())).collect::<Vec<_>>();
    assert_eq!(saved, [("M5".into(), 2), ("Office".into(), 3)]);
    assert_eq!(here(&mut app).fitting, None);
}

#[test]
fn the_closest_layout_is_offered() {
    let (w, mut app, _) = office();
    w.borrow_mut().displays.push(display(2, 1512., 0., 2560., 1440.));
    w.borrow_mut().windows[2].frame = Rect::new(1600., 100., 600., 400.);
    app.refresh();
    let two = make(&mut app, "Two displays", &[1, 2, 3]).unwrap();
    let offered = |app: &mut App<Fake, Fake>| here(app).fitting.map(|f| f.name);

    w.borrow_mut().displays = vec![display(0, 0., 0., 1512., 982.), projector()];
    app.refresh();
    assert_eq!(offered(&mut app).as_deref(), Some("Office"), "as many displays");
    w.borrow_mut().displays.push(display(6, 3432., 0., 1920., 1080.));
    app.refresh();
    assert_eq!(offered(&mut app).as_deref(), Some("Two displays"));
    w.borrow_mut().displays = vec![display(0, 0., 0., 1512., 982.), display(2, 1512., 0., 2560., 1440.)];
    app.refresh();
    assert_eq!(offered(&mut app).as_deref(), Some("Two displays"), "one of its displays is here");
    app.delete_layout(&two).unwrap();
    assert_eq!(offered(&mut app).as_deref(), Some("Office"));

    close(&w, "chrome");
    close(&w, "slack");
    app.refresh();
    assert_eq!(offered(&mut app), None, "no app of it is running");
}

#[test]
fn too_late_an_answer_does_nothing() {
    let (w, mut app, office) = at_the_hotel();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.pop();
    let before = frames(&w);
    assert_eq!(app.fit_arrived(&office), Arrival::Nothing);
    assert_eq!(app.fit(&office), Err(Error::WorkspaceGone));
    plug_in(&w);
    assert_eq!(app.fit_arrived(&office), Arrival::Nothing, "these displays have a layout");
    assert_eq!(frames(&w), before);
}

#[test]
fn a_window_that_is_only_a_guess_moves_only_for_someone_who_sees_it() {
    let (w, mut app, office) = at_the_hotel();
    close(&w, "slack");
    open(&w, vec![window(9, "slack", "random", 0., 100.)]);
    app.displays_settled(AutoRestore::On);
    let Arrival::Restored { result, .. } = app.fit_arrived(&office) else { panic!() };
    assert_eq!((result.moved, result.unsure), (2, 1));
    app.undo().unwrap();
    assert_eq!(app.fit(&office).unwrap().moved, 3);
}

/// Displays settle after three seconds. Whoever is quicker with the button in the app has said yes already.
#[test]
fn a_fit_before_the_displays_have_settled_stays() {
    let (_, mut app, office) = at_the_hotel();
    app.refresh();
    app.fit(&office).unwrap();
    assert_eq!(here(&mut app).pins.len(), 3);
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(!matches!(arrival, Arrival::Fit { .. }), "asks again for what was just done: {arrival:?}");
    assert_eq!(here(&mut app).pins.len(), 3, "the positions are gone");
}

/// A saved layout is restored again when a display flickers halfway. So is a fitted one.
#[test]
fn a_fit_that_was_interrupted_goes_on_when_the_same_displays_are_back() {
    let (w, mut app, office) = at_the_hotel();
    app.displays_settled(AutoRestore::On);
    let moves = w.borrow().moves;
    w.borrow_mut().unplug_after = Some(moves + 1);
    let arrival = app.fit_arrived(&office);
    assert!(matches!(arrival, Arrival::Restored { result: Restored { interrupted: true, .. }, .. }), "{arrival:?}");
    w.borrow_mut().unplug_after = None;
    let displays = vec![display(0, 0., 0., 1512., 982.), projector()];
    w.borrow_mut().displays = displays;
    let arrival = app.displays_settled(AutoRestore::On);
    assert!(matches!(arrival, Arrival::Restored { .. }), "{arrival:?}");
    assert!(frames(&w).iter().zip(fitted()).all(|(a, b)| a.near(&b, 1.)), "{:?}", frames(&w));
}
