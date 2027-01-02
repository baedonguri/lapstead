//! A desktop and a store that exist only in memory, and the scenes most tests start from.

// Every file of tests is a program of its own and uses only some of these.
#![allow(dead_code)]

use lapstead_core::*;
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

#[derive(Default)]
pub struct World {
    pub displays: Vec<Display>,
    pub windows: Vec<Window>,
    pub away: Vec<u32>,
    pub running: Vec<String>,
    pub hidden: Vec<String>,
    /// An app that the system doesn't hide.
    pub unhidable: Option<String>,
    pub min_width: f64,
    pub stuck: Vec<u32>,
    /// Unplug the last display after this many moves.
    pub unplug_after: Option<usize>,
    pub moves: usize,
    /// Windows that stay behind when their display moves.
    pub lazy: Vec<u32>,
    /// macOS silently keeps the arrangement as it is.
    pub fixed_displays: bool,
    pub saved: Vec<Layout>,
    pub unreadable: bool,
    pub disk_full: bool,
    pub opened: Vec<String>,
    pub settings: Option<Settings>,
    pub bad_settings: bool,
    /// Settings that could not be read were put aside.
    pub kept_settings: bool,
    pub marks: HashMap<PinId, WindowMark>,
    pub muted_outputs: BTreeSet<String>,
    /// How often the marks were written.
    pub marks_saved: usize,
    /// The shortcuts the system reports to this app.
    pub shortcuts: Shortcuts,
    /// The keys of shortcuts that another app has.
    pub taken_keys: Vec<String>,
    pub sound: Sound,
    /// The system keeps the output as it is.
    pub fixed_sound: bool,
    /// The picture on each display, by its model.
    pub wallpapers: HashMap<u32, Wallpaper>,
    pub wallpaper_reads: u32,
    /// The windows from the back to the front, as far as they were brought forward.
    pub stack: Vec<WindowId>,
    /// The person works in this app.
    pub is_in_front: bool,
    /// Windows that can be moved and don't go to full screen.
    pub no_full_screen: Vec<u32>,
    pub scenes: Vec<Scene>,
    /// The last scene still covers the desktop.
    pub is_covered: bool,
    /// How many windows were moved while it did.
    pub moves_covered: usize,
    /// The system reports windows that the mouse moves.
    pub drags_watched: bool,
    pub glow: Option<Glow>,
    /// How often the light was drawn or put out.
    pub glows_drawn: usize,
    pub streaks: Vec<Streak>,
}

#[derive(Clone)]
pub struct Fake(pub Rc<RefCell<World>>);

