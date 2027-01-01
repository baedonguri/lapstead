//! Turns what the core wants to tell into a notification, and its buttons back into requests.

use lapstead_core::{Arrival, Effect, Notice, Press, PutBack, Topic, Version};
use serde::Deserialize;

/// macOS shows at most this many buttons in full.
const BUTTONS: usize = 4;

/// The sentences of notifications in the language of the interface.
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Arrivals {
    /// The name of the default layout.
    laptop: String,
    /// `{name}` stands for the layout.
    ask_title: String,
    ask_text: String,
    ask_many_title: String,
    ask_many_text: String,
    /// `{name}` stands for the layout that can be fitted.
    fit_title: String,
    fit_text: String,
    fit: String,
    done_title: String,
    /// `{n}` stands for a number of windows.
    moved: String,
    /// `{name}` stands for the sound output.
    sound: String,
    no_sound: String,
    muted: String,
    unmuted: String,
    no_mute: String,
    no_wallpaper: String,
    skipped: String,
    /// `{n}` stands for a number of apps, here and in `open`.
    closed: String,
    opening: String,
    open: String,
    save_title: String,
    save_text: String,
    save: String,
    /// `{name}` stands for the new layout, `{n}` for a number of windows.
    saved_title: String,
    saved_text: String,
    /// After sleeping.
    back_title: String,
    ask_back_title: String,
    ask_back_text: String,
    /// `{version}` stands for the newer one.
    update_title: String,
    update_text: String,
    /// When the app can't go on by itself.
    stopped_title: String,
    stopped_text: String,
    restore: String,
    undo: String,
}

/// The name a button or a menu entry carries, so the press finds its way back.
pub fn press_id(press: &Press) -> String {
    match press {
        Press::Restore(layout) => format!("restore {layout}"),
        Press::Fit(layout) => format!("fit {layout}"),
        Press::Undo(change) => format!("undo {change}"),
        Press::Open(layout) => format!("open {layout}"),
        Press::Save => "save desktop".into(),
        Press::PutBack => "back sleep".into(),
    }
}

pub fn press_from(id: &str) -> Option<Press> {
    match id.split_once(' ')? {
        ("restore", layout) => Some(Press::Restore(layout.into())),
        ("fit", layout) => Some(Press::Fit(layout.into())),
        ("open", layout) => Some(Press::Open(layout.into())),
        ("save", _) => Some(Press::Save),
        ("back", _) => Some(Press::PutBack),
        ("undo", change) => change.parse().ok().map(Press::Undo),
        _ => None,
    }
}

impl Arrivals {
    fn name<'a>(&'a self, layout: &'a str) -> &'a str {
        if layout.is_empty() {
            &self.laptop
        } else {
            layout
        }
    }

    /// The notification for something the core wants to tell, in the language of the screen.
    pub fn notice(&self, effect: Effect) -> Option<Notice> {
        match effect {
            Effect::ClearNotices | Effect::LookForVersion | Effect::ShowChoices(_) | Effect::HideChoices => None,
            Effect::Arrived(arrival) => self.arrived(arrival),
            Effect::OfferToSave => Some(self.offer()),
            Effect::OfferToPutBack => Some(self.offer_to_put_back()),
            Effect::PutBack(done) => Some(self.put_back(&done)),
            Effect::Saved { name, windows, change } => Some(self.saved(&name, windows, change)),
            Effect::NewVersion(version) => Some(self.new_version(version)),
        }
    }

