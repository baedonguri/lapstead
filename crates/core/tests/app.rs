mod common;

use common::*;
use lapstead_core::*;
use std::{cell::RefCell, rc::Rc};

#[test]
fn open_windows_keep_their_order_and_new_ones_go_last() {
    let (w, mut app) = start(two_monitors());
    make(&mut app, "Office", &[]).unwrap();
    w.borrow_mut().windows.reverse();
    w.borrow_mut().windows.insert(0, window(4, "notes", "New", 300., 300.));
    app.refresh();
    let open: Vec<u32> = app.state().layouts[0].open.iter().map(|o| o.id.0).collect();
    assert_eq!(open, [1, 2, 3, 4]);
}

#[test]
fn a_new_layout_starts_empty_and_is_filled_step_by_step() {
    let (_, mut app) = start(two_monitors());
    let id = app.create_layout(look("Office")).unwrap();
    let l = app.state().layouts[0].clone();
    assert!(!l.connected && l.monitors.is_empty() && l.open.is_empty());
    assert!(app.pin(&id, &ids(&[1])).is_err());
    assert!(app.restore(&id).is_err());

    app.set_monitors(&id, None).unwrap();
    let l = app.state().layouts[0].clone();
    assert_eq!((l.connected, l.monitors.len(), l.pins.len(), l.open.len()), (true, 2, 0, 3));

    app.pin(&id, &ids(&[1, 3])).unwrap();
    let l = app.state().layouts[0].clone();
    assert_eq!((l.pins.len(), l.open.len(), l.open[0].id.0), (2, 1, 2));
    assert!(l.pins.iter().all(|p| p.status == Status::InPlace));
    assert_eq!(app.pin(&id, &ids(&[99])), Err(Error::WindowGone));

    for _ in 0..3 {
        app.undo().unwrap();
    }
    assert!(names(&mut app).is_empty());
}

#[test]
fn monitors_of_another_layout_can_be_used_while_they_are_away() {
    let (w, mut app, office) = office();
    w.borrow_mut().displays.pop();
    let id = app.create_layout(look("Meeting")).unwrap();
    app.set_monitors(&id, Some(&office)).unwrap();
    let l = app.state().layouts[1].clone();
    assert_eq!((l.connected, l.monitors.len(), l.pins.len()), (false, 2, 0));
    // The windows open now can be pinned ahead of time, without moving them.
    let before = frames(&w);
    assert_eq!(l.open.iter().map(|o| o.id.0).collect::<Vec<_>>(), [1]);
    app.pin(&id, &ids(&[1])).unwrap();
    app.pin(&id, &ids(&[1])).unwrap();
    let l = app.state().layouts[1].clone();
    assert_eq!((l.pins.len(), l.open.len(), l.pins[0].status), (1, 0, Status::Unknown));
    assert_eq!((l.pins[0].rect, frames(&w)), (before[0], before));
    assert!(app.set_monitors(&id, Some(&"gone".into())).is_err());
}

#[test]
fn a_window_on_a_display_the_layout_lacks_goes_to_its_first_one() {
    let (w, mut app) = start(two_monitors());
    let laptop = w.borrow_mut().displays.pop().unwrap();
    let only = make(&mut app, "Laptop", &[]).unwrap();
    w.borrow_mut().displays.push(laptop);
    app.refresh();
    // On the big display: 158 of 3840 from the left, 135 of 2135 from the top.
    let rect = app.state().layouts[0].open.iter().find(|o| o.id.0 == 2).unwrap().rect;
    assert!((rect.x - 1512. * 158. / 3840.).abs() < 1. && rect.y > 25. && rect.y < 100.);
    app.pin(&only, &ids(&[2])).unwrap();
    assert_eq!(app.state().layouts[0].pins[0].rect, rect);
}

#[test]
fn editing_changes_the_look_and_nothing_else() {
    let (_, mut app, id) = office();
    app.edit_layout(&id, Look { name: " Desk ".into(), icon: Some("code".into()), open_apps: false }).unwrap();
    let l = app.state().layouts[0].clone();
    assert_eq!((l.name.as_str(), l.icon.as_deref(), l.pins.len()), ("Desk", Some("code"), 3));
    app.undo().unwrap();
    assert_eq!(app.state().layouts[0].icon, None);
}

#[test]
fn a_replaced_display_hands_its_windows_to_the_new_one() {
    let (w, mut app, id) = office();
    let shares = |w: &Rc<RefCell<World>>| w.borrow().saved[0].pins.iter().map(|p| p.rect).collect::<Vec<_>>();
    let (before, saved) = (shares(&w), frames(&w));
    w.borrow_mut().displays[1] = display(2, 1512., 0., 2560., 1440.);
    // Windows 2 and 3 were on the replaced display, window 1 stays on the laptop.
    assert_eq!(app.set_monitors(&id, None).unwrap(), 2);
    let keys: Vec<String> = w.borrow().saved[0].pins.iter().map(|p| p.monitor.clone()).collect();
    assert_eq!((keys[0] == keys[1], keys[1].as_str(), keys[2].as_str()), (false, "1:2:0", "1:2:0"));
    assert_eq!((shares(&w), frames(&w)), (before, saved));
    app.refresh();
    assert!(app.state().layouts[0].connected);
    app.undo().unwrap();
    assert!(!app.state().layouts[0].connected);
}

#[test]
fn windows_of_a_removed_display_go_to_the_largest_one_left() {
    let (w, mut app, id) = office();
    w.borrow_mut().displays.pop();
    assert_eq!(app.set_monitors(&id, None).unwrap(), 2);
    let l = app.state().layouts[0].clone();
    assert!(l.connected && l.monitors.len() == 1);
    assert!(l.pins.iter().all(|p| l.monitors[0].visible.overlap(&p.rect) > 0.));
    w.borrow_mut().displays.clear();
    assert!(app.set_monitors(&id, None).is_err());
}

#[test]
fn layouts_can_be_reordered() {
    let (_, mut app) = start(two_monitors());
    let ids: Vec<LayoutId> = ["A", "B", "C"].map(|n| app.create_layout(look(n)).unwrap()).into();
    app.move_layout(&ids[0], 2).unwrap();
    assert_eq!(names(&mut app).concat(), "BCA");
    app.move_layout(&ids[2], 0).unwrap();
    assert_eq!(names(&mut app).concat(), "CBA");
    app.move_layout(&ids[1], 99).unwrap();
    assert_eq!(names(&mut app).concat(), "CAB");
    app.undo().unwrap();
    assert_eq!(names(&mut app).concat(), "CBA");
    assert!(app.move_layout(&"gone".into(), 0).is_err());
}

#[test]
fn restore_brings_scattered_windows_back() {
    let (w, mut app, id) = office();
    let before = frames(&w);
    scatter(&w);
    app.refresh();
    assert!(app.state().layouts[0].pins.iter().all(|f| f.status == Status::Moved));
    assert_eq!(app.restore(&id).unwrap(), Restored { moved: 3, ..Default::default() });
    assert_eq!(frames(&w), before);
    app.refresh();
    assert!(app.state().layouts[0].pins.iter().all(|f| f.status == Status::InPlace));
    assert_eq!(app.restore(&id).unwrap().moved, 0);
}

