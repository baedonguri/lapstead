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
    let mtm = MainThreadMarker::new().unwrap();
    let area = objc2_foundation::NSRect::new(objc2_foundation::NSPoint::new(900., 200.), objc2_foundation::NSSize::new(400., 300.));
    let window = unsafe { objc2_app_kit::NSWindow::initWithContentRect_styleMask_backing_defer(mtm.alloc(), area, objc2_app_kit::NSWindowStyleMask::Titled, objc2_app_kit::NSBackingStoreType::Buffered, false) };
    unsafe { window.setReleasedWhenClosed(false) };
    window.makeKeyAndOrderFront(None);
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
    let me_id = std::process::id();
    let mut me = MacPlatform.desktop();
    let other = || { osa("tell application \"Script Editor\" to activate"); wait(1500); println!("  other in front {:?}", app_in_front()); };
    let mine = || { osa(&format!("tell application \"System Events\" to set frontmost of (first process whose unix id is {me_id}) to true")); wait(1500); println!("  mine in front {:?}", app_in_front()); };
    for _ in 0..2 {
        other(); me.come_forward(); wait(1000); println!("SELF appkit over another app: {}", me.is_in_front());
        other(); lapstead_mac::come_forward_by_ax(); wait(1000); println!("SELF ax over another app: {}", me.is_in_front());
        mine(); app.refresh(); timed("choice on", || app.set_full_screen(&id, &text, true)); wait(1500);
        println!("SELF after entering: {} {:?}", me.is_in_front(), app_in_front());
        if !me.is_in_front() { lapstead_mac::come_forward_by_ax(); wait(1000); println!("SELF then by ax: {}", me.is_in_front()); }
        mine(); app.refresh(); timed("choice off", || app.set_full_screen(&id, &text, false)); wait(1500);
        println!("SELF after leaving: {} {:?}", me.is_in_front(), app_in_front());
    }
}
