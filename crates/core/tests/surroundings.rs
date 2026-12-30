//! The sound output and the wallpapers of a layout.

mod common;

use common::*;
use lapstead_core::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Instant};

fn output(id: &str, name: &str) -> SoundOutput {
    SoundOutput { id: id.into(), name: name.into() }
}
fn speakers() -> SoundOutput {
    output("mac", "Speakers")
}
fn monitor() -> SoundOutput {
    output("m1", "M1")
}
fn headphones() -> SoundOutput {
    output("pods", "Headphones")
}
fn sound(w: &Rc<RefCell<World>>) -> String {
    w.borrow().sound.current.clone().unwrap()
}
fn wallpapers(w: &Rc<RefCell<World>>) -> [String; 2] {
    [0, 1].map(|model| w.borrow().wallpapers[&model].file.clone())
}
/// Shown in a way that this app never uses itself.
fn old_wallpapers() -> HashMap<u32, Wallpaper> {
    [0, 1].map(|model| (model, Wallpaper { file: format!("/old {model}.heic"), style: Some("centered".into()) })).into()
}
fn view(app: &mut App<Fake, Fake>, id: &LayoutId) -> LayoutView {
    app.state().layouts.into_iter().find(|l| l.id == *id).unwrap()
}

const LAPTOP: &str = "builtin";
const DESK: &str = "1:1:0";

/// Office without any window, on a system with two outputs and a picture on each display.
fn empty_office() -> (Rc<RefCell<World>>, App<Fake, Fake>, LayoutId) {
    let sound = Sound { outputs: vec![speakers(), monitor()], current: Some("mac".into()) };
    let wallpapers = old_wallpapers();
    let (w, mut app) = start(World { sound, wallpapers, ..two_monitors() });
    let id = make(&mut app, "Office", &[]).unwrap();
    (w, app, id)
}
/// Settled, then unplugged with everything back as it was before the layout.
fn leave(w: &Rc<RefCell<World>>, app: &mut App<Fake, Fake>) {
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().sound.current = Some("mac".into());
    w.borrow_mut().wallpapers = old_wallpapers();
    app.sound_changed();
}

#[test]
fn a_choice_counts_right_away_while_connected_and_undo_takes_back_both() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    assert_eq!(sound(&w), "m1");
    app.set_wallpaper(&id, &[DESK.into()], Some("/sea.jpg")).unwrap();
    assert_eq!(wallpapers(&w), ["/old 0.heic", "/sea.jpg"]);
    let l = view(&mut app, &id);
    assert_eq!((l.sound, l.wallpapers), (Some(monitor()), [(DESK.into(), "/sea.jpg".into())].into()));

    app.undo().unwrap();
    assert_eq!(w.borrow().wallpapers, old_wallpapers(), "also the way they are shown");
    app.undo().unwrap();
    assert_eq!(sound(&w), "mac");
    let l = view(&mut app, &id);
    assert_eq!((l.sound, l.wallpapers.len()), (None, 0));
}

#[test]
fn leaving_things_as_they_are_changes_nothing_now() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    app.set_wallpaper(&id, &[LAPTOP.into(), DESK.into()], Some("/sea.jpg")).unwrap();
    app.set_sound(&id, None).unwrap();
    app.set_wallpaper(&id, &[LAPTOP.into()], None).unwrap();
    assert_eq!((sound(&w), wallpapers(&w)), ("m1".into(), ["/sea.jpg".into(), "/sea.jpg".into()]));
    assert_eq!(view(&mut app, &id).wallpapers, [(DESK.into(), "/sea.jpg".into())].into());
}

#[test]
fn a_layout_that_is_not_connected_only_remembers_the_choice() {
    let (w, mut app, id) = empty_office();
    leave(&w, &mut app);
    app.set_sound(&id, Some(monitor())).unwrap();
    app.set_wallpaper(&id, &[LAPTOP.into(), DESK.into()], Some("/sea.jpg")).unwrap();
    assert_eq!((sound(&w), wallpapers(&w)[0].as_str()), ("mac".into(), "/old 0.heic"));
    assert_eq!(view(&mut app, &id).wallpapers.len(), 2);
    assert!(!view(&mut app, &id).surroundings_differ);
}

#[test]
fn connecting_the_displays_changes_both_even_without_a_pinned_window() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    app.set_wallpaper(&id, &[DESK.into()], Some("/sea.jpg")).unwrap();
    leave(&w, &mut app);
    plug_in(&w);
    let Arrival::Restored { result, change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((result.sound.as_deref(), result.wallpaper_changed), (Some("M1"), true));
    assert_eq!((sound(&w), wallpapers(&w)), ("m1".into(), ["/old 0.heic".into(), "/sea.jpg".into()]));

    app.undo_change(change.unwrap()).unwrap();
    assert_eq!((sound(&w), wallpapers(&w)), ("mac".into(), ["/old 0.heic".into(), "/old 1.heic".into()]));
    assert_eq!(view(&mut app, &id).sound, Some(monitor()), "the layout keeps its choice");
}

