//! The only code that touches other apps' windows, the monitors and the sound.
#![cfg(target_os = "macos")]

mod above;
mod apps;
mod ax;
mod clicks;
mod drag;
mod glow;
mod icons;
mod login;
mod notify;
mod overlay;
mod pictures;
mod platform;
mod scene;
mod screens;
mod share;
mod shortcut;
mod signature;
mod sleep;
mod sound;
mod streak;
mod update;
mod wallpaper;

pub use platform::MacPlatform;

use ax::{AxError, Element};
use dispatch2::{run_on_main, DispatchQueue, DispatchTime};
use lapstead_core::{
    Abilities, Action, Desktop, Display, Error, Glow, Rect, Scan, Scene, Shortcuts, Sound, Streak, Wallpaper, Window,
    WindowId, WindowMark,
};
use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
use objc2_foundation::MainThreadMarker;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::{Duration, Instant};

/// How long to leave an app alone after it failed to tell its windows.
const COOL_DOWN: Duration = Duration::from_secs(30);
/// The same after it failed to move one. That is enough for the other windows of a restore, and short enough for an
/// undo right after it.
const COOL_DOWN_MOVE: Duration = Duration::from_secs(5);
/// How long AppKit may take to report displays at their new places.
const DISPLAYS_SETTLE: Duration = Duration::from_secs(2);
/// How long a window may take to start on its way to full screen or out of it, and to arrive. An app can refuse
/// without saying so.
const FULL_SCREEN_STARTS: Duration = Duration::from_secs(1);
const FULL_SCREEN_ENDS: Duration = Duration::from_secs(4);
/// It has arrived once its frame stayed the same for this long. macOS puts it back when something moves it earlier.
const FULL_SCREEN_RESTS: Duration = Duration::from_millis(400);
/// macOS brings its app to the front, and at times only after it has arrived.
const FULL_SCREEN_COMES_FORWARD: Duration = Duration::from_millis(800);
/// macOS slides over to the Space of such a window, and ends there even when another app has come to the front on the
/// way. So whoever comes forward after it looks whether its window stays in view for a while, and asks again if not.
const COMES_BACK: Duration = Duration::from_secs(3);
const COMES_BACK_RESTS: Duration = Duration::from_millis(700);
const COMES_BACK_ASKS: Duration = Duration::from_millis(500);

struct Known {
    id: WindowId,
    pid: i32,
    element: Element,
    mark: Option<WindowMark>,
}

impl Known {
    fn put(&self, to: &Rect) -> Result<Rect, AxError> {
        // Some apps animate or misplace windows while this is on (known from Rectangle).
        let app = Element::app(self.pid);
        let enhanced = app.enhanced_ui()?;
        if enhanced {
            app.set_enhanced_ui(false);
        }
        let result = self.element.set_frame(to);
        if enhanced {
            app.set_enhanced_ui(true);
        }
        result
    }

