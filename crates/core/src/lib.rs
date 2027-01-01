//! The rules of Lapstead. Knows nothing about Tauri, macOS, Windows or files:
//! the outside world comes in through the [`Desktop`], [`LayoutStore`], [`SettingsStore`] and [`Platform`] traits.

#![forbid(unsafe_code)]

mod app;
mod arrival;
mod automation;
mod desk_code;
mod drafts;
mod drag;
mod error;
mod fitting;
mod fling;
mod geometry;
mod history;
mod ids;
mod late;
mod library;
mod matching;
mod model;
mod monitors;
mod mute;
mod opened;
mod peek;
mod pinning;
mod platform;
mod preferred;
mod request;
mod restoring;
mod scene;
mod session;
mod settings;
mod shake;
mod sharing;
mod shortcut;
mod sight;
mod sleep;
mod surroundings;
mod switching;
mod unfolding;
mod unknown;
mod version;
mod view;

pub use app::{App, Touched};
pub use arrival::{Arrival, AutoRestore};
pub use automation::{Automation, Effect, Event, Press, Reaction};
pub use drag::{Glow, Hold};
pub use error::Error;
pub use fling::Streak;
pub use geometry::Rect;
pub use ids::{LayoutId, PinId, WindowId, WindowMark};
pub use model::{Layout, Look, Pin, SavedMonitor};
pub use monitors::{Display, Monitor, Origins};
pub use peek::{choices_frame, peek_frame};
pub use platform::{Notice, Notices, Platform, Signal, Topic};
pub use preferred::Shared;
pub use request::{Answer, Request};
pub use restoring::Restored;
pub use scene::{Flight, Scene};
pub use settings::{Settings, SettingsChange, SettingsStore};
pub use sharing::{ReceivedDesk, ReceivedWindow};
pub use shortcut::{Action, Shortcut, Shortcuts};
pub use sleep::{Power, PutBack};
pub use surroundings::{Sound, SoundOutput, Wallpaper};
pub use switching::Switching;
pub use version::Version;
pub use view::{AppState, Fitting, LayoutView, MonitorView, OpenView, PinView, Status};

use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

/// A window that is on screen right now. `id` stays the same for as long as the window exists.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub id: WindowId,
    /// `None` when the system has none for it.
    pub mark: Option<WindowMark>,
    /// The ID of its app. macOS calls it that; on Windows it can be a path.
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    pub frame: Rect,
    /// It has a whole display for itself, without the menu bar. Nothing can move it until it leaves that.
    pub full_screen: bool,
}

/// Where a window is or was, and how.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pose {
    pub frame: Rect,
    pub full_screen: bool,
}

impl From<Rect> for Pose {
    fn from(frame: Rect) -> Self {
        Self { frame, full_screen: false }
    }
}

impl Window {
    pub(crate) fn pose(&self) -> Pose {
        Pose { frame: self.frame, full_screen: self.full_screen }
    }
}

/// One look at the desktop.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scan {
    pub windows: Vec<Window>,
    /// Windows seen earlier that still exist but are not on screen (another desktop, minimized).
    pub away: Vec<WindowId>,
    /// Bundle IDs of running apps.
    pub running: Vec<String>,
    /// Bundle IDs of running apps whose windows are all hidden. They are in `away`.
    pub hidden: Vec<String>,
}

/// What a system can do that not every one can. The screen leaves the rest out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Abilities {
    /// Draws where windows fly when displays are connected, see [`Desktop::play_scene`].
    pub scene: bool,
    /// Hears which window the mouse drags, see [`Desktop::watch_drags`]: the magnet, throwing and shaking.
    pub drags: bool,
    /// Shows something while a shortcut is held, see [`Platform::show_above`]: all displays in small, and the workspaces
    /// to change to.
    pub peek: bool,
    /// Names apps the same on every computer, so a desk can go to others as a link or in an image.
    pub desks: bool,
    /// Gives a window a whole display for itself, see [`Desktop::set_full_screen`].
    pub full_screen: bool,
}

