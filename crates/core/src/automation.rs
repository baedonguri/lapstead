//! What the app does without being asked, and when. Events and the time come in, and what to tell the
//! person comes out, so every rule about waiting is tested with a clock that is only a number.

use crate::unknown::{Patience, Wait};
use crate::{App, Arrival, AutoRestore, Desktop, LayoutId, LayoutStore};
use std::time::{Duration, Instant};

/// How often to look at the windows while the person can see them.
const EVERY: Duration = Duration::from_secs(2);
/// Displays come up one after another, and the system moves windows itself while they do.
const SETTLE: Duration = Duration::from_secs(3);
/// How often to look whether new displays got their windows arranged. Only for a while after connecting them.
const LOOK: Duration = Duration::from_secs(10);
/// When to look for the windows of an app that just started, in seconds after the look before.
const STARTING: [u64; 6] = [1, 1, 2, 3, 5, 8];
/// When to look again after displays moved, in milliseconds after the look before. Apps react to that
/// a little later, and their windows are put back each time. The last look lets go of them.
const HOLDING: [u64; 4] = [300, 700, 1000, 500];

/// Something that happened outside.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A request from the screen was carried out. It may have moved displays.
    Requested,
    /// The person can see the window of the app, or no longer.
    Watching(bool),
    /// The system reported a display that came, went or changed.
    DisplaysChanged,
    /// An app started, named by its bundle ID.
    AppStarted(String),
    /// What the person chose in the settings. Started at login, nothing happens before the first of these.
    Chosen {
        auto: AutoRestore,
        /// Also put the windows of apps that start later in place.
        place: bool,
    },
    /// A button of a notification or an entry of the menu.
    Pressed(Press),
    /// The time [`Automation::next`] asked to wait has passed.
    Waited,
}

/// What a person can ask for without the window of the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Press {
    Restore(LayoutId),
    /// Take back the change with this number, see [`App::undo_change`].
    Undo(u64),
    /// Start the closed apps of a layout.
    Open(LayoutId),
    /// Save the displays and windows as they are now.
    Save,
}

/// Something to tell the person. Its words are not decided here.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// A layout was restored, or there is one to ask about. Never an [`Arrival`] without news.
    Arrived(Arrival),
    /// What was told before is about other displays now.
    ClearNotices,
    /// The displays have no layout and the windows look arranged: offer to save them.
    OfferToSave,
    Saved {
        /// The name of the new layout.
        name: String,
        windows: u32,
        /// Takes it back, see [`App::undo_change`].
        change: Option<u64>,
    },
}

/// The answer to an [`Event`].
#[derive(Debug, Default, PartialEq)]
pub struct Reaction {
    pub effects: Vec<Effect>,
    /// Look at the desktop again and show the screen what changed.
    pub look: bool,
}

/// Decides when to look at the desktop and what to do then. It keeps no thread and reads no clock:
/// whoever owns it passes on every [`Event`] and waits for as long as [`Automation::next`] says.
pub struct Automation {
    auto: AutoRestore,
    place: bool,
    watching: bool,
    /// Started at login: the choices come from the screen first, then the displays count.
    waiting: bool,
    settle_at: Option<Instant>,
    /// Set while the displays have no layout and the person may be arranging windows.
    unknown: Option<(Instant, Patience)>,
    /// The next look for windows of starting apps, and which one of `STARTING` it is.
    starting: Option<(Instant, usize)>,
    /// The next look after displays moved, and which one of `HOLDING` it is.
    holding: Option<(Instant, usize)>,
}

impl Automation {
    /// `at_login` says that the system started the app, not the person: the displays connected then
    /// count as just connected.
    pub fn new<D: Desktop, S: LayoutStore>(app: &mut App<D, S>, at_login: bool, now: Instant) -> Self {
        if at_login {
            app.start_as_arrival();
        }
        Self {
            auto: AutoRestore::Off,
            place: false,
            watching: !at_login,
            waiting: at_login,
            // Without a login it also settles once at the start, which tells later changes apart from what was there.
            settle_at: (!at_login).then_some(now),
            unknown: None,
            starting: None,
            holding: None,
        }
    }

