//! The keys that restore the windows from anywhere, without opening the app.

use crate::{App, Desktop, Error};
use serde::{Deserialize, Serialize};

/// One key together with the modifier keys held down for it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    /// The place of the key on the keyboard, by its name in the web standard, such as `KeyR`.
    pub key: String,
    /// What that key types on the person's keyboard: `KeyY` is a Z on a German one.
    pub label: String,
    pub ctrl: bool,
    /// Option on a Mac.
    pub alt: bool,
    pub shift: bool,
    /// Command on a Mac, the Windows key on Windows.
    pub meta: bool,
}

impl Shortcut {
    /// A shortcut is taken away from every other app. With a single modifier key that would be typing,
    /// or something like copy and paste.
    fn is_spare(&self) -> bool {
        [self.ctrl, self.alt, self.shift, self.meta].into_iter().filter(|held| *held).count() >= 2
    }
}

impl<D: Desktop, S> App<D, S> {
    /// Has the system report the saved shortcut. Nobody is there to hear about a failure while the app
    /// starts, so the state says it.
    pub(crate) fn listen_for_saved(&mut self) {
        let saved = self.settings().shortcut;
        self.session.shortcut_refused = self.listen_for(saved.as_ref()).is_err();
    }

    /// Has the system report this shortcut instead of the one before, which stays after a failure.
    pub(crate) fn listen_for(&mut self, shortcut: Option<&Shortcut>) -> Result<(), Error> {
        if shortcut.is_some_and(|s| !s.is_spare()) {
            return Err(Error::ShortcutRefused);
        }
        self.sight.listen_for(shortcut)?;
        self.session.shortcut_refused = false;
        Ok(())
    }
}