#[test]
fn asking_first_changes_nothing_before_the_answer() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    leave(&w, &mut app);
    plug_in(&w);
    assert_eq!(app.displays_settled(AutoRestore::Ask), Arrival::Ask(vec![(id.clone(), "Office".into())]));
    assert_eq!(sound(&w), "mac");
    app.restore_arrived(&id);
    assert_eq!(sound(&w), "m1");
}

#[test]
fn a_restore_with_nothing_to_change_is_no_step_and_no_news() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    app.set_wallpaper(&id, &[DESK.into()], Some("/sea.jpg")).unwrap();
    let change = app.last_change();
    assert_eq!(app.restore(&id).unwrap(), Restored::default());
    assert_eq!((app.last_change(), app.restore_arrived(&id)), (change, Arrival::Nothing));
    assert!(!view(&mut app, &id).surroundings_differ);

    w.borrow_mut().sound.current = Some("mac".into());
    app.sound_changed();
    assert!(view(&mut app, &id).surroundings_differ);
    app.restore(&id).unwrap();
    w.borrow_mut().wallpapers.insert(1, Wallpaper { file: "/other.jpg".into(), style: None });
    Automation::new(&mut app, false, Instant::now()).on(&mut app, Event::Watching(true), Instant::now());
    assert!(view(&mut app, &id).surroundings_differ);
}

#[test]
fn an_undo_is_never_offered_for_an_older_change() {
    let (w, mut app, id) = empty_office();
    app.set_wallpaper(&id, &[DESK.into()], Some("/sea.jpg")).unwrap();
    leave(&w, &mut app);
    w.borrow_mut().wallpapers.clear(); // Such as a moving one, which has no file to go back to.
    plug_in(&w);
    app.refresh();
    assert_eq!(view(&mut app, &id).one_way_wallpapers, [DESK, LAPTOP]);
    let Arrival::Restored { result, change, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert_eq!((result.wallpaper_changed, change), (true, None));
    assert_eq!(view(&mut app, &id).one_way_wallpapers, [LAPTOP]);
}

#[test]
fn an_output_that_is_connected_later_is_used_once() {
    let (w, mut app, id) = empty_office();
    leave(&w, &mut app);
    app.set_sound(&id, Some(headphones())).unwrap();
    let mut automation = Automation::new(&mut app, false, Instant::now());
    plug_in(&w);
    app.displays_settled(AutoRestore::On);
    let mut hear = |app: &mut App<Fake, Fake>| automation.on(app, Event::SoundChanged, Instant::now());
    hear(&mut app);
    assert_eq!(sound(&w), "mac");

    w.borrow_mut().sound.outputs.push(headphones());
    hear(&mut app);
    assert_eq!(sound(&w), "pods");
    w.borrow_mut().sound.current = Some("mac".into());
    hear(&mut app);
    assert_eq!(sound(&w), "mac", "the person chose another one since");
}

#[test]
fn undoing_something_else_keeps_waiting_for_an_output() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(headphones())).unwrap();
    app.rename_layout(&id, "Work").unwrap();
    app.undo().unwrap();
    w.borrow_mut().sound.outputs.push(headphones());
    app.sound_changed();
    assert_eq!(sound(&w), "pods");
}

#[test]
fn undoing_the_choice_ends_the_wait_for_an_output() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(headphones())).unwrap();
    app.undo().unwrap();
    w.borrow_mut().sound.outputs.push(headphones());
    app.sound_changed();
    assert_eq!(sound(&w), "mac");
}

#[test]
fn an_output_that_refuses_is_tried_again_unless_the_person_picks_another() {
    for (picked, expected) in [("mac", "pods"), ("m1", "m1")] {
        let (w, mut app, id) = empty_office();
        app.set_sound(&id, Some(headphones())).unwrap();
        w.borrow_mut().sound.outputs.push(headphones());
        w.borrow_mut().fixed_sound = true; // It just appeared and is not ready yet.
        app.sound_changed();
        w.borrow_mut().fixed_sound = false;
        w.borrow_mut().sound.current = Some(picked.into());
        app.sound_changed();
        app.sound_changed();
        assert_eq!(sound(&w), expected);
    }
}

#[test]
fn the_very_same_output_wins_over_a_twin_that_appears_first() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(headphones())).unwrap();
    w.borrow_mut().sound.outputs.push(output("twin", "Headphones"));
    app.sound_changed();
    assert_eq!(sound(&w), "twin");
    w.borrow_mut().sound.outputs.push(headphones());
    app.sound_changed();
    assert_eq!(sound(&w), "pods");
}

#[test]
fn a_refused_output_is_news_after_an_arrival() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    w.borrow_mut().sound.current = Some("mac".into());
    w.borrow_mut().fixed_sound = true;
    let Arrival::Restored { result, change, .. } = app.restore_arrived(&id) else { panic!() };
    assert_eq!((result.sound_failed, change), (true, None));
}

