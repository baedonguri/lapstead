//! Times the running app for `scripts/measure.sh`. Compiled only with the feature `measure`.
//! Writes numbers only: no window titles, no app names.

use crate::commands::{self, Reply};
use crate::worker::Worker;
use lapstead_core::{
    Abilities, Action, Answer, Desktop, Display, Error, Event, Glow, LayoutId, Look, OpenView, Rect, Request, Scan,
    Scene, Shortcuts, Sound, Streak, Wallpaper, WindowId,
};
use std::collections::BTreeSet;
use std::fs::OpenOptions;
use std::future::Future;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const CLICKS: usize = 100;
const RESTORES: usize = 20;
const LEAK_CHECK: usize = 500;
/// `measure.sh` opens files with this name and closes them again. No other window is moved.
const TEST_WINDOW: &str = "lapstead-measure";

static FIRST_STATE: AtomicBool = AtomicBool::new(false);
static PARTS: Mutex<Vec<(&str, Duration)>> = Mutex::new(vec![]);

fn var(name: &str) -> PathBuf {
    std::env::var_os(name).unwrap_or_else(|| panic!("{name} is not set, use scripts/measure.sh")).into()
}

pub fn layouts_file() -> PathBuf {
    var("MEASURE_DIR").join("layouts.json")
}

fn write(line: String) {
    let file = var("MEASURE_DIR").join("app.tsv");
    let mut f = OpenOptions::new().create(true).append(true).open(file).expect("app.tsv");
    writeln!(f, "{line}").expect("app.tsv");
}

/// Milliseconds since the script asked macOS to open the app.
pub fn mark(name: &str) {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64() * 1000.;
    let start: f64 = std::env::var("MEASURE_START").unwrap().parse().unwrap();
    write(format!("{name}_ms\t{:.1}", now - start));
}

/// The interface is loaded and has its first data.
pub fn first_state() {
    if !FIRST_STATE.swap(true, Ordering::Relaxed) {
        mark("launch_to_data");
    }
}

/// Passes everything on to the real desktop and notes how long it took.
pub struct Timed<D>(pub D);

fn timed<T>(name: &'static str, job: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let value = job();
    PARTS.lock().unwrap().push((name, start.elapsed()));
    value
}

impl<D: Desktop> Desktop for Timed<D> {
    fn abilities(&self) -> Abilities {
        self.0.abilities()
    }
    fn has_access(&self) -> bool {
        timed("access", || self.0.has_access())
    }
    fn displays(&mut self) -> Vec<Display> {
        timed("displays", || self.0.displays())
    }
    fn scan(&mut self) -> Scan {
        timed("scan", || self.0.scan())
    }
    fn move_displays(&mut self, moves: &[(Rect, (f64, f64))]) -> Result<(), Error> {
        timed("displays move", || self.0.move_displays(moves))
    }
    fn move_window(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        timed("move", || self.0.move_window(id, to))
    }
    fn frame_of(&mut self, id: WindowId) -> Option<Rect> {
        timed("frame", || self.0.frame_of(id))
    }
    fn front_window(&mut self) -> Option<WindowId> {
        timed("front", || self.0.front_window())
    }
    fn is_in_front(&mut self) -> bool {
        timed("in front", || self.0.is_in_front())
    }
    fn come_forward(&mut self) {
        timed("come forward", || self.0.come_forward());
    }
    fn set_full_screen(&mut self, id: WindowId, on: bool) -> Result<(), Error> {
        timed("full screen", || self.0.set_full_screen(id, on))
    }
    fn bring_forward(&mut self, windows: &[WindowId]) {
        timed("bring forward", || self.0.bring_forward(windows));
    }
    fn play_scene(&mut self, scene: &Scene) {
        timed("scene", || self.0.play_scene(scene));
    }
    fn end_scene(&mut self) {
        timed("scene end", || self.0.end_scene());
    }
    fn open_app(&mut self, bundle_id: &str) -> Result<(), Error> {
        timed("open", || self.0.open_app(bundle_id))
    }
    fn set_hidden(&mut self, bundle_id: &str, hidden: bool) -> bool {
        timed("hide", || self.0.set_hidden(bundle_id, hidden))
    }
    fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action> {
        timed("listen", || self.0.listen_for(shortcuts))
    }
    fn watch_drags(&mut self, on: bool) {
        self.0.watch_drags(on);
    }
    fn light_up(&mut self, glow: Option<&Glow>) {
        timed("light", || self.0.light_up(glow));
    }
    fn show_streak(&mut self, streak: &Streak) {
        timed("streak", || self.0.show_streak(streak));
    }
    fn sound(&mut self) -> Sound {
        timed("sound", || self.0.sound())
    }
    fn set_sound_output(&mut self, id: &str) -> Result<(), Error> {
        timed("sound output", || self.0.set_sound_output(id))
    }
    fn set_muted(&mut self, id: &str, muted: bool) -> Result<(), Error> {
        self.0.set_muted(id, muted)
    }
    fn wallpaper(&mut self, display: &Rect) -> Option<Wallpaper> {
        timed("wallpaper", || self.0.wallpaper(display))
    }
    fn set_wallpaper(&mut self, display: &Rect, wallpaper: &Wallpaper) -> Result<(), Error> {
        timed("wallpaper change", || self.0.set_wallpaper(display, wallpaper))
    }
}