#[test]
fn restore_survives_a_restart_with_new_window_ids() {
    let (w, _, id) = office();
    let before = frames(&w);
    scatter(&w);
    for x in w.borrow_mut().windows.iter_mut() {
        x.id.0 += 100;
    }
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    app.restore(&id).unwrap();
    assert_eq!(frames(&w), before);
}

#[test]
fn a_window_keeps_its_position_when_its_title_changes() {
    let (w, mut app, id) = office();
    let before = frames(&w);
    scatter(&w);
    w.borrow_mut().windows[0].title = "Docs".into();
    w.borrow_mut().windows[1].title = "Mail".into();
    app.restore(&id).unwrap();
    assert_eq!(frames(&w), before);
}

#[test]
fn windows_that_cannot_move_are_counted() {
    let (w, mut app, id) = office();
    scatter(&w);
    {
        let mut w = w.borrow_mut();
        w.stuck = vec![1];
        w.windows.retain(|x| x.id.0 != 2 && x.id.0 != 3);
        w.away = vec![2];
        w.running = vec!["chrome".into()];
    }
    let want = Restored { failed: 1, not_visible: 1, not_running: 1, ..Default::default() };
    assert_eq!(app.restore(&id).unwrap(), want);
}

#[test]
fn restore_stops_when_a_monitor_is_unplugged() {
    let (w, mut app, id) = office();
    scatter(&w);
    w.borrow_mut().unplug_after = Some(1);
    let got = app.restore(&id).unwrap();
    assert_eq!((got.moved, got.interrupted), (1, true));
}

#[test]
fn another_setup_is_not_restored() {
    let (w, mut app, id) = office();
    w.borrow_mut().displays.pop();
    scatter(&w);
    let before = frames(&w);
    assert!(app.restore(&id).is_err());
    assert_eq!(frames(&w), before);
    let p = &app.state().layouts[0];
    assert!(!p.connected && p.open.is_empty() && p.monitors.len() == 2);
}

#[test]
fn dragging_a_pinned_window_moves_it_and_saves_what_it_became() {
    let (w, mut app, id) = office();
    w.borrow_mut().min_width = 500.;
    let pin = app.state().layouts[0].pins[0].id.clone();
    // Dropped on the big monitor, narrower than the app allows, at the right edge.
    app.set_pin_rects(&id, &[(pin.clone(), Rect::new(2500., -1000., 180., 300.))]).unwrap();
    assert_eq!(frames(&w)[0], Rect::new(2182., -1000., 500., 300.));
    app.refresh();
    let f = app.state().layouts[0].pins[0].clone();
    assert_eq!((f.rect, f.status), (Rect::new(2182., -1000., 500., 300.), Status::InPlace));
    assert_eq!(w.borrow().saved[0].pins[0].monitor, "1:1:0");
}

#[test]
fn undo_restores_the_saved_position_and_the_window() {
    let (w, mut app, id) = office();
    let (before, saved) = (frames(&w), w.borrow().saved.clone());
    let pin = app.state().layouts[0].pins[0].id.clone();
    app.set_pin_rects(&id, &[(pin.clone(), Rect::new(300., 300., 700., 500.))]).unwrap();
    app.undo().unwrap();
    assert_eq!(frames(&w), before);
    assert_eq!(w.borrow().saved, saved);
}

#[test]
fn pinning_at_a_place_is_one_undo_step() {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Desk", &[1]).unwrap();
    let (before, saved) = (frames(&w), w.borrow().saved.clone());
    let to = Rect::new(300., 300., 700., 500.);
    app.pin_at(&id, WindowId(3), to).unwrap();
    assert_eq!((frames(&w)[2], w.borrow().saved[0].pins.len()), (to, 2));
    app.undo().unwrap();
    assert_eq!((frames(&w), &w.borrow().saved), (before, &saved));
}

#[test]
fn a_window_that_refuses_its_place_is_not_pinned() {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Desk", &[1]).unwrap();
    let steps = app.last_change();
    w.borrow_mut().stuck.push(3);
    assert!(app.pin_at(&id, WindowId(3), Rect::new(300., 300., 700., 500.)).is_err());
    assert_eq!((w.borrow().saved[0].pins.len(), app.last_change()), (1, steps));
}

#[test]
fn pinning_a_pinned_window_at_a_place_only_moves_it() {
    let (w, mut app, id) = office();
    let to = Rect::new(300., 300., 700., 500.);
    app.pin_at(&id, WindowId(1), to).unwrap();
    assert_eq!((frames(&w)[0], w.borrow().saved[0].pins.len()), (to, 3));
    app.undo().unwrap();
    assert_eq!(w.borrow().saved[0].pins.len(), 3);
}

#[test]
fn a_window_can_be_pinned_at_a_place_on_displays_that_are_away() {
    let (w, mut app, id) = office();
    let pin = app.state().layouts[0].pins[2].id.clone();
    app.unpin(&id, &pin).unwrap();
    w.borrow_mut().displays.pop();
    scatter(&w);
    app.refresh();
    let before = frames(&w);
    app.pin_at(&id, WindowId(3), Rect::new(-1000., -2000., 700., 500.)).unwrap();
    let pin = app.state().layouts.iter().find(|l| l.id == id).unwrap().pins[2].clone();
    assert_eq!((pin.rect, frames(&w)), (Rect::new(-1000., -2000., 700., 500.), before));
}

#[test]
fn unpin_leaves_the_window_open() {
    let (w, mut app, id) = office();
    let pin = app.state().layouts[0].pins[2].id.clone();
    app.unpin(&id, &pin).unwrap();
    let p = app.state().layouts[0].clone();
    assert_eq!((p.pins.len(), p.open.len(), p.open[0].id.0), (2, 1, 3));
    assert_eq!(w.borrow().windows.len(), 3);
    app.undo().unwrap();
    assert_eq!(app.state().layouts[0].pins.len(), 3);
}

#[test]
fn names_are_unique_ignoring_case_and_spaces() {
    let (_, mut app, _) = office();
    assert_eq!(make(&mut app, "  oFFice ", &[]), Err(Error::NameTaken("oFFice".into())));
    assert_eq!(make(&mut app, "   ", &[]), Err(Error::NameEmpty));
    assert_eq!(names(&mut app), ["Office"]);
}

#[test]
fn renaming_keeps_the_windows_and_can_be_undone() {
    let (_, mut app, id) = office();
    make(&mut app, "Home", &[]).unwrap();
    assert!(app.rename_layout(&id, " home ").is_err());
    assert!(app.rename_layout(&id, "  ").is_err());
    app.rename_layout(&id, "OFFICE").unwrap();
    app.rename_layout(&id, " Studio ").unwrap();
    let p = app.state().layouts[0].clone();
    assert_eq!((p.id, p.name.as_str(), p.pins.len()), (id, "Studio", 3));
    app.undo().unwrap();
    assert_eq!(app.state().layouts[0].name, "OFFICE");
}