impl Desktop for Fake {
    fn abilities(&self) -> Abilities {
        Abilities { scene: true, drags: true, peek: true, desks: true, full_screen: true }
    }
    fn has_access(&self) -> bool {
        true
    }
    fn displays(&mut self) -> Vec<Display> {
        self.0.borrow().displays.clone()
    }
    fn move_displays(&mut self, moves: &[(Rect, (f64, f64))]) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.fixed_displays {
            return Ok(());
        }
        let w = &mut *w;
        // Like macOS: windows keep their place on their display, most of them.
        for window in w.windows.iter_mut().filter(|window| !w.lazy.contains(&window.id.0)) {
            if let Some((from, (x, y))) = moves.iter().find(|(from, _)| from.contains(window.frame.center())) {
                (window.frame.x, window.frame.y) = (window.frame.x + x - from.x, window.frame.y + y - from.y);
            }
        }
        for d in &mut w.displays {
            if let Some((from, (x, y))) = moves.iter().find(|(from, _)| *from == d.frame) {
                (d.visible.x, d.visible.y) = (d.visible.x + x - from.x, d.visible.y + y - from.y);
                (d.frame.x, d.frame.y) = (*x, *y);
            }
        }
        Ok(())
    }
    fn scan(&mut self) -> Scan {
        let w = self.0.borrow();
        let (hidden, windows): (Vec<Window>, Vec<Window>) =
            w.windows.iter().cloned().partition(|window| w.hidden.contains(&window.bundle_id));
        let away = ids(&w.away).into_iter().chain(hidden.iter().map(|window| window.id)).collect();
        Scan { windows, away, running: w.running.clone(), hidden: w.hidden.clone() }
    }
    fn move_window(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error> {
        let mut w = self.0.borrow_mut();
        // Like macOS: nothing moves a window in full screen.
        if w.stuck.contains(&id.0) || w.windows.iter().any(|x| x.id == id && x.full_screen) {
            return Err(Error::MoveRefused);
        }
        w.moves += 1;
        w.moves_covered += usize::from(w.is_covered);
        if w.unplug_after == Some(w.moves) {
            w.displays.pop();
        }
        let min = w.min_width;
        let win = w.windows.iter_mut().find(|x| x.id == id).ok_or(Error::WindowClosed)?;
        win.frame = Rect { w: to.w.max(min), ..to };
        Ok(win.frame)
    }
    fn set_full_screen(&mut self, id: WindowId, on: bool) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.stuck.contains(&id.0) {
            return Err(Error::MoveRefused);
        }
        if on && w.no_full_screen.contains(&id.0) {
            return Err(Error::MoveRefused);
        }
        let w = &mut *w;
        let window = w.windows.iter_mut().find(|x| x.id == id).ok_or(Error::WindowClosed)?;
        if window.full_screen != on {
            let display =
                w.displays.iter().find(|d| d.frame.contains(window.frame.center())).ok_or(Error::NoDisplay)?;
            // Like macOS: it gets back the size it had.
            let small = Rect::new(display.frame.x + 200., display.frame.y + 200., 600., 400.);
            (window.frame, window.full_screen) = (if on { display.frame } else { small }, on);
        }
        if on {
            w.stack.retain(|other| *other != id);
            w.stack.push(id);
            w.is_in_front = false;
        }
        Ok(())
    }
    fn frame_of(&mut self, id: WindowId) -> Option<Rect> {
        self.0.borrow().windows.iter().find(|w| w.id == id).map(|w| w.frame)
    }
    fn front_window(&mut self) -> Option<WindowId> {
        self.0.borrow().stack.last().copied()
    }
    fn is_in_front(&mut self) -> bool {
        self.0.borrow().is_in_front
    }
    fn come_forward(&mut self) {
        self.0.borrow_mut().is_in_front = true;
    }
    fn bring_forward(&mut self, windows: &[WindowId]) {
        let mut w = self.0.borrow_mut();
        w.stack.retain(|id| !windows.contains(id));
        w.stack.extend(windows);
    }
    fn play_scene(&mut self, scene: &Scene) {
        let mut w = self.0.borrow_mut();
        w.scenes.push(scene.clone());
        w.is_covered = true;
    }
    fn end_scene(&mut self) {
        self.0.borrow_mut().is_covered = false;
    }
    fn open_app(&mut self, bundle_id: &str) -> Result<(), Error> {
        self.0.borrow_mut().opened.push(bundle_id.into());
        Ok(())
    }
    fn set_hidden(&mut self, bundle_id: &str, hidden: bool) -> bool {
        let mut w = self.0.borrow_mut();
        w.hidden.retain(|app| app != bundle_id);
        let does = w.unhidable.as_deref() != Some(bundle_id);
        w.hidden.extend((hidden && does).then(|| bundle_id.to_string()));
        does
    }
    fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action> {
        let mut w = self.0.borrow_mut();
        let (refused, free): (Shortcuts, Shortcuts) =
            shortcuts.clone().into_iter().partition(|(_, shortcut)| w.taken_keys.contains(&shortcut.key));
        w.shortcuts = free;
        refused.into_keys().collect()
    }
    fn watch_drags(&mut self, on: bool) {
        self.0.borrow_mut().drags_watched = on;
    }
    fn light_up(&mut self, glow: Option<&Glow>) {
        let mut w = self.0.borrow_mut();
        w.glow = glow.copied();
        w.glows_drawn += 1;
    }
    fn show_streak(&mut self, streak: &Streak) {
        self.0.borrow_mut().streaks.push(*streak);
    }
    fn sound(&mut self) -> Sound {
        self.0.borrow().sound.clone()
    }
    fn set_sound_output(&mut self, id: &str) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.fixed_sound || !w.sound.outputs.iter().any(|o| o.id == id) {
            return Err(Error::SoundRefused);
        }
        w.sound.current = Some(id.into());
        Ok(())
    }
    fn set_muted(&mut self, id: &str, muted: bool) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        *w.sound.muted.get_mut(id).ok_or(Error::MuteRefused)? = muted;
        Ok(())
    }
    fn wallpaper(&mut self, display: &Rect) -> Option<Wallpaper> {
        let mut w = self.0.borrow_mut();
        w.wallpaper_reads += 1;
        let on = w.displays.iter().find(|d| d.frame == *display)?;
        w.wallpapers.get(&on.model).cloned()
    }
    fn set_wallpaper(&mut self, display: &Rect, wallpaper: &Wallpaper) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        let on = w.displays.iter().find(|d| d.frame == *display).map(|d| d.model).ok_or(Error::NoDisplay)?;
        if wallpaper.file.contains("gone") {
            return Err(Error::WallpaperRefused);
        }
        w.wallpapers.insert(on, wallpaper.clone());
        Ok(())
    }
}
impl LayoutStore for Fake {
    fn load(&mut self) -> Result<Vec<Layout>, Error> {
        let w = self.0.borrow();
        if w.unreadable {
            Err(Error::Unreadable("broken".into()))
        } else {
            Ok(w.saved.clone())
        }
    }
    fn save(&mut self, layouts: &[Layout]) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.disk_full {
            return Err(Error::SaveFailed("disk full".into()));
        }
        w.saved = layouts.to_vec();
        Ok(())
    }
    fn load_marks(&mut self) -> Result<HashMap<PinId, WindowMark>, Error> {
        Ok(self.0.borrow().marks.clone())
    }
    fn save_marks(&mut self, marks: &HashMap<PinId, WindowMark>) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.disk_full {
            return Err(Error::SaveFailed("disk full".into()));
        }
        w.marks = marks.clone();
        w.marks_saved += 1;
        Ok(())
    }
    fn load_muted_outputs(&mut self) -> Result<BTreeSet<String>, Error> {
        Ok(self.0.borrow().muted_outputs.clone())
    }
    fn save_muted_outputs(&mut self, outputs: &BTreeSet<String>) -> Result<(), Error> {
        self.0.borrow_mut().muted_outputs = outputs.clone();
        Ok(())
    }
}

