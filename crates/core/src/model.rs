//! What gets saved.

use crate::{LayoutId, PinId, Rect, SoundOutput};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A monitor setup and the windows pinned on it.
/// A new one has no monitors until the person adds them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub id: LayoutId,
    /// Empty for the default layout, see [`Layout::is_default`].
    pub name: String,
    /// The name of an icon in the interface. Missing means the standard one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Restoring also opens the apps that are not running.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_apps: bool,
    /// Where sound comes out here. Missing leaves it as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sound: Option<SoundOutput>,
    /// No sound comes out here.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub muted: bool,
    /// The picture file on a monitor, by its key. Missing ones keep what they have.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub wallpapers: BTreeMap<String, String>,
    /// Of several layouts for the same monitors, this is the one that is restored without asking.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub preferred: bool,
    pub monitors: Vec<SavedMonitor>,
    pub pins: Vec<Pin>,
}

impl Layout {
    /// Whether restoring it can change anything.
    pub(crate) fn has_content(&self) -> bool {
        !self.pins.is_empty() || self.sound.is_some() || self.muted || !self.wallpapers.is_empty()
    }
}

/// What a person chooses about a layout: everything except its monitors and windows.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub name: String,
    pub icon: Option<String>,
    pub open_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedMonitor {
    pub key: String,
    pub name: String,
    pub frame: Rect,
    pub visible: Rect,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pin {
    /// Unique within a layout. One that borrowed its pins from another has them with the same ids.
    pub id: PinId,
    pub bundle_id: String,
    pub app: String,
    pub title: String,
    /// Key of the monitor the window belongs to.
    pub monitor: String,
    /// Relative to the monitor's visible area, 0 to 1.
    pub rect: Rect,
    /// It has the whole monitor for itself. `rect` is where it goes once it no longer does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub full_screen: bool,
}