#[test]
fn an_unreadable_file_is_never_overwritten() {
    let (w, mut app) = start(World { unreadable: true, ..two_monitors() });
    assert!(make(&mut app, "Office", &[]).is_err());
    assert!(w.borrow().saved.is_empty() && app.state().store_error.is_some());
    w.borrow_mut().unreadable = false;
    app.refresh();
    make(&mut app, "Office", &[]).unwrap();
}

#[test]
fn a_failed_save_changes_nothing() {
    let (w, mut app, id) = office();
    w.borrow_mut().disk_full = true;
    assert!(app.delete_layout(&id).is_err());
    assert_eq!(names(&mut app), ["Office"]);
}

#[test]
fn revision_moves_only_on_change() {
    let (w, mut app, _) = office();
    let a = app.state().revision;
    app.refresh();
    assert_eq!(app.state().revision, a);
    scatter(&w);
    app.refresh();
    assert!(app.state().revision > a);
}

#[test]
fn undo_after_restore_puts_the_windows_back_and_keeps_the_pins() {
    let (w, mut app, id) = office();
    scatter(&w);
    let scattered = frames(&w);
    app.restore(&id).unwrap();
    app.undo().unwrap();
    assert_eq!(frames(&w), scattered);
    assert_eq!(app.state().layouts[0].pins.len(), 3);
    // Nothing had to move, so there is nothing new to undo: this takes back the pinning.
    app.pin(&id, &ids(&[1])).unwrap();
    app.undo().unwrap();
    assert!(app.state().layouts[0].pins.is_empty());
}

#[test]
fn another_window_of_the_app_is_marked_as_a_guess() {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Office", &[1]).unwrap();
    assert!(!app.state().layouts[0].pins[0].guessed);
    // After a restart the pinned window is on another desktop and was never seen.
    w.borrow_mut().windows.remove(0);
    let before = frames(&w);
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    app.refresh();
    assert!(app.state().layouts[0].pins[0].guessed);
    app.restore(&id).unwrap();
    app.undo().unwrap();
    assert_eq!(frames(&w), before);
    // Placing it by hand settles it.
    let pin = app.state().layouts[0].pins[0].id.clone();
    app.set_pin_rects(&id, &[(pin.clone(), Rect::new(10., 40., 600., 400.))]).unwrap();
    assert!(!app.state().layouts[0].pins[0].guessed);
}

#[test]
fn a_failed_save_moves_the_window_back() {
    let (w, mut app, id) = office();
    let before = frames(&w);
    let pin = app.state().layouts[0].pins[0].id.clone();
    w.borrow_mut().disk_full = true;
    assert!(app.set_pin_rects(&id, &[(pin.clone(), Rect::new(300., 300., 700., 500.))]).is_err());
    assert_eq!(frames(&w), before);
}

#[test]
fn undo_stays_on_the_displays_that_are_left() {
    let (w, mut app) = start(two_monitors());
    app.move_open(WindowId(2), Rect::new(100., 100., 600., 400.), false).unwrap();
    w.borrow_mut().displays.pop();
    app.undo().unwrap();
    assert_eq!(frames(&w)[1], Rect::new(0., 25., 600., 400.));
}

#[test]
fn undo_brings_the_layout_back_even_with_every_display_asleep() {
    let (w, mut app, id) = office();
    let saved = w.borrow().saved.clone();
    let pin = app.state().layouts[0].pins[0].id.clone();
    app.set_pin_rects(&id, &[(pin, Rect::new(300., 300., 700., 500.))]).unwrap();
    w.borrow_mut().displays.clear();
    app.undo().unwrap();
    assert_eq!(w.borrow().saved, saved);
}

#[test]
fn undo_brings_the_layout_back_even_if_the_window_is_closed() {
    let (w, mut app, id) = office();
    let saved = w.borrow().saved.clone();
    let pin = app.state().layouts[0].pins[0].id.clone();
    app.set_pin_rects(&id, &[(pin.clone(), Rect::new(300., 300., 700., 500.))]).unwrap();
    w.borrow_mut().windows.remove(0);
    app.undo().unwrap();
    assert_eq!(w.borrow().saved, saved);
}

#[test]
fn a_window_is_pinned_only_once() {
    let (_, mut app, id) = office();
    app.pin(&id, &ids(&[1])).unwrap();
    assert_eq!(app.state().layouts[0].pins.len(), 3);
    make(&mut app, "Home", &[1, 1]).unwrap();
    assert_eq!(app.state().layouts[1].pins.len(), 1);
}

#[test]
fn a_window_never_lands_on_a_display_that_was_just_unplugged() {
    let (w, mut app) = start(two_monitors());
    w.borrow_mut().displays.pop();
    app.move_open(WindowId(1), Rect::new(-1000., -2000., 600., 400.), false).unwrap();
    assert_eq!(frames(&w)[0], Rect::new(0., 25., 600., 400.));
}

#[test]
fn a_drag_is_one_undo_step_and_saves_nothing() {
    let (w, mut app, _) = office();
    let (before, saved) = (frames(&w), w.borrow().saved.clone());
    let drag = |app: &mut App<Fake, Fake>, id: u32, x: f64, goes_on: bool| {
        let rect = Rect { x, ..before[0] };
        app.handle(Request::MoveOpen { window: WindowId(id), rect, goes_on }).unwrap();
    };
    for (x, goes_on) in [(100., true), (200., true), (300., false)] {
        drag(&mut app, 1, x, goes_on);
        assert_eq!(frames(&w)[0].x, x, "the window follows");
    }
    let after = frames(&w);
    drag(&mut app, 1, 400., false);
    app.undo().unwrap();
    assert_eq!(frames(&w), after, "the next drag is a step of its own");
    app.undo().unwrap();
    assert_eq!((frames(&w), &w.borrow().saved), (before.clone(), &saved));

    drag(&mut app, 1, 100., true); // Whoever dragged it is gone.
    drag(&mut app, 2, 200., false);
    app.undo().unwrap();
    assert_eq!((frames(&w)[0].x, frames(&w)[1]), (100., before[1]));
}

#[test]
fn several_windows_are_placed_as_one_undo_step() {
    let (w, mut app, id) = office();
    let before = frames(&w);
    let pins: Vec<PinId> = app.state().layouts[0].pins.iter().map(|p| p.id.clone()).collect();
    w.borrow_mut().stuck = vec![3];
    let rects = [
        (pins[0].clone(), Rect::new(0., 25., 700., 900.)),
        (pins[1].clone(), Rect::new(700., 25., 700., 900.)),
        (pins[2].clone(), Rect::new(0., 25., 300., 300.)),
    ];
    assert_eq!(app.set_pin_rects(&id, &rects).unwrap(), 1);
    assert_eq!(frames(&w)[..2], [rects[0].1, rects[1].1]);
    assert_eq!(frames(&w)[2], before[2]);
    app.undo().unwrap();
    assert_eq!(frames(&w), before);
}

