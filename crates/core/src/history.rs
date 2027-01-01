//! What can be taken back, newest last.

use crate::monitors::Origins;
use crate::surroundings::Replaced;
use crate::{Layout, LayoutId, Rect, WindowId};

const LIMIT: usize = 40;

/// Everything one change touched, as it was before.
pub(crate) struct Step {
    pub id: u64,
    pub layouts: Vec<Layout>,
    /// The real windows that were moved, and where they were.
    pub windows: Vec<(WindowId, Rect)>,
    /// The real displays that were moved, and where they were.
    pub displays: Option<Origins>,
    pub replaced: Replaced,
    /// The layout that was in use before a restore, and the restored one. `None` for any other change.
    pub active: Option<(Option<LayoutId>, LayoutId)>,
}

/// Where windows that move later belong in the history.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spot {
    /// In the step with this id.
    In(u64),
    /// In a step of their own right after this one. `None`: before all others.
    After(Option<u64>),
}

#[derive(Default)]
pub(crate) struct History {
    steps: Vec<Step>,
    /// Every step gets a number of its own, so an old "Undo" can't take back something newer.
    count: u64,
}

impl History {
    /// Answers with the id of the new step.
    pub fn push(&mut self, layouts: Vec<Layout>, windows: Vec<(WindowId, Rect)>, displays: Option<Origins>) -> u64 {
        self.insert(self.steps.len(), layouts, windows, displays)
    }

    fn insert(
        &mut self,
        at: usize,
        layouts: Vec<Layout>,
        windows: Vec<(WindowId, Rect)>,
        displays: Option<Origins>,
    ) -> u64 {
        self.count += 1;
        let step = Step { id: self.count, layouts, windows, displays, replaced: Replaced::default(), active: None };
        self.steps.insert(at, step);
        if self.steps.len() > LIMIT {
            self.steps.remove(0);
        }
        self.count
    }

    /// Adds windows that moved unnoticed without becoming the last change, or an undo would take them back
    /// instead of what the person did since. `layouts` are those of now. Answers where the next ones belong.
    pub fn add_windows_at(&mut self, spot: Spot, layouts: &[Layout], windows: Vec<(WindowId, Rect)>) -> Spot {
        let position = |id| self.steps.iter().position(|step| step.id == id);
        let at = match spot {
            Spot::In(id) => {
                if let Some(at) = position(id) {
                    self.steps[at].windows.extend(windows);
                    return spot;
                }
                self.steps.len()
            }
            Spot::After(None) => 0,
            Spot::After(Some(id)) => position(id).map_or(self.steps.len(), |at| at + 1),
        };
        // The next step knows the layouts as they were at this point.
        let layouts = self.steps.get(at).map_or(layouts, |next| &next.layouts).to_vec();
        Spot::In(self.insert(at, layouts, windows, None))
    }

    /// Adds moved windows to a step as long as it is the last one, or makes a new step for them.
    /// A window the step has already keeps its older frame.
    pub fn add_windows(&mut self, to: Option<u64>, layouts: &[Layout], windows: Vec<(WindowId, Rect)>) -> &Step {
        if to.is_none() || to != self.last_id() {
            self.push(layouts.to_vec(), vec![], None);
        }
        let step = self.steps.last_mut().expect("there is one, from above or from before");
        for (id, frame) in windows {
            if !step.windows.iter().any(|(other, _)| *other == id) {
                step.windows.push((id, frame));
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
}
