//! The thread that owns the data. It passes on what happens and waits; `Automation` in the core decides.

use crate::arrivals::Arrivals;
use crate::system::{Host, HostDesktop};
use crate::tray::Entry;
use lapstead_core::{Action, App, AppState, Automation, Effect, Error, Event, Hold, Platform, Power, Press};
use lapstead_store::JsonStore;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Instant;

#[cfg(not(feature = "measure"))]
pub type DeskApp = App<HostDesktop, JsonStore>;
#[cfg(feature = "measure")]
pub type DeskApp = App<crate::measure::Timed<HostDesktop>, JsonStore>;
type Job = Box<dyn FnOnce(&mut DeskApp) + Send>;

enum Message {
    Job(Job),
    Event(Event),
    Arrivals(Box<Arrivals>),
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
        look_for_version: impl Fn() + Send + 'static,
    ) -> std::io::Result<Self> {
        let (sender, receiver) = channel();
        std::thread::Builder::new()
            .name("desk".into())
            .spawn(move || run(make(), at_login, receiver, publish, list, look_for_version))?;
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

    pub async fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut DeskApp) -> T + Send + 'static,
    ) -> Result<T, Error> {
        let (reply, answer) = tauri::async_runtime::channel(1);
        let mut answer = answer;
        let job = Box::new(move |app: &mut DeskApp| {
            let _ = reply.try_send(job(app));
        });
        self.sender.send(Message::Job(job)).map_err(|_| Error::Stopped)?;
        answer.recv().await.ok_or(Error::Stopped)
    }
}

fn run(
    mut app: DeskApp,
    at_login: bool,
    receiver: Receiver<Message>,
    publish: impl Fn(AppState),
    list: impl Fn(Vec<Entry>),
    look_for_version: impl Fn(),
) {
    let mut automation = Automation::new(&mut app, at_login, Instant::now());
    // The sentences for notifications, in the language of the screen.
    let mut arrivals = Arrivals::default();
    let mut seen = 0;
    let mut listed = vec![];
    loop {
        let message = match automation.next(Instant::now()) {
            Some(time) => receiver.recv_timeout(time),
            None => receiver.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let event = match message {
            Ok(Message::Job(job)) => {
                job(&mut app);
                Event::Requested
            }
            Ok(Message::Event(event)) => event,
            Ok(Message::Arrivals(new)) => {
                arrivals = *new;
                Event::ScreenReady
            }
            Err(RecvTimeoutError::Timeout) => Event::Waited,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let reaction = automation.on(&mut app, event, Instant::now());
        for effect in reaction.effects {
            match effect {
                Effect::ClearNotices => Host.clear_notice(),
                Effect::LookForVersion => look_for_version(),
                effect => {
                    if let Some(notice) = arrivals.notice(effect) {
                        Host.show_notice(&notice);
                    }
                }
            }
        }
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
        let layouts = app.layout_names();
        if layouts != listed {
            listed = layouts.clone();
            list(layouts);
        }
    }
}