#[test]
fn arranging_connected_displays_changes_macos_and_undo_brings_it_back() {
    let (w, mut app, id) = office();
    let was = origin(&w, 1);
    app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    app.refresh();
    assert_eq!(origin(&w, 1), (1512., 0.));
    assert_eq!(origin(&w, 0), (0., 0.));
    let l = app.state().layouts[0].clone();
    assert!(!l.displays_moved);
    assert!(l.pins.iter().all(|p| p.status == Status::InPlace));
    app.undo().unwrap();
    assert_eq!(origin(&w, 1), was);
    assert_eq!(w.borrow().saved[0].monitors[0].frame.x, was.0);
}

#[test]
fn windows_stay_in_place_on_a_display_that_moves() {
    let (w, mut app, id) = office();
    let last = app.state().layouts[0].pins[2].id.clone();
    app.unpin(&id, &last).unwrap();
    let was = frames(&w);
    w.borrow_mut().lazy = vec![2, 3];
    // The large display goes from above the laptop to its right: 2670 further right, 2160 further down.
    app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    let moved = |r: Rect| Rect { x: r.x + 2670., y: r.y + 2160., ..r };
    let after = [was[0], moved(was[1]), moved(was[2])];
    assert_eq!(frames(&w), after, "pinned or not");

    // An app changes its window by itself. That is undone for a moment, and then left alone.
    assert!(app.is_holding());
    w.borrow_mut().windows[1].frame.w -= 100.;
    app.refresh();
    assert_eq!(frames(&w), after);
    assert_eq!(app.state().layouts[0].pins[1].status, Status::InPlace);
    app.let_go();
    w.borrow_mut().windows[1].frame.w -= 100.;
    app.refresh();
    assert_eq!(app.state().layouts[0].pins[1].status, Status::Moved);

    app.undo().unwrap();
    assert_eq!(frames(&w)[2], was[2]);
}

#[test]
fn arranging_displays_brings_pinned_windows_back_and_undo_returns_them() {
    let (w, mut app, id) = office();
    let was = frames(&w);
    w.borrow_mut().windows[1].frame.y += 300.;
    let off = frames(&w);
    app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    assert!(app.state().layouts[0].pins.iter().all(|p| p.status == Status::InPlace));
    assert_eq!(frames(&w)[1].y, was[1].y + 2160.);
    app.undo().unwrap();
    assert_eq!(frames(&w), off);
}

#[test]
fn a_window_moved_right_after_its_display_stays_where_it_was_put() {
    let (w, mut app, id) = office();
    app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    let pin = app.state().layouts[0].pins[1].id.clone();
    let to = Rect::new(1600., 100., 800., 700.);
    app.set_pin_rects(&id, &[(pin, to)]).unwrap();
    app.refresh();
    assert_eq!(frames(&w)[1], to);
    // Nothing is held for displays that are gone.
    w.borrow_mut().displays.pop();
    app.refresh();
    assert!(!app.is_holding());
}

#[test]
fn the_main_display_stays_at_the_origin() {
    let (w, mut app, id) = office();
    // The built-in one is dragged to the right of the other: the other moves instead.
    app.arrange(&id, &origins(&[("builtin", 2682., -2160.)])).unwrap();
    assert_eq!(origin(&w, 0), (0., 0.));
    assert_eq!(origin(&w, 1), (-3840., 0.));
}

#[test]
fn arrangements_macos_cannot_use_are_refused() {
    let (w, mut app, id) = office();
    let was = origin(&w, 1);
    for (x, y) in [(5000., 0.), (100., 0.), (1512., 982.), (f64::NAN, 0.)] {
        assert!(app.arrange(&id, &origins(&[("1:1:0", x, y)])).is_err(), "{x}, {y}");
    }
    w.borrow_mut().fixed_displays = true;
    assert!(app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).is_err());
    w.borrow_mut().fixed_displays = false;
    w.borrow_mut().disk_full = true;
    assert!(app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).is_err());
    assert_eq!(origin(&w, 1), was);
}

#[test]
fn restoring_arranges_the_displays_first() {
    let (w, mut app, id) = office();
    let (was, before) = (origin(&w, 1), frames(&w));
    // Someone changed it in System Settings.
    let other = make(&mut app, "Other", &[]).unwrap();
    app.arrange(&other, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    app.refresh();
    assert!(app.state().layouts[0].displays_moved);
    let done = app.restore(&id).unwrap();
    assert!(done.displays_moved && done.moved == 0);
    assert_eq!((origin(&w, 1), frames(&w)), (was, before));
    app.undo().unwrap();
    assert_eq!(origin(&w, 1), (1512., 0.));
}

#[test]
fn a_display_with_another_resolution_is_left_where_it_is() {
    let (w, mut app, id) = office();
    w.borrow_mut().displays[1] = display(1, -500., -1440., 2560., 1440.);
    app.refresh();
    assert!(!app.state().layouts[0].displays_moved);
    assert!(!app.restore(&id).unwrap().displays_moved);
    assert_eq!(origin(&w, 1), (-500., -1440.));
}

#[test]
fn displays_of_a_layout_that_is_not_connected_are_arranged_on_paper_only() {
    let (w, mut app, id) = office();
    let gone = w.borrow_mut().displays.pop().unwrap();
    app.refresh();
    app.arrange(&id, &origins(&[("1:1:0", 1512., 0.)])).unwrap();
    assert_eq!(origin(&w, 0), (0., 0.));
    w.borrow_mut().displays.push(gone);
    app.refresh();
    assert!(app.state().layouts[0].displays_moved);
    app.restore(&id).unwrap();
    assert_eq!(origin(&w, 1), (1512., 0.));
}

#[test]
fn swapping_identical_displays_keeps_each_window_on_its_own() {
    let mut world = two_monitors();
    world.displays = vec![display(7, 0., 0., 1000., 800.), display(7, 1000., 0., 1000., 800.)];
    world.windows = vec![window(1, "chrome", "Mail", 100., 100.)];
    let (w, mut app) = start(world);
    let id = make(&mut app, "Twins", &[1]).unwrap();
    app.arrange(&id, &origins(&[("1:7:0#1", 2000., 0.)])).unwrap();
    app.refresh();
    // The left display is the main one and stays at 0, 0, so its twin is now left of it.
    assert_eq!(origin(&w, 1), (-1000., 0.));
    let l = app.state().layouts[0].clone();
    assert_eq!(l.pins[0].status, Status::InPlace);
    assert_eq!(w.borrow().saved[0].pins[0].monitor, "1:7:0#2");
    app.undo().unwrap();
    app.refresh();
    assert_eq!(origin(&w, 1), (1000., 0.));
    assert_eq!(app.state().layouts[0].pins[0].status, Status::InPlace);
}

#[test]
fn connecting_the_displays_restores_their_layout() {
    let (w, mut app, _) = away_from_office();
    let scattered = frames(&w);
    plug_in(&w);
    let Arrival::Restored { name, result, change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((name.as_str(), result.moved, result.unsure), ("Office", 3, 0));
    assert_eq!(frames(&w), two_monitors().windows.iter().map(|w| w.frame).collect::<Vec<_>>());
    app.undo_change(change.unwrap()).unwrap();
    assert_eq!(frames(&w), scattered);
}

#[test]
fn starting_or_waking_with_the_same_displays_moves_nothing() {
    let (w, mut app, _) = office();
    scatter(&w);
    let before = frames(&w);
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Same);
    w.borrow_mut().displays.clear();
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Same);
    plug_in(&w);
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Same);
    assert_eq!(frames(&w), before);
}

