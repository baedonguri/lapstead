//! The thread that owns the data. It passes on what happens and waits; `Automation` in the core decides.

use crate::arrivals::Arrivals;
use crate::system::{Host, HostDesktop};
use crate::tray::Entry;
use lapstead_core::{Action, App, AppState, Automation, Effect, Error, Event, Hold, Platform, Power, Press};
use lapstead_store::JsonStore;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

#[cfg(not(feature = "measure"))]
pub type DeskApp = App<HostDesktop, JsonStore>;
#[cfg(feature = "measure")]
pub type DeskApp = App<crate::measure::Timed<HostDesktop>, JsonStore>;
type Job = Box<dyn FnOnce(&mut DeskApp) + Send>;

enum Message {
    /// Something to do, and what to tell `Automation` about it then.
    Job(Job, Event),
    Event(Event),
    Arrivals(Box<Arrivals>),
}

/// Runs the app on its own thread, one job at a time, so a hung app never freezes the screen.
pub struct Worker {
    sender: Sender<Message>,
}

impl Worker {
    /// `act` does what has to do with more than the worker and the system, see [`Effect`].
    pub fn start(
        at_login: bool,
        make: impl Fn() -> DeskApp + Send + 'static,
        publish: impl Fn(AppState) + Send + 'static,
        list: impl Fn(Vec<Entry>) + Send + 'static,
        act: impl Fn(Effect) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (sender, receiver) = channel();
        std::thread::Builder::new()
            .name("desk".into())
            .spawn(move || run(make, at_login, receiver, publish, list, act))?;
        Ok(Self { sender })
    }

    fn tell(&self, event: Event) {
        let _ = self.sender.send(Message::Event(event));
    }

    /// While watching, windows moved by hand show up without pressing anything.
    pub fn set_watching(&self, on: bool) {
        self.tell(Event::Watching(on));
    }

    pub fn displays_changed(&self) {
        self.tell(Event::DisplaysChanged);
    }

    pub fn power(&self, power: Power) {
        self.tell(Event::Power(power));
    }

    pub fn sound_changed(&self) {
        self.tell(Event::SoundChanged);
    }

    pub fn app_started(&self, bundle_id: String) {
        self.tell(Event::AppStarted(bundle_id));
    }

    pub fn windows_shown(&self) {
        self.tell(Event::WindowsShown);
    }

    pub fn press(&self, press: Press) {
        self.tell(Event::Pressed(press));
    }

    pub fn shortcut_pressed(&self, action: Action) {
        self.tell(Event::ShortcutPressed(action));
    }

    pub fn shortcut_released(&self, action: Action) {
        self.tell(Event::ShortcutReleased(action));
    }

    pub fn shortcut_cancelled(&self, action: Action) {
        self.tell(Event::ShortcutCancelled(action));
    }

    pub fn dragged(&self, hold: Hold) {
        self.tell(Event::Dragged(hold));
    }

    pub fn dropped(&self, hold: Hold) {
        self.tell(Event::Dropped(hold));
    }

    pub fn drag_lost(&self) {
        self.tell(Event::DragLost);
    }

    /// Asks for the newest version on a thread of its own, since the network can take long.
    pub fn look_for_version(&self) {
        let sender = self.sender.clone();
        std::thread::spawn(move || {
            if let Ok(version) = Host.newest_version() {
                let _ = sender.send(Message::Event(Event::VersionFound(version)));
            }
        });
    }

    pub fn set_arrivals(&self, arrivals: Arrivals) {
        let _ = self.sender.send(Message::Arrivals(Box::new(arrivals)));
    }

    /// Carries out a job, and tells `Automation` this about it: [`Event::Requested`] when the person asked for it,
    /// [`Event::Fetched`] when the screen did by itself.
    pub async fn call<T: Send + 'static>(
        &self,
        event: Event,
        job: impl FnOnce(&mut DeskApp) -> T + Send + 'static,
    ) -> Result<T, Error> {
        let (reply, answer) = tauri::async_runtime::channel(1);
        let mut answer = answer;
        let job = Box::new(move |app: &mut DeskApp| {
            let _ = reply.try_send(job(app));
        });
        self.sender.send(Message::Job(job, event)).map_err(|_| Error::Stopped)?;
        answer.recv().await.ok_or(Error::Stopped)
    }
}