    fn arrived(&self, arrival: Arrival) -> Option<Notice> {
        match arrival {
            Arrival::Same | Arrival::Nothing | Arrival::Unknown => None,
            Arrival::Ask(layouts) => Some(match layouts.as_slice() {
                [(id, name)] => Notice {
                    topic: Topic::Windows,
                    title: self.ask_title.replace("{name}", self.name(name)),
                    body: self.ask_text.clone(),
                    buttons: vec![(press_id(&Press::Restore(id.clone())), self.restore.clone())],
                },
                _ => Notice {
                    topic: Topic::Windows,
                    title: self.ask_many_title.clone(),
                    body: self.ask_many_text.clone(),
                    buttons: layouts
                        .into_iter()
                        .take(BUTTONS)
                        .map(|(id, name)| (press_id(&Press::Restore(id)), self.name(&name).into()))
                        .collect(),
                },
            }),
            Arrival::Fit { layout, name } => Some(Notice {
                topic: Topic::Windows,
                title: self.fit_title.replace("{name}", &name),
                body: self.fit_text.clone(),
                buttons: vec![(press_id(&Press::Fit(layout)), self.fit.clone())],
            }),
            Arrival::Restored { name, result, layout, closed, change } => {
                let skipped = result.unsure + result.failed;
                let lines = [
                    count(&self.moved, result.moved),
                    result.sound.map(|output| self.sound.replace("{name}", &output)),
                    result.sound_failed.then(|| self.no_sound.clone()),
                    result.muted.map(|muted| if muted { &self.muted } else { &self.unmuted }.clone()),
                    result.mute_failed.then(|| self.no_mute.clone()),
                    result.wallpaper_failed.then(|| self.no_wallpaper.clone()),
                    count(&self.skipped, skipped),
                    count(&self.opening, result.opened),
                    count(&self.closed, closed),
                ];
                let open = count(&self.open, closed).map(|label| (press_id(&Press::Open(layout)), label));
                let undo = change.map(|c| (press_id(&Press::Undo(c)), self.undo.clone()));
                Some(Notice {
                    topic: Topic::Windows,
                    title: self.done_title.replace("{name}", self.name(&name)),
                    body: lines.into_iter().flatten().collect::<Vec<_>>().join(" "),
                    buttons: open.into_iter().chain(undo).collect(),
                })
            }
        }
    }

    /// Offers to save displays that no layout is for.
    fn offer(&self) -> Notice {
        Notice {
            topic: Topic::Windows,
            title: self.save_title.clone(),
            body: self.save_text.clone(),
            buttons: vec![(press_id(&Press::Save), self.save.clone())],
        }
    }

    fn offer_to_put_back(&self) -> Notice {
        Notice {
            topic: Topic::Windows,
            title: self.ask_back_title.clone(),
            body: self.ask_back_text.clone(),
            buttons: vec![(press_id(&Press::PutBack), self.restore.clone())],
        }
    }

    /// Without buttons: a click opens the window, where it can be installed.
    fn new_version(&self, version: Version) -> Notice {
        Notice {
            topic: Topic::Update,
            title: self.update_title.replace("{version}", &version.to_string()),
            body: self.update_text.clone(),
            buttons: vec![],
        }
    }

    /// The last thing there is to tell. Without words nothing was restored yet that could be missed.
    pub fn stopped(&self) -> Option<Notice> {
        (!self.stopped_title.is_empty()).then(|| Notice {
            topic: Topic::Windows,
            title: self.stopped_title.clone(),
            body: self.stopped_text.clone(),
            buttons: vec![],
        })
    }

    fn put_back(&self, done: &PutBack) -> Notice {
        Notice {
            topic: Topic::Windows,
            title: self.back_title.clone(),
            body: count(&self.moved, done.windows).unwrap_or_default(),
            buttons: vec![(press_id(&Press::Undo(done.change)), self.undo.clone())],
        }
    }

    fn saved(&self, name: &str, windows: u32, change: Option<u64>) -> Notice {
        Notice {
            topic: Topic::Windows,
            title: self.saved_title.replace("{name}", name),
            body: count(&self.saved_text, windows).unwrap_or_default(),
            buttons: change.map(|c| (press_id(&Press::Undo(c)), self.undo.clone())).into_iter().collect(),
        }
    }
}

/// `None` leaves out a line about nothing.
fn count(text: &str, n: u32) -> Option<String> {
    (n > 0).then(|| text.replace("{n}", &n.to_string()))
}