    /// Whoever brings another window forward before macOS is done with this one would lose against it.
    fn wait_until_in_front(&self) {
        let started = Instant::now();
        while apps::front() != Some(self.pid) && started.elapsed() < FULL_SCREEN_COMES_FORWARD {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Answers `false` when the app refused without saying so.
    fn set_full_screen(&self, on: bool) -> Result<bool, AxError> {
        let (mut frame, is_full) = self.element.pose()?;
        if is_full == on {
            return Ok(true);
        }
        self.element.set_full_screen(on)?;
        let mut asked_again = false;
        let mut started = Instant::now();
        let mut rests_since = started;
        let mut answer = Ok(());
        while started.elapsed() < FULL_SCREEN_ENDS {
            std::thread::sleep(Duration::from_millis(50));
            // On the way an app may be too busy to answer.
            let (now, is_full) = match self.element.pose() {
                Ok(pose) => pose,
                Err(e) => {
                    answer = Err(e);
                    continue;
                }
            };
            answer = Ok(());
            if is_full != on {
                if started.elapsed() > FULL_SCREEN_STARTS {
                    // macOS ignores the first time while the window is still on its way out on another display.
                    if std::mem::replace(&mut asked_again, true) {
                        return Ok(false);
                    }
                    self.element.set_full_screen(on)?;
                    started = Instant::now();
                }
                rests_since = Instant::now();
            } else if now != frame {
                (frame, rests_since) = (now, Instant::now());
            } else if rests_since.elapsed() >= FULL_SCREEN_RESTS {
                if on {
                    self.wait_until_in_front();
                }
                return Ok(true);
            }
        }
        // Too late, with the reason if the app gave one.
        answer.map(|()| false)
    }
}

struct RunningApp {
    pid: i32,
    /// In seconds since 1970. `None` when the app was not started the usual way.
    started: Option<i64>,
    bundle_id: String,
    name: String,
    hidden: bool,
}

impl RunningApp {
    fn window(&self, known: &Known, title: String, frame: Rect, full_screen: bool) -> Window {
        Window {
            id: known.id,
            mark: known.mark.clone(),
            bundle_id: self.bundle_id.clone(),
            app: self.name.clone(),
            title,
            frame,
            full_screen,
        }
    }
}

/// Lives on one worker thread, never the main one: calls into a hung app block for up to a second.
pub struct Mac {
    known: Vec<Known>,
    next_id: u32,
    /// Apps that did not answer, and until when to leave them alone.
    unresponsive: HashMap<i32, Instant>,
    /// The app whose window went to full screen last, and when it got there.
    went_full: Option<(i32, Instant)>,
}

impl Mac {
    pub fn new() -> Self {
        ax::limit_waiting(1.0);
        Self { known: vec![], next_id: 1, unresponsive: HashMap::new(), went_full: None }
    }

    /// Whether an app did not answer a moment ago, so that asking again would only mean waiting again.
    fn is_cooling_down(&self, pid: i32) -> bool {
        self.unresponsive.get(&pid).is_some_and(|until| Instant::now() < *until)
    }

    /// Calls `ask` to bring the app `pid` to the front. Right after a window went to full screen it makes sure that
    /// what `shows` looks for stays in view, unless the person goes to another app meanwhile.
    fn come_to_front(&mut self, pid: i32, ask: impl Fn(), shows: impl Fn() -> bool) {
        ask();
        let went_full = self.went_full.take().filter(|(_, at)| at.elapsed() < COMES_BACK);
        let Some((full, _)) = went_full else { return };
        let started = Instant::now();
        let (mut asked, mut rests_since) = (started, started);
        let mut was_in_front = false;
        while started.elapsed() < COMES_BACK {
            std::thread::sleep(Duration::from_millis(50));
            let front = apps::front();
            was_in_front |= front == Some(pid);
            // Before that it can be one of the apps that this restore brought forward just now.
            if was_in_front && front.is_some_and(|front| front != pid && front != full) {
                return;
            }
            if front != Some(pid) || !shows() {
                if asked.elapsed() >= COMES_BACK_ASKS {
                    ask();
                    asked = Instant::now();
                }
                rests_since = Instant::now();
            } else if rests_since.elapsed() >= COMES_BACK_RESTS {
                return;
            }
        }
    }

    /// An app lists only the windows of the Spaces that show now, and one in full screen has a Space of its own. Those
    /// seen before still answer and can be taken out of it, so they are not away.
    fn add_full_screens_elsewhere(&mut self, apps: &[RunningApp], windows: &mut Vec<Window>) {
        for known in &self.known {
            let Some(app) = apps.iter().find(|a| a.pid == known.pid && !a.hidden) else { continue };
            if windows.iter().any(|w| w.id == known.id) || self.unresponsive.contains_key(&known.pid) {
                continue;
            }
            match known.element.describe() {
                Ok(Some((title, frame, true))) => {
                    // The tabs behind the one that shows say they are in full screen too.
                    let is_tab = |w: &Window| w.full_screen && w.bundle_id == app.bundle_id && w.frame.near(&frame, 1.);
                    if !windows.iter().any(is_tab) {
                        windows.push(app.window(known, title, frame, true));
                    }
                }
                Err(e) if e.is_timeout() => {
                    self.unresponsive.insert(known.pid, Instant::now() + COOL_DOWN);
                }
                _ => {}
            }
        }
    }

    /// The same window keeps its id, so the rest of the app never sees an accessibility element.
    fn known(&mut self, app: &RunningApp, element: Element) -> &Known {
        if let Some(i) = self.known.iter().position(|k| k.pid == app.pid && k.element.same_as(&element)) {
            let known = &mut self.known[i];
            if known.mark.is_none() {
                known.mark = mark_of(app, &known.element);
            }
            return known;
        }
        let id = WindowId(self.next_id);
        self.next_id += 1;
        let mark = mark_of(app, &element);
        self.known.push(Known { id, pid: app.pid, element, mark });
        &self.known[self.known.len() - 1]
    }
}

impl Default for Mac {
    fn default() -> Self {
        Self::new()
    }
}

impl Desktop for Mac {
    fn abilities(&self) -> Abilities {
        Abilities { scene: true, drags: true, peek: true, desks: true, full_screen: true }
    }

    fn has_access(&self) -> bool {
        ax::has_access()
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
        self.unresponsive.retain(|pid, until| pids.contains(pid) && Instant::now() < *until);

        let mut windows = vec![];
        for app in apps.iter().filter(|a| !a.hidden) {
            if self.unresponsive.contains_key(&app.pid) {
                continue;
            }
            let elements = match Element::app(app.pid).windows() {
                Ok(e) => e,
                Err(e) if e.is_timeout() => {
                    self.unresponsive.insert(app.pid, Instant::now() + COOL_DOWN);
                    continue;
                }
                Err(_) => continue,
            };
            for element in elements {
                match element.describe() {
                    Ok(Some((title, frame, full_screen))) => {
                        let known = self.known(app, element);
                        windows.push(app.window(known, title, frame, full_screen));
                    }
                    Ok(None) => {}
                    Err(e) if e.is_timeout() => {
                        self.unresponsive.insert(app.pid, Instant::now() + COOL_DOWN);
                        break;
                    }
                    Err(_) => {}
                }
            }
        }

        self.add_full_screens_elsewhere(&apps, &mut windows);
        let on: HashSet<WindowId> = windows.iter().map(|w| w.id).collect();
        let unresponsive = &self.unresponsive;
        self.known.retain(|k| on.contains(&k.id) || unresponsive.contains_key(&k.pid) || k.element.exists());
        let away = self.known.iter().map(|k| k.id).filter(|id| !on.contains(id)).collect();
        let hidden = apps.iter().filter(|a| a.hidden).map(|a| a.bundle_id.clone()).collect();
        let running = apps.into_iter().map(|a| a.bundle_id).collect();
        Scan { windows, away, running, hidden }
    }

    fn move_window(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        let known = self.known.iter().find(|k| k.id == id).ok_or(Error::WindowClosed)?;
        // One wait for an app that hangs is enough, however many windows it has.
        if self.is_cooling_down(known.pid) {
            return Err(Error::MoveRefused);
        }
        known.put(&to).map_err(|e| {
            if e.is_timeout() {
                self.unresponsive.insert(known.pid, Instant::now() + COOL_DOWN_MOVE);
            }
            Error::MoveRefused
        })
    }

    fn set_full_screen(&mut self, id: WindowId, on: bool) -> Result<(), Error> {
        let known = self.known.iter().find(|k| k.id == id).ok_or(Error::WindowClosed)?;
        if self.is_cooling_down(known.pid) {
            return Err(Error::MoveRefused);
        }
        match known.set_full_screen(on) {
            Ok(true) => {
                if on {
                    self.went_full = Some((known.pid, Instant::now()));
                }
                Ok(())
            }
            Ok(false) => Err(Error::MoveRefused),
            Err(e) => {
                if e.is_timeout() {
                    self.unresponsive.insert(known.pid, Instant::now() + COOL_DOWN_MOVE);
                }
                Err(Error::MoveRefused)
            }
        }
    }

    fn frame_of(&mut self, id: WindowId) -> Option<Rect> {
        let known = self.known.iter().find(|k| k.id == id)?;
        if self.is_cooling_down(known.pid) {
            return None;
        }
        let frame = known.element.frame();
        if frame.is_err_and(AxError::is_timeout) {
            self.unresponsive.insert(known.pid, Instant::now() + COOL_DOWN_MOVE);
        }
        frame.ok()
    }

    fn front_window(&mut self) -> Option<WindowId> {
        let window = Element::app(apps::front()?).focused_window()?;
        self.known.iter().find(|k| k.element.same_as(&window)).map(|k| k.id)
    }

    fn is_in_front(&mut self) -> bool {
        apps::front() == Some(std::process::id() as i32)
    }

    fn come_forward(&mut self) {
        self.come_to_front(std::process::id() as i32, apps::come_forward, apps::shows);
    }

    fn bring_forward(&mut self, windows: &[WindowId]) {
        // First the window among those of its app. An app that comes to the front only takes along that one.
        let raise = |pid: i32, element: &Element| {
            element.raise();
            Element::app(pid).set_frontmost();
        };
        let known = windows.iter().filter_map(|id| self.known.iter().find(|k| k.id == *id));
        let known = known.filter(|k| !self.is_cooling_down(k.pid)).map(|k| (k.pid, k.element.clone()));
        let mut known: Vec<(i32, Element)> = known.collect();
        // The others end up behind the last one.
        let Some((pid, last)) = known.pop() else { return };
        known.iter().for_each(|(pid, element)| raise(*pid, element));
        let shows = || Element::app(pid).windows().is_ok_and(|all| all.iter().any(|w| w.same_as(&last)));
        self.come_to_front(pid, || raise(pid, &last), shows);
    }

    fn play_scene(&mut self, scene: &Scene) {
        scene::play(scene);
    }

    fn end_scene(&mut self) {
        scene::end();
    }

    fn open_app(&mut self, bundle_id: &str) -> Result<(), Error> {
        apps::open(bundle_id)
    }

    fn set_hidden(&mut self, bundle_id: &str, hidden: bool) -> bool {
        apps::set_hidden(bundle_id, hidden)
    }

    fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action> {
        shortcut::listen_for(shortcuts)
    }

    fn watch_drags(&mut self, on: bool) {
        run_on_main(move |_| drag::watch(on));
    }

    fn light_up(&mut self, glow: Option<&Glow>) {
        let glow = glow.copied();
        run_on_main(move |mtm| glow::show(mtm, glow));
    }

    fn show_streak(&mut self, streak: &Streak) {
        let streak = *streak;
        run_on_main(move |mtm| streak::show(mtm, &streak));
    }

    fn sound(&mut self) -> Sound {
        sound::read()
    }

    fn set_sound_output(&mut self, id: &str) -> Result<(), Error> {
        sound::play_on(id)
    }

    fn set_muted(&mut self, id: &str, muted: bool) -> Result<(), Error> {
        sound::set_muted(id, muted)
    }

    fn wallpaper(&mut self, display: &Rect) -> Option<Wallpaper> {
        wallpaper::read(display)
    }

    fn set_wallpaper(&mut self, display: &Rect, wallpaper: &Wallpaper) -> Result<(), Error> {
        wallpaper::set(display, wallpaper)
    }
}

fn mark_of(app: &RunningApp, window: &Element) -> Option<WindowMark> {
    Some(mark(app.started?, app.pid, window.number()?))
}

/// macOS uses the number of a window again after a login, and the one of a process sooner than that. Together
/// with the time the app started they are unique.
fn mark(app_started: i64, pid: i32, window: u32) -> WindowMark {
    format!("{app_started}-{pid}-{window}").into()
}

/// When an app started, in seconds since 1970.
fn started(app: &NSRunningApplication) -> Option<i64> {
    app.launchDate().map(|date| date.timeIntervalSince1970() as i64)
}

/// AppKit tells these things only to the main thread.
fn on_main() -> MainThreadMarker {
    MainThreadMarker::new().expect("called on the main thread")
}

/// Does something on the main thread, this many seconds later.
fn after(seconds: f64, work: impl FnOnce() + Send + 'static) {
    let time = DispatchTime::try_from(Duration::from_secs_f64(seconds)).unwrap_or(DispatchTime::NOW);
    let _ = DispatchQueue::main().after(time, work);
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
                    started: started(&a),
                    bundle_id: a.bundleIdentifier()?.to_string(),
                    name: a.localizedName()?.to_string(),
                    hidden: a.isHidden(),
                })
            })
            .collect()
    })
}
