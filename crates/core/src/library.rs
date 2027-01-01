//! What is saved, the layouts and the settings, and the one way to change either.

use crate::{Error, Layout, LayoutStore, PinId, Settings, SettingsChange, SettingsStore, WindowMark};
use std::collections::{BTreeSet, HashMap};

/// Memory and the store never disagree: a change is written first, and memory follows only if that worked.
pub(crate) struct Library<S> {
    store: S,
    layouts: Vec<Layout>,
    /// Why the store could not be read. Until it can, nothing is written, so nothing gets overwritten.
    error: Option<Error>,
    /// `None` while the person has not chosen anything.
    settings: Option<Settings>,
    /// Why the settings could not be read.
    settings_error: Option<Error>,
    /// What the person changed since, which holds but is not saved yet.
    unsaved: Vec<SettingsChange>,
    /// The window each pin stood for when it was last seen, so it is found again after a restart.
    marks: HashMap<PinId, WindowMark>,
    muted_outputs: BTreeSet<String>,
}

impl<S: LayoutStore + SettingsStore> Library<S> {
    pub fn open(mut store: S) -> Self {
        // Without the marks windows are recognized by their titles.
        let marks = store.load_marks().unwrap_or_default();
        // Without these the sound stays off until the person turns it on.
        let muted_outputs = store.load_muted_outputs().unwrap_or_default();
        let mut library = Self {
            store,
            layouts: vec![],
            error: None,
            settings: None,
            settings_error: None,
            unsaved: vec![],
            marks,
            muted_outputs,
        };
        library.load_settings();
        library.load();
        library
    }

    fn load_settings(&mut self) {
        match self.store.load_settings() {
            Ok(settings) => {
                (self.settings, self.settings_error) = (settings, None);
                self.unsaved.clear();
            }
            Err(e) => self.settings_error = Some(e),
        }
    }

    /// Tries again after a failure. Answers whether there are settings now that could not be read before.
    pub fn retry_settings(&mut self) -> bool {
        if self.settings_error.is_none() {
            return false;
        }
        self.load_settings();
        self.settings_error.is_none()
    }

    /// Settings that could not be read are only replaced once a copy of them is safe.
    pub fn set_settings(&mut self, settings: Settings) -> Result<(), Error> {
        if self.settings_error.is_some() {
            self.store.keep_unread_settings()?;
        }
        self.store.save_settings(&settings)?;
        (self.settings, self.settings_error) = (Some(settings), None);
        self.unsaved.clear();
        Ok(())
    }
}

impl<S> Library<S> {
    pub fn settings(&self) -> Settings {
        if self.settings_error.is_some() {
            return self.with_unsaved(Settings::cautious());
        }
        self.settings.clone().unwrap_or_default()
    }

    /// The changes since the settings could not be read, on top of others.
    pub fn with_unsaved(&self, settings: Settings) -> Settings {
        self.unsaved.iter().cloned().fold(settings, |settings, change| change.apply(settings))
    }

    pub fn change_unsaved(&mut self, change: SettingsChange) {
        self.unsaved.push(change);
    }

    pub fn settings_error(&self) -> Option<&Error> {
        self.settings_error.as_ref()
    }

    /// Whether the person has chosen anything, even if nobody can read what.
    pub fn has_settings(&self) -> bool {
        self.settings.is_some() || self.settings_error.is_some()
    }
}

impl<S: LayoutStore> Library<S> {
    fn load(&mut self) {
        match self.store.load() {
            Ok(layouts) => (self.layouts, self.error) = (layouts, None),
            Err(e) => self.error = Some(e),
        }
    }

    /// Tries again after a failure: the person may have repaired the file.
    /// Answers whether that worked.
    pub fn retry(&mut self) -> bool {
        if self.error.is_none() {
            return false;
        }
        self.load();
        self.error.is_none()
    }

    pub fn layouts(&self) -> &[Layout] {
        &self.layouts
    }

    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }

    pub fn save(&mut self, layouts: Vec<Layout>) -> Result<(), Error> {
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        self.store.save(&layouts)?;
        self.layouts = layouts;
        Ok(())
    }

    /// See [`LayoutStore::load_muted_outputs`].
    pub fn muted_outputs(&self) -> &BTreeSet<String> {
        &self.muted_outputs
    }

    /// Unlike a choice this already happened, so memory keeps it even if the store can't.
    pub fn set_muted_output(&mut self, id: &str, by_layout: bool) {
        let changed = if by_layout { self.muted_outputs.insert(id.into()) } else { self.muted_outputs.remove(id) };
        if changed {
            let _ = self.store.save_muted_outputs(&self.muted_outputs);
        }
    }

    pub fn marks(&self) -> &HashMap<PinId, WindowMark> {
        &self.marks
    }

    /// Takes over the marks of the windows on screen, and drops those of pins that are gone. A pin that is
    /// not in `seen` keeps its mark, because its window may only be out of sight.
    pub fn remember(&mut self, seen: &HashMap<PinId, Option<WindowMark>>) {
        if self.error.is_some() {
            return; // Without the layouts every pin would look gone.
        }
        let pins = self.layouts.iter().flat_map(|l| &l.pins);
        let marks: HashMap<PinId, WindowMark> = pins
            .filter_map(|pin| {
                let mark = seen.get(&pin.id).map_or_else(|| self.marks.get(&pin.id), Option::as_ref)?;
                Some((pin.id.clone(), mark.clone()))
            })
            .collect();
        // Nobody asked for this, so a failure is not reported. The next look tries again.
        if marks != self.marks && self.store.save_marks(&marks).is_ok() {
            self.marks = marks;
        }
    }
}
