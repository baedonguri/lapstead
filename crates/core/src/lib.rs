//! The rules of Lapstead. Knows nothing about Tauri, macOS or files:
//! the outside world comes in through the [`Desktop`] and [`LayoutStore`] traits.

#![forbid(unsafe_code)]

mod app;
mod arrival;
mod drafts;
mod geometry;
mod matching;
mod model;
mod monitors;
mod opened;
mod unknown;
mod view;

pub use app::{App, Restored};
pub use arrival::{Arrival, AutoRestore};
pub use geometry::Rect;
pub use model::{Layout, Look, Pin, SavedMonitor};
pub use monitors::{Display, Monitor, Origins};
pub use unknown::{Patience, Wait};
pub use view::{AppState, LayoutView, MonitorView, OpenView, PinView, Status};

/// A window that is on screen right now. `id` stays the same for as long as the window exists.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub id: u32,
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    pub frame: Rect,
}

/// One look at the desktop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scan {
    pub windows: Vec<Window>,
    /// Windows seen earlier that still exist but are not on screen (another desktop, minimized).
    pub away: Vec<u32>,
    /// Bundle IDs of running apps.
    pub running: Vec<String>,
}

/// The Mac as this crate needs it: its displays and the windows on them.
pub trait Desktop {
    fn has_access(&self) -> bool;
    fn displays(&mut self) -> Vec<Display>;
    /// Changes how the displays are arranged, in the system too. Each one is named by its current frame.
    /// Returns once `displays` reports the change.
    fn move_displays(&mut self, moves: &[(Rect, (f64, f64))]) -> Result<(), String>;
    fn scan(&mut self) -> Scan;
    /// Moves and resizes a window, then returns the frame it really ended up with.
    fn move_window(&mut self, id: u32, to: Rect) -> Result<Rect, String>;
    /// Starts an app without bringing it to the front.
    fn open_app(&mut self, bundle_id: &str) -> Result<(), String>;
}

/// Where layouts are kept. An error is a sentence for the person.
pub trait LayoutStore {
    fn load(&mut self) -> Result<Vec<Layout>, String>;
    fn save(&mut self, layouts: &[Layout]) -> Result<(), String>;
}