fn report(name: &str, mut times: Vec<Duration>) {
    if times.is_empty() {
        return;
    }
    times.sort();
    let at = |share: f64| times[((times.len() - 1) as f64 * share).round() as usize].as_secs_f64() * 1000.;
    write(format!("{name}_p50_ms\t{:.2}", at(0.5)));
    write(format!("{name}_p95_ms\t{:.2}", at(0.95)));
}

/// Reports a request as the screen sees it, and the parts it is made of.
async fn sample<F: Future<Output = ()>>(name: &str, times: usize, mut request: impl FnMut() -> F) {
    PARTS.lock().unwrap().clear();
    let mut all = vec![];
    for _ in 0..times {
        let start = Instant::now();
        request().await;
        all.push(start.elapsed());
    }
    report(name, all);
    let parts = std::mem::take(&mut *PARTS.lock().unwrap());
    for part in ["access", "displays", "scan", "move"] {
        report(&format!("{name}.{part}"), parts.iter().filter(|p| p.0 == part).map(|p| p.1).collect());
    }
}

fn pause(seconds: u64) {
    std::thread::sleep(Duration::from_secs(seconds));
}

/// The script reads memory and CPU time between the marks `phase ...`.
pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        while !FIRST_STATE.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(10));
        }
        if std::env::var_os("MEASURE_LAUNCH_ONLY").is_some() {
            return;
        }
        let worker = || app.state::<Worker>();
        pause(5);
        worker().set_watching(true);
        write("phase\twatching".into());
        pause(28);
        worker().set_watching(false);
        write("phase\tbackground".into());
        pause(22);
        write("phase\ttiming".into());
        tauri::async_runtime::block_on(time(&app));
        write("phase\tleak".into());
        pause(4);
        tauri::async_runtime::block_on(async {
            for _ in 0..LEAK_CHECK {
                let _ = commands::ask(app.clone(), worker(), Request::GetState).await;
            }
        });
        write("phase\tdone".into());
    });
}

async fn time(app: &AppHandle) {
    let worker = || app.state::<Worker>();
    let look = Look { name: "Measure".into(), icon: None, open_apps: false };
    let layout = commands::ask(app.clone(), worker(), Request::CreateLayout { look }).await;
    let Ok(Answer::Layout(id)) = layout.map(|r| r.value) else { return write("error\tno layout".into()) };
    let Ok(reply) = commands::ask(app.clone(), worker(), Request::SetMonitors { layout: id.clone(), from: None }).await
    else {
        return write("error\tno displays".into());
    };
    let open = &reply.state.layouts[0].open;
    write(format!("windows\t{}", open.len()));
    write(format!("state_kb\t{:.1}", serde_json::to_vec(&reply.state).unwrap().len() as f64 / 1024.));
    let test: Vec<_> = open.iter().filter(|w| w.title.starts_with(TEST_WINDOW)).cloned().collect();

    sample("refresh", CLICKS, || async {
        let _ = commands::ask(app.clone(), worker(), Request::GetState).await;
    })
    .await;
    restore(app, &id, &test).await;
    // Last: it mostly waits for the disk, and a Mac that has been idle answers the next requests slower.
    let mut n = 0;
    sample("rename", CLICKS, || {
        n += 1;
        let rename = Request::RenameLayout { layout: id.clone(), name: format!("Measure {n}") };
        async {
            let _ = commands::ask(app.clone(), worker(), rename).await;
        }
    })
    .await;
}

async fn restore(app: &AppHandle, id: &LayoutId, test: &[OpenView]) {
    let worker = || app.state::<Worker>();
    write(format!("restore_windows\t{}", test.len()));
    if test.is_empty() {
        return write("error\tthe TextEdit windows were not found".into());
    }
    let pin = Request::Pin { layout: id.clone(), windows: test.iter().map(|w| w.id).collect() };
    if commands::ask(app.clone(), worker(), pin).await.is_err() {
        return;
    }
    let mut all = vec![];
    let mut parts = vec![];
    for _ in 0..RESTORES {
        for w in test {
            let away = Rect { x: w.rect.x + 60., y: w.rect.y + 40., ..w.rect };
            let id = w.id;
            let _ = worker().call(Event::Requested, move |app| app.move_open(id, away, false)).await;
        }
        PARTS.lock().unwrap().clear();
        let start = Instant::now();
        let restored = commands::ask(app.clone(), worker(), Request::Restore { layout: id.clone() }).await;
        all.push(start.elapsed());
        parts.extend(std::mem::take(&mut *PARTS.lock().unwrap()));
        if !matches!(&restored, Ok(Reply { value: Answer::Restored(r), .. }) if r.moved as usize == test.len()) {
            write("error\ta window was not restored".into());
        }
    }
    report("restore", all);
    for part in ["displays", "scan", "move"] {
        report(&format!("restore.{part}"), parts.iter().filter(|p| p.0 == part).map(|p| p.1).collect());
    }
}
