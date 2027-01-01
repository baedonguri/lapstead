//! What the app does without being asked, and when. Events and the time come in, and what to tell the
//! person comes out, so every rule about waiting is tested with a clock that is only a number.

use crate::unknown::{Patience, Wait};
use crate::{Action, App, Arrival, AutoRestore, Desktop, Hold, LayoutId, LayoutStore, Power, PutBack, Version};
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

/// How long the displays from before may take to come back after waking up, or after unlocking the screen.
const BACK: Duration = Duration::from_secs(120);
/// When to look for windows of apps that did not answer right after waking up, in seconds after the look before.
const WAKING: [u64; 3] = [5, 10, 20];

/// When to look for windows a restore could not reach, after the look before. Apps that were busy or behind the
/// lock screen come around by themselves.
const LATE: [Duration; 3] = [Duration::from_secs(5), Duration::from_secs(10), Duration::from_secs(20)];
/// How long a window counts that may not have been there during the restore. After that it is more likely one the
/// person just opened and put somewhere.
const MISSING: Duration = Duration::from_secs(10 * 60);
/// How long a window takes to be there after its desktop or app came to the front.
const SHOWN: Duration = Duration::from_millis(300);

/// When to look for a newer version for the first time: starting comes first, and after a login the network
/// may take a moment.
const LOOK_FOR_VERSION_AFTER: Duration = Duration::from_secs(10);
/// When to look again after no answer, such as without a network, and after one. Time asleep doesn't count, so on
/// a laptop a day can take longer. It also looks after every start.
const LOOK_FOR_VERSION_AGAIN: Duration = Duration::from_secs(60 * 60);
const LOOK_FOR_VERSION_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// Something that happened outside.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A request of the person from the screen was carried out. It may have moved displays.
    Requested,
    /// The screen asked for something by itself, which does not mean that someone is there. See [`Request::event`].
    Fetched,
    /// The person can see the window of the app, or no longer.
    Watching(bool),
    /// The system reported a display that came, went or changed.
    DisplaysChanged,
    /// The displays or the computer sleep or wake up, or the screen is locked or unlocked.
    Power(Power),
    /// A sound output came or went, another one is in use, or one was muted or no longer is.
    SoundChanged,
    /// An app started, named by its bundle ID.
    AppStarted(String),
    /// Another desktop or another app came to the front, which can bring windows into view.
    WindowsShown,
    /// The screen is loaded and has sent the sentences for notifications. Started at login, nothing
    /// happens before the first of these, or a notification would have no words.
    ScreenReady,
    /// A button of a notification or an entry of the menu.
    Pressed(Press),
    /// The shortcut for this action was pressed, in whichever app.
    ShortcutPressed(Action),
    /// Its keys are up again, see [`Signal::ShortcutReleased`](crate::Signal::ShortcutReleased).
    ShortcutReleased(Action),
    /// See [`Signal::ShortcutCancelled`](crate::Signal::ShortcutCancelled).
    ShortcutCancelled(Action),
    /// The mouse moved a window of another app.
    Dragged(Hold),
    /// The mouse let go of that window.
    Dropped(Hold),
    /// The mouse let go of that window unnoticed.
    DragLost,
    /// The answer to [`Effect::LookForVersion`]. None comes when there is no network.
    VersionFound(Version),
    /// The time [`Automation::next`] asked to wait has passed.
    Waited,
}

/// What a person can ask for without the window of the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Press {
    Restore(LayoutId),
    /// Fit a layout to the connected displays, see [`App::fit_arrived`].
    Fit(LayoutId),
    /// Take back the change with this number, see [`App::undo_change`].
    Undo(u64),
    /// Start the closed apps of a layout.
    Open(LayoutId),
    /// Save the displays and windows as they are now.
    Save,
    /// Put the windows back to where they were before sleeping.
    PutBack,
}

/// Something to do outside, mostly to tell the person. Its words are not decided here.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// A layout was restored, or there is one to ask about. Never an [`Arrival`] without news.
    Arrived(Arrival),
    /// What was told before is about other displays now.
    ClearNotices,
    /// The displays have no layout and the windows look arranged: offer to save them.
    OfferToSave,
    /// Sleeping mixed up the windows: offer to put them back.
    OfferToPutBack,
    /// Windows are back where they were before sleeping.
    PutBack(PutBack),
    Saved {
        /// The name of the new layout.
        name: String,
        windows: u32,
        /// Takes it back, see [`App::undo_change`].
        change: Option<u64>,
    },
    /// Show this many layouts to pick from, which the state names.
    ShowChoices(usize),
    HideChoices,
    /// Ask for the newest version, and send [`Event::VersionFound`].
    LookForVersion,
    /// There is a newer version to install.
    NewVersion(Version),
}

