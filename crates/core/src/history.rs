//! What can be taken back, newest last.

use crate::monitors::Origins;
use crate::{Layout, Rect, WindowId};

const LIMIT: usize = 40;

/// Everything one change touched, as it was before.
pub(crate) struct Step {
    pub id: u64,
    pub layouts: Vec<Layout>,
    /// The real windows that were moved, and where they were.
    pub windows: Vec<(WindowId, Rect)>,
    /// The real displays that were moved, and where they were.
    pub displays: Option<Origins>,
}

#[derive(Default)]
pub(crate) struct History {
    steps: Vec<Step>,
    /// Every step gets a number of its own, so an old "Undo" can't take back something newer.
    count: u64,
}

impl History {
    pub fn push(&mut self, layouts: Vec<Layout>, windows: Vec<(WindowId, Rect)>, displays: Option<Origins>) {
        self.count += 1;
        self.steps.push(Step { id: self.count, layouts, windows, displays });
        if self.steps.len() > LIMIT {
            self.steps.remove(0);
        }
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
