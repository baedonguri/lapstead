//! What the app asks of the system it runs on besides windows and displays: notifications,
//! opening at login, app icons, updates and what the system reports by itself.

use crate::{Action, Desktop, Error, Hold, Power, Rect, Version};
use serde::Serialize;
use std::path::Path;

/// What a notification is about.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Topic {
    #[default]
    Windows,
    Update,
}

/// A notification. A new one replaces the one before about the same topic.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notice {
    pub topic: Topic,
    pub title: String,
    pub body: String,
    /// Id and label. A press reports the id. Only for windows.
    pub buttons: Vec<(String, String)>,
}

/// Whether the system shows the notifications of this app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Notices {
    Allowed,
    /// The person turned them off. Only the settings of the system can change that.
    Denied,
    /// Nobody has asked them yet.
    Unasked,
}

/// Something the system reports by itself.
#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    /// A display came, went or changed. Often several times for one cable.
    DisplaysChanged,
    /// The displays or the computer sleep or wake up. Any of these can come twice, or not at all.
    Power(Power),
    /// A sound output came or went, another one is in use, or one was muted or no longer is.
    SoundChanged,
    /// An app started, named by its bundle ID.
    AppStarted(String),
    /// Another desktop or another app came to the front.
    WindowsShown,
    /// The id of a pressed button of a notification, or `None` for a click on the notification itself.
    NoticePressed(Option<String>),
    /// The keys of [`Desktop::listen_for`] for this action were pressed.
    ShortcutPressed(Action),
    /// The keys for this action are up again. For [`Action::Switch`] that means the modifier keys: the other one goes up
    /// and down to pick the next layout.
    ShortcutReleased(Action),
    /// The person pressed Esc while the keys for this action were held. They still get up later.
    ShortcutCancelled(Action),
    /// The mouse moved a window of another app. Comes again and again until the drop, while
    /// [`Desktop::watch_drags`] is on. A window that only changes its size is not reported.
    Dragged(Hold),
    /// The mouse let go of the window reported last.
    Dropped(Hold),
    /// The mouse let go of that window at some time, and the system did not say when or where.
    DragLost,
    /// The person started the app while it was running.
    StartedAgain,
}

/// One system Lapstead runs on. A crate next to `crates/mac` implements it for another one, and
/// the compiler then lists everything that is missing.
pub trait Platform: Send + Sync + 'static {
    type Desktop: Desktop;

    /// Call it before anything else. When another copy of the app runs already, this one has to end, and the other
    /// one gets [`Signal::StartedAgain`].
    fn is_only_one(&self) -> bool;

    /// Call it on the thread that will use the desktop: its windows may be bound to that thread.
    fn desktop(&self) -> Self::Desktop;

    /// Call it once, on the main thread, while the app starts: a press that started the app is lost
    /// later. `tell` is called on any thread.
    fn listen(&self, tell: impl Fn(Signal) + Send + Sync + 'static);

    /// Shows a notification. Nothing is shown where the person does not allow notifications.
    fn show_notice(&self, notice: &Notice);
    /// Takes back a notification about windows that no longer fits.
    fn clear_notice(&self);
    /// May wait for the system for a moment, so never call it on a thread others wait for.
    fn notices(&self) -> Notices;
    /// Has the system ask the person to allow notifications, unless they have answered before. Waits for them.
    fn ask_for_notices(&self) -> Notices;
    /// Opens the settings of the system where the person allows notifications.
    fn open_notice_settings(&self);

    /// Call it on the main thread while the app starts. Whether the system started the app at login, not the person.
    fn started_at_login(&self) -> bool;
    /// Whether the system opens the app at login. `None` when only the settings of the system can turn that on.
    fn opens_at_login(&self) -> Option<bool>;
    fn set_opens_at_login(&self, on: bool) -> Result<(), Error>;
    /// Opens the settings of the system where the person allows opening at login.
    fn open_login_settings(&self);
    /// Opens the settings of the system where the person allows moving the windows of other apps.
    fn open_access_settings(&self);

    /// Shows the window of this app with this title above everything else, on the display the mouse is on. `frame` gets
    /// the frames of all displays and the usable area of that one, and answers where. The window takes clicks, but the
    /// app in front stays in front and keeps the keyboard.
    fn show_above(&self, title: &str, frame: impl Fn(&[Rect], &Rect) -> Rect + Send + 'static);
    /// Takes a window away that [`Platform::show_above`] has shown.
    fn hide_above(&self, title: &str);

    /// The icon of an installed app as a PNG at least `size` pixels wide.
    fn app_icon(&self, bundle_id: &str, size: u32) -> Option<Vec<u8>>;

    /// Puts a PNG on the clipboard.
    fn copy_picture(&self, png: &[u8]) -> Result<(), Error>;
    /// Puts a text on the clipboard.
    fn copy_text(&self, text: &str) -> Result<(), Error>;
    /// Lets the person choose where to save a PNG. Choosing nothing is no failure. Waits for them, so never call it on
    /// a thread others wait for.
    fn save_picture(&self, png: &[u8]) -> Result<(), Error>;

    /// Lets the person choose a picture file. `None` when they chose none. Waits for them, so never call it on a thread
    /// others wait for.
    fn choose_picture(&self) -> Option<String>;
    /// A picture file in small, as something a browser can show. `None` when it is gone or no picture.
    fn small_picture(&self, file: &str) -> Option<Vec<u8>>;

    /// Shows a file in its folder, or the folder if the system has no way to point at a file.
    fn show_file(&self, file: &Path);

    /// Asks for the newest released version. Uses the network, so never call it on a thread others wait for.
    fn newest_version(&self) -> Result<Version, Error>;
    /// Downloads a version, checks that it comes from the maker of this app, and puts it in the place of this
    /// app, which has to restart then. After a failure this app is still there. Takes as long as the download.
    fn install(&self, version: Version) -> Result<(), Error>;
    /// Opens the page where the person can download the app.
    fn open_download_page(&self);
}
