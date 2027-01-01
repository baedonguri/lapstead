//! What a layout changes besides windows: where sound comes out, and the wallpaper of each display.
//! Whatever nobody chose is left alone.

use crate::mute::Muting;
use crate::{App, Desktop, Error, Layout, LayoutId, LayoutStore, Restored};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// A device that can play the sound of the system.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SoundOutput {
    /// The same for this device after a restart.
    pub id: String,
    pub name: String,
}

/// One look at the sound of the system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sound {
    pub outputs: Vec<SoundOutput>,
    /// The id of the output in use.
    pub current: Option<String>,
    /// Whether an output is muted, by its id. The speakers of many monitors can't be, and are missing here.
    pub muted: HashMap<String, bool>,
}

impl Sound {
    /// Whether the output in use is muted. `None` when it can't be.
    pub(crate) fn is_muted(&self) -> Option<bool> {
        self.muted.get(self.current.as_ref()?).copied()
    }

    /// The connected output a layout means: the very same one, or the only one with its name. The speakers of a
    /// monitor get another id when a monitor of the same model takes its place.
    pub(crate) fn find(&self, wanted: &SoundOutput) -> Option<&SoundOutput> {
        self.outputs.iter().find(|o| o.id == wanted.id).or_else(|| {
            let mut same_name = self.outputs.iter().filter(|o| o.name == wanted.name);
            same_name.next().filter(|_| same_name.next().is_none())
        })
    }
}

/// The picture on a display, with all it takes to put it back.
#[derive(Clone, Debug, PartialEq)]
pub struct Wallpaper {
    /// The path of the picture, written the same way each time.
    pub file: String,
    /// How the picture covers the display. What it says is up to the [`Desktop`], and `None` fills the display.
    pub style: Option<String>,
}

/// The layout that still waits for its sound output.
#[derive(Clone, Debug)]
pub(crate) struct Awaited {
    layout: LayoutId,
    /// The output in use after a try that fell short: the system refused, or only one of the same name was there.
    /// Once another one is in use, the person chose it. `None` as long as there was nothing to try.
    instead: Option<String>,
}

/// What was there before a layout changed it, as far as the system said.
#[derive(Debug, Default)]
pub(crate) struct Replaced {
    /// The id of an output.
    pub sound: Option<String>,
    pub muted: Vec<Muting>,
    /// By the key of their monitor.
    pub wallpapers: Vec<(String, Wallpaper)>,
    /// The layout waits for its output since then.
    pub awaits_sound: bool,
}

impl Replaced {
    /// Whether there is nothing to put back.
    pub fn is_empty(&self) -> bool {
        self.sound.is_none() && self.muted.is_empty() && self.wallpapers.is_empty()
    }
}

impl<D: Desktop, S: LayoutStore> App<D, S> {
    /// Chooses where sound comes out in a layout. `None` leaves it as it is. A connected layout changes it right away.
    pub fn set_sound(&mut self, layout: &LayoutId, sound: Option<SoundOutput>) -> Result<(), Error> {
        self.read_monitors();
        let mut replaced = Replaced::default();
        if self.sight.is_connected(self.layout(layout)?) {
            self.sight.read_sound();
            let awaited = self.session.here.awaited_sound.clone();
            if let Err(e) = self.play_on(layout, sound.as_ref(), &mut replaced) {
                self.session.here.awaited_sound = awaited;
                return Err(e);
            }
            let l = self.layout(layout)?;
            if self.is_in_use(l) {
                // The other output may be one that can't be muted. It is what the person just asked for, so it counts.
                let _ = self.mute_for(l.muted, &mut replaced);
            }
        }
        let saved = self.edit(layout, vec![], |l| l.sound = sound);
        self.keep_or_put_back(saved, replaced)
    }

    /// Chooses the picture file on some monitors of a layout. `None` leaves them as they are. A connected layout
    /// changes them right away, so a file the system can't show is never saved.
    pub fn set_wallpaper(&mut self, layout: &LayoutId, monitors: &[String], file: Option<&str>) -> Result<(), Error> {
        self.read_monitors();
        let l = self.layout(layout)?;
        let own = l.monitors.iter().map(|m| &m.key).filter(|key| monitors.contains(key));
        let chosen: BTreeMap<String, String> = own.filter_map(|key| Some((key.clone(), file?.to_string()))).collect();
        let mut replaced = Replaced::default();
        if self.sight.is_connected(l) {
            if let (_, Err(e)) = self.hang(&chosen, &mut replaced) {
                self.put_surroundings_back(&replaced);
                return Err(e);
            }
        }
        let saved = self.edit(layout, vec![], |l| {
            l.wallpapers.retain(|key, _| !monitors.contains(key));
            l.wallpapers.extend(chosen);
        });
        self.keep_or_put_back(saved, replaced)
    }

    /// Makes one undo step of a saved change and what it did to the system.
    pub(crate) fn keep_or_put_back(&mut self, saved: Result<(), Error>, replaced: Replaced) -> Result<(), Error> {
        if saved.is_ok() {
            self.history.last_mut().expect("edit adds a step").replaced = replaced;
        } else {
            self.put_surroundings_back(&replaced);
        }
        saved
    }

    /// Changes everything that is not as the layout has it, and answers with the way back.
    pub(crate) fn change_surroundings(&mut self, l: &Layout, out: &mut Restored) -> Replaced {
        let mut replaced = Replaced::default();
        let (changed, hung) = self.hang(&l.wallpapers, &mut replaced);
        (out.wallpaper_changed, out.wallpaper_failed) = (changed, hung.is_err());
        self.sight.read_sound();
        match self.play_on(&l.id, l.sound.as_ref(), &mut replaced) {
            Ok(output) => out.sound = output.map(|o| o.name),
            Err(_) => out.sound_failed = true,
        }
        match self.mute_for(l.muted, &mut replaced) {
            Ok(changed) => out.muted = changed.then_some(l.muted),
            Err(_) => out.mute_failed = true,
        }
        replaced
    }

