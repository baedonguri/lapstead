//! What the app noticed since it started. None of it is saved.

use crate::drag::Drag;
use crate::fitting::Fitted;
use crate::history::{Spot, Step};
use crate::late::Late;
use crate::sleep::Slept;
use crate::surroundings::Awaited;
use crate::switching::Switching;
use crate::unfolding::Unfolded;
use crate::{Action, LayoutId, Monitor, Rect, Version, WindowId};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Session {
    /// The displays that were last settled, see `App::displays_settled`. `None` until the first time.
    pub settled: Option<Vec<Monitor>>,
    /// Displays changed during the last restore, so whatever settles next is an arrival, even the same ones.
    pub was_interrupted: bool,
    pub here: Here,
    /// The layout with external displays that was in use last.
    pub last_desk: Option<LayoutId>,
    /// Apps that just started, by bundle ID, each with the windows already put in place.
    pub starting: HashMap<String, Vec<WindowId>>,
    /// Bundle IDs of apps this app started itself.
    pub requested: HashSet<String>,
    /// Displays without a layout that the person was already asked about.
    pub asked: Vec<Vec<Monitor>>,
    /// Where the windows were at the last look, see `App::windows_moved`.
    pub looked: Vec<(WindowId, Rect)>,
    /// What the computer looked like before it slept, until its windows are back in place.
    pub slept: Option<Slept>,
    /// The window the mouse is moving.
    pub drag: Option<Drag>,
    /// The lock screen is in front of everything.
    pub is_locked: bool,
    /// The window that is being dragged by [`App::move_open`](crate::App::move_open), and the undo step of the drag.
    pub dragged: Option<(WindowId, u64)>,
    /// What there is to pick from while the shortcut for switching is held.
    pub switching: Option<Switching>,
    /// Bundle IDs of apps this app has hidden, each with whether a look has found it hidden since: that takes the system a
    /// moment.
    pub hidden: BTreeMap<String, bool>,
    /// Those of them that were hidden on the way from a layout to another one. Back in it they show again, also when they
    /// have no saved window there.
    pub set_aside: HashMap<LayoutId, Vec<String>>,
    /// The saved shortcuts that don't work.
    pub refused_shortcuts: BTreeSet<Action>,
    /// The newest released version, as of the last answer.
    pub newest: Option<Version>,
    /// Newer versions the person was already told about.
    pub told: Vec<Version>,
}

/// What goes on with the displays that are connected. Others start with nothing of it, and after sleep it goes on where
/// it stopped. So it is replaced as a whole, and nothing of it can be left over on the wrong displays.
#[derive(Clone, Default)]
pub(crate) struct Here {
    /// The layout restored last.
    pub active: Option<LayoutId>,
    /// The layout the person had fitted to these displays.
    pub fitted: Option<Fitted>,
    /// The display the laptop stands in for.
    pub unfolded: Option<Unfolded>,
    /// Windows the last restore could not reach.
    pub late: Option<Late>,
    /// A sound output the last restore did not find.
    pub awaited_sound: Option<Awaited>,
}

impl Here {
    /// What goes on since a step ends with it when it is taken back, or follows what is last without it.
    pub fn leave(&mut self, step: &Step, last: Option<u64>) {
        self.fitted.take_if(|fitted| fitted.change == Some(step.id));
        self.unfolded.take_if(|unfolded| unfolded.change == Some(step.id));
        // Later features follow the layout in use, so it goes back along with its windows.
        if let Some((before, after)) = &step.active {
            if self.active == *after {
                self.active = before.clone();
            }
        }
        // Its windows would undo a part of this.
        self.late.take_if(|late| late.undo == Spot::In(step.id));
        if let Some(late) = self.late.as_mut().filter(|late| late.undo == Spot::After(Some(step.id))) {
            late.undo = Spot::After(last);
        }
    }
}