/// Whether windows may be mixed up from sleeping.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rest {
    Awake,
    Asleep,
    /// Awake again, and windows may still wait for their place from before. Without a locked screen
    /// that ends at this time.
    Waking(Instant),
}

/// The answer to an [`Event`].
#[derive(Debug, Default, PartialEq)]
pub struct Reaction {
    pub effects: Vec<Effect>,
    /// Look at the desktop again and show the screen what changed.
    pub look: bool,
    /// Show the screen what changed without looking again.
    pub show: bool,
}

/// Decides when to look at the desktop and what to do then. It keeps no thread and reads no clock:
/// whoever owns it passes on every [`Event`] and waits for as long as [`Automation::next`] says.
pub struct Automation {
    watching: bool,
    /// Started at login: the screen gets ready first, then the displays count.
    waiting: bool,
    settle_at: Option<Instant>,
    /// Set while the displays have no layout and the person may be arranging windows.
    unknown: Option<(Instant, Patience)>,
    /// The next look for windows of starting apps, and which one of `STARTING` it is.
    starting: Option<(Instant, usize)>,
    /// The next look after displays moved, and which one of `HOLDING` it is.
    holding: Option<(Instant, usize)>,
    rest: Rest,
    locked: bool,
    /// The next look for windows that did not answer after waking up, and which one of `WAKING` it is.
    waking: Option<(Instant, usize)>,
    /// The next look for windows a restore could not reach, and which one of `LATE` it is.
    late: Option<(Instant, usize)>,
    /// The look for such windows after something was shown.
    shown_at: Option<Instant>,
    /// Until when any window counts, see `MISSING`.
    missing_until: Option<Instant>,
    /// When to look for a newer version. `None` while the person doesn't want that.
    version_at: Option<Instant>,
}

impl Automation {
    /// `at_login` says that the system started the app, not the person: the displays connected then
    /// count as just connected.
    pub fn new<D: Desktop, S: LayoutStore>(app: &mut App<D, S>, at_login: bool, now: Instant) -> Self {
        if at_login {
            app.start_as_arrival();
        }
        Self {
            watching: !at_login,
            waiting: at_login,
            // Without a login it also settles once at the start, which tells later changes apart from what was there.
            settle_at: (!at_login).then_some(now),
            unknown: None,
            starting: None,
            holding: None,
            rest: Rest::Awake,
            locked: false,
            waking: None,
            late: None,
            shown_at: None,
            missing_until: None,
            version_at: None,
        }
    }

    /// How long to wait for an event before sending [`Event::Waited`]. `None`: until one comes.
    pub fn next(&self, now: Instant) -> Option<Duration> {
        let look = self.unknown.as_ref().map(|(at, _)| *at);
        let start = self.starting.map(|(at, _)| at);
        let hold = self.holding.map(|(at, _)| at);
        let wake = self.waking.map(|(at, _)| at);
        let back = match self.rest {
            Rest::Waking(until) if !self.locked => Some(until),
            _ => None,
        };
        let late = self.late.map(|(at, _)| at);
        let all = [self.settle_at, look, start, hold, wake, back, late, self.shown_at, self.version_at];
        let next = all.into_iter().flatten().min();
        let next = next.map(|at| at.saturating_duration_since(now));
        if self.watching {
            Some(next.map_or(EVERY, |n| n.min(EVERY)))
        } else {
            next
        }
    }

