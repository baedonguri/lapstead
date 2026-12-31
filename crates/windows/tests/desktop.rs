//! Moves a real window. It belongs to a second copy of this program, because the app leaves its own windows alone.
#![cfg(windows)]

use lapstead_core::{Desktop, Platform, Rect, Window};
use lapstead_windows::WindowsPlatform;
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING};
use windows::Win32::UI::WindowsAndMessaging::*;

const TITLE: &str = "LAPSTEAD_TEST_WINDOW";

struct OtherApp(Child);

impl OtherApp {
    fn start(title: &str) -> Self {
        let mut program = Command::new(std::env::current_exe().unwrap());
        Self(program.args(["--ignored", "--exact", "other_app"]).env(TITLE, title).spawn().unwrap())
    }
}

impl Drop for OtherApp {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "the other tests start it as a program of its own"]
fn other_app() {
    let Ok(title) = std::env::var(TITLE) else { return };
    let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
    // SAFETY: the texts outlive the call, and `BUTTON` is a class every program has. `message` outlives its calls.
    unsafe {
        let title = HSTRING::from(title);
        let none = WINDOW_EX_STYLE::default();
        CreateWindowExW(none, w!("BUTTON"), &title, style, 80, 60, 500, 400, None, None, None, None).unwrap();
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
    }
}

fn find(desktop: &mut impl Desktop, title: &str) -> Option<Window> {
    desktop.scan().windows.into_iter().find(|w| w.title == title)
}

fn wait_for(desktop: &mut impl Desktop, title: &str) -> Window {
    let started = Instant::now();
    loop {
        if let Some(window) = find(desktop, title) {
            return window;
        }
        assert!(started.elapsed() < Duration::from_secs(20), "the window does not show up");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_window_goes_where_it_is_told_and_keeps_its_name() {
    let title = format!("moving {}", std::process::id());
    let app = OtherApp::start(&title);
    let mut desktop = WindowsPlatform.desktop();
    let window = wait_for(&mut desktop, &title);
    assert!(window.mark.is_some());
    assert!(window.bundle_id.ends_with(".exe"), "{}", window.bundle_id);

    let place = Rect::new(200., 150., 640., 420.);
    let got = desktop.move_window(window.id, place).unwrap();
    assert!(got.near(&place, 1.), "{got:?}");
    let moved = find(&mut desktop, &title).unwrap();
    assert!(moved.frame.near(&place, 1.), "{:?}", moved.frame);
    assert_eq!((moved.id, &moved.mark), (window.id, &window.mark));

    // Another start of this app gives it another id, but the same mark.
    let mut later = WindowsPlatform.desktop();
    assert_eq!(wait_for(&mut later, &title).mark, window.mark);

    drop(app);
    let scan = desktop.scan();
    assert!(!scan.windows.iter().any(|w| w.id == window.id) && !scan.away.contains(&window.id));
    assert!(desktop.move_window(window.id, place).is_err());
}

#[test]
fn a_window_that_fills_its_display_is_maximized() {
    let title = format!("filling {}", std::process::id());
    let _app = OtherApp::start(&title);
    let mut desktop = WindowsPlatform.desktop();
    let window = wait_for(&mut desktop, &title);
    let all = desktop.displays()[0].visible;

    assert_eq!(desktop.move_window(window.id, all), Ok(all));
    assert_eq!(find(&mut desktop, &title).unwrap().frame, all);
    // SAFETY: the text outlives the call, and the rest only reads.
    let handle = unsafe { FindWindowW(None, &HSTRING::from(&title)) }.unwrap();
    // SAFETY: only reads.
    let is_maximized = || unsafe { IsZoomed(handle) }.as_bool();
    assert!(is_maximized());

    let half = Rect { w: (all.w / 2.).round(), ..all };
    assert!(desktop.move_window(window.id, half).unwrap().near(&half, 1.));
    assert!(!is_maximized());
}
