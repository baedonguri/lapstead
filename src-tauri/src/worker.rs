//! The thread that owns the data, and when it looks at the desktop by itself.

use crate::arrivals::{Arrivals, Press};
use crate::tray::Entry;
use lapstead_core::{App, AppState, Arrival, AutoRestore, Patience, Wait};
use lapstead_mac::Mac;
use lapstead_store::JsonStore;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

#[cfg(not(feature = "measure"))]
pub type DeskApp = App<Mac, JsonStore>;
#[cfg(feature = "measure")]
pub type DeskApp = App<crate::measure::Timed<Mac>, JsonStore>;
type Job = Box<dyn FnOnce(&mut DeskApp) + Send>;

const EVERY: Duration = Duration::from_secs(2);
/// Displays come up one after another, and macOS moves windows itself while they do.
const SETTLE: Duration = Duration::from_secs(3);
/// How often to look whether new displays got their windows arranged. Only for a while after connecting them.
const LOOK: Duration = Duration::from_secs(10);
/// When to look for the windows of an app that just started, in seconds after the look before.
const STARTING: [u64; 6] = [1, 1, 2, 3, 5, 8];

/// When to look again after displays moved, in milliseconds after the look before. Apps react to that
/// a little later, and their windows are put back each time. The last look lets go of them.
const HOLDING: [u64; 4] = [300, 700, 1000, 500];

enum Message {
    Job(Job),
    Watch(bool),
    DisplaysChanged,
    AppStarted(String),
    Arrivals(Box<Arrivals>),
    Press(Press),
}

/// Runs the app on its own thread, one job at a time, so a hung app never freezes the screen.
pub struct Worker {
    sender: Sender<Message>,
}

impl Worker {
    pub fn start(
        at_login: bool,
        make: impl FnOnce() -> DeskApp + Send + 'static,
        publish: impl Fn(AppState) + Send + 'static,
        list: impl Fn(Vec<Entry>) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (sender, receiver) = channel();
        std::thread::Builder::new()
            .name("desk".into())
            .spawn(move || Loop::new(make(), at_login).run(receiver, publish, list))?;
        Ok(Self { sender })
    }

    /// While watching, windows moved by hand show up without pressing anything.
    pub fn set_watching(&self, on: bool) {
        let _ = self.sender.send(Message::Watch(on));
    }

    pub fn displays_changed(&self) {
        let _ = self.sender.send(Message::DisplaysChanged);
    }

    pub fn app_started(&self, bundle_id: String) {
        let _ = self.sender.send(Message::AppStarted(bundle_id));
    }

    pub fn set_arrivals(&self, arrivals: Arrivals) {
        let _ = self.sender.send(Message::Arrivals(Box::new(arrivals)));
    }

    pub fn press(&self, press: Press) {
        let _ = self.sender.send(Message::Press(press));
    }

    pub async fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut DeskApp) -> T + Send + 'static,
    ) -> Result<T, String> {
        let (reply, answer) = tauri::async_runtime::channel(1);
        let mut answer = answer;
        let job = Box::new(move |app: &mut DeskApp| {
            let _ = reply.try_send(job(app));
        });
        self.sender.send(Message::Job(job)).map_err(|_| STOPPED)?;
        answer.recv().await.ok_or_else(|| STOPPED.into())
    }
}

const STOPPED: &str = "Lapstead stopped working. Restart it.";

struct Loop {
    app: DeskApp,
    arrivals: Arrivals,
    watching: bool,
    /// Started at login: the choices and sentences come from the screen first, then the displays count.
    waiting: bool,
    settle_at: Option<Instant>,
    /// Set while the displays have no layout and the person may be arranging windows.
    unknown: Option<(Instant, Patience)>,
    /// The next look for windows of starting apps, and which one of `STARTING` it is.
    starting: Option<(Instant, usize)>,
    /// The next look after displays moved, and which one of `HOLDING` it is.
    holding: Option<(Instant, usize)>,
}

impl Loop {
    fn new(mut app: DeskApp, at_login: bool) -> Self {
        if at_login {
            app.start_as_arrival();
        }
        // Without a login it also settles once at the start, which tells later changes apart from what was there.
        let settle_at = (!at_login).then(Instant::now);
        Self {
            app,
            arrivals: Arrivals::default(),
            watching: !at_login,
            waiting: at_login,
            settle_at,
            unknown: None,
            starting: None,
            holding: None,
        }
    }