impl SettingsStore for Fake {
    fn load_settings(&mut self) -> Result<Option<Settings>, Error> {
        if self.0.borrow().bad_settings {
            return Err(Error::BadVersion(3));
        }
        Ok(self.0.borrow().settings.clone())
    }
    fn save_settings(&mut self, settings: &Settings) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.disk_full {
            return Err(Error::SaveFailed("disk full".into()));
        }
        w.settings = Some(settings.clone());
        w.bad_settings = false;
        Ok(())
    }
    fn keep_unread_settings(&mut self) -> Result<(), Error> {
        let mut w = self.0.borrow_mut();
        if w.disk_full {
            return Err(Error::SaveFailed("disk full".into()));
        }
        w.kept_settings = true;
        Ok(())
    }
}

pub fn display(model: u32, x: f64, y: f64, w: f64, h: f64) -> Display {
    Display {
        vendor: 1,
        model,
        serial: 0,
        builtin: model == 0,
        name: format!("M{model}"),
        frame: Rect::new(x, y, w, h),
        visible: Rect::new(x, y + 25., w, h - 25.),
    }
}
pub fn window(id: u32, app: &str, title: &str, x: f64, y: f64) -> Window {
    Window {
        id: WindowId(id),
        mark: Some(format!("{app} {id}").into()),
        bundle_id: app.into(),
        app: app.into(),
        title: title.into(),
        frame: Rect::new(x, y, 600., 400.),
        full_screen: false,
    }
}

