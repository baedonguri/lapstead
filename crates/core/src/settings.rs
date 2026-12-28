//! What the person chose about what the app does by itself. Kept by the app, not by the screen, so
//! the choices count from the moment the app starts.

use crate::{App, AutoRestore, Desktop, Error, LayoutStore};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// What to do with a layout when its displays get connected.
    pub auto: AutoRestore,
    /// Also put the windows of apps that start later in place.
    pub place: bool,
}

/// What holds until the person chooses.
impl Default for Settings {
    fn default() -> Self {
        Self { auto: AutoRestore::On, place: true }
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
        self.library.set_settings(settings)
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