    pub fn on<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, event: Event, now: Instant) -> Reaction {
        let mut effects = vec![];
        let mut show = false;
        let ends_picking = matches!(
            event,
            Event::DisplaysChanged | Event::Power(Power::Sleeping | Power::Locked) | Event::ShortcutCancelled(_)
        );
        if ends_picking && app.stop_switching() {
            effects.push(Effect::HideChoices);
            show = true;
        }
        let look = match event {
            // The reply to the request carries the new state.
            Event::Requested => {
                self.holding = None; // It may have moved displays again.
                self.person_is_here(app);
                false
            }
            Event::Fetched => false,
            Event::Watching(on) => {
                self.watching = on;
                if on {
                    app.read_wallpapers();
                }
                on
            }
            Event::DisplaysChanged => {
                if !self.waiting {
                    self.settle_at = Some(now + SETTLE);
                }
                false
            }
            Event::Power(power) => {
                self.on_power(app, power, now);
                false
            }
            Event::SoundChanged => {
                app.sound_changed();
                show = self.watching; // Windows have nothing to do with it.
                false
            }
            Event::AppStarted(id) => {
                if app.app_started(&id, app.settings().place) {
                    self.starting = Some((now + Duration::from_secs(STARTING[0]), 0));
                }
                false
            }
            Event::WindowsShown => {
                self.look_for_shown(app, now);
                false
            }
            Event::ScreenReady => {
                if std::mem::take(&mut self.waiting) {
                    self.settle_at = Some(now + SETTLE);
                }
                false
            }
            Event::Pressed(press) => {
                self.person_is_here(app);
                if press != Press::PutBack {
                    app.forget_sleep(); // What the person asks for counts more than where windows were.
                }
                effects.extend(press_effect(app, press));
                true
            }
            Event::ShortcutPressed(Action::Restore) => {
                self.person_is_here(app);
                app.forget_sleep();
                let arrival = app.restore_in_use();
                effects.extend(asked_for(app, arrival));
                true
            }
            Event::ShortcutPressed(Action::Unfold) => {
                self.person_is_here(app);
                app.forget_sleep();
                app.unfold();
                true
            }
            // Showing the displays is up to the outside. They should show the windows where they are at this moment.
            Event::ShortcutPressed(Action::Peek) => {
                self.person_is_here(app);
                true
            }
            Event::ShortcutPressed(Action::Switch) => {
                self.person_is_here(app);
                effects.push(Effect::ShowChoices(app.pick_next()));
                show = true;
                false
            }
            Event::ShortcutReleased(Action::Switch) => {
                app.forget_sleep();
                let arrival = app.switch();
                // The person sees the change, so only a failure is worth a word.
                let has_failed = matches!(&arrival, Arrival::Restored { result, .. } if result.failed > 0);
                effects.push(Effect::HideChoices);
                effects.extend(news(arrival).filter(|_| has_failed));
                true
            }
            Event::ShortcutReleased(_) | Event::ShortcutCancelled(_) => false,
            Event::Dragged(hold) => {
                let is_shaken = app.dragged(&hold);
                if is_shaken {
                    self.person_is_here(app);
                    app.forget_sleep();
                    let arrival = app.gather();
                    effects.extend(asked_for(app, arrival));
                }
                is_shaken
            }
            Event::Dropped(hold) => {
                let is_placed = app.dropped(&hold);
                if is_placed {
                    self.person_is_here(app);
                    app.forget_sleep();
                }
                is_placed
            }
            Event::DragLost => {
                app.abandon_drag();
                false
            }
            Event::VersionFound(version) => {
                self.version_at = Some(now + LOOK_FOR_VERSION_EVERY);
                let is_news = app.found_version(version);
                // The window shows it by itself.
                effects.extend((is_news && !self.watching).then_some(Effect::NewVersion(version)));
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
        if !app.waits_for_late() {
            (self.late, self.shown_at) = (None, None);
        } else if app.started_waiting() {
            self.late = Some((now + LATE[0], 0));
            self.missing_until = Some(now + MISSING);
        }
        let looks_for_versions = app.settings().updates && !self.waiting;
        self.version_at = looks_for_versions.then(|| self.version_at.unwrap_or(now + LOOK_FOR_VERSION_AFTER));
        Reaction { effects, look, show }
    }

    fn on_power<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, power: Power, now: Instant) {
        if matches!(power, Power::Sleeping | Power::Locked) {
            app.abandon_drag(); // The system does not report the drop behind the lock screen.
        }
        match power {
            // Only the first report comes before macOS moves windows.
            Power::Sleeping if self.rest != Rest::Asleep => {
                if !app.fall_asleep() && self.rest == Rest::Awake {
                    app.forget_sleep(); // Nobody can tell whether the windows were moved since then.
                }
                (self.rest, self.waking) = (Rest::Asleep, None);
            }
            Power::Sleeping => {}
            Power::Woke | Power::Unlocked => {
                self.locked &= power != Power::Unlocked;
                self.look_for_shown(app, now);
                if self.rest != Rest::Awake && !self.waiting {
                    self.rest = Rest::Waking(now + BACK);
                    self.settle_at = Some(now + SETTLE);
                }
            }
            Power::Locked => self.locked = true,
        }
    }

    /// Only while windows are missing, so changing desktops costs nothing the rest of the time.
    fn look_for_shown<D: Desktop, S: LayoutStore>(&mut self, app: &App<D, S>, now: Instant) {
        if app.waits_for_late() {
            self.shown_at = Some(now + SHOWN);
        }
    }

    /// Someone uses the app, so a report of waking up or unlocking that is still missing won't come. Without this
    /// the next sleep would count as part of the last one, with its outdated places.
    fn person_is_here<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>) {
        self.locked = false;
        if self.rest == Rest::Asleep {
            app.forget_sleep();
            self.end_sleep();
        }
    }

    /// Nothing more is put back by itself.
    fn end_sleep(&mut self) {
        (self.rest, self.waking) = (Rest::Awake, None);
    }

    fn on_time<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, now: Instant, effects: &mut Vec<Effect>) {
        if self.version_at.is_some_and(|at| at <= now) {
            self.version_at = Some(now + LOOK_FOR_VERSION_AGAIN);
            effects.push(Effect::LookForVersion);
        }
        if self.settle_at.is_some_and(|at| at <= now) {
            self.settle_at = None;
            self.on_settled(app, now, effects);
        }
        if let Some((_, step)) = self.waking.filter(|(at, _)| *at <= now) {
            effects.extend(app.put_back().map(Effect::PutBack));
            self.waking = WAKING.get(step).map(|s| (now + Duration::from_secs(*s), step + 1));
            if !app.remembers_sleep() {
                self.end_sleep();
            } else if !app.is_back_from_sleep() {
                self.waking = None; // Displays that settle later start again.
            } else if self.waking.is_none() && !self.locked {
                app.forget_sleep();
                self.end_sleep();
            }
        }
        if matches!(self.rest, Rest::Waking(until) if until <= now && !self.locked) {
            app.forget_sleep();
            self.end_sleep();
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
        let late = self.late.filter(|(at, _)| *at <= now);
        if late.is_some() || self.shown_at.is_some_and(|at| at <= now) {
            app.place_late(self.missing_until.is_some_and(|until| now < until));
            self.shown_at = None;
        }
        if let Some((_, step)) = late {
            self.late = LATE.get(step + 1).map(|time| (now + *time, step + 1));
        }
        if let Some((_, step)) = self.starting.filter(|(at, _)| *at <= now) {
            app.place_starting();
            self.starting = STARTING.get(step + 1).map(|s| (now + Duration::from_secs(*s), step + 1));
            if self.starting.is_none() {
                app.all_started();
            }
        }
    }

    fn on_settled<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, now: Instant, effects: &mut Vec<Effect>) {
        if matches!(self.rest, Rest::Waking(_)) && app.is_back_from_sleep() {
            return self.on_back(app, now, effects);
        }
        app.screen_is_locked(self.locked);
        let arrival = app.displays_settled(app.settings().auto);
        // Restoring moves displays too, which must not clear its own notification.
        if arrival != Arrival::Same {
            effects.push(Effect::ClearNotices);
            self.unknown = (arrival == Arrival::Unknown).then(|| (now + LOOK, Patience::default()));
            if self.rest == Rest::Awake {
                app.forget_sleep(); // An offer to put windows back is about other displays.
            }
        } else {
            self.look_for_shown(app, now); // Nothing was moved while a display was gone for a moment.
        }
        effects.extend(news(arrival));
    }

    /// The displays from before sleeping get their windows from before, not those of their layout.
    fn on_back<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, now: Instant, effects: &mut Vec<Effect>) {
        if app.settle_after_sleep() {
            self.unknown = None;
            effects.push(Effect::ClearNotices);
        }
        self.look_for_shown(app, now);
        match app.settings().auto {
            AutoRestore::On => self.waking = Some((now, 0)),
            AutoRestore::Ask => {
                effects.extend(app.is_mixed_up().then_some(Effect::OfferToPutBack));
                if !self.locked {
                    self.end_sleep(); // The answer can come any time later.
                }
            }
            AutoRestore::Off => {
                app.forget_sleep();
                self.end_sleep();
            }
        }
    }

    fn look_at_unknown<D: Desktop, S: LayoutStore>(&mut self, app: &mut App<D, S>, now: Instant) -> Option<Effect> {
        let (_, mut patience) = self.unknown.take()?;
        let moved = app.windows_moved();
        if !app.is_unknown() || app.settings().auto == AutoRestore::Off {
            return None; // Saved in the window, or not wanted any more.
        }
        // Someone who has the window open can save there.
        let wait = if self.watching { Wait::Longer } else { patience.look(moved) };
        match wait {
            Wait::Longer => self.unknown = Some((now + LOOK, patience)),
            Wait::GiveUp => {}
            Wait::Ask => {
                app.remember_asking();
                return Some(Effect::OfferToSave);
            }
        }
        None
    }
}

fn press_effect<D: Desktop, S: LayoutStore>(app: &mut App<D, S>, press: Press) -> Option<Effect> {
    match press {
        Press::Restore(layout) => news(app.restore_arrived(&layout)),
        Press::Fit(layout) => news(app.fit_arrived(&layout)),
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
        Press::PutBack => app.put_back().map(Effect::PutBack),
    }
}

/// What to tell after a restore that the person asked for without the window of the app.
fn asked_for<D: Desktop, S: LayoutStore>(app: &mut App<D, S>, arrival: Arrival) -> Option<Effect> {
    if arrival == Arrival::Unknown {
        // Asking says that these displays matter, so no waiting for the windows to rest.
        app.remember_asking();
        return Some(Effect::OfferToSave);
    }
    news(arrival)
}

/// Only what the person should hear about.
fn news(arrival: Arrival) -> Option<Effect> {
    matches!(arrival, Arrival::Ask(_) | Arrival::Fit { .. } | Arrival::Restored { .. })
        .then_some(Effect::Arrived(arrival))
}
