//! What the person chose about what the app does by itself. Kept by the app, not by the screen, so
//! the choices count from the moment the app starts.

use crate::library::Library;
use crate::{Action, App, AutoRestore, Desktop, Error, LayoutStore, Shortcut, Shortcuts};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// What to do with a layout when its displays get connected.
    pub auto: AutoRestore,
    /// Show where windows go when displays get connected. Files up to 0.2 don't have it.
    #[serde(default = "yes")]
    pub animate: bool,
    /// Also put the windows of apps that start later in place.
    pub place: bool,
    /// Light up the saved position of a window that is dragged, and put the window there when it is dropped close by.
    /// Files up to 0.3 don't have it.
    #[serde(default = "yes")]
    pub magnet: bool,
    /// Send a window on to the next display when it is let go of in a fast move there. Off until the person turns it
    /// on, since a fast hand may not mean it. Files up to 0.3 don't have it.
    #[serde(default)]
    pub throw: bool,
    /// Restore the windows when one of them is shaken from side to side. Off until the person turns it on, since it
    /// moves every window. Files up to 0.3 don't have it.
    #[serde(default)]
    pub shake: bool,
    /// Hide the apps that have no window in a workspace when the person changes to it with the shortcut. Files up to 0.3
    /// don't have it.
    #[serde(default = "yes")]
    pub hide: bool,
    /// What works from anywhere. Empty until the person picks one, since it is taken away from every
    /// other app.
    pub shortcuts: Shortcuts,
    /// Look for a newer version once a day. Off until the person turns it on, since nothing else in the
    /// app uses the network by itself. Files of 0.1.0 don't have it.
    #[serde(default)]
    pub updates: bool,
}

fn yes() -> bool {
    true
}

/// What holds until the person chooses.
impl Default for Settings {
    fn default() -> Self {
        Self {
            auto: AutoRestore::On,
            animate: true,
            place: true,
            magnet: true,
            throw: false,
            shake: false,
            hide: true,
            shortcuts: Shortcuts::new(),
            updates: false,
        }
    }
}

/// The settings that are different from now on. All others stay as they are, also those that changed since the screen
/// last heard of them.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct SettingsChange {
    pub auto: Option<AutoRestore>,
    pub animate: Option<bool>,
    pub place: Option<bool>,
    pub magnet: Option<bool>,
    pub throw: Option<bool>,
    pub shake: Option<bool>,
    pub hide: Option<bool>,
    /// Null removes the shortcut of an action.
    pub shortcuts: Option<BTreeMap<Action, Option<Shortcut>>>,
    pub updates: Option<bool>,
}

impl SettingsChange {
    pub(crate) fn apply(self, now: Settings) -> Settings {
        let mut shortcuts = now.shortcuts;
        for (action, shortcut) in self.shortcuts.into_iter().flatten() {
            match shortcut {
                Some(shortcut) => drop(shortcuts.insert(action, shortcut)),
                None => drop(shortcuts.remove(&action)),
            }
        }
        Settings {
            auto: self.auto.unwrap_or(now.auto),
            animate: self.animate.unwrap_or(now.animate),
            place: self.place.unwrap_or(now.place),
            magnet: self.magnet.unwrap_or(now.magnet),
            throw: self.throw.unwrap_or(now.throw),
            shake: self.shake.unwrap_or(now.shake),
            hide: self.hide.unwrap_or(now.hide),
            shortcuts,
            updates: self.updates.unwrap_or(now.updates),
        }
    }
}

impl Settings {
    /// What holds while the saved settings can't be read: nothing moves a window unless the person asks for it, because
    /// that may be what they chose.
    pub(crate) fn cautious() -> Self {
        Self { auto: AutoRestore::Off, place: false, magnet: false, ..Self::default() }
    }

    /// Whether anything depends on windows that the mouse moves.
    pub(crate) fn watches_drags(&self) -> bool {
        self.magnet || self.throw || self.shake
    }
}

/// Where the settings are kept.
pub trait SettingsStore {
    /// `None` while the person has not chosen anything.
    fn load_settings(&mut self) -> Result<Option<Settings>, Error>;
    fn save_settings(&mut self, settings: &Settings) -> Result<(), Error>;
    /// Puts a copy of settings aside that can't be read, before others take their place.
    fn keep_unread_settings(&mut self) -> Result<(), Error>;
}

impl<D: Desktop, S: LayoutStore + SettingsStore> App<D, S> {
    pub fn set_settings(&mut self, settings: Settings) -> Result<(), Error> {
        self.switch_to(settings.clone(), |library| library.set_settings(settings))
    }

    fn switch_to(
        &mut self,
        settings: Settings,
        keep: impl FnOnce(&mut Library<S>) -> Result<(), Error>,
    ) -> Result<(), Error> {
        let before = self.settings();
        let is_new = settings.shortcuts != before.shortcuts;
        if is_new {
            self.listen_for_new(&settings.shortcuts)?;
        }
        let saved = keep(&mut self.library);
        if saved.is_err() && is_new {
            self.listen_for_saved();
        }
        self.abandon_drag(); // It began under the old settings.
        let watches = self.settings().watches_drags();
        if watches != before.watches_drags() {
            self.sight.watch_drags(watches);
        }
        saved
    }

    pub fn change_settings(&mut self, change: SettingsChange) -> Result<(), Error> {
        let settings = change.clone().apply(self.settings());
        if self.library.settings_error().is_none() {
            return self.set_settings(settings);
        }
        match change.auto {
            // The question what happens by itself is still open, so the file stays and the screen goes on asking.
            None => self.switch_to(settings, |library| {
                library.change_unsaved(change);
                Ok(())
            }),
            Some(AutoRestore::Off) => self.set_settings(settings),
            // Windows may move again, so what was only off out of caution is back to how it starts.
            Some(_) => self.set_settings(change.apply(self.library.with_unsaved(Settings::default()))),
        }
    }

    /// Settings that could not be read may be repaired by now. Costs nothing the rest of the time.
    pub(crate) fn retry_settings(&mut self) {
        if self.library.retry_settings() {
            self.listen_for_saved();
            self.sight.watch_drags(self.settings().watches_drags());
        }
    }

    /// Takes over what an older version kept in the screen. A choice made since then wins.
    pub fn adopt_settings(&mut self, choices: SettingsChange) -> Result<(), Error> {
        if self.library.has_settings() {
            return Ok(());
        }
        self.set_settings(choices.apply(Settings::default()))
    }
}

impl<D, S> App<D, S> {
    pub fn settings(&self) -> Settings {
        self.library.settings()
    }
}