/// How often the app may start over in this time. An error that comes back at once would do so forever.
const MOST: usize = 3;
const WITHIN: Duration = Duration::from_secs(60);

/// Does the work, and starts it over when an error in the program ends it: without this thread nothing would be
/// restored any more, and nobody would notice. Answers once the work is done, or `false` when it fails again and again.
fn keep_working(mut work: impl FnMut()) -> bool {
    let mut failures: Vec<Instant> = vec![];
    // What the work owned is gone afterwards, and what is saved was written as a whole or not at all.
    while catch_unwind(AssertUnwindSafe(&mut work)).is_err() {
        failures.retain(|at| at.elapsed() < WITHIN);
        failures.push(Instant::now());
        if failures.len() > MOST {
            return false;
        }
    }
    true
}

/// What outlasts an error in the program.
#[derive(Default)]
struct Kept {
    /// The sentences for notifications, in the language of the screen. None before it is ready.
    arrivals: Option<Arrivals>,
    is_watching: Option<bool>,
    /// Of the last state. None before there was one.
    revision: Option<u32>,
}

fn run(
    make: impl Fn() -> DeskApp,
    at_login: bool,
    receiver: Receiver<Message>,
    publish: impl Fn(AppState),
    list: impl Fn(Vec<Entry>),
    act: impl Fn(Effect),
) {
    let mut kept = Kept::default();
    let is_done = keep_working(|| work(&make, at_login, &receiver, &publish, &list, &act, &mut kept));
    if !is_done {
        // Only to clear away what the last one drew. If even that fails, there is nothing more to do.
        let _ = catch_unwind(AssertUnwindSafe(|| make().take_over(kept.revision.unwrap_or_default())));
        if let Some(notice) = kept.arrivals.unwrap_or_default().stopped() {
            Host.show_notice(&notice);
        }
    }
}

fn work(
    make: &impl Fn() -> DeskApp,
    at_login: bool,
    receiver: &Receiver<Message>,
    publish: &impl Fn(AppState),
    list: &impl Fn(Vec<Entry>),
    act: &impl Fn(Effect),
    kept: &mut Kept,
) {
    let mut app = make();
    if let Some(revision) = kept.revision {
        app.take_over(revision);
    }
    let waits_for_screen = at_login && kept.arrivals.is_none();
    let mut automation = Automation::new(&mut app, waits_for_screen, Instant::now());
    if let Some(on) = kept.is_watching {
        automation.on(&mut app, Event::Watching(on), Instant::now());
    }
    let mut seen = 0;
    let mut listed = vec![];
    loop {
        kept.revision = Some(app.revision());
        let message = match automation.next(Instant::now()) {
            Some(time) => receiver.recv_timeout(time),
            None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let event = match message {
            Ok(Message::Job(job, event)) => {
                job(&mut app);
                event
            }
            Ok(Message::Event(event)) => event,
            Ok(Message::Arrivals(new)) => {
                kept.arrivals = Some(*new);
                Event::ScreenReady
            }
            Err(RecvTimeoutError::Timeout) => Event::Waited,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        if let Event::Watching(on) = event {
            kept.is_watching = Some(on);
        }
        let reaction = automation.on(&mut app, event, Instant::now());
        if reaction.look {
            app.refresh();
        }
        if reaction.look || reaction.show {
            let state = app.state();
            if state.revision != seen {
                seen = state.revision;
                publish(state);
            }
        }
        // After the state, which has to be there before the choices show.
        for effect in reaction.effects {
            match effect {
                Effect::ClearNotices => Host.clear_notice(),
                Effect::LookForVersion | Effect::ShowChoices(_) | Effect::HideChoices => act(effect),
                effect => {
                    if let Some(notice) = kept.arrivals.as_ref().and_then(|arrivals| arrivals.notice(effect)) {
                        Host.show_notice(&notice);
                    }
                }
            }
        }
        let layouts = app.layout_names();
        if layouts != listed {
            listed = layouts.clone();
            list(layouts);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_work_goes_on_after_an_error_but_not_forever() {
        let mut runs = 0;
        let is_done = keep_working(|| {
            runs += 1;
            assert!(runs > 2, "this is part of the test");
        });
        assert_eq!((is_done, runs), (true, 3));

        runs = 0;
        let is_done = keep_working(|| {
            runs += 1;
            panic!("this is part of the test");
        });
        assert_eq!((is_done, runs), (false, MOST + 1));
    }
}