#[test]
fn asking_or_being_off_moves_nothing() {
    for (auto, answer) in [(AutoRestore::Off, false), (AutoRestore::Ask, true)] {
        let (w, mut app, id) = away_from_office();
        let before = frames(&w);
        plug_in(&w);
        let expected = if answer { Arrival::Ask(vec![(id, "Office".into())]) } else { Arrival::Nothing };
        assert_eq!(app.displays_settled(auto), expected);
        assert_eq!(frames(&w), before);
    }
}

#[test]
fn nothing_is_asked_when_every_window_is_in_place() {
    let (w, mut app, _) = office();
    app.displays_settled(AutoRestore::Ask);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::Ask);
    plug_in(&w);
    assert_eq!(app.displays_settled(AutoRestore::Ask), Arrival::Nothing);
}

#[test]
fn two_layouts_for_the_same_displays_are_a_question() {
    let (w, mut app, office) = away_from_office();
    plug_in(&w);
    app.refresh();
    let meeting = make(&mut app, "Meeting", &[1]).unwrap();
    app.set_preferred(&office, false).unwrap();
    scatter(&w);
    w.borrow_mut().windows[0].frame.x += 50.;
    let before = frames(&w);
    let expected = vec![(office, "Office".to_string()), (meeting, "Meeting".to_string())];
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Ask(expected));
    assert_eq!(frames(&w), before);
}

