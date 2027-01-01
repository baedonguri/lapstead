//! The keys that make the app do something from anywhere, without opening it.

use crate::{App, Desktop, Error};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// What a shortcut does. A new one is a new variant here, and the compiler and TypeScript list what it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Action {
    /// Restores the layout for the connected displays.
    Restore,
    /// Shows the windows of an external display on that of the laptop, see [`App::unfold`].
    Unfold,
    /// Shows every display in small for as long as the keys are held.
    Peek,
    /// Shows the layouts for the connected displays for as long as the keys are held, and changes to one of them, see
    /// [`App::pick_next`].
    Switch,
}

impl Action {
    /// Whether something shows for as long as the keys are held, see [`Platform::show_above`](crate::Platform::show_above).
    pub fn is_held(self) -> bool {
        matches!(self, Self::Peek | Self::Switch)
    }
}

/// The shortcuts a person has set. An action without one is not in here.
pub type Shortcuts = BTreeMap<Action, Shortcut>;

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

    /// Whether Esc with its modifier keys can cancel what it started. On a Mac ⌥⌘ and Esc quit apps, and macOS keeps
    /// that for itself.
    pub fn leaves_esc(&self) -> bool {
        !(self.alt && self.meta)
    }

    /// The label doesn't count: it is only how the key is shown.
    fn has_keys_of(&self, other: &Self) -> bool {
        let keys = |s: &Self| (s.ctrl, s.alt, s.shift, s.meta);
        self.key == other.key && keys(self) == keys(other)
    }
}

/// Whether the system may be asked for the shortcut of this action. Two actions with the same keys both get none,
/// since nobody could tell which one is meant.
fn is_usable(action: Action, shortcut: &Shortcut, all: &Shortcuts) -> bool {
    shortcut.is_spare() && !all.iter().any(|(other, s)| *other != action && s.has_keys_of(shortcut))
}

impl<D: Desktop, S> App<D, S> {
    /// Has the system report the saved shortcuts. Nobody is there to hear about a failure while the app
    /// starts, so the state says it.
    pub(crate) fn listen_for_saved(&mut self) {
        let saved = self.settings().shortcuts;
        self.session.refused_shortcuts = self.listen_for(&saved);
    }

    /// Has the system report these shortcuts instead of the saved ones, which stay when a new one can't be used.
    /// One that is saved already may still be refused: that is no reason to refuse the others.
    pub(crate) fn listen_for_new(&mut self, shortcuts: &Shortcuts) -> Result<(), Error> {
        let saved = self.settings().shortcuts;
        let refused = self.listen_for(shortcuts);
        if refused.iter().any(|action| saved.get(action) != shortcuts.get(action)) {
            self.listen_for_saved();
            return Err(Error::ShortcutRefused);
        }
        self.session.refused_shortcuts = refused;
        Ok(())
    }

    /// Answers with the actions whose shortcut can't be used.
    fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action> {
        let (usable, unusable): (Shortcuts, Shortcuts) =
            shortcuts.clone().into_iter().partition(|(action, shortcut)| is_usable(*action, shortcut, shortcuts));
        let mut refused = self.sight.listen_for(&usable);
        refused.extend(unusable.into_keys());
        refused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_keys_are_the_same_whatever_is_printed_on_them() {
        let y = Shortcut { key: "KeyY".into(), label: "Y".into(), ctrl: true, alt: true, ..Shortcut::default() };
        assert!(y.has_keys_of(&Shortcut { label: "Z".into(), ..y.clone() }));
        assert!(!y.has_keys_of(&Shortcut { key: "KeyZ".into(), ..y.clone() }));
        assert!(!y.has_keys_of(&Shortcut { shift: true, ..y.clone() }));
    }
}
