//! The saved layouts, and the one way to change them.

use crate::{Error, Layout, LayoutStore};

/// Memory and the store never disagree: a change is written first, and memory follows only if that worked.
pub(crate) struct Library<S> {
    store: S,
    layouts: Vec<Layout>,
    /// Why the store could not be read. Until it can, nothing is written, so nothing gets overwritten.
    error: Option<Error>,
}

impl<S: LayoutStore> Library<S> {
    pub fn open(store: S) -> Self {
        let mut library = Self { store, layouts: vec![], error: None };
        library.load();
        library
    }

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
