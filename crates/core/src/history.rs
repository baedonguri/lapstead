//! What can be taken back, newest last, and what was, to do it again.

use crate::monitors::Origins;
use crate::surroundings::Replaced;
use crate::{Layout, LayoutId, Pose, WindowId};

const LIMIT: usize = 40;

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

/// Everything one change touched, as it was before.
pub(crate) struct Step {
    pub id: u64,
    pub layouts: Vec<Layout>,
    /// The real windows that were moved, and where they were.
    pub windows: Vec<(WindowId, Pose)>,
    /// The real displays that were moved, and where they were.
    pub displays: Option<Origins>,
    pub replaced: Replaced,
    /// Bundle IDs of apps that were hidden by it, and of those that no longer are.
    pub hidden: Vec<String>,
    pub shown: Vec<String>,
    /// The layout that was in use before a restore, and the restored one. `None` for any other change.
    pub active: Option<(Option<LayoutId>, Option<LayoutId>)>,
}

/// Where windows that move later belong in the history.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot {
    /// In the step with this id.
    In(u64),
    /// In a step of their own right after this one. `None`: before all others. That is also where a step was that is
    /// forgotten by now.
    After(Option<u64>),
}

#[derive(Default)]
pub(crate) struct History {
    steps: Vec<Step>,
    /// The way back to each change that was taken back, the last one at the end. Any other change forgets them.
    undone: Vec<Step>,
    /// Every step gets a number of its own, so an old "Undo" can't take back something newer.
    count: u64,
}

impl History {
    /// Answers with the id of the new step.
    pub fn push(&mut self, layouts: Vec<Layout>, windows: Vec<(WindowId, Pose)>, displays: Option<Origins>) -> u64 {
        self.undone.clear();
        self.insert(self.steps.len(), layouts, windows, displays)
    }

    fn insert(
        &mut self,
        at: usize,
        layouts: Vec<Layout>,
        windows: Vec<(WindowId, Pose)>,
        displays: Option<Origins>,
    ) -> u64 {
        self.count += 1;
        let step = Step {
            id: self.count,
            layouts,
            windows,
            displays,
            replaced: Replaced::default(),
            hidden: vec![],
            shown: vec![],
            active: None,
        };
        self.steps.insert(at, step);
        if self.steps.len() > LIMIT {
            self.steps.remove(0);
        }
        self.count
    }

    /// Adds windows that moved unnoticed without becoming the last change, or an undo would take them back
    /// instead of what the person did since. When all the steps there is room for came later, nothing can take them
    /// back. `layouts` are those of now. Answers where the next ones belong.
    pub fn add_windows_at(&mut self, spot: Spot, layouts: &[Layout], windows: Vec<(WindowId, Pose)>) -> Spot {
        let position = |id| self.steps.iter().position(|step| step.id == id);
        let at = match spot {
            Spot::In(id) => {
                if let Some(at) = position(id) {
                    self.steps[at].windows.extend(windows);
                    return spot;
                }
                0
            }
            Spot::After(id) => id.and_then(position).map_or(0, |at| at + 1),
        };
        if at == 0 && self.steps.len() == LIMIT {
            return Spot::After(None);
        }
        // The next step knows the layouts as they were at this point.
        let layouts = self.steps.get(at).map_or(layouts, |next| &next.layouts).to_vec();
        Spot::In(self.insert(at, layouts, windows, None))
    }

    /// Adds moved windows to a step as long as it is the last one, or makes a new step for them.
    /// A window the step has already keeps its older pose.
    pub fn add_windows(&mut self, to: Option<u64>, layouts: &[Layout], windows: Vec<(WindowId, Pose)>) -> &Step {
        if to.is_none() || to != self.last_id() {
            self.push(layouts.to_vec(), vec![], None);
        }
        self.undone.clear();
        let step = self.steps.last_mut().expect("there is one, from above or from before");
        for (id, pose) in windows {
            if !step.windows.iter().any(|(other, _)| *other == id) {
                step.windows.push((id, pose));
            }
        }
        step
    }

    pub fn pop(&mut self) -> Option<Step> {
        self.steps.pop()
    }

    /// For a step that could not be taken back after all.
    pub fn put_back(&mut self, step: Step) {
        self.steps.push(step);
    }

    /// Keeps the way back to a change that was just taken back.
    pub fn keep_undone(&mut self, step: Step) {
        self.undone.push(step);
    }

    pub fn pop_undone(&mut self) -> Option<Step> {
        self.undone.pop()
    }

    /// Adds a change that was done again. What was taken back before it can still follow.
    pub fn push_redone(&mut self, step: Step) {
        self.count += 1;
        self.steps.push(Step { id: self.count, ..step });
    }

    /// For a change that failed halfway and was taken back by the app itself, so nobody wants it again.
    pub fn forget_undone(&mut self) {
        self.undone.clear();
    }

    /// For layouts that are no longer those the steps know.
    pub fn forget(&mut self) {
        self.steps.clear();
        self.undone.clear();
    }

    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    pub fn last_id(&self) -> Option<u64> {
        self.steps.last().map(|step| step.id)
    }

    pub fn last_mut(&mut self) -> Option<&mut Step> {
        self.steps.last_mut()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rect;

    #[test]
    fn the_oldest_steps_are_forgotten_and_numbers_never_repeat() {
        let mut h = History::default();
        for _ in 0..LIMIT + 2 {
            h.push(vec![], vec![], None);
        }
        let last = h.pop().unwrap();
        h.push(vec![], vec![], None);
        assert_eq!((last.id, h.last_id()), (LIMIT as u64 + 2, Some(LIMIT as u64 + 3)));
        assert_eq!(std::iter::from_fn(|| h.pop()).count(), LIMIT);
    }

    #[test]
    fn windows_from_before_all_steps_never_become_the_last_change() {
        let moved = |id| vec![(WindowId(id), Rect::default().into())];
        for forgotten in [Spot::In(1), Spot::After(Some(1)), Spot::After(None)] {
            let mut h = History::default();
            for _ in 0..=LIMIT {
                h.push(vec![], vec![], None);
            }
            let last = h.last_id();
            let next = h.add_windows_at(forgotten, &[], moved(1));
            h.add_windows_at(next, &[], moved(2));
            assert_eq!(h.last_id(), last);
            assert!(std::iter::from_fn(|| h.pop()).all(|step| step.windows.is_empty()));
        }
    }
}
