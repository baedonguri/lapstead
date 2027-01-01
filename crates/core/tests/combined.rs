//! What features do together: moving a window on the small displays while a display is unfolded or a layout is fitted.

mod common;

use common::*;
use lapstead_core::*;

/// The app looks at the windows again after a shortcut.
fn unfold(app: &mut App<Fake, Fake>) {
    app.unfold();
    app.refresh();
}

fn drag(app: &mut App<Fake, Fake>, id: u32, x: f64) {
    for (x, goes_on) in [(x - 20., true), (x, false)] {
        let rect = Rect::new(x, 200., 500., 300.);
        app.handle(Request::MoveOpen { window: WindowId(id), rect, goes_on }).unwrap();
    }
}

#[test]
fn a_drag_while_unfolded_is_a_step_of_its_own_and_folding_still_brings_everything_back() {
    for undone in [true, false] {
        let (w, mut app, _) = away_from_office();
        app.displays_settled(AutoRestore::On);
        let (before, first) = (frames(&w), app.last_change());
        unfold(&mut app);
        let unfolded = frames(&w);
        assert_ne!(unfolded, before);
        drag(&mut app, 2, 300.);
        let dragged = frames(&w);
        assert_ne!(dragged, unfolded);
        if undone {
            app.undo().unwrap();
            assert_eq!(frames(&w), unfolded, "only the drag");
            unfold(&mut app);
            assert_eq!((frames(&w), app.last_change()), (before, first), "nothing is left to undo");
        } else {
            unfold(&mut app);
            assert_eq!(frames(&w), before);
            for expected in [&dragged, &unfolded, &before] {
                app.undo().unwrap();
                assert_eq!(&frames(&w), expected);
            }
            assert_eq!(app.last_change(), first);
            unfold(&mut app);
            assert_eq!(frames(&w), unfolded, "it starts over");
        }
    }
}

#[test]
fn undoing_only_the_unfolding_after_a_drag_was_undone_starts_over() {
    let (w, mut app, _) = away_from_office();
    app.displays_settled(AutoRestore::On);
    let before = frames(&w);
    unfold(&mut app);
    let unfolded = frames(&w);
    drag(&mut app, 2, 300.);
    app.undo().unwrap();
    app.undo().unwrap();
    assert_eq!(frames(&w), before);
    unfold(&mut app);
    assert_eq!(frames(&w), unfolded);
}

#[test]
fn a_window_dragged_off_its_fitted_place_is_restored_there_and_undo_ends_the_fit_last() {
    let (w, mut app, office) = away_from_office();
    w.borrow_mut().displays.push(display(5, 1512., 0., 1920., 1080.));
    app.displays_settled(AutoRestore::On);
    let before = frames(&w);
    app.handle(Request::Fit { layout: office }).unwrap();
    let fitted = frames(&w);
    let pins = |app: &mut App<Fake, Fake>| app.state().layouts.into_iter().find(|l| l.connected).unwrap().pins.len();
    drag(&mut app, 2, 300.);
    assert_eq!(w.borrow().saved.len(), 1, "a drag there saves nothing");
    assert!(matches!(app.restore_in_use(), Arrival::Restored { .. }));
    app.refresh();
    assert_eq!(frames(&w), fitted);
    app.undo().unwrap();
    app.undo().unwrap();
    assert_eq!((frames(&w), pins(&mut app)), (fitted, 3), "the fit stays without the drag");
    app.undo().unwrap();
    assert_eq!((frames(&w), pins(&mut app)), (before, 0));
}