    /// Goes by the last look at the sound. Answers with the output if it was another one before. Unless the very
    /// output of the layout plays now, the layout waits for it, see [`App::sound_changed`].
    fn play_on(
        &mut self,
        layout: &LayoutId,
        wanted: Option<&SoundOutput>,
        replaced: &mut Replaced,
    ) -> Result<Option<SoundOutput>, Error> {
        self.session.here.awaited_sound = None;
        let Some(wanted) = wanted else { return Ok(None) };
        let found = self.sight.sound().find(wanted).cloned();
        let before = self.sight.sound().current.clone();
        let result = match &found {
            Some(output) if before.as_ref() != Some(&output.id) => self.sight.play_on(&output.id).map(|()| {
                replaced.sound = before;
                Some(output.clone())
            }),
            _ => Ok(None),
        };
        if result.is_err() || found.as_ref().is_none_or(|output| output.id != wanted.id) {
            let instead = found.and(self.sight.sound().current.clone());
            self.session.here.awaited_sound = Some(Awaited { layout: layout.clone(), instead });
            replaced.awaits_sound = true;
        }
        result
    }

    /// Call this when an output came or went, another one is in use, or one was muted or no longer is.
    /// An output that was missing when its layout was restored gets used now, once: from then on the person decides.
    pub fn sound_changed(&mut self) {
        self.sight.read_sound();
        self.forget_unmuted();
        let Some(Awaited { layout, instead }) = self.session.here.awaited_sound.clone() else { return };
        if instead.is_some() && instead != self.sight.sound().current {
            self.session.here.awaited_sound = None;
            return;
        }
        let Ok(l) = self.layout(&layout) else { return };
        if self.sight.is_connected(l) {
            let (wanted, muted) = (l.sound.clone(), l.muted);
            // The undo of the restore takes back what happened then, not this.
            let mut replaced = Replaced::default();
            if let Ok(Some(_)) = self.play_on(&layout, wanted.as_ref(), &mut replaced) {
                let _ = self.mute_for(muted, &mut replaced);
            }
        }
    }

    /// Looks at the wallpapers again. The system answers slower than about other things, so this happens only when
    /// someone starts to look at them or the displays changed, and whenever this app changes one.
    pub fn read_wallpapers(&mut self) {
        self.sight.read_wallpapers();
    }

    /// Puts pictures on the monitors with these keys. Answers whether any had another one before, and with a
    /// failure if there was one. The other monitors still get theirs.
    fn hang(&mut self, wallpapers: &BTreeMap<String, String>, replaced: &mut Replaced) -> (bool, Result<(), Error>) {
        if wallpapers.is_empty() {
            return (false, Ok(()));
        }
        self.sight.read_wallpapers();
        let (mut changed, mut result) = (false, Ok(()));
        for (key, file) in wallpapers {
            let before = self.sight.wallpaper(key).cloned();
            if before.as_ref().is_some_and(|before| before.file == *file) {
                continue;
            }
            match self.sight.hang(key, &Wallpaper { file: file.clone(), style: None }) {
                Ok(()) => {
                    replaced.wallpapers.extend(before.map(|before| (key.clone(), before)));
                    changed = true;
                }
                Err(e) => result = Err(e),
            }
        }
        (changed, result)
    }

    /// Answers with the way back from this, which is empty if nothing changed. An output or a monitor may be gone by now.
    pub(crate) fn put_surroundings_back(&mut self, replaced: &Replaced) -> Replaced {
        if replaced.awaits_sound || replaced.sound.is_some() {
            self.session.here.awaited_sound = None;
        }
        let mut back = Replaced::default();
        if let Some(id) = &replaced.sound {
            let current = self.sight.sound().current.clone();
            back.sound = current.filter(|_| self.sight.play_on(id).is_ok());
        }
        back.muted = self.put_mute_back(&replaced.muted);
        for (key, before) in &replaced.wallpapers {
            let now = self.sight.wallpaper(key).cloned();
            if self.sight.hang(key, before).is_ok() {
                back.wallpapers.extend(now.map(|now| (key.clone(), now)));
            }
        }
        back
    }

    /// The keys of connected monitors whose wallpaper can't be put back, because the system did not say what it is.
    pub(crate) fn one_way_wallpapers(&self, l: &Layout) -> Vec<String> {
        if !self.sight.is_connected(l) {
            return vec![];
        }
        let keys = l.monitors.iter().map(|m| &m.key);
        keys.filter(|key| self.sight.wallpaper(key).is_none()).cloned().collect()
    }

    /// Whether a layout has this picture file on any display.
    pub fn has_wallpaper(&self, file: &str) -> bool {
        let layouts = self.library.layouts().iter().chain(&self.drafts);
        layouts.flat_map(|l| l.wallpapers.values()).any(|own| own == file)
    }

    /// Whether restoring a layout would change the sound or a wallpaper.
    pub(crate) fn surroundings_differ(&self, l: &Layout) -> bool {
        let sound = self.sight.sound();
        let output = l.sound.as_ref().and_then(|wanted| sound.find(wanted));
        let is_other = |(key, file): (&String, &String)| self.sight.wallpaper(key).is_some_and(|now| now.file != *file);
        self.sight.is_connected(l)
            && (self.mute_differs(l)
                || output.is_some_and(|o| sound.current.as_ref() != Some(&o.id))
                || l.wallpapers.iter().any(is_other))
    }
}
