//! Saves a window in full screen on the second display, and restores it from everywhere. Only for a Mac nobody uses.
use lapstead_core::*;
use lapstead_mac::MacPlatform;
use lapstead_store::JsonStore;
use objc2_app_kit::NSApplication;
use objc2_foundation::MainThreadMarker;
use std::time::{Duration, Instant};

type Real = App<<MacPlatform as Platform>::Desktop, JsonStore>;
fn wait(ms: u64) { std::thread::sleep(Duration::from_millis(ms)); }
fn main() {
    let ns = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    std::thread::spawn(|| { run(); std::process::exit(0) });
    ns.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Regular);
    ns.run();
}
fn look(what: &str, app: &mut Real) {
    println!("  at once in front {:?}", app_in_front()); wait(1500);
    app.refresh();
    println!("{what}: a fresh look finds {}, in front {:?}", MacPlatform.desktop().scan().windows.len(), app_in_front());
    let state = app.state();
    for l in state.layouts.iter().filter(|l| l.saved) {
        for p in &l.pins { println!("   {} saved full {} {:?} now {:?} {:?}", p.app, p.full_screen, p.status, p.now.as_ref().map(|n| n.full_screen), p.now.as_ref().map(|n| n.rect)); }
    }
}
fn app_in_front() -> String {
    std::process::Command::new("lsappinfo").args(["info", "-only", "name", &String::from_utf8_lossy(&std::process::Command::new("lsappinfo").arg("front").output().unwrap().stdout).trim().to_string()]).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}
fn shot(name: &str) { let _ = std::process::Command::new("screencapture").args(["-x", &format!("shots/{name}a.png"), &format!("shots/{name}b.png")]).status(); }
fn timed<T: std::fmt::Debug>(what: &str, f: impl FnOnce() -> T) { let before = app_in_front(); let s = Instant::now(); let r = f(); println!("  before it in front {before:?}"); println!("{what}: {r:?} in {:?}", s.elapsed()); }
fn osa(s: &str) { println!("osa {:?}", std::process::Command::new("osascript").args(["-e", s]).output().map(|o| String::from_utf8_lossy(&o.stderr).to_string())); }
fn full(on: bool) { osa("tell application \"TextEdit\" to activate"); wait(1500); osa(&format!("tell application \"System Events\" to tell process \"TextEdit\" to set value of attribute \"AXFullScreen\" of window 1 to {on}")); wait(2500); }
fn run() {
    let file = std::env::temp_dir().join(format!("trial{}/layouts.json", std::process::id()));
    let mut app: Real = App::new(MacPlatform.desktop(), JsonStore::new(file));
    println!("access {}", MacPlatform.desktop().has_access());
    for _ in 0..30 { if MacPlatform.desktop().scan().windows.len() >= 2 { break; } wait(2000); }
    app.refresh();
    let displays = app.state().monitors;
    println!("{:?}", displays.iter().map(|m| (&m.key, m.frame, m.visible)).collect::<Vec<_>>());
    let same = std::env::args().any(|a| a == "same");
    println!("==== the other window is on the {} display", if same { "same" } else { "other" });
    let pick = |last: bool| if last { displays.iter().max_by(|a, b| a.frame.x.total_cmp(&b.frame.x)) } else { displays.iter().min_by(|a, b| a.frame.x.total_cmp(&b.frame.x)) };
    let second = pick(same).unwrap().visible;
    let _unused = displays.iter().max_by(|a, b| a.frame.x.total_cmp(&b.frame.x)).unwrap().visible;
    let first = displays.iter().min_by(|a, b| a.frame.x.total_cmp(&b.frame.x)).unwrap().visible;
    let id = app.create_layout(Look { name: "Desk".into(), ..Look::default() }).unwrap();
    app.set_monitors(&id, None).unwrap();
    app.refresh();
    let open: Vec<_> = app.state().layouts.iter().find(|l| l.id == id).unwrap().open.iter().map(|w| (w.id, w.bundle_id.clone())).collect();
    println!("{open:?}");
    app.pin(&id, &open.iter().map(|w| w.0).collect::<Vec<_>>()).unwrap();
    look("saved", &mut app);
    let pin = |app: &mut Real, b: &str| app.state().layouts.iter().find(|l| l.id == id).unwrap().pins.iter().find(|p| p.bundle_id == b).unwrap().id.clone();
    let text = pin(&mut app, "com.apple.TextEdit");
    timed("to the second display", || app.set_pin_rects(&id, &[(text.clone(), Rect::new(second.x + 200., second.y + 100., 600., 400.))]));
    look("there", &mut app);
    timed("choice on", || app.set_full_screen(&id, &text, true)); wait(500);
    look("full", &mut app); shot("1");
    full(false); look("the person left it", &mut app);
    osa("tell application \"Script Editor\" to activate"); wait(1500);
    timed("restore", || app.restore(&id)); look("restored", &mut app); shot("2");
    timed("undo", || app.undo()); look("undone", &mut app);
    timed("redo", || app.redo()); look("redone", &mut app);
    full(false);
    osa("tell application \"System Events\" to tell process \"TextEdit\" to set position of window 1 to {100, 100}"); let _ = first;
    full(true); look("the person has it full on the first display", &mut app); shot("3");
    osa("tell application \"Script Editor\" to activate"); wait(1500);
    timed("restore", || app.restore(&id)); look("changed over", &mut app); shot("4");
    timed("undo", || app.undo()); look("full on the first again", &mut app);
    for i in 0..3 { osa("tell application \"Script Editor\" to activate"); wait(1500); app.refresh();
        timed(&format!("over again {i}"), || app.redo()); look("over", &mut app); timed("back again", || app.undo()); look("back", &mut app); }
    // Restoring from this app itself: it has to be in front again afterwards.
    full(false);
    let mut me = MacPlatform.desktop();
    me.come_forward(); wait(1500);
    println!("SELF while TextEdit was active: {:?} is_in_front {}", app_in_front(), me.is_in_front());
    osa("tell application \"System Events\" to set frontmost of (first process whose unix id is ".to_string().as_str().strip_suffix(" ").map(|x| format!("{x} {}) to true", std::process::id())).unwrap().as_str());
    wait(1500); println!("SELF before the restore: is_in_front {}", me.is_in_front());
    timed("restore from this app", || app.restore(&id)); wait(1500);
    println!("SELF after the restore: {:?} is_in_front {}", app_in_front(), me.is_in_front());
    look("restored from this app", &mut app);
    timed("choice off", || app.set_full_screen(&id, &text, false)); look("ordinary", &mut app);
    full(true);
    timed("unasked restore leaves it", || app.restore_certain(&id)); look("left alone", &mut app);
    timed("asked restore", || app.restore(&id)); look("ordinary again", &mut app); shot("5");
}
