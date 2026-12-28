//! The only code that touches other apps' windows and the monitors.
#![cfg(target_os = "macos")]

mod apps;
mod ax;
mod icons;
mod login;
mod notify;
mod screens;

pub use apps::on_start as on_app_started;
pub use ax::{has_access, open_access_settings};
pub use icons::app_icon;
pub use login::{open_login_settings, opens_at_login, set_opens_at_login, started_at_login};
pub use notify::{clear as clear_notice, on_press, show as show_notice, Notice};
pub use screens::on_change as on_displays_changed;

use ax::Element;
use lapstead_core::{Desktop, Display, Error, Rect, Scan, Window, WindowId};
use dispatch2::run_on_main;
use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
use objc2_foundation::MainThreadMarker;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

/// How long to leave an app alone after it failed to answer.
const COOL_DOWN: Duration = Duration::from_secs(30);
/// How long AppKit may take to report displays at their new places.
const DISPLAYS_SETTLE: Duration = Duration::from_secs(2);

struct Known {
    id: WindowId,
    pid: i32,
    element: Element,
}

struct RunningApp {
    pid: i32,
    bundle_id: String,
    name: String,
    hidden: bool,
}

/// Lives on one worker thread, never the main one: calls into a hung app block for up to a second.
pub struct Mac {
    known: Vec<Known>,
    next_id: u32,
    unresponsive: HashMap<i32, Instant>,
}

impl Mac {
    pub fn new() -> Self {
        ax::limit_waiting(1.0);
        Self { known: vec![], next_id: 1, unresponsive: HashMap::new() }
    }

    /// The same window keeps its id, so the rest of the app never sees an accessibility element.
    fn id_for(&mut self, pid: i32, element: Element) -> WindowId {
        if let Some(k) = self.known.iter().find(|k| k.pid == pid && k.element.same_as(&element)) {
            return k.id;
        }
        let id = WindowId(self.next_id);
        self.next_id += 1;
        self.known.push(Known { id, pid, element });
        id
    }
}

impl Default for Mac {
    fn default() -> Self {
        Self::new()
    }
}

impl Desktop for Mac {
    fn has_access(&self) -> bool {
        has_access()
    }

    fn displays(&mut self) -> Vec<Display> {
        run_on_main(screens::read)
    }

    fn move_displays(&mut self, moves: &[(Rect, (f64, f64))]) -> Result<(), Error> {
        let list = moves.to_vec();
        run_on_main(move |mtm| screens::arrange(mtm, &list)).map_err(|_| Error::ArrangeRefused)?;
        // Not reaching the exact place is fine: the caller looks at where the displays ended up.
        let started = Instant::now();
        while started.elapsed() < DISPLAYS_SETTLE {
            let now = self.displays();
            let arrived = |(from, (x, y)): &(Rect, (f64, f64))| {
                now.iter().any(|d| d.frame.near(&Rect { x: *x, y: *y, ..*from }, 1.))
            };
            if moves.iter().all(arrived) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(())
    }

    fn scan(&mut self) -> Scan {
        let apps = running_apps();
        let pids: HashSet<i32> = apps.iter().map(|a| a.pid).collect();
        self.known.retain(|k| pids.contains(&k.pid));
        self.unresponsive.retain(|pid, since| pids.contains(pid) && since.elapsed() < COOL_DOWN);

        let mut windows = vec![];
        for app in apps.iter().filter(|a| !a.hidden) {
            if self.unresponsive.contains_key(&app.pid) {
                continue;
            }
            let elements = match Element::app(app.pid).windows() {
                Ok(e) => e,
                Err(e) if e.is_timeout() => {
                    self.unresponsive.insert(app.pid, Instant::now());
                    continue;
                }
                Err(_) => continue,
            };
            for element in elements {
                match element.describe() {
                    Ok(Some((title, frame))) => {
                        let id = self.id_for(app.pid, element);
                        windows.push(Window {
                            id,
                            bundle_id: app.bundle_id.clone(),
                            app: app.name.clone(),
                            title,
                            frame,
                        });
                    }
                    Ok(None) => {}
                    Err(e) if e.is_timeout() => {
                        self.unresponsive.insert(app.pid, Instant::now());
                        break;
                    }
                    Err(_) => {}
                }
            }
        }

        let on: HashSet<WindowId> = windows.iter().map(|w| w.id).collect();
        let unresponsive = &self.unresponsive;
        self.known.retain(|k| on.contains(&k.id) || unresponsive.contains_key(&k.pid) || k.element.exists());
        let away = self.known.iter().map(|k| k.id).filter(|id| !on.contains(id)).collect();
        Scan { windows, away, running: apps.into_iter().map(|a| a.bundle_id).collect() }
    }

    fn move_window(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        let known = self.known.iter().find(|k| k.id == id).ok_or(Error::WindowClosed)?;
        // Some apps animate or misplace windows while this is on (known from Rectangle).
        let app = Element::app(known.pid);
        let enhanced = app.enhanced_ui();
        if enhanced {
            app.set_enhanced_ui(false);
        }
        let result = known.element.set_frame(&to);
        if enhanced {
            app.set_enhanced_ui(true);
        }
        result.map_err(|_| Error::MoveRefused)
    }

    fn open_app(&mut self, bundle_id: &str) -> Result<(), Error> {
        apps::open(bundle_id)
    }
}

/// AppKit tells these things only to the main thread.
fn on_main() -> MainThreadMarker {
    MainThreadMarker::new().expect("called on the main thread")
}

/// Apps with a Dock icon, except this one.
fn running_apps() -> Vec<RunningApp> {
    let me = std::process::id() as i32;
    run_on_main(move |_| {
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular && a.processIdentifier() != me)
            .filter_map(|a| {
                Some(RunningApp {
                    pid: a.processIdentifier(),
                    bundle_id: a.bundleIdentifier()?.to_string(),
                    name: a.localizedName()?.to_string(),
                    hidden: a.isHidden(),
                })
            })
            .collect()
    })
}
