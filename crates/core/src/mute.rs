//! Muted layouts. Which outputs a layout muted is remembered, also after a restart, so the next layout can turn on
//! what this app turned off, and nothing that the person did on the Mac.

use crate::surroundings::Replaced;
use crate::{App, Desktop, Error, Layout, LayoutId, LayoutStore};

/// An output as it was before it was muted, or no longer was.
#[derive(Clone, Debug)]
pub(crate) struct Muting {
    output: String,
    was_muted: bool,
    /// A layout had muted it, not the person.
    by_layout: bool,
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Mutes a layout, or no longer. The one in use does that right away, whoever muted the output.
    pub fn set_muted(&mut self, layout: &LayoutId, muted: bool) -> Result<(), Error> {
        self.read_monitors();
        let mut replaced = Replaced::default();
        if self.is_in_use(self.layout(layout)?) {
            self.sight.read_sound();
            if let Err(e) = self.mute_now(muted, &mut replaced) {
                self.put_surroundings_back(&replaced);
                return Err(e);
            }
        }
        let saved = self.edit(layout, vec![], |l| l.muted = muted);
        self.keep_or_put_back(saved, replaced)
    }

    fn mute_now(&mut self, muted: bool, replaced: &mut Replaced) -> Result<(), Error> {
        self.mute_for(muted, replaced)?;
        // What is left is muted by the person, who wants it on now. An output that can't be muted is on already.
        let sound = self.sight.sound();
        match sound.current.clone().filter(|_| !muted && sound.is_muted() == Some(true)) {
            Some(output) => self.mute(output, false, replaced),
            None => Ok(()),
        }
    }

    /// Mutes the output in use for a muted layout. For any other it only turns on what muted layouts turned off.
    /// Goes by the last look at the sound. Answers whether anything changed.
    pub(crate) fn mute_for(&mut self, muted: bool, replaced: &mut Replaced) -> Result<bool, Error> {
        let outputs = self.outputs_to_mute(muted)?;
        let mut changed = false;
        for output in outputs {
            match self.mute(output, muted, replaced) {
                Ok(()) => changed = true,
                Err(e) if muted => return Err(e),
                Err(_) => {} // It stays remembered, and the next layout tries again.
            }
        }
        Ok(changed)
    }

    /// The ids of the outputs that change with a layout that is muted or not. Fails if the one in use can't be muted.
    fn outputs_to_mute(&self, muted: bool) -> Result<Vec<String>, Error> {
        let sound = self.sight.sound();
        if muted {
            let is_on = !sound.is_muted().ok_or(Error::MuteRefused)?;
            return Ok(sound.current.iter().filter(|_| is_on).cloned().collect());
        }
        let by_layout = self.library.muted_outputs().iter();
        Ok(by_layout.filter(|id| sound.muted.get(*id) == Some(&true)).cloned().collect())
    }

    fn mute(&mut self, output: String, muted: bool, replaced: &mut Replaced) -> Result<(), Error> {
        self.sight.mute(&output, muted)?;
        let by_layout = self.library.muted_outputs().contains(&output);
        self.library.set_muted_output(&output, muted);
        replaced.muted.push(Muting { output, was_muted: !muted, by_layout });
        Ok(())
    }

    /// Answers with the way back from this.
    pub(crate) fn put_mute_back(&mut self, replaced: &[Muting]) -> Vec<Muting> {
        let mut changed = vec![];
        for before in replaced {
            let output = before.output.clone();
            let was_muted = self.sight.sound().muted.get(&output).copied().unwrap_or(!before.was_muted);
            let by_layout = self.library.muted_outputs().contains(&output);
            if self.sight.mute(&before.output, before.was_muted).is_ok() {
                self.library.set_muted_output(&before.output, before.by_layout);
                changed.push(Muting { output, was_muted, by_layout });
            }
        }
        changed
    }

    /// Forgets outputs that the person turned on since a layout muted them: they may mute them again on their own.
    pub(crate) fn forget_unmuted(&mut self) {
        let is_on = |id: &&String| self.sight.sound().muted.get(*id) == Some(&false);
        let on: Vec<String> = self.library.muted_outputs().iter().filter(is_on).cloned().collect();
        for output in on {
            self.library.set_muted_output(&output, false);
        }
    }

    /// Whether restoring a connected layout would mute an output, or turn one on.
    pub(crate) fn mute_differs(&self, l: &Layout) -> bool {
        self.outputs_to_mute(l.muted).is_ok_and(|outputs| !outputs.is_empty())
    }

    /// Whether no sound comes out in a layout. For the one in use that is what the Mac does now, however it came to
    /// that, and for any other what was chosen.
    pub(crate) fn is_silent(&self, l: &Layout) -> bool {
        let now = self.sight.sound().is_muted().filter(|_| self.is_in_use(l));
        now.unwrap_or(l.muted)
    }

    /// Whether the mute of a layout and the Mac go together. Of several for the connected displays only the one
    /// restored last does, or else the preferred one. Unlike `layout_in_use` this counts layouts without content and
    /// new ones, because their speaker can be pressed too.
    pub(crate) fn is_in_use(&self, l: &Layout) -> bool {
        let all = self.library.layouts().iter().chain(&self.drafts);
        let connected: Vec<&Layout> = all.filter(|l| self.sight.is_connected(l)).collect();
        let used = match connected[..] {
            [only] => Some(only),
            _ => {
                let last = connected.iter().find(|l| self.session.here.active.as_ref() == Some(&l.id));
                last.or_else(|| connected.iter().find(|l| l.preferred)).copied()
            }
        };
        used.is_some_and(|used| used.id == l.id)
    }
}
