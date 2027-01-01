//! Seeds two workspaces, and presses the shortcut for changing them. Only for a Mac nobody uses.
use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use lapstead_core::*;
use lapstead_mac::MacPlatform;
use lapstead_store::JsonStore;
use objc2_app_kit::NSApplication;
use objc2_foundation::MainThreadMarker;
use std::time::{Duration, Instant};

fn wait(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }
fn main() {
    let ns = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    let mode = std::env::args().nth(1).unwrap();
    std::thread::spawn(move || { match mode.as_str() { "seed" => seed(), "keys" => keys(), _ => { look("look"); } }; std::process::exit(0) });
    ns.run();
}
fn look(what: &str) -> Scan {
    let scan = MacPlatform.desktop().scan();
    println!("{what}: hidden {:?} front {:?}", scan.hidden, MacPlatform.desktop().front_window());
    for w in &scan.windows { println!("   {} {:?} {:?}", w.bundle_id, w.title, w.frame); }
    scan
}
fn seed() {
    let file = std::path::PathBuf::from(std::env::var("HOME").unwrap()).join(".config/lapstead-dev/layouts.json");
    let mut app = App::new(MacPlatform.desktop(), JsonStore::new(file));
    println!("access {}", MacPlatform.desktop().has_access());
    for _ in 0..30 { if look("seed").windows.len() >= 2 { break; } wait(2000); }
    app.refresh();
    let keys = Shortcut { key: "KeyW".into(), label: "W".into(), ctrl: false, meta: true, alt: true, ..Shortcut::default() };
    app.set_settings(Settings { shortcuts: [(Action::Switch, keys)].into(), ..Settings::default() }).unwrap();
    for (name, only) in [("Write", "com.apple.TextEdit"), ("Look", "com.apple.ScriptEditor2")] {
        let id = app.create_layout(Look { name: name.into(), ..Look::default() }).unwrap();
        app.set_monitors(&id, None).unwrap();
        app.refresh();
        let state = app.state();
        let open = &state.layouts.iter().find(|l| l.id == id).unwrap().open;
        let w = open.iter().find(|w| w.bundle_id == only).expect("its window is open").id;
        app.pin(&id, &[w]).unwrap();
        let state = app.state();
        let pin = state.layouts.iter().find(|l| l.id == id).unwrap().pins[0].id.clone();
        let x = if name == "Write" { 60. } else { 300. };
        println!("{:?}", app.set_pin_rects(&id, &[(pin, Rect::new(x, 120., 560., 420.))]));
    }
    println!("{:?}", app.state().layouts.iter().map(|l| (&l.name, l.pins.len())).collect::<Vec<_>>());
}
fn post(code: u16, down: bool, flags: CGEventFlags) {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState).unwrap();
    let e = CGEvent::new_keyboard_event(source, code, down).unwrap();
    e.set_flags(flags);
    e.post(CGEventTapLocation::HID);
    wait(30);
}
fn shot(name: &str) { let _ = std::process::Command::new("screencapture").args(["-x", &format!("shots/{name}.png")]).status(); }
const C: CGEventFlags = CGEventFlags::CGEventFlagCommand;
fn hold() { post(55, true, C); post(58, true, C | CGEventFlags::CGEventFlagAlternate); }
fn tap() { let f = C | CGEventFlags::CGEventFlagAlternate; post(13, true, f); post(13, false, f); }
fn release() { post(58, false, C); post(55, false, CGEventFlags::CGEventFlagNull); }
fn keys() {
    look("before");
    hold(); tap(); wait(1500); shot("1-first"); look("held");
    tap(); wait(800); shot("2-second");
    tap(); wait(500); release();
    let start = Instant::now(); wait(700); shot("3-let-go"); println!("after {:?}", start.elapsed());
    wait(1500); look("switched"); shot("4-switched");
    hold(); tap(); release(); wait(2500); look("a quick tap back"); shot("5-back");
    hold(); tap(); wait(600); tap(); wait(300); release(); wait(1500); look("stayed"); 
    hold(); tap(); wait(600); post(53, true, C | CGEventFlags::CGEventFlagAlternate); post(53, false, C | CGEventFlags::CGEventFlagAlternate); wait(400); shot("7-esc"); release(); wait(1500); look("cancelled with esc"); println!("force quit window: {:?}", std::process::Command::new("osascript").args(["-e", "tell application \"System Events\" to get name of windows of process \"loginwindow\""]).output());
    for _ in 0..4 { hold(); tap(); release(); wait(60); } wait(3000); look("four quick taps"); shot("6-quick");
}