    fn run(mut self, receiver: Receiver<Message>, publish: impl Fn(AppState), list: impl Fn(Vec<Entry>)) {
        let mut seen = 0;
        let mut listed = vec![];
        loop {
            let look = self.unknown.as_ref().map(|(at, _)| *at);
            let start = self.starting.map(|(at, _)| at);
            let hold = self.holding.map(|(at, _)| at);
            let next = [self.settle_at, look, start, hold].into_iter().flatten().min();
            let next = next.map(|at| at.saturating_duration_since(Instant::now()));
            let wait = if self.watching { Some(next.map_or(EVERY, |n| n.min(EVERY))) } else { next };
            let message = match wait {
                Some(time) => receiver.recv_timeout(time),
                None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            let refresh = match message {
                Ok(message) => self.handle(message),
                Err(RecvTimeoutError::Timeout) => {
                    self.on_time();
                    true
                }
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if self.holding.is_none() && self.app.is_holding() {
                self.holding = Some((Instant::now() + Duration::from_millis(HOLDING[0]), 0));
            }
            if refresh {
                self.app.refresh();
                let state = self.app.state();
                if state.revision != seen {
                    seen = state.revision;
                    publish(state);
                }
            }
            let layouts = self.app.layout_names();
            if layouts != listed {
                listed = layouts.clone();
                list(layouts);
            }
        }
    }

    /// Answers whether to look at the desktop again and tell the screen.
    fn handle(&mut self, message: Message) -> bool {
        match message {
            // The reply carries the new state.
            Message::Job(job) => {
                job(&mut self.app);
                self.holding = None; // It may have moved displays again.
            }
            Message::Watch(on) => {
                self.watching = on;
                return on;
            }
            Message::DisplaysChanged if self.waiting => {}
            Message::DisplaysChanged => self.settle_at = Some(Instant::now() + SETTLE),
            Message::AppStarted(id) => {
                if self.app.app_started(&id, self.arrivals.place) {
                    self.starting = Some((Instant::now() + Duration::from_secs(STARTING[0]), 0));
                }
            }
            Message::Arrivals(new) => {
                self.arrivals = *new;
                if std::mem::take(&mut self.waiting) {
                    self.settle_at = Some(Instant::now() + SETTLE);
                }
            }
            Message::Press(press) => {
                self.press(press);
                return true;
            }
        }
        false
    }

    fn press(&mut self, press: Press) {
        match press {
            Press::Restore(layout) => {
                let arrival = self.app.restore_arrived(&layout);
                self.tell(arrival);
            }
            Press::Undo(change) => {
                let _ = self.app.undo_change(change);
            }
            Press::Open(layout) => {
                let _ = self.app.open_apps(&layout);
            }
            Press::Save => {
                if let Ok(Some((name, windows))) = self.app.save_desktop() {
                    lapstead_mac::show_notice(&self.arrivals.saved(&name, windows, self.app.last_change()));
                }
            }
        }
    }

    fn on_time(&mut self) {
        let now = Instant::now();
        if self.settle_at.is_some_and(|at| at <= now) {
            self.settle_at = None;
            let arrival = self.app.displays_settled(self.arrivals.auto());
            // Restoring moves displays too, which must not clear its own notification.
            if arrival != Arrival::Same {
                lapstead_mac::clear_notice();
                self.unknown = (arrival == Arrival::Unknown).then(|| (now + LOOK, Patience::default()));
            }
            self.tell(arrival);
        }
        if self.unknown.as_ref().is_some_and(|(at, _)| *at <= now) {
            self.look_at_unknown(now);
        }
        if let Some((_, step)) = self.holding.filter(|(at, _)| *at <= now) {
            self.holding = HOLDING.get(step + 1).map(|ms| (now + Duration::from_millis(*ms), step + 1));
            if self.holding.is_none() {
                self.app.let_go();
            }
        }
        if let Some((_, step)) = self.starting.filter(|(at, _)| *at <= now) {
            self.app.place_starting();
            self.starting = STARTING.get(step + 1).map(|s| (now + Duration::from_secs(*s), step + 1));
            if self.starting.is_none() {
                self.app.all_started();
            }
        }
    }

    fn look_at_unknown(&mut self, now: Instant) {
        let Some((_, mut patience)) = self.unknown.take() else { return };
        let moved = self.app.windows_moved();
        if !self.app.is_unknown() || self.arrivals.auto() == AutoRestore::Off {
            return; // Saved in the window, or not wanted any more.
        }
        // Someone who has the window open can save there.
        let wait = if self.watching { Wait::Longer } else { patience.look(moved) };
        match wait {
            Wait::Longer => self.unknown = Some((now + LOOK, patience)),
            Wait::GiveUp => {}
            Wait::Ask => {
                self.app.asked_to_save();
                lapstead_mac::show_notice(&self.arrivals.offer());
            }
        }
    }

    fn tell(&self, arrival: Arrival) {
        if let Some(notice) = self.arrivals.notice(arrival) {
            lapstead_mac::show_notice(&notice);
        }
    }
}