/// The computer as this crate needs it: its displays with their wallpaper, the windows on them, the sound, and the
/// keys that work from anywhere.
pub trait Desktop {
    /// Always the same answer.
    fn abilities(&self) -> Abilities;
    fn has_access(&self) -> bool;
    fn displays(&mut self) -> Vec<Display>;
    /// Changes how the displays are arranged, in the system too. Each one is named by its current frame.
    /// Returns once `displays` reports the change.
    fn move_displays(&mut self, moves: &[(Rect, (f64, f64))]) -> Result<(), Error>;
    fn scan(&mut self) -> Scan;
    /// Moves and resizes a window, then returns the frame it really ended up with.
    fn move_window(&mut self, id: WindowId, to: Rect) -> Result<Rect, Error>;
    /// Has a window go to full screen on the display it is on, or leave it, and returns once that is done, or at once if
    /// it is so already. A window that goes there comes to the front, and the person works in it then.
    fn set_full_screen(&mut self, id: WindowId, on: bool) -> Result<(), Error>;
    /// Where a window is at this moment, without looking at any other. `None` when it is gone or its app does not answer.
    fn frame_of(&mut self, id: WindowId) -> Option<Rect>;
    /// The window the person works in. `None` when that is this app, or the system doesn't say.
    fn front_window(&mut self) -> Option<WindowId>;
    /// Whether this app is the one the person works in.
    fn is_in_front(&mut self) -> bool;
    /// Puts this app in front, for when another one came there meanwhile.
    fn come_forward(&mut self);
    /// Puts these windows in front of all others, the last one frontmost. The person works in that one then.
    fn bring_forward(&mut self, windows: &[WindowId]);
    /// Shows the scene over everything else, and returns once it covers the places of the windows, or at once for a
    /// person who asked the system for less motion. Without a scene, too, when the system does not hand over the icons in
    /// time. The mouse and the keyboard work as always meanwhile. When [`Desktop::end_scene`] does not come within a few
    /// seconds, the places are uncovered without it.
    fn play_scene(&mut self, scene: &Scene);
    /// Uncovers the places again. Returns at once.
    fn end_scene(&mut self);
    /// Starts an app without bringing it to the front.
    fn open_app(&mut self, bundle_id: &str) -> Result<(), Error>;
    /// Hides all windows of an app, or shows them again behind those in front. They may take a moment to come back, which
    /// [`Signal::WindowsShown`] reports. Answers whether the system does it.
    fn set_hidden(&mut self, bundle_id: &str, hidden: bool) -> bool;
    /// Reports [`Signal::ShortcutPressed`] for these keys from now on, whichever app is in front, and no
    /// longer for those before. Answers with the actions whose keys the system refused.
    fn listen_for(&mut self, shortcuts: &Shortcuts) -> BTreeSet<Action>;
    /// Reports [`Signal::Dragged`] and [`Signal::Dropped`] from now on, or no longer.
    fn watch_drags(&mut self, on: bool);
    /// Lights up a place on the desktop instead of the one before. `None` puts the light out.
    fn light_up(&mut self, glow: Option<&Glow>);
    /// Shows light on its way over the desktop, and returns at once.
    fn show_streak(&mut self, streak: &Streak);
    fn sound(&mut self) -> Sound;
    /// Has all sound come out of the output with this id.
    fn set_sound_output(&mut self, id: &str) -> Result<(), Error>;
    /// Mutes the output with this id, or no longer.
    fn set_muted(&mut self, id: &str, muted: bool) -> Result<(), Error>;
    /// What is on a display, named by its current frame. `None` when it could not be put back, such as a moving
    /// wallpaper, or the system doesn't say.
    fn wallpaper(&mut self, display: &Rect) -> Option<Wallpaper>;
    /// Fails for a file the system can't show as a picture.
    fn set_wallpaper(&mut self, display: &Rect, wallpaper: &Wallpaper) -> Result<(), Error>;
}

/// Where layouts are kept. [`SettingsStore`] is its other half.
pub trait LayoutStore {
    fn load(&mut self) -> Result<Vec<Layout>, Error>;
    fn save(&mut self, layouts: &[Layout]) -> Result<(), Error>;
    /// The window each pin stood for when it was last seen.
    fn load_marks(&mut self) -> Result<HashMap<PinId, WindowMark>, Error>;
    fn save_marks(&mut self, marks: &HashMap<PinId, WindowMark>) -> Result<(), Error>;
    /// The ids of the sound outputs that a layout muted and that still are.
    fn load_muted_outputs(&mut self) -> Result<BTreeSet<String>, Error>;
    fn save_muted_outputs(&mut self, outputs: &BTreeSet<String>) -> Result<(), Error>;
}
