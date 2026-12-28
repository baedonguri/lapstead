//! What is saved, the layouts and the settings, and the one way to change either.

use crate::{Error, Layout, LayoutStore, Settings, SettingsStore};

/// Memory and the store never disagree: a change is written first, and memory follows only if that worked.
pub(crate) struct Library<S> {
    store: S,
    layouts: Vec<Layout>,
    /// Why the store could not be read. Until it can, nothing is written, so nothing gets overwritten.
    error: Option<Error>,
    /// `None` while the person has not chosen anything.
    settings: Option<Settings>,
}

impl<S: LayoutStore + SettingsStore> Library<S> {
    pub fn open(mut store: S) -> Self {
        // Settings that can't be read count as not chosen. Two choices are not worth refusing to start for.
        let settings = store.load_settings().ok().flatten();
        let mut library = Self { store, layouts: vec![], error: None, settings };
        library.load();
        library
    }

    pub fn set_settings(&mut self, settings: Settings) -> Result<(), Error> {
        self.store.save_settings(&settings)?;
        self.settings = Some(settings);
        Ok(())
    }
}

impl<S> Library<S> {
    pub fn settings(&self) -> Settings {
        self.settings.unwrap_or_default()
    }

    pub fn has_settings(&self) -> bool {
        self.settings.is_some()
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
    pub fn retry(&mut self) {
        if self.error.is_some() {
            self.load();
        }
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
}
