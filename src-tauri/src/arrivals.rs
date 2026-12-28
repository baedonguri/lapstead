//! Turns what happened when displays were connected into a notification, and its buttons back into requests.

use crate::system::Notice;
use lapstead_core::{Arrival, AutoRestore, LayoutId};
use serde::Deserialize;

/// macOS shows at most this many buttons in full.
const BUTTONS: usize = 4;

/// The choice in the settings, and the sentences in the language of the interface.
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Arrivals {
    auto: String,
    /// Also put the windows of apps that start later in place.
    pub place: bool,
    /// The name of the default layout.
    laptop: String,
    /// `{name}` stands for the layout.
    ask_title: String,
    ask_text: String,
    ask_many_title: String,
    ask_many_text: String,
    done_title: String,
    /// `{n}` stands for a number of windows.
    moved: String,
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
    restore: String,
    undo: String,
}

pub enum Press {
    Restore(LayoutId),
    Undo(u64),
    /// Start the closed apps of a layout.
    Open(LayoutId),
    /// Save the displays and windows as they are now.
    Save,
}

impl Press {
    pub fn id(&self) -> String {
        match self {
            Press::Restore(layout) => format!("restore {layout}"),
            Press::Undo(change) => format!("undo {change}"),
            Press::Open(layout) => format!("open {layout}"),
            Press::Save => "save desktop".into(),
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id.split_once(' ')? {
            ("restore", layout) => Some(Press::Restore(layout.into())),
            ("open", layout) => Some(Press::Open(layout.into())),
            ("save", _) => Some(Press::Save),
            ("undo", change) => change.parse().ok().map(Press::Undo),
            _ => None,
        }
    }
}

impl Arrivals {
    pub fn auto(&self) -> AutoRestore {
        match self.auto.as_str() {
            "on" => AutoRestore::On,
            "ask" => AutoRestore::Ask,
            _ => AutoRestore::Off,
        }
    }

    fn name<'a>(&'a self, layout: &'a str) -> &'a str {
        if layout.is_empty() {
            &self.laptop
        } else {
            layout
        }
    }

    pub fn notice(&self, arrival: Arrival) -> Option<Notice> {
        match arrival {
            Arrival::Same | Arrival::Nothing | Arrival::Unknown => None,
            Arrival::Ask(layouts) => Some(match layouts.as_slice() {
                [(id, name)] => Notice {
                    title: self.ask_title.replace("{name}", self.name(name)),
                    body: self.ask_text.clone(),
                    buttons: vec![(Press::Restore(id.clone()).id(), self.restore.clone())],
                },
                _ => Notice {
                    title: self.ask_many_title.clone(),
                    body: self.ask_many_text.clone(),
                    buttons: layouts
                        .into_iter()
                        .take(BUTTONS)
                        .map(|(id, name)| (Press::Restore(id).id(), self.name(&name).into()))
                        .collect(),
                },
            }),
            Arrival::Restored { name, result, layout, closed, change } => {
                let skipped = result.unsure + result.failed;
                let lines = [
                    count(&self.moved, result.moved),
                    count(&self.skipped, skipped),
                    count(&self.opening, result.opened),
                    count(&self.closed, closed),
                ];
                let open = count(&self.open, closed).map(|label| (Press::Open(layout).id(), label));
                let undo = change.map(|c| (Press::Undo(c).id(), self.undo.clone()));
                Some(Notice {
                    title: self.done_title.replace("{name}", self.name(&name)),
                    body: lines.into_iter().flatten().collect::<Vec<_>>().join(" "),
                    buttons: open.into_iter().chain(undo).collect(),
                })
            }
        }
    }

    /// Offers to save displays that no layout is for.
    pub fn offer(&self) -> Notice {
        Notice {
            title: self.save_title.clone(),
            body: self.save_text.clone(),
            buttons: vec![(Press::Save.id(), self.save.clone())],
        }
    }

    pub fn saved(&self, name: &str, windows: u32, change: Option<u64>) -> Notice {
        Notice {
            title: self.saved_title.replace("{name}", name),
            body: count(&self.saved_text, windows).unwrap_or_default(),
            buttons: change.map(|c| (Press::Undo(c).id(), self.undo.clone())).into_iter().collect(),
        }
    }
}

/// `None` leaves out a line about nothing.
fn count(text: &str, n: u32) -> Option<String> {
    (n > 0).then(|| text.replace("{n}", &n.to_string()))
}
