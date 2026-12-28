//! Displays that no layout is for yet: once the windows are arranged, saving them is one press away.

use crate::monitors::same_setup;
use crate::{App, Desktop, Error, LayoutStore, WindowId};

/// Looks without movement before asking.
const QUIET: u32 = 3;
/// Looks before giving up on someone who leaves the windows as they are.
const LIMIT: u32 = 90;

#[derive(Debug, PartialEq, Eq)]
pub enum Wait {
    Longer,
    Ask,
    GiveUp,
}

/// Finds the moment to ask: after windows were moved, and then left alone for a while.
/// Asking right away would save the mess macOS made of them.
#[derive(Debug, Default)]
pub struct Patience {
    looks: u32,
    moved: bool,
    quiet: u32,
}

impl Patience {
    pub fn look(&mut self, moved: bool) -> Wait {
        self.looks += 1;
        self.moved |= moved;
        self.quiet = if moved { 0 } else { self.quiet + 1 };
        if self.moved && self.quiet >= QUIET {
            Wait::Ask
        } else if self.looks >= LIMIT {
            Wait::GiveUp
        } else {
            Wait::Longer
        }
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Whether to offer a layout for the connected displays. A laptop on its own is no place to remember,
    /// and with borrowed positions there is one that works already.
    pub fn is_unknown(&self) -> bool {
        self.sight.has_access()
            && self.unsaved().is_some_and(|l| l.pins.is_empty())
            && !self.session.asked.iter().any(|m| same_setup(m, self.sight.monitors()))
    }

    /// Remembers the question, so it comes up once for the same displays.
    pub fn asked_to_save(&mut self) {
        self.session.asked.push(self.sight.monitors().to_vec());
    }

    /// Whether a window is somewhere else than at the last call. Windows that came or went don't count:
    /// switching desktops changes those.
    pub fn windows_moved(&mut self) -> bool {
        self.refresh();
        let now: Vec<_> = self.sight.windows().iter().map(|w| (w.id, w.frame)).collect();
        let before = std::mem::replace(&mut self.session.looked, now);
        self.session.looked.iter().any(|(id, frame)| before.iter().any(|(old, was)| old == id && was != frame))
    }

    /// Saves the connected displays and every window on screen as a new layout, in one undo step.
    /// Answers with the name and the number of windows, or `None` if there is a layout for these
    /// displays by now, or no window.
    pub fn save_desktop(&mut self) -> Result<Option<(String, u32)>, Error> {
        self.refresh();
        let windows: Vec<WindowId> = self.sight.windows().iter().map(|w| w.id).collect();
        let Some(l) = self.unsaved().filter(|_| !windows.is_empty()) else { return Ok(None) };
        let (id, name) = (l.id.clone(), l.name.clone());
        self.pin(&id, &windows)?;
        Ok(Some((name, self.layout(&id)?.pins.len() as u32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_once_the_windows_rest() {
        let mut p = Patience::default();
        let looks = [false, false, false, false, true, false, true, false, false, false];
        let answers: Vec<Wait> = looks.into_iter().map(|moved| p.look(moved)).collect();
        assert!(answers[..9].iter().all(|a| *a == Wait::Longer));
        assert_eq!(answers[9], Wait::Ask);
    }

    #[test]
    fn gives_up_when_nothing_moves() {
        let mut p = Patience::default();
        assert!((1..LIMIT).all(|_| p.look(false) == Wait::Longer));
        assert_eq!(p.look(false), Wait::GiveUp);
    }
}