#[test]
fn a_guessed_window_is_not_moved_on_its_own() {
    let (w, mut app) = start(two_monitors());
    make(&mut app, "Office", &[1]).unwrap();
    // After a restart the pinned window was never seen, only another one of the same app.
    w.borrow_mut().windows.remove(0);
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    plug_in(&w);
    let before = frames(&w);
    let Arrival::Restored { result, change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((result.moved, result.unsure, change), (0, 1, None));
    assert_eq!(frames(&w), before);
}

#[test]
fn an_interrupted_arrival_starts_over() {
    let (w, mut app, _) = away_from_office();
    plug_in(&w);
    w.borrow_mut().unplug_after = Some(1);
    w.borrow_mut().moves = 0;
    assert!(matches!(app.displays_settled(AutoRestore::On), Arrival::Restored { result, .. } if result.interrupted));
    plug_in(&w);
    let Arrival::Restored { result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((result.moved, result.interrupted), (2, false));
}

#[test]
fn an_old_notification_does_not_undo_something_newer() {
    let (w, mut app, id) = away_from_office();
    plug_in(&w);
    let Arrival::Restored { change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    app.rename_layout(&id, "Work").unwrap();
    app.undo_change(change.unwrap()).unwrap();
    assert_eq!(app.state().layouts[0].name, "Work");
}

#[test]
fn connecting_the_displays_arranges_them_too() {
    let (w, mut app, _) = office();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    plug_in(&w);
    w.borrow_mut().displays[1] = display(1, 1512., 0., 3840., 2160.);
    let Arrival::Restored { result, change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert!(result.displays_moved && change.is_some());
    assert_eq!(origin(&w, 1), (-1158., -2160.));
    // macOS reports the change it was asked for.
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Same);
}

#[test]
fn an_app_opened_later_goes_to_its_place_once() {
    let (w, mut app, _) = office();
    let home = frame(&w, 3);
    close(&w, "slack");
    app.refresh();
    open(&w, vec![window(9, "slack", "Another title", 0., 100.)]);
    assert!(app.app_started("slack", true));
    app.place_starting();
    assert!(frame(&w, 9).near(&home, 1.));
    // Moved by hand while the app is still starting: it stays there.
    w.borrow_mut().windows.iter_mut().find(|x| x.id.0 == 9).unwrap().frame.x = 300.;
    app.place_starting();
    assert_eq!(frame(&w, 9).x, 300.);
    app.all_started();
    assert!(!app.app_started("notes", true), "not pinned here");
}

#[test]
fn an_app_with_several_places_moves_only_windows_it_is_sure_about() {
    let (w, mut app, _) = office();
    let docs = frame(&w, 2);
    close(&w, "chrome");
    app.refresh();
    open(&w, vec![window(8, "chrome", "Docs", 0., 100.), window(9, "chrome", "New tab", 10., 200.)]);
    assert!(app.app_started("chrome", true));
    app.place_starting();
    assert!(frame(&w, 8).near(&docs, 1.));
    assert_eq!((frame(&w, 9).x, frame(&w, 9).y), (10., 200.));
}

#[test]
fn with_placing_off_only_apps_opened_from_here_are_placed() {
    let (w, mut app, id) = office();
    close(&w, "slack");
    app.refresh();
    assert!(!app.app_started("slack", false));
    assert_eq!(app.open_apps(&id), Ok(1));
    assert_eq!(w.borrow().opened, ["slack"]);
    assert!(app.app_started("slack", false));
    assert!(!app.app_started("slack", false), "a later start is the person's own");
}

#[test]
fn of_two_layouts_the_restored_one_places_apps() {
    let (w, mut app, office) = office();
    let focus = make(&mut app, "Focus", &[3]).unwrap();
    app.set_preferred(&office, false).unwrap();
    close(&w, "slack");
    app.refresh();
    assert!(!app.app_started("slack", true));
    app.restore(&focus).unwrap();
    assert!(app.app_started("slack", true));
}

#[test]
fn a_layout_can_open_its_closed_apps() {
    let (w, mut app, id) = office();
    close(&w, "chrome");
    let out = app.restore(&id).unwrap();
    assert_eq!((out.opened, out.not_running), (0, 2));
    app.edit_layout(&id, Look { open_apps: true, ..look("Office") }).unwrap();
    let out = app.restore(&id).unwrap();
    assert_eq!((out.opened, out.not_running), (1, 0));
    assert_eq!(w.borrow().opened, ["chrome"]);
}

#[test]
fn an_arrival_reports_closed_apps() {
    let (w, mut app, id) = away_from_office();
    close(&w, "chrome");
    close(&w, "slack");
    plug_in(&w);
    let Arrival::Restored { layout, closed, change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((layout, closed, change), (id, 2, None));
}

#[test]
fn turning_the_mac_on_at_the_desk_is_an_arrival() {
    let (w, _, _) = office();
    scatter(&w);
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    app.start_as_arrival();
    assert!(matches!(app.displays_settled(AutoRestore::On), Arrival::Restored { .. }));
}

#[test]
fn unknown_displays_can_be_saved_in_one_step() {
    let mut world = two_monitors();
    let external = world.displays.pop().unwrap();
    let (w, mut app) = start(world);
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.push(external);
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Unknown);
    assert!(!app.windows_moved());
    w.borrow_mut().windows[0].frame.x += 50.;
    w.borrow_mut().windows.push(window(7, "notes", "New", 0., 0.));
    assert!(app.windows_moved());
    w.borrow_mut().windows.pop();
    assert!(!app.windows_moved(), "a closed window is no movement");

    app.remember_asking();
    assert!(!app.is_unknown());
    assert_eq!(app.save_desktop(), Ok(Some(("M1".into(), 3))));
    assert_eq!(app.save_desktop(), Ok(None));
    let state = app.state();
    assert!(state.layouts[0].connected && state.layouts[0].pins.iter().all(|p| p.status == Status::InPlace));
    app.undo().unwrap();
    assert!(names(&mut app).is_empty());
}

#[test]
fn a_laptop_alone_is_not_offered_a_layout() {
    let mut world = two_monitors();
    world.displays.truncate(1);
    let (_, mut app) = start(world);
    app.start_as_arrival();
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Nothing);
    assert_eq!(app.save_desktop(), Ok(None));
}

/// What the list on the screen shows apart from the saved layouts: the default one, then the one in use.
fn drafts(app: &mut App<Fake, Fake>) -> Vec<LayoutView> {
    app.state().layouts.into_iter().filter(|l| !l.saved).collect()
}

#[test]
fn the_default_layout_is_there_from_the_start_and_apart_from_the_others() {
    let (w, mut app, office) = office();
    let [default] = &drafts(&mut app)[..] else { panic!() };
    assert_eq!((default.is_default, default.connected, default.name.as_str()), (true, false, ""));
    assert_eq!(default.monitors.iter().map(|m| m.key.as_str()).collect::<Vec<_>>(), ["builtin"]);
    assert_eq!(w.borrow().saved.len(), 1, "nothing is stored before it is used");

    // It can be prepared while the other displays are still connected.
    let id = default.id.clone();
    app.pin(&id, &ids(&[1])).unwrap();
    assert!(drafts(&mut app).is_empty());
    assert!(app.rename_layout(&id, "Mine").is_ok() && w.borrow().saved[0].name.is_empty());
    app.create_layout(look("Home")).unwrap();
    app.move_layout(&office, 1).unwrap();
    assert_eq!(names(&mut app), ["", "Home", "Office"]);

    app.delete_layout(&id).unwrap();
    assert!(drafts(&mut app)[0].is_default, "there is always one");
}

#[test]
fn unplugging_everything_restores_the_default_layout() {
    let (w, mut app, _) = office();
    app.displays_settled(AutoRestore::On);
    let id = drafts(&mut app)[0].id.clone();
    app.pin(&id, &ids(&[1])).unwrap();
    let place = app.state().layouts[0].pins[0].rect;
    scatter(&w);
    w.borrow_mut().displays.truncate(1);
    let Arrival::Restored { layout, result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((layout, result.moved), (id, 1));
    assert_eq!(frames(&w)[0], place);
}

#[test]
fn displays_without_a_layout_have_one_that_is_saved_with_the_first_change() {
    let (w, mut app) = start(two_monitors());
    let [default, here] = &drafts(&mut app)[..] else { panic!() };
    assert!(default.is_default && !here.is_default);
    assert_eq!((here.connected, here.name.as_str(), here.open.len()), (true, "M1", 3));
    let id = here.id.clone();
    app.refresh();
    assert_eq!(drafts(&mut app)[1].id, id, "it stays the same one");
    assert!(app.delete_layout(&id).is_err() && app.move_layout(&id, 0).is_err());

    app.pin(&id, &ids(&[2])).unwrap();
    let state = app.state();
    assert_eq!((state.layouts[0].id.as_str(), state.layouts[0].saved), (id.as_str(), true));
    assert_eq!(w.borrow().saved.len(), 1);
    assert!(drafts(&mut app).iter().all(|l| l.is_default));

    // Another set of displays: one more, with a name that is still free.
    w.borrow_mut().displays.push(Display { serial: 5, ..display(1, 1512., 0., 3840., 2160.) });
    w.borrow_mut().displays.remove(1);
    app.refresh();
    let here = drafts(&mut app).pop().unwrap();
    assert_eq!((here.connected, here.name.as_str()), (true, "M1 2"));
    w.borrow_mut().displays.truncate(1);
    app.refresh();
    let [default] = &drafts(&mut app)[..] else { panic!() };
    assert!(default.is_default && default.connected);
}

#[test]
fn unplugging_restores_a_layout_for_the_laptop_alone() {
    let mut world = two_monitors();
    let external = world.displays.pop().unwrap();
    let (w, mut app) = start(world);
    make(&mut app, "Laptop", &[1]).unwrap();
    w.borrow_mut().displays.push(external);
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    w.borrow_mut().displays.pop();
    let Arrival::Restored { name, result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((name.as_str(), result.moved), ("Laptop", 1));
    assert_eq!(frames(&w)[0], two_monitors().windows[0].frame);
}

#[test]
fn with_the_lid_closed_each_window_stays_on_its_very_own_display() {
    let external = |serial, x| Display { serial, ..display(7, x, 0., 1000., 800.) };
    let (w, mut app) = start(World {
        displays: vec![display(0, 0., 0., 1000., 800.), external(1, 1000.), external(2, 2000.)],
        windows: vec![window(1, "a", "A", 1100., 100.), window(2, "b", "B", 2100., 100.)],
        running: vec!["a".into(), "b".into()],
        ..World::default()
    });
    make(&mut app, "Office", &[1, 2]).unwrap();
    app.displays_settled(AutoRestore::On);
    // macOS may put the two of them in another order then.
    w.borrow_mut().displays = vec![external(2, 0.), external(1, 1000.)];
    app.displays_settled(AutoRestore::On);
    assert_eq!((frame(&w, 1).x, frame(&w, 2).x), (1100., 100.));
}

#[test]
fn another_desk_borrows_from_the_layout_with_the_lid_in_the_same_position() {
    let external = |serial, x| Display { serial, ..display(7, x, 0., 1000., 800.) };
    let laptop = display(0, 0., 0., 1000., 800.);
    let (w, mut app) = start(World {
        displays: vec![laptop.clone(), external(1, 1000.)],
        windows: vec![window(1, "a", "A", 1100., 100.)],
        running: vec!["a".into()],
        ..World::default()
    });
    make(&mut app, "Open", &[1]).unwrap();
    w.borrow_mut().displays = vec![external(1, 0.)];
    w.borrow_mut().windows[0].frame.x = 300.;
    app.refresh();
    make(&mut app, "Closed", &[1]).unwrap();
    for (displays, name) in [(vec![external(9, 0.)], "Closed"), (vec![laptop, external(9, 1000.)], "Open")] {
        w.borrow_mut().displays = displays;
        app.refresh();
        let lender = app.state().layouts.into_iter().find_map(|l| l.borrowed_from);
        assert_eq!(lender.as_deref(), Some(name));
    }
}

/// The second display of the office, as another one of the same model.
fn another_desk() -> Display {
    Display { serial: 9, ..two_monitors().displays[1].clone() }
}

#[test]
fn another_desk_with_the_same_displays_borrows_the_saved_positions() {
    let (w, mut app, office) = away_from_office();
    w.borrow_mut().displays.push(another_desk());
    let Arrival::Restored { name, result, layout, change, .. } = app.displays_settled(AutoRestore::On) else {
        panic!()
    };
    assert_eq!((name.as_str(), result.moved), ("Office 2", 3));
    assert_eq!(frames(&w), two_monitors().windows.iter().map(|w| w.frame).collect::<Vec<_>>());
    assert!(!app.is_unknown(), "there is nothing to offer");
    let here = drafts(&mut app).pop().unwrap();
    assert_eq!((here.id, here.borrowed_from.as_deref()), (layout.clone(), Some("Office")));
    assert_eq!(app.layout_names()[0], (layout.clone(), "Office 2".into(), true));
    assert_eq!(w.borrow().saved.len(), 1, "borrowing stores nothing");
    app.undo_change(change.unwrap()).unwrap();

    // The first change makes it a layout of its own, and the other one stays as it was.
    let before = w.borrow().saved[0].clone();
    let pin = app.state().layouts.iter().find(|l| l.id == layout).unwrap().pins[2].id.clone();
    app.unpin(&layout, &pin).unwrap();
    assert_eq!(w.borrow().saved.iter().map(|l| l.pins.len()).collect::<Vec<_>>(), [2, 3]);
    assert_eq!(w.borrow().saved[1], before);
    assert_eq!(before.id, office);
    assert!(app.state().layouts.iter().all(|l| l.borrowed_from.is_none()));

    w.borrow_mut().displays[1].serial = 10;
    app.refresh();
    let third = drafts(&mut app).pop().unwrap();
    assert_eq!((third.name.as_str(), third.borrowed_from.as_deref()), ("Office 3", Some("Office 2")));
}

#[test]
fn with_the_lid_closed_only_windows_of_the_other_displays_are_restored() {
    let (w, mut app, _) = office();
    app.displays_settled(AutoRestore::On);
    let external = Display {
        frame: Rect::new(0., 0., 3840., 2160.),
        visible: Rect::new(0., 25., 3840., 2135.),
        ..two_monitors().displays[1].clone()
    };
    w.borrow_mut().displays = vec![external];
    scatter(&w);
    let scattered = frames(&w);
    let Arrival::Restored { result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!(result.moved, 2);
    assert_eq!(frames(&w)[0], scattered[0], "its display is not there");
    assert_eq!(frames(&w)[1], Rect::new(158., 160., 600., 400.));
}

#[test]
fn the_very_same_displays_win_over_the_same_model() {
    let mut world = two_monitors();
    world.displays[1] = another_desk();
    let (w, mut app) = start(world);
    make(&mut app, "Other desk", &[1, 2]).unwrap();
    w.borrow_mut().displays = two_monitors().displays;
    app.refresh();
    make(&mut app, "Office", &[2, 3]).unwrap();
    w.borrow_mut().displays.remove(0);
    app.refresh();
    assert_eq!(drafts(&mut app).pop().unwrap().borrowed_from.as_deref(), Some("Office"));
}

#[test]
fn nothing_is_borrowed_when_only_the_person_knows_from_where() {
    let (w, mut app, layout) = office();
    make(&mut app, "Meeting", &[1]).unwrap();
    app.set_preferred(&layout, false).unwrap();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays[1] = another_desk();
    assert_eq!(app.displays_settled(AutoRestore::On), Arrival::Fit { layout, name: "Office".into() });
    assert!(drafts(&mut app).pop().unwrap().pins.is_empty());
}

#[test]
fn an_app_that_starts_goes_to_its_borrowed_position() {
    let (w, mut app, _) = office();
    close(&w, "slack");
    w.borrow_mut().displays[1] = another_desk();
    app.displays_settled(AutoRestore::On);
    open(&w, vec![window(9, "slack", "general", 0., 100.)]);
    assert!(app.app_started("slack", true));
    app.place_starting();
    assert_eq!(frame(&w, 9), two_monitors().windows[2].frame);
}

#[test]
fn a_window_with_another_title_is_still_known_after_a_restart() {
    let (w, _, _) = office();
    let before = frames(&w);
    w.borrow_mut().displays.pop();
    let mut app = restart(&w);
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    // Two windows of one app, both showing something else than when they were pinned.
    w.borrow_mut().windows[0].title = "News".into();
    w.borrow_mut().windows[1].title = "Mail".into();
    plug_in(&w);
    let Arrival::Restored { result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((result.moved, result.unsure), (3, 0));
    assert_eq!(frames(&w), before);
}

#[test]
fn the_window_seen_last_wins_over_an_exact_title_after_a_restart() {
    let (w, _, _) = office();
    w.borrow_mut().windows[0].title = "Docs".into();
    w.borrow_mut().windows[1].title = "Mail".into();
    let mut app = restart(&w);
    let now: Vec<u32> = app.state().layouts[0].pins.iter().map(|p| p.now.as_ref().unwrap().id.0).collect();
    assert_eq!(now, [101, 102, 103]);
}

#[test]
fn a_new_window_never_inherits_the_mark_of_a_closed_one() {
    let (w, _, _) = office();
    w.borrow_mut().windows[2] = window(4, "slack", "Another title", 0., 100.);
    let mut app = restart(&w);
    let slack = app.state().layouts[0].pins[2].clone();
    assert!(slack.guessed);
}

#[test]
fn choosing_a_window_the_system_cannot_name_forgets_the_old_one() {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Office", &[1]).unwrap();
    let mail = w.borrow_mut().windows.remove(0);
    w.borrow_mut().windows[0].mark = None;
    let mut app = restart(&w);
    let pin = app.state().layouts[0].pins[0].id.clone();
    assert_eq!(w.borrow().marks.len(), 1, "the window may only be out of sight");
    app.set_pin_rects(&id, &[(pin, Rect::new(10., 40., 600., 400.))]).unwrap();
    assert!(w.borrow().marks.is_empty());
    w.borrow_mut().windows.push(Window { title: "News".into(), ..mail });
    let pin = restart(&w).state().layouts[0].pins[0].clone();
    assert!(pin.guessed);
}

#[test]
fn marks_are_written_only_when_they_change_and_go_with_their_pin() {
    let (w, mut app, id) = office();
    let (saved, all) = (w.borrow().marks_saved, w.borrow().marks.clone());
    assert_eq!(all.len(), 3);
    w.borrow_mut().windows[0].title = "News".into();
    scatter(&w);
    app.refresh();
    assert_eq!(w.borrow().marks_saved, saved);

    let pin = app.state().layouts[0].pins[2].id.clone();
    app.unpin(&id, &pin).unwrap();
    app.refresh();
    assert_eq!(w.borrow().marks.len(), 2);
    app.undo().unwrap();
    app.refresh();
    assert_eq!(w.borrow().marks, all);
}

#[test]
fn an_unreadable_file_of_layouts_costs_no_marks() {
    let (w, _, _) = office();
    let all = w.borrow().marks.clone();
    w.borrow_mut().unreadable = true;
    let mut app = restart(&w);
    assert_eq!(w.borrow().marks, all);
    w.borrow_mut().unreadable = false;
    w.borrow_mut().windows[0].title = "News".into();
    app.refresh();
    assert!(!app.state().layouts[0].pins[0].guessed);
}

#[test]
fn another_document_with_a_similar_title_is_not_moved_on_its_own() {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Office", &[3]).unwrap();
    w.borrow_mut().saved[0].pins[0].title = "Budget (2024) - Excel".into();
    w.borrow_mut().windows[2] = window(4, "slack", "Budget (2025) - Excel", 700., 500.);
    let done = restart(&w).restore_certain(&id).unwrap();
    assert_eq!((done.moved, done.unsure), (0, 1));
}

#[test]
fn a_borrowed_layout_knows_its_windows_after_a_restart_too() {
    let (w, _, _) = office();
    let saved = w.borrow().marks.clone();
    w.borrow_mut().displays[1] = another_desk();
    w.borrow_mut().windows[0].title = "News".into();
    let mut app = restart(&w);
    let here = drafts(&mut app).pop().unwrap();
    assert!(here.borrowed_from.is_some() && here.pins.iter().all(|p| !p.guessed));
    assert_eq!(w.borrow().marks, saved);
}

/// Later features follow the layout in use, such as the shortcut and the magnet.
#[test]
fn undoing_a_restore_goes_back_to_the_layout_before() {
    let (w, mut app, office) = office();
    let at_office = frames(&w);
    scatter(&w);
    app.refresh();
    let second = make(&mut app, "Second", &[1, 2, 3]).unwrap();
    app.restore(&office).unwrap();
    app.restore(&second).unwrap();
    app.undo().unwrap();
    assert_eq!(frames(&w), at_office);
    w.borrow_mut().windows[0].frame.x += 300.;
    assert!(matches!(app.restore_in_use(), Arrival::Restored { name, .. } if name == "Office"));
    assert_eq!(frames(&w), at_office);
}

#[test]
fn a_display_at_a_fraction_of_a_point_takes_windows_too() {
    let visible = Rect::new(187.66666666666669, 1774.6666666666667, 2756.3333333333335, 598.3333333333334);
    let mut world = two_monitors();
    world.displays = vec![Display { visible, ..display(0, 0., 0., 4000., 4000.) }];
    world.windows = vec![Window { frame: Rect::new(0., 1700., 4000., 4000.), ..window(1, "chrome", "Mail", 0., 0.) }];
    let (w, mut app) = start(world);
    let id = make(&mut app, "Office", &[1]).unwrap();
    app.restore(&id).unwrap();
    assert!(frames(&w)[0].near(&visible, 1.));
}

#[test]
fn what_was_undone_can_be_done_again_step_by_step() {
    let (w, mut app, id) = office();
    let pinned = frames(&w);
    scatter(&w);
    app.refresh();
    let scattered = frames(&w);
    app.restore(&id).unwrap();
    app.rename_layout(&id, "Studio").unwrap();
    assert!(!app.state().can_redo);
    for _ in 0..2 {
        app.undo().unwrap();
        app.refresh();
    }
    assert_eq!((names(&mut app), frames(&w)), (vec!["Office".into()], scattered.clone()));

    app.redo().unwrap();
    app.refresh();
    assert_eq!((names(&mut app), frames(&w)), (vec!["Office".into()], pinned.clone()));
    app.redo().unwrap();
    assert_eq!((names(&mut app), app.state().can_redo), (vec!["Studio".into()], false));
    assert_eq!(app.redo(), Ok(None));

    app.undo().unwrap();
    app.undo().unwrap();
    assert_eq!(frames(&w), scattered, "a change that was done again can be undone again");
}

#[test]
fn a_new_change_forgets_what_was_undone() {
    let (_, mut app, id) = office();
    app.rename_layout(&id, "Studio").unwrap();
    app.undo().unwrap();
    assert!(app.state().can_redo);
    app.rename_layout(&id, "Desk").unwrap();
    assert!(!app.state().can_redo);
    app.redo().unwrap();
    assert_eq!(names(&mut app), ["Desk"]);
}

#[test]
fn a_redo_that_can_not_be_saved_can_be_tried_again() {
    let (w, mut app, id) = office();
    app.rename_layout(&id, "Studio").unwrap();
    app.undo().unwrap();
    w.borrow_mut().disk_full = true;
    assert!(matches!(app.redo(), Err(Error::SaveFailed(_))));
    w.borrow_mut().disk_full = false;
    app.redo().unwrap();
    assert_eq!(names(&mut app), ["Studio"]);
}

#[test]
fn a_pin_that_failed_halfway_is_not_offered_again() {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Office", &[]).unwrap();
    w.borrow_mut().stuck.push(1);
    assert!(app.pin_at(&id, WindowId(1), Rect::new(0., 25., 800., 600.)).is_err());
    assert!(!app.state().can_redo);
}

#[test]
fn undo_and_redo_name_the_layout_they_changed() {
    let (w, mut app, office) = office();
    let home = make(&mut app, "Home", &[]).unwrap();
    let name = |touched: Result<Option<Touched>, Error>| touched.unwrap().map(|t| (t.layout, t.name));
    let pin = app.state().layouts.iter().find(|l| l.id == office).unwrap().pins[0].id.clone();
    app.unpin(&office, &pin).unwrap();
    assert_eq!(name(app.undo()), Some((office.clone(), "Office".into())));
    assert_eq!(name(app.redo()), Some((office.clone(), "Office".into())));
    app.delete_layout(&home).unwrap();
    assert_eq!(name(app.undo()), Some((home.clone(), "Home".into())));
    assert_eq!(name(app.redo()), Some((home, "Home".into())), "it is gone again, but not its name");

    scatter(&w);
    app.refresh();
    app.restore(&office).unwrap();
    assert_eq!(app.undo(), Ok(None), "only windows moved");
}

#[test]
fn an_undo_after_the_file_was_repaired_keeps_the_workspaces() {
    let (w, mut app) = start(two_monitors());
    make(&mut app, "Office", &[1]).unwrap();
    make(&mut app, "Home", &[2]).unwrap();
    drop(app);
    w.borrow_mut().unreadable = true;
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    app.refresh();
    app.move_open(WindowId(1), Rect::new(100., 100., 800., 600.), false).unwrap();
    w.borrow_mut().unreadable = false;
    assert_eq!(app.undo(), Ok(None));
    assert!(!app.state().can_undo && !app.state().can_redo);
    assert_eq!(w.borrow().saved.len(), 2);
}
