//! Links that open the app: `lapstead://` addresses, which any website can have. They are only handed on here. The core
//! reads them, and nothing happens before the person says so.

use crate::show;
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager, Url};

/// The newest link the screen has not taken yet. A link that starts the app comes before there is a screen.
#[derive(Default)]
pub struct OpenedLink(Mutex<Option<String>>);

impl OpenedLink {
    pub fn take(&self) -> Option<String> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).take()
    }

    fn put(&self, link: String) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(link);
    }
}

pub fn open(app: &AppHandle, links: Vec<Url>) {
    let Some(link) = links.into_iter().next_back() else { return };
    app.state::<OpenedLink>().put(link.into());
    let _ = app.emit("link", ());
    show(app);
}
