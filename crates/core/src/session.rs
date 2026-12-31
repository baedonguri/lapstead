//! What the app noticed since it started. None of it is saved.

use crate::drag::Drag;
use crate::fitting::Fitted;
use crate::late::Late;
use crate::sleep::Slept;
use crate::surroundings::Awaited;
use crate::unfolding::Unfolded;
use crate::{Action, LayoutId, Monitor, Rect, Version, WindowId};
use std::collections::{BTreeSet, HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Session {
    /// The displays that were last settled, see `App::displays_settled`. `None` until the first time.
    pub settled: Option<Vec<Monitor>>,
    /// Displays changed during the last restore, so whatever settles next is an arrival, even the same ones.
    pub was_interrupted: bool,
    /// The layout restored last on these displays.
    pub active: Option<LayoutId>,
    /// The layout with external displays that was in use last.
    pub last_desk: Option<LayoutId>,
    pub unfolded: Option<Unfolded>,
    /// Apps that just started, by bundle ID, each with the windows already put in place.
    pub starting: HashMap<String, Vec<WindowId>>,
    pub awaited_sound: Option<Awaited>,
    /// Bundle IDs of apps this app started itself.
    pub requested: HashSet<String>,
    /// The layout the person had fitted to the connected displays, until others are settled.
    pub fitted: Option<Fitted>,
    /// Displays without a layout that the person was already asked about.
    pub asked: Vec<Vec<Monitor>>,
    /// Where the windows were at the last look, see `App::windows_moved`.
    pub looked: Vec<(WindowId, Rect)>,
    /// What the computer looked like before it slept, until its windows are back in place.
    pub slept: Option<Slept>,
    /// Windows the last restore could not reach.
    pub late: Option<Late>,
    /// The window the mouse is moving.
    pub drag: Option<Drag>,
    /// The lock screen is in front of everything.
    pub is_locked: bool,
    /// The window that is being dragged by [`App::move_open`](crate::App::move_open), and the undo step of the drag.
    pub dragged: Option<(WindowId, u64)>,
    /// The saved shortcuts that don't work.
    pub refused_shortcuts: BTreeSet<Action>,
    /// The newest released version, as of the last answer.
    pub newest: Option<Version>,
    /// Newer versions the person was already told about.
    pub told: Vec<Version>,
}