pub type Desk = (Rc<RefCell<World>>, App<Fake, Fake>);
pub fn start(world: World) -> Desk {
    let w = Rc::new(RefCell::new(world));
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    app.refresh();
    (w, app)
}
pub fn two_monitors() -> World {
    World {
        displays: vec![display(0, 0., 0., 1512., 982.), display(1, -1158., -2160., 3840., 2160.)],
        windows: vec![
            window(1, "chrome", "Mail", 100., 100.),
            window(2, "chrome", "Docs", -1000., -2000.),
            window(3, "slack", "general", 50., -1500.),
        ],
        running: vec!["chrome".into(), "slack".into()],
        ..World::default()
    }
}
pub fn ids(windows: &[u32]) -> Vec<WindowId> {
    windows.iter().copied().map(WindowId).collect()
}
pub fn look(name: &str) -> Look {
    Look { name: name.into(), ..Look::default() }
}
/// The names of the saved layouts, in their order.
pub fn names(app: &mut App<Fake, Fake>) -> Vec<String> {
    app.state().layouts.into_iter().filter(|l| l.saved).map(|l| l.name).collect()
}
/// A layout with the monitors connected now and the given windows pinned.
pub fn make(app: &mut App<Fake, Fake>, name: &str, windows: &[u32]) -> Result<LayoutId, Error> {
    let id = app.create_layout(look(name))?;
    app.set_monitors(&id, None)?;
    if !windows.is_empty() {
        app.pin(&id, &ids(windows))?;
    }
    Ok(id)
}
pub fn office() -> (Rc<RefCell<World>>, App<Fake, Fake>, LayoutId) {
    let (w, mut app) = start(two_monitors());
    let id = make(&mut app, "Office", &[]).unwrap();
    app.pin(&id, &ids(&[1, 2, 3])).unwrap();
    (w, app, id)
}
pub fn frames(w: &Rc<RefCell<World>>) -> Vec<Rect> {
    w.borrow().windows.iter().map(|w| w.frame).collect()
}
pub fn scatter(w: &Rc<RefCell<World>>) {
    for (i, x) in w.borrow_mut().windows.iter_mut().enumerate() {
        x.frame = Rect::new(200. + 10. * i as f64, 200., 500., 300.);
    }
}

/// Office is saved and settled, then its second display is unplugged and the windows get mixed up.
pub fn away_from_office() -> (Rc<RefCell<World>>, App<Fake, Fake>, LayoutId) {
    let (w, mut app, id) = office();
    app.displays_settled(AutoRestore::On);
    w.borrow_mut().displays.pop();
    app.displays_settled(AutoRestore::On);
    scatter(&w);
    (w, app, id)
}
pub fn plug_in(w: &Rc<RefCell<World>>) {
    w.borrow_mut().displays = two_monitors().displays;
}
/// Closes an app; `open` gives it one new window again.
pub fn close(w: &Rc<RefCell<World>>, bundle: &str) {
    w.borrow_mut().windows.retain(|x| x.bundle_id != bundle);
    w.borrow_mut().running.retain(|b| b != bundle);
}
pub fn open(w: &Rc<RefCell<World>>, windows: Vec<Window>) {
    let mut w = w.borrow_mut();
    w.running.push(windows[0].bundle_id.clone());
    w.windows.extend(windows);
}
/// Starts the app again. The windows stay open, but get other ids.
pub fn restart(w: &Rc<RefCell<World>>) -> App<Fake, Fake> {
    for x in w.borrow_mut().windows.iter_mut() {
        x.id.0 += 100;
    }
    let mut app = App::new(Fake(w.clone()), Fake(w.clone()));
    app.refresh();
    app
}
pub fn frame(w: &Rc<RefCell<World>>, id: u32) -> Rect {
    w.borrow().windows.iter().find(|x| x.id.0 == id).unwrap().frame
}
pub fn origin(w: &Rc<RefCell<World>>, display: usize) -> (f64, f64) {
    let f = w.borrow().displays[display].frame;
    (f.x, f.y)
}
pub fn origins(places: &[(&str, f64, f64)]) -> Origins {
    places.iter().map(|(key, x, y)| (key.to_string(), (*x, *y))).collect()
}
