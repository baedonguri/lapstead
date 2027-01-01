//! Why a request failed. The screen turns each one into a sentence in the person's language.

use serde::Serialize;

/// On the way to the screen it is `{ code, detail }`. The name of a variant is its code.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, rename = "DeskError"))]
#[serde(tag = "code", content = "detail", rename_all = "camelCase")]
pub enum Error {
    NoAccess,
    NameEmpty,
    /// The name that is taken.
    NameTaken(String),
    WorkspaceGone,
    /// No display is connected that a layout could be for.
    NoDisplay,
    NoDisplaysInWorkspace,
    /// The name of the layout.
    NotConnected(String),
    /// The window is closed or on another desktop.
    WindowGone,
    /// The system can no longer reach the window.
    WindowClosed,
    /// The pin is gone.
    NotSaved,
    BadSize,
    /// Displays have to touch without overlapping.
    MustTouch,
    /// The system refused to arrange the displays.
    ArrangeRefused,
    /// The app refused to move its window.
    MoveRefused,
    NotInstalled,
    /// The system could not copy or save the picture of a desk.
    PictureFailed,
    /// Neither a link nor an image with a desk in it, or it is damaged.
    NotADesk,
    /// A later version of the app made it, and this one can't read it.
    DeskTooNew,
    /// Too many windows for a link.
    DeskTooLarge,
    /// The system refused to change what opens at login.
    LoginRefused,
    /// The system refused to use another sound output.
    SoundRefused,
    /// The sound output in use can't be muted, like the speakers of many monitors.
    MuteRefused,
    /// The picture is gone, or the system can't show it.
    WallpaperRefused,
    /// Too few modifier keys, or the system refused because another app has the shortcut.
    ShortcutRefused,
    /// The page with the releases did not answer, or not with a version.
    UpdateUnreachable,
    /// The downloaded app is damaged, not newer, or not signed like this one.
    UpdateRefused,
    /// The system does not let the app replace itself where it is.
    UpdateBlocked,
    /// What the system or the parser said, in English.
    Unreadable(String),
    /// The version of a file that this app can't read.
    BadVersion(u32),
    /// What the system said.
    SaveFailed(String),
    /// The thread that owns the data ended.
    Stopped,
}