#[test]
fn only_a_look_at_the_window_reads_the_wallpapers_again() {
    let (w, mut app, _) = empty_office();
    let reads = w.borrow().wallpaper_reads;
    app.refresh();
    app.refresh();
    assert_eq!(w.borrow().wallpaper_reads, reads);
}

#[test]
fn other_displays_end_the_wait_for_an_output() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(headphones())).unwrap();
    leave(&w, &mut app);
    w.borrow_mut().sound.outputs.push(headphones());
    app.sound_changed();
    assert_eq!(sound(&w), "mac");
}

#[test]
fn an_output_with_another_id_is_known_by_a_name_that_only_it_has() {
    let (w, mut app, id) = empty_office();
    app.set_sound(&id, Some(monitor())).unwrap();
    w.borrow_mut().sound = Sound { outputs: vec![speakers(), output("m2", "M1")], current: Some("mac".into()) };
    app.restore(&id).unwrap();
    assert_eq!(sound(&w), "m2");
    let twins = vec![speakers(), output("m2", "M1"), output("m3", "M1")];
    w.borrow_mut().sound = Sound { outputs: twins, current: Some("mac".into()) };
    app.restore(&id).unwrap();
    assert_eq!(sound(&w), "mac");
}

#[test]
fn what_the_system_refuses_is_not_saved_and_not_half_done() {
    let (w, mut app, id) = empty_office();
    let both = [LAPTOP.into(), DESK.into()];
    assert_eq!(app.set_wallpaper(&id, &both, Some("/gone.jpg")), Err(Error::WallpaperRefused));
    w.borrow_mut().fixed_sound = true;
    assert_eq!(app.set_sound(&id, Some(monitor())), Err(Error::SoundRefused));
    let l = view(&mut app, &id);
    assert_eq!((l.sound, l.wallpapers.len()), (None, 0));

    w.borrow_mut().fixed_sound = false;
    w.borrow_mut().disk_full = true;
    assert!(app.set_wallpaper(&id, &both, Some("/sea.jpg")).is_err());
    assert!(app.set_sound(&id, Some(monitor())).is_err());
    assert_eq!((sound(&w), wallpapers(&w)), ("mac".into(), ["/old 0.heic".into(), "/old 1.heic".into()]));
}

#[test]
fn a_picture_that_is_gone_stops_neither_the_sound_nor_the_windows() {
    let (w, mut app, id) = empty_office();
    app.pin(&id, &ids(&[1])).unwrap();
    leave(&w, &mut app);
    app.set_sound(&id, Some(monitor())).unwrap();
    app.set_wallpaper(&id, &[LAPTOP.into()], Some("/gone.jpg")).unwrap();
    app.set_wallpaper(&id, &[DESK.into()], Some("/sea.jpg")).unwrap();
    scatter(&w);
    plug_in(&w);
    let Arrival::Restored { result, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    assert!(result.wallpaper_failed && result.wallpaper_changed);
    assert_eq!((result.moved, sound(&w), wallpapers(&w)[1].as_str()), (1, "m1".into(), "/sea.jpg"));
}

#[test]
fn wallpapers_go_along_when_a_layout_gets_other_displays() {
    let (w, mut app, id) = empty_office();
    app.set_wallpaper(&id, &[DESK.into()], Some("/sea.jpg")).unwrap();
    w.borrow_mut().displays[1].model = 2;
    app.set_monitors(&id, None).unwrap();
    assert_eq!(view(&mut app, &id).wallpapers, [("1:2:0".into(), "/sea.jpg".into())].into());
    w.borrow_mut().displays.pop();
    app.set_monitors(&id, None).unwrap();
    assert!(view(&mut app, &id).wallpapers.is_empty(), "the laptop was there before, without one");
}

#[test]
fn a_similar_desk_borrows_the_wallpapers_and_the_sound_too() {
    let (w, mut app, id) = empty_office();
    app.pin(&id, &ids(&[2])).unwrap();
    app.set_sound(&id, Some(monitor())).unwrap();
    app.set_wallpaper(&id, &[LAPTOP.into(), DESK.into()], Some("/sea.jpg")).unwrap();
    leave(&w, &mut app);
    plug_in(&w);
    w.borrow_mut().displays[1].serial = 7;
    w.borrow_mut().sound.outputs = vec![speakers(), output("m7", "M1")];
    let Arrival::Restored { layout, .. } = app.displays_settled(AutoRestore::On) else { panic!() };
    let l = view(&mut app, &layout);
    assert!(!l.saved && l.wallpapers.contains_key("1:1:7") && l.wallpapers.contains_key(LAPTOP));
    assert_eq!((sound(&w), wallpapers(&w)[1].as_str()), ("m7".into(), "/sea.jpg"));
}
