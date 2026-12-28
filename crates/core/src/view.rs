//! What the screen gets to see. `cargo test` turns these types into `ui/bridge/types`.

use crate::{Error, LayoutId, PinId, Rect, WindowId};
use serde::Serialize;

/// Everything the screen needs, sent as a whole. A higher `revision` is newer.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    pub revision: u32,
    pub has_access: bool,
    pub store_error: Option<Error>,
    pub monitors: Vec<MonitorView>,
    /// While displays are connected, at least one of these is for them.
    pub layouts: Vec<LayoutView>,
    pub can_undo: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct MonitorView {
    pub key: String,
    pub name: String,
    pub frame: Rect,
    /// `frame` without the menu bar and the Dock.
    pub visible: Rect,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct LayoutView {
    pub id: LayoutId,
    pub name: String,
    pub icon: Option<String>,
    pub open_apps: bool,
    /// The one for the laptop on its own. It is always there, and its name is empty.
    pub is_default: bool,
    /// The person changed something in it. Until then nothing about it is stored.
    pub saved: bool,
    /// The monitors of this layout are the ones connected now.
    pub connected: bool,
    pub monitors: Vec<MonitorView>,
    /// The displays are arranged differently in macOS than in this layout. Restoring changes that too.
    pub displays_moved: bool,
    pub pins: Vec<PinView>,
    /// Windows on screen that are not pinned here. While not connected, `rect` is where
    /// pinning would put them, not where they are.
    pub open: Vec<OpenView>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PinView {
    pub id: PinId,
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    /// The saved position, on the monitors of the layout.
    pub rect: Rect,
    /// The real window and where it is now. `None` while it can't be seen.
    pub now: Option<OpenView>,
    /// `now` is only the closest window of the same app: neither its title nor anything seen
    /// while running says it is the pinned one. Never move it without the person asking.
    pub guessed: bool,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct OpenView {
    pub id: WindowId,
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    pub rect: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Status {
    InPlace,
    Moved,
    /// The app is running, but this window is not on screen.
    NotVisible,
    NotRunning,
    /// The layout is not connected, or there is no permission to look.
    Unknown,
}