    /// How long to wait for an event before sending [`Event::Waited`]. `None`: until one comes.
    pub fn next(&self, now: Instant) -> Option<Duration> {
        let look = self.unknown.as_ref().map(|(at, _)| *at);
        let start = self.starting.map(|(at, _)| at);
        let hold = self.holding.map(|(at, _)| at);
        let next = [self.settle_at, look, start, hold].into_iter().flatten().min();
        let next = next.map(|at| at.saturating_duration_since(now));
        if self.watching {
            Some(next.map_or(EVERY, |n| n.min(EVERY)))
        } else {
            next
        }
    }

    pub fn on<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, event: Event, now: Instant) -> Reaction {
        let mut effects = vec![];
        let look = match event {
            // The reply to the request carries the new state.
            Event::Requested => {
                self.holding = None; // It may have moved displays again.
                false
            }
            Event::Watching(on) => {
                self.watching = on;
                on
            }
            Event::DisplaysChanged => {
                if !self.waiting {
                    self.settle_at = Some(now + SETTLE);
                }
                false
            }
            Event::AppStarted(id) => {
                if app.app_started(&id, self.place) {
                    self.starting = Some((now + Duration::from_secs(STARTING[0]), 0));
                }
                false
            }
            Event::Chosen { auto, place } => {
                (self.auto, self.place) = (auto, place);
                if std::mem::take(&mut self.waiting) {
                    self.settle_at = Some(now + SETTLE);
                }
                false
            }
            Event::Pressed(press) => {
                effects.extend(press_effect(app, press));
                true
            }
            Event::Waited => {
                self.on_time(app, now, &mut effects);
                true
            }
        };
        if self.holding.is_none() && app.is_holding() {
            self.holding = Some((now + Duration::from_millis(HOLDING[0]), 0));
        }
        Reaction { effects, look }
    }

    fn on_time<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, now: Instant, effects: &mut Vec<Effect>) {
        if self.settle_at.is_some_and(|at| at <= now) {
            self.settle_at = None;
            let arrival = app.displays_settled(self.auto);
            // Restoring moves displays too, which must not clear its own notification.
            if arrival != Arrival::Same {
                effects.push(Effect::ClearNotices);
                self.unknown = (arrival == Arrival::Unknown).then(|| (now + LOOK, Patience::default()));
            }
            effects.extend(news(arrival));
        }
        if self.unknown.as_ref().is_some_and(|(at, _)| *at <= now) {
            effects.extend(self.look_at_unknown(app, now));
        }
        if let Some((_, step)) = self.holding.filter(|(at, _)| *at <= now) {
            self.holding = HOLDING.get(step + 1).map(|ms| (now + Duration::from_millis(*ms), step + 1));
            if self.holding.is_none() {
                app.let_go();
            }
        }
        if let Some((_, step)) = self.starting.filter(|(at, _)| *at <= now) {
            app.place_starting();
            self.starting = STARTING.get(step + 1).map(|s| (now + Duration::from_secs(*s), step + 1));
            if self.starting.is_none() {
                app.all_started();
            }
        }
    }

    fn look_at_unknown<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, now: Instant) -> Option<Effect> {
        let (_, mut patience) = self.unknown.take()?;
        let moved = app.windows_moved();
        if !app.is_unknown() || self.auto == AutoRestore::Off {
            return None; // Saved in the window, or not wanted any more.
        }
        // Someone who has the window open can save there.
        let wait = if self.watching { Wait::Longer } else { patience.look(moved) };
        match wait {
            Wait::Longer => self.unknown = Some((now + LOOK, patience)),
            Wait::GiveUp => {}
            Wait::Ask => {
                app.asked_to_save();
                return Some(Effect::OfferToSave);
            }
        }
        None
    }
}

fn press_effect<D: Desktop, S: LayoutStore>(app: &mut App<D, S>, press: Press) -> Option<Effect> {
    match press {
        Press::Restore(layout) => news(app.restore_arrived(&layout)),
        Press::Undo(change) => {
            let _ = app.undo_change(change);
            None
        }
        Press::Open(layout) => {
            let _ = app.open_apps(&layout);
            None
        }
        Press::Save => {
            let (name, windows) = app.save_desktop().ok()??;
            Some(Effect::Saved { name, windows, change: app.last_change() })
        }
    }
}

/// Only what the person should hear about.
fn news(arrival: Arrival) -> Option<Effect> {
    matches!(arrival, Arrival::Ask(_) | Arrival::Restored { .. }).then_some(Effect::Arrived(arrival))
}
