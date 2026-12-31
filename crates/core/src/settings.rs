//! What the person chose about what the app does by itself. Kept by the app, not by the screen, so
//! the choices count from the moment the app starts.

use crate::{App, AutoRestore, Desktop, Error, LayoutStore, Shortcuts};
use serde::{Deserialize, Serialize};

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
            shortcuts: Shortcuts::new(),
            updates: false,
        }
    }
}

impl Settings {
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
}

impl<D: Desktop, S: LayoutStore + SettingsStore> App<D, S> {
    pub fn set_settings(&mut self, settings: Settings) -> Result<(), Error> {
        let before = self.settings();
        let is_new = settings.shortcuts != before.shortcuts;
        if is_new {
            self.listen_for_new(&settings.shortcuts)?;
        }
        let saved = self.library.set_settings(settings);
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

    /// Takes over what an older version kept in the screen. A choice made since then wins.
    pub fn adopt_settings(&mut self, settings: Settings) -> Result<(), Error> {
        if self.library.has_settings() {
            return Ok(());
        }
        self.set_settings(settings)
    }
}

impl<D, S> App<D, S> {
    pub fn settings(&self) -> Settings {
        self.library.settings()
    }
}
